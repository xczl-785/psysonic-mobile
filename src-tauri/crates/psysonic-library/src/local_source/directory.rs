//! Browse the published directory snapshot. IPC arguments are catalog keys,
//! never filesystem paths to open or canonicalize.
use super::{require_local_key, LibraryStore};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, specta::Type)]
pub struct LocalDirectoryChild {
    pub path: String,
    pub name: String,
}

#[derive(Debug, Serialize, specta::Type)]
pub struct LocalDirectory {
    pub directories: Vec<LocalDirectoryChild>,
    pub tracks: Vec<LocalDirectoryTrack>,
}

#[derive(Debug, Deserialize, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct LocalDirectoryArtist {
    name: String,
    id: String,
}

/// Playback metadata only. Do not expose the original filesystem path.
#[derive(Debug, Deserialize, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct LocalDirectoryTrack {
    pub id: String,
    pub title: String,
    artist: Option<String>,
    artist_id: Option<String>,
    artists: Option<Vec<LocalDirectoryArtist>>,
    album: String,
    album_id: String,
    cover_art: String,
    duration: u32,
    duration_ms: Option<u64>,
    disc_number: Option<u32>,
    size: Option<u64>,
    starred: Option<String>,
    user_rating: Option<u8>,
    play_count: Option<u32>,
    track: Option<u32>,
    year: Option<u32>,
    bit_rate: Option<u32>,
    suffix: String,
    genre: Option<String>,
}

pub(super) fn playback_track_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<LocalDirectoryTrack> {
    let value: String = row.get(0)?;
    let mut track: LocalDirectoryTrack = serde_json::from_str(&value).map_err(|err| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(err))
    })?;
    track.starred = row.get(1)?;
    track.user_rating = row.get(2)?;
    track.play_count = row.get(3)?;
    Ok(track)
}

#[derive(Debug, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct LocalTrackDirectory {
    pub root_id: String,
    pub relative_dir: String,
}

pub fn list_directory(
    store: &LibraryStore,
    server_key: &str,
    root_id: &str,
    relative_dir: &str,
) -> Result<LocalDirectory, String> {
    require_local_key(server_key)?;
    // Read both projections from the same SQLite snapshot, even if a refresh
    // publishes a replacement between these queries.
    store.with_read_conn(|conn| {
        let tx = conn.unchecked_transaction()?;
        let directories = {
            let mut query = tx.prepare_cached(
                "SELECT path,name FROM local_library_directory
                 WHERE server_id=?1 AND root_id=?2 AND parent=?3
                 ORDER BY name COLLATE NOCASE,path",
            )?;
            let rows = query
                .query_map(params![server_key, root_id, relative_dir], |row| {
                    Ok(LocalDirectoryChild {
                        path: row.get(0)?,
                        name: row.get(1)?,
                    })
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            rows
        };
        let tracks = {
            let mut query = tx.prepare_cached(
                "SELECT t.raw_json, strftime('%Y-%m-%dT%H:%M:%fZ',t.starred_at/1000.0,'unixepoch'),
                        t.user_rating, t.play_count FROM local_track_file f
                   JOIN track t ON t.server_id=f.server_id AND t.id=f.track_id
                 WHERE f.server_id=?1 AND f.root_id=?2 AND f.directory=?3 AND t.deleted=0
                 ORDER BY t.server_path COLLATE NOCASE,t.id",
            )?;
            let rows = query
                .query_map(
                    params![server_key, root_id, relative_dir],
                    playback_track_row,
                )?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            rows
        };
        tx.commit()?;
        Ok(LocalDirectory {
            directories,
            tracks,
        })
    })
}

pub fn track_directory(
    store: &LibraryStore,
    server_key: &str,
    track_id: &str,
) -> Result<Option<LocalTrackDirectory>, String> {
    require_local_key(server_key)?;
    store.with_read_conn(|conn| {
        conn.query_row(
            "SELECT root_id,directory FROM local_track_file WHERE server_id=?1 AND track_id=?2",
            params![server_key, track_id],
            |row| {
                Ok(LocalTrackDirectory {
                    root_id: row.get(0)?,
                    relative_dir: row.get(1)?,
                })
            },
        )
        .optional()
    })
}
