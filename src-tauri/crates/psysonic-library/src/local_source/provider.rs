use super::*;
use psysonic_core::local_media::{AuthorizedReader, LocalProvider};
use std::collections::{HashMap, HashSet};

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
    refresh_provider_cancelable(store, provider, server, roots, || false)
}

pub fn refresh_provider_cancelable(
    store: &LibraryStore,
    provider: &LocalProvider,
    server: &str,
    roots: &[String],
    cancelled: impl Fn() -> bool,
) -> Result<LocalScanResult, String> {
    refresh_provider_incremental(store, provider, server, roots, true, cancelled)
}
pub fn refresh_provider_incremental(
    store: &LibraryStore,
    provider: &LocalProvider,
    server: &str,
    roots: &[String],
    force: bool,
    cancelled: impl Fn() -> bool,
) -> Result<LocalScanResult, String> {
    use std::io::{Read, Seek, SeekFrom};
    require_local_key(server)?;
    let _guard = REFRESH.lock().map_err(|_| "Local refresh interrupted")?;
    let check = || {
        if cancelled() {
            Err("Local refresh superseded".to_string())
        } else {
            Ok(())
        }
    };
    check()?;
    // (id, root, locator, relative path, revision). Opaque locators are never OS paths.
    type Known = (String, String, String, String, String);
    let old: Vec<Known> = store.with_read_conn(|conn| conn.prepare(
        "SELECT f.track_id,f.root_id,f.locator,t.server_path,f.file_revision FROM local_track_file f JOIN track t ON t.server_id=f.server_id AND t.id=f.track_id WHERE f.server_id=?1")?
        .query_map([server],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)))?.collect())?;
    let known: HashMap<_, _> = old
        .iter()
        .map(|r| ((r.1.as_str(), r.2.as_str()), r))
        .collect();
    let taken: HashSet<String> = store.with_read_conn(|conn| {
        conn.prepare("SELECT id FROM track WHERE server_id=?1")?
            .query_map([server], |r| r.get(0))?
            .collect()
    })?;
    let mut folders = Vec::new();
    let mut directories = Vec::new();
    let mut tracks = Vec::new();
    let mut resources = Vec::new();
    let mut present = HashSet::new();
    let mut seen = HashSet::new();
    let mut skipped = 0;
    for root in roots {
        check()?;
        if !seen.insert(root.clone()) {
            continue;
        }
        let snapshot = provider.list(root)?;
        let folder = LocalFolder {
            id: stable_id("root", &[root]),
            name: snapshot.name,
            path: root.clone(),
        };
        let mut locators = HashSet::new();
        for row in snapshot.entries {
            check()?;
            if !valid_relative(&row.relative_path) || !locators.insert(row.locator.clone()) {
                if known.contains_key(&(folder.id.as_str(), row.locator.as_str())) {
                    return Err(
                        "Invalid or ambiguous provider enumeration; retained prior catalog".into(),
                    );
                }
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
            let previous = known
                .get(&(folder.id.as_str(), row.locator.as_str()))
                .copied();
            let prefix = format!("{}:{}:", row.size, row.modified_ms);
            if let Some(prev) = previous {
                // A positive timestamp+size saves file opens, but missing provider
                // revision information cannot validate the same-size replacement.
                if !force
                    && row.modified_ms > 0
                    && row.size > 0
                    && prev.3 == row.relative_path
                    && prev.4.starts_with(&prefix)
                {
                    present.insert(prev.0.clone());
                    continue;
                }
            }
            let result = (|| {
                let mut reader = provider.open(root, &row.locator).ok()?;
                let size = reader.len();
                let mut digest = Sha256::new();
                let mut buf = vec![0; 128 * 1024];
                loop {
                    if cancelled() {
                        return None;
                    }
                    let n = reader.read(&mut buf).ok()?;
                    if n == 0 {
                        break;
                    }
                    digest.update(&buf[..n]);
                }
                let revision = format!("{}:{}:{:x}", size, row.modified_ms, digest.finalize());
                if let Some(prev) = previous {
                    if prev.3 == row.relative_path && prev.4 == revision {
                        present.insert(prev.0.clone());
                        return Some(None);
                    }
                }
                reader.seek(SeekFrom::Start(0)).ok()?;
                let stored_locator = format!("{}:{}", root, row.locator);
                let mut t = scan::parse_track(
                    reader,
                    &folder,
                    &stored_locator,
                    &row.relative_path,
                    suffix,
                    size,
                    row.modified_ms,
                    revision,
                )?;
                t.path = row.locator.clone();
                if let Some(prev) = previous.filter(|p| p.3 == row.relative_path) {
                    t.id = prev.0.clone();
                } else if taken.contains(&t.id) {
                    let original_id = t.id.clone();
                    let now = unix_ms().to_string();
                    let mut nonce = 0u64;
                    loop {
                        t.id = stable_id("track", &[&original_id, &now, &nonce.to_string()]);
                        if !taken.contains(&t.id) {
                            break;
                        }
                        nonce += 1;
                    }
                }
                Some(Some(t))
            })();
            check()?;
            match result {
                Some(Some(t)) => {
                    if previous.is_some_and(|p| p.3 == t.relative_path) {
                        present.insert(t.id.clone());
                    }
                    tracks.push(t);
                }
                Some(None) => {}
                None => {
                    if previous.is_some() {
                        return Err("Previously indexed original is currently unreadable; retained prior catalog".into());
                    }
                    skipped += 1;
                }
            }
        }
        folders.push(folder);
    }
    // Only transfer ownership if content identity is unique across the entire
    // former and resulting readable source snapshots, not just removal pairs.
    fn hash(revision: &str) -> Option<&str> {
        let h = revision.split(':').nth(2)?;
        (h.len() == 64).then_some(h)
    }
    let mut old_counts: HashMap<&str, Vec<&Known>> = HashMap::new();
    for row in &old {
        if let Some(h) = hash(&row.4) {
            old_counts.entry(h).or_default().push(row);
        }
    }
    let mut new_counts: HashMap<String, usize> = HashMap::new();
    let changed_ids: HashSet<_> = tracks.iter().map(|t| t.id.clone()).collect();
    for row in &old {
        if present.contains(&row.0) && !changed_ids.contains(&row.0) {
            if let Some(h) = hash(&row.4) {
                *new_counts.entry(h.into()).or_default() += 1;
            }
        }
    }
    for t in &tracks {
        if let Some(h) = hash(&t.revision) {
            *new_counts.entry(h.into()).or_default() += 1;
        }
    }
    for t in &mut tracks {
        if !present.contains(&t.id) {
            if let Some(h) = hash(&t.revision) {
                if new_counts.get(h) == Some(&1) {
                    if let Some(matches) = old_counts.get(h).filter(|m| m.len() == 1) {
                        let previous = matches[0];
                        if !present.contains(&previous.0) {
                            t.id = previous.0.clone();
                        }
                    }
                }
            }
        }
        present.insert(t.id.clone());
    }
    check()?;
    directories.sort();
    resources.sort();
    let structural_change = store.with_read_conn(|conn|{
        let mut previous_folders:Vec<(String,String,String)>=conn.prepare("SELECT id,name,locator FROM local_library_root WHERE server_id=?1")?.query_map([server],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?.collect::<rusqlite::Result<_>>()?;
        previous_folders.sort();
        let mut next_folders:Vec<_>=folders.iter().map(|f|(f.id.clone(),f.name.clone(),f.path.clone())).collect();
        next_folders.sort();
        let previous_dirs:Vec<(String,String)>=conn.prepare("SELECT root_id,path FROM local_library_directory WHERE server_id=?1 ORDER BY root_id,path")?.query_map([server],|r|Ok((r.get(0)?,r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
        let previous_resources:Vec<(String,String,String)>=conn.prepare("SELECT root_id,relative_path,locator FROM local_source_resource WHERE server_id=?1 ORDER BY root_id,relative_path,locator")?.query_map([server],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?.collect::<rusqlite::Result<_>>()?;
        let initialized:bool=conn.query_row("SELECT EXISTS(SELECT 1 FROM sync_state WHERE server_id=?1 AND library_scope='' AND last_full_sync_at IS NOT NULL)",[server],|r|r.get(0))?;
        Ok(!initialized || previous_folders!=next_folders || previous_dirs!=directories || previous_resources!=resources)
    })?;
    let changed = force
        || structural_change
        || !tracks.is_empty()
        || present.len() != old.len()
        || !resources.is_empty();
    if changed {
        check()?;
        ingest::publish(
            store,
            server,
            &folders,
            &tracks,
            &present,
            &directories,
            &resources,
        )?;
    }
    Ok(LocalScanResult {
        folders,
        track_count: present.len().try_into().unwrap_or(u32::MAX),
        skipped_count: skipped,
        changed,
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
