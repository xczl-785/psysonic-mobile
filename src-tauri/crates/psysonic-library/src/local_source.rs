//! User-owned originals are never managed as offline downloads. The local
//! index publishes one atomic read-only filesystem snapshot to the same
//! track/artist/album projections as remote sources.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::LibraryStore;

mod artwork;
mod directory;
pub use directory::{list_directory, track_directory, LocalDirectory, LocalTrackDirectory};
mod ingest;
pub mod playlists;
mod preferences;
pub use preferences::{set_entity_rating, set_entity_starred};
mod provider;
mod scan;
pub use provider::{
    open_provider_track, provider_cover, provider_sidecar, provider_track_location,
    provider_track_revisions, refresh_provider, refresh_provider_cancelable,
    refresh_provider_incremental,
};
#[cfg(test)]
mod tests;

pub use artwork::{cover, LocalCover};

static REFRESH: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Serialize, specta::Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LocalFolder {
    pub id: String,
    pub name: String,
    pub path: String,
}

#[derive(Debug, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct LocalScanResult {
    pub folders: Vec<LocalFolder>,
    pub track_count: u32,
    pub skipped_count: u32,
    pub changed: bool,
}

pub(crate) fn require_local_key(key: &str) -> Result<(), String> {
    let valid = key.strip_prefix("local-").is_some_and(|id| {
        id.len() == 36
            && id.bytes().enumerate().all(|(i, c)| {
                if matches!(i, 8 | 13 | 18 | 23) {
                    c == b'-'
                } else {
                    c.is_ascii_hexdigit() && !c.is_ascii_uppercase()
                }
            })
    });
    if valid {
        Ok(())
    } else {
        Err("Invalid local source".into())
    }
}

fn stable_id(kind: &str, keys: &[&str]) -> String {
    let mut digest = Sha256::new();
    for key in keys {
        digest.update((key.len() as u64).to_le_bytes());
        digest.update(key.as_bytes());
    }
    format!("local-{kind}-{:x}", digest.finalize())
}

fn unix_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .min(i64::MAX as u128) as i64
}

pub fn refresh(
    store: &LibraryStore,
    server_id: &str,
    roots: &[String],
) -> Result<LocalScanResult, String> {
    require_local_key(server_id)?;
    let _guard = REFRESH
        .lock()
        .map_err(|_| "Local library refresh interrupted".to_string())?;
    // Keep input order for the folder picker, but use the most specific owner
    // when roots overlap so the same real file is indexed exactly once.
    let mut folders = Vec::new();
    let mut known = BTreeMap::<PathBuf, usize>::new();
    for root in roots {
        let path = fs::canonicalize(root).map_err(|e| format!("{root}: {e}"))?;
        if !path.is_dir() {
            return Err(format!("{root}: expected a music folder"));
        }
        if known.contains_key(&path) {
            continue;
        }
        let persisted = path.to_str().ok_or("Music folder path is not valid text")?;
        let folder = LocalFolder {
            id: stable_id("root", &[persisted]),
            name: path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(persisted)
                .into(),
            path: persisted.into(),
        };
        known.insert(path, folders.len());
        folders.push(folder);
    }

    let (tracks, directories, skipped_count) = scan::collect(&folders, &known)?;
    let present = tracks.iter().map(|track| track.id.clone()).collect();
    ingest::publish(
        store,
        server_id,
        &folders,
        &tracks,
        &present,
        &directories,
        &[],
    )?;
    Ok(LocalScanResult {
        folders,
        track_count: u32::try_from(tracks.len()).unwrap_or(u32::MAX),
        skipped_count: u32::try_from(skipped_count).unwrap_or(u32::MAX),
        changed: true,
    })
}

/// Read only a catalog-authorized original; no arbitrary path comes from IPC.
/// A stale queue ref to missing/removed/replaced-by-link media resolves to None.
pub fn resolve_track_path(
    store: &LibraryStore,
    server_id: &str,
    track_id: &str,
) -> Result<Option<String>, String> {
    require_local_key(server_id)?;
    let found = store.with_read_conn(|conn| {
        conn.query_row(
            "SELECT f.locator, r.locator FROM local_track_file f
               JOIN local_library_root r ON r.server_id=f.server_id AND r.id=f.root_id
               WHERE f.server_id=?1 AND f.track_id=?2",
            params![server_id, track_id],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
        )
        .optional()
    })?;
    Ok(found.and_then(|(file, root)| {
        authorized_file(Path::new(&file), Path::new(&root)).then_some(file)
    }))
}

fn authorized_file(path: &Path, root: &Path) -> bool {
    if !fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_file()) {
        return false;
    }
    fs::canonicalize(path).is_ok_and(|real| real == path && real.starts_with(root))
}
