use super::*;
use lofty::config::ParseOptions;
use lofty::file::TaggedFileExt;
use lofty::probe::Probe;
use std::io::Read;

const MAX_ART_BYTES: usize = 8 * 1024 * 1024;
const ART_KEEP_PER_SOURCE: usize = 96;

#[derive(Debug, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct LocalCover {
    pub mime_type: String,
    pub bytes: Vec<u8>,
}

/// A frontend requests an indexed track ID or album ID, never a filesystem
/// path. Cover reads are derived only; no fetch ever reaches a remote server.
pub fn cover(
    store: &LibraryStore,
    server_id: &str,
    track_or_album_id: &str,
) -> Result<Option<LocalCover>, String> {
    require_local_key(server_id)?;
    let cover_id = track_or_album_id;
    let _guard = REFRESH
        .lock()
        .map_err(|_| "Local library artwork interrupted".to_string())?;
    if let Some(cached) = store.with_read_conn(|conn| {
        conn.query_row(
            "SELECT mime_type,bytes FROM local_cover_cache WHERE server_id=?1 AND cover_id=?2",
            params![server_id, cover_id],
            |row| {
                Ok(LocalCover {
                    mime_type: row.get(0)?,
                    bytes: row.get(1)?,
                })
            },
        )
        .optional()
    })? {
        return Ok(Some(cached));
    }
    let found: Vec<(String, String)> = store.with_read_conn(|conn| {
        conn.prepare(
            "SELECT f.locator,r.locator FROM local_track_file f
               JOIN local_library_root r ON r.server_id=f.server_id AND r.id=f.root_id
               JOIN track t ON t.server_id=f.server_id AND t.id=f.track_id
              WHERE f.server_id=?1 AND (t.id=?2 OR t.album_id=?2)
              ORDER BY COALESCE(t.disc_number,1), COALESCE(t.track_number,0), f.locator",
        )?
        .query_map(params![server_id, cover_id], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?
        .collect()
    })?;
    for (original, root) in found {
        if let Some(result) = read_cover(Path::new(&original), Path::new(&root)) {
            store.with_conn_mut("local_source.cover_cache", |conn| {
                let tx = conn.transaction()?;
                tx.execute(
                    "INSERT OR REPLACE INTO local_cover_cache (server_id,cover_id,mime_type,bytes) VALUES (?1,?2,?3,?4)",
                    params![server_id, cover_id, result.mime_type, result.bytes],
                )?;
                tx.execute(
                    "DELETE FROM local_cover_cache WHERE rowid IN
                       (SELECT rowid FROM local_cover_cache WHERE server_id=?1 ORDER BY rowid DESC LIMIT -1 OFFSET ?2)",
                    params![server_id, ART_KEEP_PER_SOURCE as i64],
                )?;
                tx.commit()
            })?;
            return Ok(Some(result));
        }
    }
    Ok(None)
}

fn read_cover(path: &Path, root: &Path) -> Option<LocalCover> {
    if !authorized_file(path, root) {
        return None;
    }
    if let Ok(tagged) = Probe::open(path).and_then(|probe| {
        probe
            .guess_file_type()?
            .options(ParseOptions::new().read_properties(false))
            .read()
    }) {
        for tag in tagged.tags() {
            if let Some(picture) = tag.pictures().iter().find_map(|p| image(p.data())) {
                return Some(picture);
            }
        }
    }
    let mut nearby: Vec<_> = fs::read_dir(path.parent()?)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let stem = path.file_stem()?.to_str()?.to_ascii_lowercase();
            let rank = ["cover", "folder", "front"]
                .iter()
                .position(|s| *s == stem)?;
            let extension = path.extension()?.to_str()?.to_ascii_lowercase();
            matches!(extension.as_str(), "jpg" | "jpeg" | "png" | "webp" | "gif")
                .then_some((rank, path))
        })
        .collect();
    nearby.sort_unstable();
    nearby.into_iter().find_map(|(_, path)| {
        if !authorized_file(&path, root) {
            return None;
        }
        let file = fs::File::open(path).ok()?;
        let mut bytes = Vec::new();
        file.take((MAX_ART_BYTES + 1) as u64)
            .read_to_end(&mut bytes)
            .ok()?;
        image(&bytes)
    })
}

pub(super) fn image(bytes: &[u8]) -> Option<LocalCover> {
    if bytes.len() > MAX_ART_BYTES {
        return None;
    }
    let mime_type = match bytes {
        jpeg if jpeg.starts_with(&[0xff, 0xd8, 0xff]) => "image/jpeg",
        png if png.starts_with(b"\x89PNG\r\n\x1a\n") => "image/png",
        webp if webp.starts_with(b"RIFF") && webp.get(8..12) == Some(b"WEBP") => "image/webp",
        gif if gif.starts_with(b"GIF87a") || gif.starts_with(b"GIF89a") => "image/gif",
        _ => return None,
    };
    Some(LocalCover {
        mime_type: mime_type.into(),
        bytes: bytes.to_vec(),
    })
}

pub(super) fn embedded(reader: impl std::io::Read + std::io::Seek) -> Option<LocalCover> {
    let tagged = Probe::new(reader)
        .guess_file_type()
        .ok()?
        .options(ParseOptions::new().read_properties(false))
        .read()
        .ok()?;
    tagged
        .tags()
        .iter()
        .flat_map(|t| t.pictures())
        .find_map(|p| image(p.data()))
}
