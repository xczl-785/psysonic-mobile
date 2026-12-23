use super::{scan::LocalTrack, unix_ms, LibraryStore, LocalFolder};
use crate::browse_projection::collect_album_scopes_for_track_ids;
use rusqlite::params;
use serde_json::json;
use std::collections::HashSet;

pub(super) fn publish(
    store: &LibraryStore,
    server_id: &str,
    folders: &[LocalFolder],
    tracks: &[LocalTrack],
    present: &HashSet<String>,
    directories: &[(String, String)],
    resources: &[(String, String, String)],
) -> Result<(), String> {
    let now = unix_ms();
    store.with_conn_mut("local_source.publish", |conn| {
        let tx = conn.transaction()?;
        let previous_revisions: std::collections::HashMap<String,String> = {
            let mut stmt = tx.prepare("SELECT track_id,file_revision FROM local_track_file WHERE server_id=?1")?;
            let revisions = stmt.query_map([server_id],|r|Ok((r.get(0)?,r.get(1)?)))?.collect::<rusqlite::Result<_>>()?; revisions
        };
        let removed: Vec<String> = previous_revisions.keys().filter(|id| !present.contains(*id)).cloned().collect();
        let mut affected_ids = removed.clone();
        affected_ids.extend(tracks.iter().map(|track| track.id.clone()));
        let mut scopes = collect_album_scopes_for_track_ids(&tx,server_id,&affected_ids)?;
        scopes.extend(tracks.iter().map(|track|(server_id.to_owned(),track.root_id.clone(),track.album_id.clone())));
        let albums: HashSet<String> = scopes.iter().map(|(_,_,album)|album.clone()).collect();
        // Only retire changed/deleted source-owned rows; preserve other album projections.
        for id in &affected_ids {
            tx.execute("DELETE FROM local_track_file WHERE server_id=?1 AND track_id=?2",params![server_id,id])?;
            tx.execute("DELETE FROM track_genre WHERE server_id=?1 AND track_id=?2",params![server_id,id])?;
            tx.execute("DELETE FROM track_mood WHERE server_id=?1 AND track_id=?2",params![server_id,id])?;
            tx.execute("DELETE FROM track_label WHERE server_id=?1 AND track_id=?2",params![server_id,id])?;
        }
        for id in &removed { tx.execute("UPDATE track SET deleted=1 WHERE server_id=?1 AND id=?2",params![server_id,id])?; }
        tx.execute("DELETE FROM local_cover_cache WHERE server_id=?1",[server_id])?;
        tx.execute("DELETE FROM local_library_directory WHERE server_id=?1",[server_id])?;
        tx.execute("DELETE FROM local_source_resource WHERE server_id=?1",[server_id])?;
        for folder in folders {
            tx.execute(
                "INSERT INTO local_library_root (server_id,id,locator,name) VALUES (?1,?2,?3,?4) ON CONFLICT(server_id,id) DO UPDATE SET locator=excluded.locator,name=excluded.name",
                params![server_id, folder.id, folder.path, folder.name],
            )?;
        }
        for (root,path,locator) in resources {
            tx.execute("INSERT OR REPLACE INTO local_source_resource(server_id,root_id,relative_path,locator) VALUES (?1,?2,?3,?4)",params![server_id,root,path,locator])?;
        }
        {
            let mut directory = tx.prepare_cached(
                "INSERT INTO local_library_directory (server_id,root_id,path,parent,name)
                 VALUES (?1,?2,?3,?4,?5)",
            )?;
            for (root, path) in directories {
                let (parent, name) = path.rsplit_once('/').unwrap_or(("", path));
                directory.execute(params![server_id, root, path, parent, name])?;
            }
        }
        {
            let mut upsert = tx.prepare_cached(
                "INSERT INTO track (server_id,id,title,artist,artist_id,album,album_id,album_artist,
                    duration_sec,track_number,disc_number,year,genre,suffix,bit_rate,size_bytes,
                    cover_art_id,server_path,library_id,server_updated_at,synced_at,raw_json,deleted)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,
                    ?2,?17,?18,?19,?20,?21,0)
                 ON CONFLICT(server_id,id) DO UPDATE SET title=excluded.title,
                    artist=excluded.artist, artist_id=excluded.artist_id, album=excluded.album,
                    album_id=excluded.album_id, album_artist=excluded.album_artist,
                    duration_sec=excluded.duration_sec, track_number=excluded.track_number,
                    disc_number=excluded.disc_number, year=excluded.year, genre=excluded.genre,
                    suffix=excluded.suffix, bit_rate=excluded.bit_rate, size_bytes=excluded.size_bytes,
                    cover_art_id=excluded.cover_art_id, server_path=excluded.server_path,
                    library_id=excluded.library_id, server_updated_at=excluded.server_updated_at,
                    synced_at=excluded.synced_at, raw_json=excluded.raw_json, deleted=0",
            )?;
            let mut original = tx.prepare_cached(
                "INSERT INTO local_track_file (server_id,track_id,root_id,locator,file_revision,directory)
                 VALUES (?1,?2,?3,?4,?5,?6)",
            )?;
            let mut artists = tx.prepare_cached(
                "INSERT INTO artist (server_id,id,name,name_sort,name_fold,synced_at)
                 VALUES (?1,?2,?3,?4,?4,?5)
                 ON CONFLICT(server_id,id) DO UPDATE SET name=excluded.name,
                   name_sort=excluded.name_sort, name_fold=excluded.name_fold, synced_at=excluded.synced_at",
            )?;
            for track in tracks {
                let artist = nonempty(&track.artist);
                let artist_id = artist.map(|_| track.artist_id.as_str());
                let album_artist = nonempty(&track.album_artist);
                let album_artist_id = album_artist.map(|_| track.album_artist_id.as_str());
                let duration_sec = track.duration_ms.saturating_add(999) / 1000;
                let raw = json!({
                    "id": track.id, "title": track.title, "isDir": false,
                    "artist": artist, "artistId": artist_id,
                    "album": track.album, "albumId": track.album_id,
                    "albumArtist": album_artist, "albumArtistId": album_artist_id,
                    "artists": artist.zip(artist_id).map(|(name,id)| vec![json!({"id": id, "name": name})]),
                    "albumArtists": album_artist.zip(album_artist_id).map(|(name,id)| vec![json!({"id": id, "name": name})]),
                    "duration": duration_sec, "durationMs": track.duration_ms,
                    "track": track.track, "discNumber": track.disc, "year": track.year,
                    "genre": track.genre, "suffix": track.suffix, "bitRate": track.bit_rate,
                    "size": track.size, "coverArt": track.id,
                    "path": track.relative_path, "libraryId": track.root_id,
                }).to_string();
                upsert.execute(params![
                    server_id, track.id, track.title, artist, artist_id, track.album, track.album_id,
                    album_artist, duration_sec, track.track, track.disc, track.year, track.genre,
                    track.suffix, track.bit_rate, track.size, track.relative_path, track.root_id,
                    track.modified_ms, now, raw,
                ])?;
                if previous_revisions.get(&track.id).is_some_and(|revision| revision != &track.revision && !revision.split(':').nth(2).filter(|hash|hash.len()==64).is_some_and(|hash|track.revision.split(':').nth(2)==Some(hash))) {
                    tx.execute("UPDATE track SET content_hash=NULL WHERE server_id=?1 AND id=?2",params![server_id,track.id])?;
                }
                let directory = track.relative_path.rsplit_once('/').map_or("", |(parent, _)| parent);
                original.execute(params![server_id, track.id, track.root_id, track.path, track.revision, directory])?;
                if let Some(genre) = track.genre.as_ref() {
                    crate::genre_tags::replace_track_genre_rows(
                        &tx, server_id, &track.id, Some(&track.album_id), Some(&track.root_id),
                        std::slice::from_ref(genre),
                    )?;
                }
                for (name,id) in artist.zip(artist_id).into_iter().chain(album_artist.zip(album_artist_id)) {
                    artists.execute(params![server_id,id,name,name.to_lowercase(),now])?;
                }
            }
        }
        let registered: Vec<String> = tx.prepare("SELECT id FROM local_library_root WHERE server_id=?1")?
            .query_map([server_id], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        for id in registered {
            if !folders.iter().any(|folder| folder.id==id) {
                tx.execute("DELETE FROM local_library_root WHERE server_id=?1 AND id=?2",params![server_id,id])?;
            }
        }
        // Keep the artist index and album metadata in sync with the physical
        // catalog. Upstream's independently fetched album/artist overlays are
        // never consulted on behalf of this source.
        tx.execute(
            "DELETE FROM artist AS a WHERE server_id=?1 AND NOT EXISTS (
               SELECT 1 FROM track t WHERE t.server_id=a.server_id AND t.deleted=0
                 AND (t.artist_id=a.id OR json_extract(t.raw_json,'$.albumArtistId')=a.id))",
            [server_id],
        )?;
        for album in albums {
            tx.execute("DELETE FROM album AS a WHERE server_id=?1 AND id=?2 AND NOT EXISTS (
                SELECT 1 FROM track t WHERE t.server_id=a.server_id AND t.album_id=a.id AND t.deleted=0)",params![server_id,album])?;
            tx.execute(
                "INSERT INTO album(server_id,id,name,artist,artist_id,song_count,duration_sec,year,genre,cover_art_id,synced_at)
                 SELECT server_id,album_id,MAX(album),MAX(COALESCE(album_artist,artist)),
                    MAX(COALESCE(json_extract(raw_json,'$.albumArtistId'),artist_id)),COUNT(*),SUM(duration_sec),MAX(year),MAX(genre),album_id,MAX(synced_at)
                 FROM track WHERE server_id=?1 AND album_id=?2 AND deleted=0 GROUP BY server_id,album_id
                 ON CONFLICT(server_id,id) DO UPDATE SET name=excluded.name,artist=excluded.artist,artist_id=excluded.artist_id,
                    song_count=excluded.song_count,duration_sec=excluded.duration_sec,year=excluded.year,genre=excluded.genre,
                    cover_art_id=excluded.cover_art_id,synced_at=excluded.synced_at",params![server_id,album])?;
        }
        if !affected_ids.is_empty() {
            crate::identity::mark_cluster_keys_dirty(&tx, [server_id])?;
            crate::browse_projection::refresh_album_scopes(&tx,scopes)?;
        }
        tx.execute(
            "INSERT INTO sync_state (server_id,library_scope,last_full_sync_at,server_track_count,
                local_track_count,sync_phase)
             VALUES (?1,'',?2,?3,?3,'ready')
             ON CONFLICT(server_id,library_scope) DO UPDATE SET
                 last_full_sync_at=excluded.last_full_sync_at,
                 server_track_count=excluded.server_track_count,
                 local_track_count=excluded.local_track_count,sync_phase='ready',last_error=NULL",
            params![server_id, now, present.len() as i64],
        )?;
        tx.commit()
    })
}

fn nonempty(s: &str) -> Option<&str> {
    (!s.trim().is_empty()).then_some(s)
}
