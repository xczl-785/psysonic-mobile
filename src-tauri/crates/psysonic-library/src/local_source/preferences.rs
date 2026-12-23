use super::{require_local_key, unix_ms, LibraryStore};
use rusqlite::{params, Transaction};

enum Entity {
    Track,
    Album,
    Artist,
}

impl Entity {
    fn parse(kind: &str) -> Result<Self, String> {
        match kind {
            "track" => Ok(Self::Track),
            "album" => Ok(Self::Album),
            "artist" => Ok(Self::Artist),
            _ => Err("Invalid local library entity".into()),
        }
    }

    fn owner_exists(
        &self,
        tx: &Transaction<'_>,
        server_id: &str,
        id: &str,
    ) -> rusqlite::Result<bool> {
        let query = match self {
            Self::Track => {
                "SELECT EXISTS(SELECT 1 FROM local_track_file WHERE server_id=?1 AND track_id=?2)"
            }
            Self::Album => "SELECT EXISTS(SELECT 1 FROM album WHERE server_id=?1 AND id=?2)",
            Self::Artist => "SELECT EXISTS(SELECT 1 FROM artist WHERE server_id=?1 AND id=?2)",
        };
        tx.query_row(query, params![server_id, id], |r| r.get(0))
    }
}

pub fn set_entity_starred(
    store: &LibraryStore,
    server_id: &str,
    kind: &str,
    id: &str,
    starred: bool,
) -> Result<(), String> {
    require_local_key(server_id)?;
    let entity = Entity::parse(kind)?;
    let sql = match entity {
        Entity::Track => "UPDATE track SET starred_at=?3 WHERE server_id=?1 AND id=?2",
        Entity::Album => "UPDATE album SET starred_at=?3 WHERE server_id=?1 AND id=?2",
        Entity::Artist => "UPDATE artist SET starred_at=?3 WHERE server_id=?1 AND id=?2",
    };
    let saved = store.with_conn_mut("local_source.set_starred", |conn| {
        let tx = conn.transaction()?;
        if !entity.owner_exists(&tx, server_id, id)? {
            return Ok(false);
        }
        // The entity's star is authoritative. Album browsing already overlays its
        // own album metadata, so a track star never means its album is starred.
        tx.execute(sql, params![server_id, id, starred.then(unix_ms)])?;
        tx.commit()?;
        Ok(true)
    })?;
    saved
        .then_some(())
        .ok_or_else(|| "Local library item not found".into())
}

pub fn set_entity_rating(
    store: &LibraryStore,
    server_id: &str,
    kind: &str,
    id: &str,
    rating: u8,
) -> Result<(), String> {
    require_local_key(server_id)?;
    let entity = Entity::parse(kind)?;
    if rating > 5 {
        return Err("Rating must be between 0 and 5".into());
    }
    let saved = store.with_conn_mut("local_source.set_rating", |conn| {
        let tx = conn.transaction()?;
        if !entity.owner_exists(&tx, server_id, id)? {
            return Ok(false);
        }
        // Keep DTO metadata and the existing rating lookup in the same
        // transaction. Album and artist rows have no dedicated rating columns.
        let sql = match entity {
            Entity::Track => "UPDATE track SET user_rating=?3 WHERE server_id=?1 AND id=?2",
            Entity::Album => {
                "UPDATE album SET raw_json=json_set(COALESCE(raw_json,'{}'),'$.userRating',?3)
                               WHERE server_id=?1 AND id=?2"
            }
            Entity::Artist => {
                "UPDATE artist SET raw_json=json_set(COALESCE(raw_json,'{}'),'$.userRating',?3)
                                WHERE server_id=?1 AND id=?2"
            }
        };
        tx.execute(sql, params![server_id, id, rating])?;
        tx.execute(
            "INSERT INTO entity_user_rating (server_id,entity_kind,entity_id,rating,fetched_at)
             VALUES (?1,?2,?3,?4,?5)
             ON CONFLICT(server_id,entity_kind,entity_id) DO UPDATE
                SET rating=excluded.rating,fetched_at=excluded.fetched_at",
            params![server_id, kind, id, rating, unix_ms()],
        )?;
        tx.commit()?;
        Ok(true)
    })?;
    saved
        .then_some(())
        .ok_or_else(|| "Local library item not found".into())
}
