//! Source-owned playlists. Membership uses durable track ids and survives a
//! scanner publish; it must not have a cascading FK to local_track_file.
use super::directory::{playback_track_row, LocalDirectoryTrack};
use super::{require_local_key, unix_ms, LibraryStore};
use rusqlite::{params, Connection, Transaction};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct LocalPlaylist {
    pub(super) id: String,
    name: String,
    comment: String,
    created: String,
    changed: String,
    song_count: u32,
    duration: u32,
}

#[derive(Debug, Serialize, specta::Type)]
pub struct LocalPlaylistDetail {
    pub playlist: LocalPlaylist,
    pub songs: Vec<LocalDirectoryTrack>,
}

#[derive(Debug, Deserialize, specta::Type)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum LocalPlaylistMutation {
    Create {
        name: String,
        song_ids: Vec<String>,
    },
    Append {
        id: String,
        song_ids: Vec<String>,
    },
    Remove {
        id: String,
        indices: Vec<u32>,
    },
    Replace {
        id: String,
        song_ids: Vec<String>,
    },
    Rename {
        id: String,
        name: String,
        comment: String,
    },
    Delete {
        id: String,
    },
}

#[derive(Debug, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct LocalPlaylistImport {
    pub playlist: LocalPlaylist,
    pub skipped: u32,
}

const SELECT_PLAYLISTS: &str = "SELECT p.id,p.name,p.comment,
    strftime('%Y-%m-%dT%H:%M:%fZ',p.created_ms/1000.0,'unixepoch'),
    strftime('%Y-%m-%dT%H:%M:%fZ',p.changed_ms/1000.0,'unixepoch'),
    COUNT(f.track_id),COALESCE(SUM(t.duration_sec),0)
    FROM local_playlist p
    LEFT JOIN local_playlist_entry e ON e.server_id=p.server_id AND e.playlist_id=p.id
    LEFT JOIN local_track_file f ON f.server_id=e.server_id AND f.track_id=e.track_id
    LEFT JOIN track t ON t.server_id=f.server_id AND t.id=f.track_id AND t.deleted=0
    WHERE p.server_id=?1";

fn playlist_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<LocalPlaylist> {
    Ok(LocalPlaylist {
        id: row.get(0)?,
        name: row.get(1)?,
        comment: row.get(2)?,
        created: row.get(3)?,
        changed: row.get(4)?,
        song_count: u32::try_from(row.get::<_, i64>(5)?).unwrap_or(u32::MAX),
        duration: u32::try_from(row.get::<_, i64>(6)?).unwrap_or(u32::MAX),
    })
}

fn one(conn: &Connection, server: &str, id: &str) -> rusqlite::Result<LocalPlaylist> {
    conn.query_row(
        &format!("{SELECT_PLAYLISTS} AND p.id=?2 GROUP BY p.id"),
        params![server, id],
        playlist_row,
    )
}

pub fn list(store: &LibraryStore, server: &str) -> Result<Vec<LocalPlaylist>, String> {
    require_local_key(server)?;
    store.with_read_conn(|conn| {
        let mut stmt = conn.prepare_cached(&format!(
            "{SELECT_PLAYLISTS} GROUP BY p.id ORDER BY p.name COLLATE NOCASE,p.id"
        ))?;
        let rows = stmt.query_map([server], playlist_row)?;
        rows.collect()
    })
}

pub fn detail(store: &LibraryStore, server: &str, id: &str) -> Result<LocalPlaylistDetail, String> {
    require_local_key(server)?;
    store.with_read_conn(|conn| {
        let tx = conn.unchecked_transaction()?;
        let playlist = one(&tx, server, id)?;
        let songs = {
            let mut stmt = tx.prepare_cached(
                "SELECT t.raw_json, strftime('%Y-%m-%dT%H:%M:%fZ',t.starred_at/1000.0,'unixepoch'),
                        t.user_rating, t.play_count FROM local_playlist_entry e
                JOIN local_track_file f ON f.server_id=e.server_id AND f.track_id=e.track_id
                JOIN track t ON t.server_id=f.server_id AND t.id=f.track_id AND t.deleted=0
                WHERE e.server_id=?1 AND e.playlist_id=?2 ORDER BY e.position",
            )?;
            let rows = stmt.query_map(params![server, id], playback_track_row)?;
            rows.collect::<rusqlite::Result<_>>()?
        };
        tx.commit()?;
        Ok(LocalPlaylistDetail { playlist, songs })
    })
}

fn validate_name(name: &str) -> Result<&str, String> {
    let name = name.trim();
    if name.is_empty() {
        Err("Playlist name cannot be empty".into())
    } else {
        Ok(name)
    }
}

