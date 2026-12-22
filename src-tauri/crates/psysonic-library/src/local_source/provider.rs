use super::*;
use psysonic_core::local_media::{AuthorizedReader, LocalProvider};

fn valid_relative(path: &str) -> bool {
    !path.is_empty()
        && path.split('/').all(|part| {
            !part.is_empty() && part != "." && part != ".." && !part.contains(char::from(92))
        })
}

pub fn provider_track_location(
    store: &LibraryStore,
    server: &str,
    track: &str,
) -> Result<Option<(String, String, String)>, String> {
    require_local_key(server)?;
    store.with_read_conn(|conn| {
        conn.query_row(
            "SELECT r.locator,f.locator,t.server_path FROM local_track_file f
         JOIN local_library_root r ON r.server_id=f.server_id AND r.id=f.root_id
         JOIN track t ON t.server_id=f.server_id AND t.id=f.track_id
         WHERE f.server_id=?1 AND f.track_id=?2 AND t.deleted=0",
            params![server, track],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
    })
}

pub fn open_provider_track(
    store: &LibraryStore,
    provider: &LocalProvider,
    server: &str,
    track: &str,
) -> Result<Option<(AuthorizedReader, String)>, String> {
    let Some((root, locator, path)) = provider_track_location(store, server, track)? else {
        return Ok(None);
    };
    let reader = provider.open(&root, &locator)?;
    let hint = Path::new(&path)
        .extension()
        .and_then(|x| x.to_str())
        .unwrap_or("")
        .to_string();
    Ok(Some((reader, hint)))
}

pub fn refresh_provider(
    store: &LibraryStore,
    provider: &LocalProvider,
    server: &str,
    roots: &[String],
) -> Result<LocalScanResult, String> {
    require_local_key(server)?;
    let _guard = REFRESH.lock().map_err(|_| "Local refresh interrupted")?;
    let mut folders = Vec::new();
    let mut directories = Vec::new();
    let mut tracks = Vec::new();
    let mut resources = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut skipped = 0;
    // Never publish a failed enumeration. On individual read failures retain the
    // previous snapshot if this previously readable locator would otherwise be lost.
    for root in roots {
        if !seen.insert(root.clone()) {
            continue;
        }
        let snapshot = provider.list(root)?;
        let folder = LocalFolder {
            id: stable_id("root", &[root]),
            name: snapshot.name,
            path: root.clone(),
        };
        let mut locators = std::collections::HashSet::new();
        for row in snapshot.entries {
            if !valid_relative(&row.relative_path) || !locators.insert(row.locator.clone()) {
                continue;
            }
            if row.directory {
                directories.push((folder.id.clone(), row.relative_path));
                continue;
            }
            let suffix = Path::new(&row.relative_path)
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if matches!(
                suffix.as_str(),
                "lrc" | "jpg" | "jpeg" | "png" | "webp" | "gif"
            ) {
                resources.push((
                    folder.id.clone(),
                    row.relative_path.clone(),
                    row.locator.clone(),
                ));
            }
            if !matches!(
                suffix.as_str(),
                "flac"
                    | "mp3"
                    | "m4a"
                    | "m4b"
                    | "aac"
                    | "alac"
                    | "wav"
                    | "ogg"
                    | "oga"
                    | "opus"
                    | "aif"
                    | "aiff"
                    | "aifc"
            ) {
                continue;
            }
            let stored_locator = format!("{}:{}", root, row.locator);
            let result = provider.open(root, &row.locator).ok().and_then(|reader| {
                let size = reader.len();
                scan::parse_track(
                    reader,
                    &folder,
                    &stored_locator,
                    &row.relative_path,
                    suffix,
                    size,
                    row.modified_ms,
                    format!("{}:{}", size, row.modified_ms),
                )
            });
            if let Some(mut t) = result {
                t.path = row.locator.clone(); // native-only; never use as OS path
                tracks.push(t);
            } else {
                let existing = store.with_read_conn(|conn| conn.query_row(
                    "SELECT EXISTS(SELECT 1 FROM local_track_file WHERE server_id=?1 AND root_id=?2 AND locator=?3)",
                    params![server,folder.id,row.locator],|r| r.get::<_,bool>(0)))?;
                if existing {
                    return Err("Previously indexed original is currently unreadable; retained prior catalog".into());
                }
                skipped += 1;
            }
        }
        folders.push(folder);
    }
    tracks.sort_unstable_by(|a, b| a.id.cmp(&b.id));
    ingest::publish(store, server, &folders, &tracks, &directories, &resources)?;
    Ok(LocalScanResult {
        folders,
        track_count: tracks.len().try_into().unwrap_or(u32::MAX),
        skipped_count: skipped,
    })
}

pub fn provider_cover(
    store: &LibraryStore,
    provider: &LocalProvider,
    server: &str,
    entity: &str,
) -> Result<Option<LocalCover>, String> {
    require_local_key(server)?;
    let tracks:Vec<String> = store.with_read_conn(|conn| conn.prepare(
        "SELECT id FROM track WHERE server_id=?1 AND deleted=0 AND (id=?2 OR album_id=?2) ORDER BY disc_number, track_number")?
        .query_map(params![server,entity],|r|r.get(0))?.collect())?;
    for track in tracks {
        if let Ok(Some((reader, _))) = open_provider_track(store, provider, server, &track) {
            if let Some(cover) = super::artwork::embedded(reader) {
                return Ok(Some(cover));
            }
        }
        if let Some((root, _, path)) = provider_track_location(store, server, &track)? {
            let parent = Path::new(&path)
                .parent()
                .and_then(Path::to_str)
                .unwrap_or("");
            for stem in ["cover", "folder", "front"] {
                for ext in ["jpg", "jpeg", "png", "webp", "gif"] {
                    let sibling = if parent.is_empty() {
                        format!("{stem}.{ext}")
                    } else {
                        format!("{parent}/{stem}.{ext}")
                    };
                    if let Some(locator) = neighbor(store, server, &root, &sibling)? {
                        if let Ok(reader) = provider.open(&root, &locator) {
                            let mut bytes = Vec::new();
                            use std::io::Read;
                            if reader
                                .take(8 * 1024 * 1024 + 1)
                                .read_to_end(&mut bytes)
                                .is_ok()
                            {
                                if let Some(cover) = super::artwork::image(&bytes) {
                                    return Ok(Some(cover));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(None)
}

fn neighbor(
    store: &LibraryStore,
    server: &str,
    root: &str,
    path: &str,
) -> Result<Option<String>, String> {
    store.with_read_conn(|conn|conn.query_row(
        "SELECT s.locator FROM local_source_resource s JOIN local_library_root r ON s.server_id=r.server_id AND s.root_id=r.id WHERE s.server_id=?1 AND r.locator=?2 AND s.relative_path=?3 COLLATE NOCASE LIMIT 1",
        params![server,root,path],|r|r.get(0)).optional())
}
pub fn provider_sidecar(
    store: &LibraryStore,
    provider: &LocalProvider,
    server: &str,
    track: &str,
) -> Result<Option<String>, String> {
    let Some((root, _, path)) = provider_track_location(store, server, track)? else {
        return Ok(None);
    };
    let sidecar = Path::new(&path).with_extension("lrc");
    let Some(path) = sidecar.to_str() else {
        return Ok(None);
    };
    let Some(locator) = neighbor(store, server, &root, path)? else {
        return Ok(None);
    };
    let mut text = String::new();
    use std::io::Read;
    let Ok(reader) = provider.open(&root, &locator) else {
        return Ok(None);
    };
    if reader.len() > 256 * 1024
        || reader
            .take(256 * 1024 + 1)
            .read_to_string(&mut text)
            .is_err()
        || text.len() > 256 * 1024
    {
        return Ok(None);
    }
    let text = text
        .trim_start_matches(char::from_u32(0xfeff).unwrap())
        .trim();
    Ok((!text.is_empty()).then(|| text.to_owned()))
}

pub fn provider_track_revisions(
    store: &LibraryStore,
    server: &str,
) -> Result<std::collections::HashMap<String, String>, String> {
    require_local_key(server)?;
    store.with_read_conn(|conn| {
        conn.prepare("SELECT track_id,file_revision FROM local_track_file WHERE server_id=?1")?
            .query_map([server], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect()
    })
}
