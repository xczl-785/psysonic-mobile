use super::*;
use crate::{library_readiness::library_server_is_ready, search::search_tracks};

const SOURCE: &str = "local-12345678-1234-1234-1234-123456789abc";

fn wav(seconds: u32) -> Vec<u8> {
    let samples = 8_000 * seconds;
    let mut bytes = Vec::new();
    bytes.extend(b"RIFF");
    bytes.extend((36 + 2 * samples).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(8_000_u32.to_le_bytes());
    bytes.extend(16_000_u32.to_le_bytes());
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(16_u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend((2 * samples).to_le_bytes());
    bytes.resize(bytes.len() + (2 * samples) as usize, 0);
    bytes
}

#[test]
fn refresh_indexes_owned_relative_tracks_and_preserves_originals() {
    let temp = tempfile::tempdir().unwrap();
    let one = temp.path().join("One").join("Disc");
    fs::create_dir_all(&one).unwrap();
    let source = one.join("Piano.wav");
    fs::write(&source, wav(1)).unwrap();
    fs::write(one.join("Broken.flac"), b"not audio").unwrap();
    let store = LibraryStore::open_in_memory();

    let roots = [
        one.parent().unwrap().display().to_string(),
        one.display().to_string(),
    ];
    let scan = refresh(&store, SOURCE, &roots).unwrap();
    assert_eq!((scan.track_count, scan.skipped_count), (1, 1));
    assert_eq!(scan.folders.len(), 2);
    assert!(library_server_is_ready(&store, SOURCE).unwrap());
    let track = search_tracks(&store, SOURCE, "Piano", 10, &[])
        .unwrap()
        .remove(0);
    assert_eq!(track.title, "Piano");
    assert_eq!(
        resolve_track_path(&store, SOURCE, &track.id).unwrap(),
        Some(source.canonicalize().unwrap().display().to_string())
    );
    assert!(resolve_track_path(&store, SOURCE, "../Piano.wav")
        .unwrap()
        .is_none());
    assert!(refresh(&store, "https://example.org", &[]).is_err());

    fs::write(&source, wav(2)).unwrap();
    let added = one.join("Guitar.wav");
    fs::write(&added, wav(1)).unwrap();
    let scan2 = refresh(&store, SOURCE, &roots).unwrap();
    assert_eq!(scan.folders, scan2.folders);
    assert_eq!(scan2.track_count, 2);
    let retained = search_tracks(&store, SOURCE, "Piano", 10, &[])
        .unwrap()
        .remove(0);
    assert_eq!(retained.id, track.id);
    let stored: (String, i64, String) = store
        .with_read_conn(|db| {
            db.query_row(
                "SELECT server_path,duration_sec,raw_json FROM track WHERE server_id=?1 AND id=?2",
                params![SOURCE, track.id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
        })
        .unwrap();
    assert_eq!((&*stored.0, stored.1), ("Piano.wav", 2));
    assert!(!stored.2.contains(&temp.path().display().to_string()));
    assert!(refresh(
        &store,
        SOURCE,
        &[temp.path().join("Missing").display().to_string()]
    )
    .is_err());
    assert_eq!(
        search_tracks(&store, SOURCE, "Piano", 10, &[])
            .unwrap()
            .len(),
        1
    );
    fs::remove_file(&source).unwrap();
    assert!(resolve_track_path(&store, SOURCE, &track.id)
        .unwrap()
        .is_none());
    assert_eq!(refresh(&store, SOURCE, &roots).unwrap().track_count, 1);
    assert!(search_tracks(&store, SOURCE, "Piano", 10, &[])
        .unwrap()
        .is_empty());
    assert_eq!(refresh(&store, SOURCE, &[]).unwrap().track_count, 0);
    assert_eq!(fs::read(&added).unwrap(), wav(1));
}

#[cfg(unix)]
#[test]
fn scan_and_resolve_do_not_follow_symlink_escape() {
    use std::os::unix::fs::symlink;
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("Music");
    fs::create_dir(&root).unwrap();
    let outside = temp.path().join("Outside.wav");
    fs::write(&outside, wav(1)).unwrap();
    symlink(&outside, root.join("Escape.wav")).unwrap();
    let original = root.join("Original.wav");
    fs::write(&original, wav(1)).unwrap();
    let store = LibraryStore::open_in_memory();
    let roots = [root.display().to_string()];
    assert_eq!(refresh(&store, SOURCE, &roots).unwrap().track_count, 1);
    let id = search_tracks(&store, SOURCE, "Original", 1, &[])
        .unwrap()
        .remove(0)
        .id;
    fs::remove_file(&original).unwrap();
    symlink(&outside, &original).unwrap();
    assert!(resolve_track_path(&store, SOURCE, &id).unwrap().is_none());
}

#[test]
fn album_artwork_is_source_owned_cached_and_refreshed_without_writing_images() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let track_file = root.join("Piano.wav");
    let cover_file = root.join("Folder.PNG");
    // A real 1x1 PNG, independent of the OS and any synthesis dependencies.
    let png = [
        137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 4,
        0, 0, 0, 181, 28, 12, 2, 0, 0, 0, 11, 73, 68, 65, 84, 120, 218, 99, 252, 255, 31, 0, 3, 3,
        2, 0, 239, 163, 155, 73, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
    ];
    fs::write(track_file, wav(1)).unwrap();
    fs::write(&cover_file, png).unwrap();
    let store = LibraryStore::open_in_memory();
    let roots = [root.display().to_string()];
    refresh(&store, SOURCE, &roots).unwrap();
    let album_id: String = store
        .with_read_conn(|db| {
            db.query_row("SELECT id FROM album WHERE server_id=?1", [SOURCE], |r| {
                r.get(0)
            })
        })
        .unwrap();
    let art = cover(&store, SOURCE, &album_id).unwrap().unwrap();
    assert_eq!((&*art.mime_type, &*art.bytes), ("image/png", &png[..]));
    assert!(cover(
        &store,
        "local-aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa",
        &album_id
    )
    .unwrap()
    .is_none());
    assert_eq!(fs::read(&cover_file).unwrap(), png);
    fs::remove_file(&cover_file).unwrap();
    assert!(cover(&store, SOURCE, &album_id).unwrap().is_some());
    refresh(&store, SOURCE, &roots).unwrap();
    assert!(cover(&store, SOURCE, &album_id).unwrap().is_none());
}

#[test]
fn folder_index_browses_exact_children_and_retires_removed_paths() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("Songs");
    let nested = root.join("Live_%").join("东京");
    fs::create_dir_all(&nested).unwrap();
    fs::create_dir(root.join("Empty")).unwrap();
    fs::write(root.join("Home.wav"), wav(1)).unwrap();
    fs::write(nested.join("Stage.wav"), wav(1)).unwrap();
    let roots = [root.display().to_string()];
    let store = LibraryStore::open_in_memory();
    let scan = refresh(&store, SOURCE, &roots).unwrap();
    let id = &scan.folders[0].id;
    let first = list_directory(&store, SOURCE, id, "").unwrap();
    assert_eq!(
        first
            .directories
            .iter()
            .map(|d| d.name.as_str())
            .collect::<Vec<_>>(),
        ["Empty", "Live_%"]
    );
    assert_eq!(first.tracks[0].title, "Home");
    assert_eq!(first.tracks.len(), 1);
    let second = list_directory(&store, SOURCE, id, "Live_%").unwrap();
    assert_eq!(second.directories[0].path, "Live_%/东京");
    assert!(second.tracks.is_empty());
    let leaf = list_directory(&store, SOURCE, id, &second.directories[0].path).unwrap();
    assert_eq!(leaf.tracks[0].title, "Stage");
    let track = leaf.tracks[0].id.as_str();
    let location = track_directory(&store, SOURCE, track).unwrap().unwrap();
    assert_eq!(location.root_id, *id);
    assert_eq!(location.relative_dir, "Live_%/东京");
    for path in ["/", "../", "Live_X/东京", root.to_str().unwrap()] {
        let result = list_directory(&store, SOURCE, id, path).unwrap();
        assert!(result.tracks.is_empty() && result.directories.is_empty());
    }
    let other = "local-00000000-0000-0000-0000-000000000000";
    assert!(list_directory(&store, other, id, "")
        .unwrap()
        .directories
        .is_empty());
    assert!(track_directory(&store, other, track).unwrap().is_none());
    assert!(list_directory(&store, "https://example.test", id, "").is_err());
    fs::remove_dir_all(root.join("Live_%")).unwrap();
    refresh(&store, SOURCE, &roots).unwrap();
    assert!(track_directory(&store, SOURCE, track).unwrap().is_none());
    assert_eq!(
        list_directory(&store, SOURCE, id, "")
            .unwrap()
            .directories
            .len(),
        1
    );
}

#[test]
fn opaque_provider_catalog_preserves_previous_snapshot_on_permission_loss() {
    use psysonic_core::local_media::{
        AuthorizedReader, LocalProvider, ProviderEntry, ProviderSnapshot,
    };
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    let folder = tempfile::tempdir().unwrap();
    let original = folder.path().join("actual.wav");
    fs::write(&original, wav(1)).unwrap();
    let permission = Arc::new(AtomicBool::new(true));
    let list_permission = permission.clone();
    let open_permission = permission.clone();
    let file = original.clone();
    let provider = LocalProvider::new(
        move |_| {
            if !list_permission.load(Ordering::SeqCst) {
                return Err("Android directory provider list failed: missing method".into());
            }
            Ok(ProviderSnapshot {
                name: "Music".into(),
                entries: vec![
                    ProviderEntry {
                        locator: "file-id".into(),
                        relative_path: "Disc/Song.wav".into(),
                        directory: false,
                        size: 16044,
                        modified_ms: 123,
                    },
                    ProviderEntry {
                        locator: "unreadable".into(),
                        relative_path: "Broken.wav".into(),
                        directory: false,
                        size: 0,
                        modified_ms: 0,
                    },
                ],
            })
        },
        move |_, locator| {
            if !open_permission.load(Ordering::SeqCst) || locator != "file-id" {
                return Err("Unavailable".into());
            }
            AuthorizedReader::new(fs::File::open(&file).unwrap(), None)
        },
    );
    let store = LibraryStore::open_in_memory();
    let roots = ["opaque-grant".to_string()];
    let scan = refresh_provider(&store, &provider, SOURCE, &roots).unwrap();
    assert_eq!((scan.track_count, scan.skipped_count), (1, 1));
    let track = search_tracks(&store, SOURCE, "Song", 1, &[])
        .unwrap()
        .remove(0);
    let (reader, hint) = open_provider_track(&store, &provider, SOURCE, &track.id)
        .unwrap()
        .unwrap();
    assert_eq!(hint, "wav");
    assert_eq!(reader.len(), wav(1).len() as u64);
    permission.store(false, Ordering::SeqCst);
    assert_eq!(
        refresh_provider(&store, &provider, SOURCE, &roots).unwrap_err(),
        "Android directory provider list failed: missing method"
    );
    assert_eq!(
        open_provider_track(&store, &provider, SOURCE, &track.id).err().unwrap(),
        "Unavailable"
    );
    assert_eq!(
        search_tracks(&store, SOURCE, "Song", 1, &[]).unwrap().len(),
        1
    );
    assert_eq!(
        refresh_provider(&store, &provider, SOURCE, &[])
            .unwrap()
            .track_count,
        0
    );
    assert_eq!(fs::read(&original).unwrap(), wav(1));
}

#[test]
fn provider_delta_preserves_unique_move_assets_and_rejects_cancelled_or_failed_snapshot() {
    use psysonic_core::local_media::{
        AuthorizedReader, LocalProvider, ProviderEntry, ProviderSnapshot,
    };
    use std::sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    };
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().to_owned();
    let root = path.clone();
    let allow = Arc::new(AtomicBool::new(true));
    let list_allow = allow.clone();
    let original = wav(1);
    fs::write(path.join("Alpha.wav"), &original).unwrap();
    fs::write(path.join("Beta.wav"), wav(2)).unwrap();
    let provider = LocalProvider::new(
        move |_| {
            if !list_allow.load(Ordering::Acquire) {
                return Err("unavailable".into());
            }
            let entries = fs::read_dir(&root)
                .unwrap()
                .map(|entry| {
                    let entry = entry.unwrap();
                    let name = entry.file_name().to_string_lossy().into_owned();
                    ProviderEntry {
                        locator: name.clone(),
                        relative_path: name,
                        directory: false,
                        size: entry.metadata().unwrap().len(),
                        modified_ms: 0,
                    }
                })
                .collect();
            Ok(ProviderSnapshot {
                name: "Music".into(),
                entries,
            })
        },
        move |_, locator| {
            AuthorizedReader::new(
                fs::File::open(tmp.path().join(locator)).map_err(|e| e.to_string())?,
                None,
            )
        },
    );
    let store = LibraryStore::open_in_memory();
    let roots = ["grant".to_owned()];
    refresh_provider(&store, &provider, SOURCE, &roots).unwrap();
    let a = search_tracks(&store, SOURCE, "Alpha", 10, &[])
        .unwrap()
        .remove(0);
    let b = search_tracks(&store, SOURCE, "Beta", 10, &[])
        .unwrap()
        .remove(0);
    set_entity_starred(&store, SOURCE, "track", &a.id, true).unwrap();
    set_entity_rating(&store, SOURCE, "track", &a.id, 4).unwrap();
    let playlist = playlists::mutate(
        &store,
        SOURCE,
        playlists::LocalPlaylistMutation::Create {
            name: "Songs".into(),
            song_ids: vec![a.id.clone()],
        },
    )
    .unwrap()
    .unwrap();
    let b_revision = provider_track_revisions(&store, SOURCE).unwrap()[&b.id].clone();
    assert!(
        !refresh_provider_incremental(&store, &provider, SOURCE, &roots, false, || false)
            .unwrap()
            .changed
    );
    fs::rename(path.join("Alpha.wav"), path.join("Moved.wav")).unwrap();
    assert!(refresh_provider_cancelable(&store, &provider, SOURCE, &roots, || true).is_err());
    assert_eq!(
        search_tracks(&store, SOURCE, "Alpha", 10, &[]).unwrap()[0].id,
        a.id
    );
    allow.store(false, Ordering::Release);
    assert!(refresh_provider(&store, &provider, SOURCE, &roots).is_err());
    assert_eq!(
        provider_track_revisions(&store, SOURCE).unwrap()[&b.id],
        b_revision
    );
    allow.store(true, Ordering::Release);
    refresh_provider(&store, &provider, SOURCE, &roots).unwrap();
    let moved = search_tracks(&store, SOURCE, "Moved", 10, &[])
        .unwrap()
        .remove(0);
    assert_eq!(moved.id, a.id);
    let detail =
        serde_json::to_value(playlists::detail(&store, SOURCE, &playlist.id).unwrap()).unwrap();
    assert_eq!(detail["songs"][0]["id"], a.id);
    assert_eq!(detail["songs"][0]["userRating"], 4);
    assert!(detail["songs"][0]["starred"].is_string());
    assert_eq!(fs::read(path.join("Moved.wav")).unwrap(), original);
    assert_eq!(
        provider_track_revisions(&store, SOURCE).unwrap()[&b.id],
        b_revision
    );
    // A provider that cannot report mtime must not miss a same-length edit.
    let mut edited = original.clone();
    edited[100] = 1;
    fs::write(path.join("Moved.wav"), &edited).unwrap();
    let previous = provider_track_revisions(&store, SOURCE).unwrap()[&a.id].clone();
    refresh_provider(&store, &provider, SOURCE, &roots).unwrap();
    assert_ne!(
        provider_track_revisions(&store, SOURCE).unwrap()[&a.id],
        previous
    );
    // Duplicate content must never inherit another file's identity.
    fs::copy(path.join("Moved.wav"), path.join("Copy.wav")).unwrap();
    refresh_provider(&store, &provider, SOURCE, &roots).unwrap();
    assert_ne!(
        search_tracks(&store, SOURCE, "Copy", 10, &[]).unwrap()[0].id,
        a.id
    );
    fs::rename(path.join("Moved.wav"), path.join("Ambiguous.wav")).unwrap();
    refresh_provider(&store, &provider, SOURCE, &roots).unwrap();
    assert_ne!(
        search_tracks(&store, SOURCE, "Ambiguous", 10, &[]).unwrap()[0].id,
        a.id
    );
}
