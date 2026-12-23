use super::*;

#[test]
fn local_qualified_play_projects_once_and_remote_counts_are_unchanged() {
    let temp = tempfile::tempdir().unwrap();
    let db_path = temp.path().join("library.sqlite");
    let store = LibraryStore::open_path_for_test(&db_path).unwrap();
    seed_track(&store, "local", "same-track", 120);
    seed_track(&store, "remote", "same-track", 120);
    store
        .with_conn("seed local original", |conn| {
            conn.execute_batch(
                "INSERT INTO local_library_root(server_id,id,locator,name)
               VALUES ('local','root','/music','Music');
             INSERT INTO local_track_file(server_id,track_id,root_id,locator,file_revision,directory)
               VALUES ('local','same-track','root','/music/same.flac','rev','');
             UPDATE track SET play_count=9,played_at=5 WHERE server_id='remote';
             UPDATE track SET album_id='album',library_id='root' WHERE server_id='local';",
            )
        })
        .unwrap();

    let repo = PlaySessionRepository::new(&store);
    // Mid-year UTC also stays in 2025 in every test runner's local zone.
    const START: i64 = 1_750_000_000_000;
    let mut input = PlaySessionInputDto {
        server_id: "local".into(),
        track_id: "same-track".into(),
        started_at_ms: START + 2_000,
        listened_sec: 12.0,
        position_max_sec: 12.0,
        end_reason: "skip".into(),
        duration_sec_hint: None,
    };
    repo.insert(&input).unwrap();
    repo.insert(&input).unwrap();
    input.started_at_ms = START + 1_000;
    repo.insert(&input).unwrap();
    input.listened_sec = 10.0;
    input.started_at_ms = START + 3_000;
    assert!(repo.insert(&input).is_err());
    input.server_id = "remote".into();
    input.listened_sec = 12.0;
    repo.insert(&input).unwrap();
    drop(repo);
    drop(store);
    let store = LibraryStore::open_path_for_test(&db_path).unwrap();
    let repo = PlaySessionRepository::new(&store);
    let result = |server: &str| {
        store
            .with_conn("check local count", |conn| {
                conn.query_row(
                    "SELECT play_count, played_at, (SELECT COUNT(*) FROM play_session
                   WHERE server_id=?1 AND track_id='same-track')
                 FROM track WHERE server_id=?1 AND id='same-track'",
                    [server],
                    |row| {
                        Ok((
                            row.get::<_, i64>(0)?,
                            row.get::<_, i64>(1)?,
                            row.get::<_, i64>(2)?,
                        ))
                    },
                )
            })
            .unwrap()
    };
    assert_eq!(result("local"), (2, START + 2_000, 2));
    assert_eq!(result("remote"), (9, 5, 1));

    let most_played = crate::most_played::query_most_played(
        &store,
        &crate::dto::LibraryMostPlayedRequest {
            scopes: vec![crate::dto::LibraryStatisticsScope {
                server_id: "local".into(),
                library_ids: vec!["root".into()],
            }],
            limit: None,
            offset: None,
        },
    )
    .unwrap();
    assert_eq!(most_played.albums.len(), 1);
    assert_eq!(most_played.albums[0].id, "album");
    assert_eq!(most_played.albums[0].play_count, 2);

    let recent = crate::mainstage_browse::list_mainstage_albums(
        &store,
        &crate::dto::LibraryMainstageAlbumsRequest {
            scopes: vec![crate::dto::LibraryScopePair {
                server_id: "local".into(),
                library_id: Some("root".into()),
            }],
            feed: crate::dto::LibraryMainstageAlbumFeed::RecentlyPlayed,
            limit: None,
            offset: None,
            genres: vec![],
            include_genre_counts: false,
        },
    )
    .unwrap();
    assert_eq!(recent.albums.len(), 1);
    assert_eq!(recent.albums[0].id, "album");

    // Statistics counts the two local sessions and the separate remote one.
    assert_eq!(repo.year_summary(2025).unwrap().track_play_count, 3);
}
