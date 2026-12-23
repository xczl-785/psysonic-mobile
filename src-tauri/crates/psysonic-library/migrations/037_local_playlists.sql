CREATE TABLE local_playlist (
    server_id TEXT NOT NULL,
    id TEXT NOT NULL,
    name TEXT NOT NULL,
    comment TEXT NOT NULL DEFAULT '',
    created_ms INTEGER NOT NULL,
    changed_ms INTEGER NOT NULL,
    PRIMARY KEY (server_id,id)
);

CREATE TABLE local_playlist_entry (
    server_id TEXT NOT NULL,
    playlist_id TEXT NOT NULL,
    position INTEGER NOT NULL,
    track_id TEXT NOT NULL,
    PRIMARY KEY (server_id,playlist_id,position),
    FOREIGN KEY (server_id,playlist_id) REFERENCES local_playlist(server_id,id) ON DELETE CASCADE
);
