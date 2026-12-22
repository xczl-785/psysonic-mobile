CREATE TABLE local_library_root (
    server_id TEXT NOT NULL,
    id TEXT NOT NULL,
    locator TEXT NOT NULL,
    name TEXT NOT NULL,
    PRIMARY KEY (server_id, id),
    UNIQUE (server_id, locator)
);

CREATE TABLE local_track_file (
    server_id TEXT NOT NULL,
    track_id TEXT NOT NULL,
    root_id TEXT NOT NULL,
    locator TEXT NOT NULL,
    file_revision TEXT NOT NULL,
    PRIMARY KEY (server_id, track_id),
    UNIQUE (server_id, root_id, locator),
    FOREIGN KEY (server_id, root_id) REFERENCES local_library_root (server_id, id),
    FOREIGN KEY (server_id, track_id) REFERENCES track (server_id, id) ON DELETE CASCADE
);

CREATE TABLE local_cover_cache (
    server_id TEXT NOT NULL,
    cover_id TEXT NOT NULL,
    mime_type TEXT NOT NULL,
    bytes BLOB NOT NULL,
    PRIMARY KEY (server_id, cover_id)
);

CREATE TABLE local_source_resource (
    server_id TEXT NOT NULL,
    root_id TEXT NOT NULL,
    relative_path TEXT NOT NULL,
    locator TEXT NOT NULL,
    PRIMARY KEY(server_id, root_id, relative_path),
    FOREIGN KEY(server_id, root_id) REFERENCES local_library_root(server_id,id) ON DELETE CASCADE
);
