use std::path::Path;
use std::sync::Arc;

use psysonic_library::{local_source::playlists, LibraryRuntime};
use tauri::State;

#[tauri::command]
#[specta::specta]
pub(crate) async fn local_playlists_list(
    runtime: State<'_, LibraryRuntime>,
    server_key: String,
) -> Result<Vec<playlists::LocalPlaylist>, String> {
    let store = Arc::clone(&runtime.store);
    tauri::async_runtime::spawn_blocking(move || playlists::list(&store, &server_key))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
#[specta::specta]
pub(crate) async fn local_playlist_get(
    runtime: State<'_, LibraryRuntime>,
    server_key: String,
    id: String,
) -> Result<playlists::LocalPlaylistDetail, String> {
    let store = Arc::clone(&runtime.store);
    tauri::async_runtime::spawn_blocking(move || playlists::detail(&store, &server_key, &id))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
#[specta::specta]
pub(crate) async fn local_playlist_mutate(
    runtime: State<'_, LibraryRuntime>,
    server_key: String,
    mutation: playlists::LocalPlaylistMutation,
) -> Result<Option<playlists::LocalPlaylist>, String> {
    let store = Arc::clone(&runtime.store);
    tauri::async_runtime::spawn_blocking(move || playlists::mutate(&store, &server_key, mutation))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
#[specta::specta]
pub(crate) async fn local_playlist_import(
    runtime: State<'_, LibraryRuntime>,
    server_key: String,
    name: String,
    contents: String,
) -> Result<playlists::LocalPlaylistImport, String> {
    if contents.len() > 16 * 1024 * 1024 {
        return Err("Playlist file is too large".into());
    }
    let store = Arc::clone(&runtime.store);
    tauri::async_runtime::spawn_blocking(move || {
        playlists::import_m3u(&store, &server_key, Path::new(&name), &contents)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
#[specta::specta]
pub(crate) async fn local_playlist_export(
    runtime: State<'_, LibraryRuntime>,
    server_key: String,
    id: String,
) -> Result<String, String> {
    let store = Arc::clone(&runtime.store);
    tauri::async_runtime::spawn_blocking(move || playlists::export_m3u(&store, &server_key, &id))
        .await
        .map_err(|e| e.to_string())?
}