fn insert(tx: &Transaction<'_>, server: &str, name: &str, now: i64) -> rusqlite::Result<String> {
    tx.query_row(
        "INSERT INTO local_playlist(server_id,id,name,created_ms,changed_ms)
        VALUES (?1,'local-playlist-' || lower(hex(randomblob(16))),?2,?3,?3) RETURNING id",
        params![server, name, now],
        |r| r.get(0),
    )
}

fn append(tx: &Transaction<'_>, server: &str, id: &str, songs: &[String]) -> rusqlite::Result<()> {
    let next: i64 = tx.query_row(
        "SELECT COALESCE(MAX(position)+1,0) FROM local_playlist_entry
        WHERE server_id=?1 AND playlist_id=?2",
        params![server, id],
        |r| r.get(0),
    )?;
    let mut put = tx.prepare_cached(
        "INSERT INTO local_playlist_entry(server_id,playlist_id,position,track_id)
        SELECT ?1,?2,?3,track_id FROM local_track_file WHERE server_id=?1 AND track_id=?4",
    )?;
    for (i, track_id) in songs.iter().enumerate() {
        if put.execute(params![server, id, next + i as i64, track_id])? == 0 {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
    }
    Ok(())
}

pub fn mutate(
    store: &LibraryStore,
    server: &str,
    mutation: LocalPlaylistMutation,
) -> Result<Option<LocalPlaylist>, String> {
    require_local_key(server)?;
    match &mutation {
        LocalPlaylistMutation::Create { name, .. } | LocalPlaylistMutation::Rename { name, .. } => {
            validate_name(name)?;
        }
        _ => {}
    }
    let now = unix_ms();
    store.with_conn_mut("local_playlist.mutate", |conn| {
        let tx = conn.transaction()?;
        let owned = |id: &str| -> rusqlite::Result<()> {
            tx.query_row("SELECT 1 FROM local_playlist WHERE server_id=?1 AND id=?2",
                params![server,id], |_| Ok(()))
        };
        let id = match mutation {
            LocalPlaylistMutation::Create { name, song_ids } => {
                let id = insert(&tx,server,name.trim(),now)?;
                append(&tx,server,&id,&song_ids)?;
                id
            }
            LocalPlaylistMutation::Append { id, song_ids } => {
                owned(&id)?;
                append(&tx,server,&id,&song_ids)?;
                id
            }
            LocalPlaylistMutation::Remove { id, indices } => {
                owned(&id)?;
                let positions = {
                    let mut stmt = tx.prepare_cached("SELECT e.position FROM local_playlist_entry e
                        JOIN local_track_file f ON f.server_id=e.server_id AND f.track_id=e.track_id
                        WHERE e.server_id=?1 AND e.playlist_id=?2 ORDER BY e.position")?;
                    let rows = stmt.query_map(params![server,id], |r| r.get::<_,i64>(0))?;
                    rows.collect::<rusqlite::Result<Vec<_>>>()?
                };
                for index in indices.into_iter().collect::<BTreeSet<_>>() {
                    if let Some(position) = positions.get(index as usize) {
                        tx.execute("DELETE FROM local_playlist_entry WHERE server_id=?1 AND playlist_id=?2 AND position=?3",
                            params![server,id,position])?;
                    }
                }
                id
            }
            LocalPlaylistMutation::Replace { id, song_ids } => {
                owned(&id)?;
                // Omitted, presently offline originals stay durable. Visible
                // songs are replaced in order as a single write transaction.
                tx.execute("DELETE FROM local_playlist_entry AS e WHERE server_id=?1 AND playlist_id=?2
                    AND EXISTS (SELECT 1 FROM local_track_file f WHERE f.server_id=e.server_id AND f.track_id=e.track_id)",
                    params![server,id])?;
                append(&tx,server,&id,&song_ids)?;
                id
            }
            LocalPlaylistMutation::Rename { id, name, comment } => {
                owned(&id)?;
                tx.execute("UPDATE local_playlist SET name=?3,comment=?4 WHERE server_id=?1 AND id=?2",
                    params![server,id,name.trim(),comment])?;
                id
            }
            LocalPlaylistMutation::Delete { id } => {
                owned(&id)?;
                tx.execute("DELETE FROM local_playlist WHERE server_id=?1 AND id=?2",params![server,id])?;
                tx.commit()?;
                return Ok(None);
            }
        };
        tx.execute("UPDATE local_playlist SET changed_ms=?3 WHERE server_id=?1 AND id=?2",
            params![server,id,now])?;
        let row = one(&tx,server,&id)?;
        tx.commit()?;
        Ok(Some(row))
    })
}

fn absolute_m3u_path(base: &Path, entry: &str) -> Option<PathBuf> {
    if entry.contains("://") || entry.contains('\0') {
        return None;
    }
    let path = Path::new(entry);
    let joined = if path.is_absolute() {
        path.to_owned()
    } else {
        base.join(path)
    };
    let mut clean = PathBuf::new();
    for segment in joined.components() {
        match segment {
            Component::CurDir => (),
            Component::ParentDir => {
                if !clean.pop() {
                    return None;
                }
            }
            _ => clean.push(segment.as_os_str()),
        }
    }
    Some(clean)
}

pub fn import_m3u(
    store: &LibraryStore,
    server: &str,
    selected: &Path,
    contents: &str,
) -> Result<LocalPlaylistImport, String> {
    require_local_key(server)?;
    let base = selected.parent().unwrap_or(Path::new(""));
    let name = selected
        .file_stem()
        .and_then(|n| n.to_str())
        .filter(|n| !n.trim().is_empty())
        .unwrap_or("Playlist");
    let now = unix_ms();
    store.with_conn_mut("local_playlist.import", |conn| {
        let tx = conn.transaction()?;
        let (ids, skipped) = {
            let mut ids = Vec::new();
            let mut skipped: u32 = 0;
            let mut lookup = tx.prepare_cached(
                "SELECT f.track_id FROM local_track_file f JOIN track t ON t.server_id=f.server_id AND t.id=f.track_id JOIN local_library_root r ON r.server_id=f.server_id AND r.id=f.root_id WHERE f.server_id=?1 AND t.deleted=0 AND (f.locator=?2 OR t.server_path=?3 OR r.name || '/' || t.server_path=?3)",
            )?;
            for line in contents
                .trim_start_matches('\u{feff}')
                .lines()
                .map(str::trim)
                .filter(|s| !s.is_empty() && !s.starts_with('#'))
            {
                let normalized = line.strip_prefix("./").unwrap_or(line);
                let relative = !normalized.starts_with('/') && !normalized.contains([':', '\\']) &&
                    normalized.split('/').all(|part| !part.is_empty() && part != "." && part != "..");
                let absolute = absolute_m3u_path(base, line);
                let absolute = absolute.as_deref().and_then(Path::to_str).filter(|p| p.starts_with('/')).unwrap_or("");
                let id = if relative || !absolute.is_empty() {
                    let matches = lookup.query_map(params![server, absolute, if relative { normalized } else { "" }], |r| r.get::<_,String>(0))?
                        .collect::<rusqlite::Result<Vec<_>>>()?;
                    if matches.len() == 1 { matches.into_iter().next() } else { None }
                } else { None };
                if let Some(id) = id {
                    ids.push(id);
                } else {
                    skipped = skipped.saturating_add(1);
                }
            }
            (ids, skipped)
        };
        let id = insert(&tx, server, name.trim(), now)?;
        append(&tx, server, &id, &ids)?;
        let playlist = one(&tx, server, &id)?;
        tx.commit()?;
        Ok(LocalPlaylistImport { playlist, skipped })
    })
}

pub fn export_m3u(store: &LibraryStore, server: &str, id: &str) -> Result<String, String> {
    require_local_key(server)?;
    store.with_read_conn(|conn| {
        let _ = one(conn, server, id)?;
        let mut stmt = conn.prepare_cached(
            "SELECT r.name || '/' || t.server_path FROM local_playlist_entry e
            JOIN local_track_file f ON f.server_id=e.server_id AND f.track_id=e.track_id
            JOIN track t ON t.server_id=f.server_id AND t.id=f.track_id
            JOIN local_library_root r ON r.server_id=f.server_id AND r.id=f.root_id
            WHERE e.server_id=?1 AND e.playlist_id=?2 ORDER BY e.position",
        )?;
        let rows = stmt.query_map(params![server, id], |r| r.get::<_, String>(0))?;
        let mut text = String::from("#EXTM3U\n");
        for path in rows {
            let path = path?;
            if !path.contains(['\r', '\n']) {
                text.push_str(&path);
                text.push('\n');
            }
        }
        Ok(text)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::local_source::refresh;
    const SOURCE: &str = "local-10000000-0000-0000-0000-000000000000";
    const OTHER: &str = "local-20000000-0000-0000-0000-000000000000";

    fn wave(path: &Path) {
        let mut wav = b"RIFF".to_vec();
        wav.extend(16_036_u32.to_le_bytes());
        wav.extend(b"WAVEfmt ");
        wav.extend(16_u32.to_le_bytes());
        wav.extend(1_u16.to_le_bytes());
        wav.extend(1_u16.to_le_bytes());
        wav.extend(8_000_u32.to_le_bytes());
        wav.extend(16_000_u32.to_le_bytes());
        wav.extend(2_u16.to_le_bytes());
        wav.extend(16_u16.to_le_bytes());
        wav.extend(b"data");
        wav.extend(16_000_u32.to_le_bytes());
        wav.resize(wav.len() + 16_000, 0);
        std::fs::write(path, wav).unwrap();
    }

    #[test]
    fn local_playlist_crud_and_m3u_are_source_bound_and_preserve_audio() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("Music");
        std::fs::create_dir(&root).unwrap();
        let root = root.canonicalize().unwrap();
        let one = root.join("A.wav");
        let two = root.join("B ü.wav");
        wave(&one);
        wave(&two);
        let before = std::fs::read(&one).unwrap();
        let db_path = temp.path().join("library.sqlite");
        let db = LibraryStore::open_path_for_test(&db_path).unwrap();
        let roots = [root.to_string_lossy().to_string()];
        refresh(&db, SOURCE, &roots).unwrap();
        refresh(&db, OTHER, &roots).unwrap();
        let imported = import_m3u(
            &db,
            SOURCE,
            &root.join("Songs.m3u8"),
            "\u{feff}#EXTM3U\nA.wav\n./B ü.wav\nhttps://example.test/x\nmissing.wav\n",
        )
        .unwrap();
        assert_eq!(imported.skipped, 2);
        assert_eq!(imported.playlist.song_count, 2);
        let id = &imported.playlist.id;
        let songs = detail(&db, SOURCE, id).unwrap().songs;
        let a = songs[0].id.clone();
        let b = songs[1].id.clone();
        assert!(list(&db, OTHER).unwrap().is_empty());
        assert!(detail(&db, OTHER, id).is_err());
        assert!(mutate(&db, OTHER, LocalPlaylistMutation::Delete { id: id.clone() }).is_err());
        assert!(mutate(
            &db,
            SOURCE,
            LocalPlaylistMutation::Append {
                id: id.clone(),
                song_ids: vec![a.clone(), "wrong-id".into()]
            }
        )
        .is_err());
        assert_eq!(detail(&db, SOURCE, id).unwrap().songs.len(), 2);
        super::super::set_entity_starred(&db, SOURCE, "track", &a, true).unwrap();
        super::super::set_entity_rating(&db, SOURCE, "track", &a, 4).unwrap();
        let detail_view = serde_json::to_value(detail(&db, SOURCE, id).unwrap()).unwrap();
        let owned = detail_view["songs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|song| song["id"] == a)
            .unwrap();
        assert!(owned["starred"].is_string());
        assert_eq!(owned["userRating"], 4);
        mutate(
            &db,
            SOURCE,
            LocalPlaylistMutation::Append {
                id: id.clone(),
                song_ids: vec![b.clone()],
            },
        )
        .unwrap();
        mutate(
            &db,
            SOURCE,
            LocalPlaylistMutation::Remove {
                id: id.clone(),
                indices: vec![1, 1],
            },
        )
        .unwrap();
        mutate(
            &db,
            SOURCE,
            LocalPlaylistMutation::Replace {
                id: id.clone(),
                song_ids: vec![b, a],
            },
        )
        .unwrap();
        mutate(
            &db,
            SOURCE,
            LocalPlaylistMutation::Rename {
                id: id.clone(),
                name: "Renamed".into(),
                comment: "note".into(),
            },
        )
        .unwrap();
        refresh(&db, SOURCE, &roots).unwrap();
        assert_eq!(list(&db, SOURCE).unwrap()[0].name, "Renamed");
        drop(db);
        let db = LibraryStore::open_path_for_test(&db_path).unwrap();
        let saved = serde_json::to_value(detail(&db, SOURCE, id).unwrap()).unwrap();
        assert_eq!(saved["playlist"]["name"], "Renamed");
        assert_eq!(saved["songs"][1]["userRating"], 4);
        assert!(saved["songs"][1]["starred"].is_string());
        let exported = export_m3u(&db, SOURCE, id).unwrap();
        assert!(exported.lines().nth(1).unwrap().ends_with("B ü.wav"));
        assert!(exported.lines().nth(2).unwrap().ends_with("A.wav"));
        mutate(
            &db,
            SOURCE,
            LocalPlaylistMutation::Delete { id: id.clone() },
        )
        .unwrap();
        assert!(list(&db, SOURCE).unwrap().is_empty());
        assert_eq!(std::fs::read(&one).unwrap(), before);
        assert!(two.exists());
    }
}
