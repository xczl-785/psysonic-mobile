//! Local artwork command, deliberately separate from the HTTP ensure command.

use psysonic_library::LibraryRuntime;
use tauri::{AppHandle, State};

use crate::cover_cache::CoverCacheEnsureResult;

#[tauri::command]
#[specta::specta]
pub async fn local_library_cover(
    app: AppHandle,
    runtime: State<'_, LibraryRuntime>,
    server_key: String,
    entity_id: String,
    cache_entity_id: String,
    tier: u32,
) -> Result<CoverCacheEnsureResult, String> {
    crate::cover_cache::ensure_native_local_cover(
        &app,
        &runtime,
        server_key,
        entity_id,
        cache_entity_id,
        tier,
    )
    .await
}
