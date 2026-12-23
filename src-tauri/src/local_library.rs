use std::sync::Arc;
#[cfg(mobile)]
use std::sync::{
    atomic::{AtomicBool, Ordering},
    LazyLock, Mutex,
};
#[cfg(mobile)]
static REFRESH_TOKENS: LazyLock<Mutex<std::collections::HashMap<String, Arc<AtomicBool>>>> =
    LazyLock::new(Default::default);

use psysonic_library::{local_source, LibraryRuntime};
use tauri::State;

#[tauri::command]
#[specta::specta]
pub(crate) async fn local_library_refresh(
    app: tauri::AppHandle,
    runtime: State<'_, LibraryRuntime>,
    server_key: String,
    roots: Vec<String>,
    automatic: Option<bool>,
) -> Result<local_source::LocalScanResult, String> {
    let store = Arc::clone(&runtime.store);
    #[cfg(mobile)]
    let token = {
        let mut tokens = REFRESH_TOKENS
            .lock()
            .map_err(|_| "Local refresh interrupted")?;
        let token = Arc::new(AtomicBool::new(false));
        if let Some(previous) = tokens.insert(server_key.clone(), token.clone()) {
            previous.store(true, Ordering::Release);
        }
        token
    };
    #[cfg(mobile)]
    let cache_target = (app.clone(), server_key.clone());
    #[cfg(mobile)]
    let provider = {
        use tauri::Manager;
        app.state::<psysonic_core::local_media::LocalProvider>()
            .inner()
            .clone()
    };
    #[cfg(not(mobile))]
    let _ = (app, automatic);
    let scanned = tauri::async_runtime::spawn_blocking(move || {
        #[cfg(mobile)]
        {
            use tauri::Manager;
            let before = local_source::provider_track_revisions(&store, &server_key)?;
            let result = local_source::refresh_provider_incremental(
                &store,
                &provider,
                &server_key,
                &roots,
                !automatic.unwrap_or(false),
                || token.load(Ordering::Acquire),
            )?;
            let after = local_source::provider_track_revisions(&store, &server_key)?;
            if let Some(cache) = app.try_state::<psysonic_analysis::analysis_cache::AnalysisCache>()
            {
                for (id, revision) in before {
                    if after
                        .get(&id)
                        .is_none_or(|next| !local_revision_same_content(&revision, next))
                    {
                        cache.delete_waveform_for_track_id(&server_key, &id)?;
                        cache.delete_loudness_for_track_id(&server_key, &id)?;
                    }
                }
            }
            Ok(result)
        }
        #[cfg(not(mobile))]
        {
            local_source::refresh(&store, &server_key, &roots)
        }
    })
    .await
    .map_err(|err| err.to_string())?;
    #[cfg(mobile)]
    if scanned.as_ref().is_ok_and(|result| result.changed) {
        // Clear only the source bucket of derived cover images; user originals have no path here.
        let _ = crate::cover_cache::cover_cache_clear_server(cache_target.0, cache_target.1).await;
    }
    scanned
}

fn sidecar_lyrics(audio: &std::path::Path) -> Option<String> {
    use std::io::Read;
    const MAX_LYRIC_BYTES: u64 = 256 * 1024;
    let sidecar = audio.with_extension("lrc");
    let metadata = std::fs::symlink_metadata(&sidecar).ok()?;
    if !metadata.is_file() || metadata.len() > MAX_LYRIC_BYTES {
        return None;
    }
    let mut text = String::new();
    std::fs::File::open(sidecar)
        .ok()?
        .take(MAX_LYRIC_BYTES + 1)
        .read_to_string(&mut text)
        .ok()?;
    if text.len() as u64 > MAX_LYRIC_BYTES {
        return None;
    }
    let text = text.trim_start_matches('\u{feff}').trim();
    (!text.is_empty()).then(|| text.to_owned())
}

#[tauri::command]
#[specta::specta]
pub(crate) async fn local_library_lyrics(
    app: tauri::AppHandle,
    runtime: State<'_, LibraryRuntime>,
    server_key: String,
    track_id: String,
) -> Result<Option<String>, String> {
    let store = Arc::clone(&runtime.store);
    #[cfg(mobile)]
    let provider = {
        use tauri::Manager;
        app.state::<psysonic_core::local_media::LocalProvider>()
            .inner()
            .clone()
    };
    #[cfg(not(mobile))]
    let _ = app;
    tauri::async_runtime::spawn_blocking(move || {
        #[cfg(mobile)]
        {
            let Some((reader, _)) =
                local_source::open_provider_track(&store, &provider, &server_key, &track_id)?
            else {
                return Ok(None);
            };
            if let Some(text) =
                psysonic_syncfs::cache::downloads::get_embedded_lyrics_from_reader(reader)
            {
                return Ok(Some(text));
            }
            return local_source::provider_sidecar(&store, &provider, &server_key, &track_id);
        }
        #[cfg(not(mobile))]
        {
            let Some(path) = local_source::resolve_track_path(&store, &server_key, &track_id)?
            else {
                return Ok(None);
            };
            Ok(
                psysonic_syncfs::cache::downloads::get_embedded_lyrics(path.clone())
                    .or_else(|| sidecar_lyrics(std::path::Path::new(&path))),
            )
        }
    })
    .await
    .map_err(|err| err.to_string())?
}

#[cfg(test)]
mod lyrics_tests {
    use super::*;

    #[test]
    fn sidecar_reads_same_stem_with_bom_without_touching_audio() {
        let tmp = std::env::temp_dir().join(format!("psysonic-sidecar-{}", std::process::id()));
        std::fs::create_dir(&tmp).unwrap();
        let audio = tmp.join("a.flac");
        std::fs::write(&audio, b"original").unwrap();
        assert_eq!(sidecar_lyrics(&audio), None);
        let sidecar = audio.with_extension("lrc");
        std::fs::write(&sidecar, "\u{feff}[00:01.00]test\n").unwrap();
        assert_eq!(sidecar_lyrics(&audio).as_deref(), Some("[00:01.00]test"));
        std::fs::write(&sidecar, vec![b'x'; 256 * 1024 + 1]).unwrap();
        assert_eq!(sidecar_lyrics(&audio), None);
        assert_eq!(std::fs::read(&audio).unwrap(), b"original");
        std::fs::remove_dir_all(tmp).unwrap();
    }
}
#[tauri::command]
#[specta::specta]
pub(crate) async fn local_library_directory(
    runtime: State<'_, LibraryRuntime>,
    server_key: String,
    root_id: String,
    relative_dir: String,
) -> Result<local_source::LocalDirectory, String> {
    let store = Arc::clone(&runtime.store);
    tauri::async_runtime::spawn_blocking(move || {
        local_source::list_directory(&store, &server_key, &root_id, &relative_dir)
    })
    .await
    .map_err(|err| err.to_string())?
}

#[tauri::command]
#[specta::specta]
pub(crate) async fn local_library_track_directory(
    runtime: State<'_, LibraryRuntime>,
    server_key: String,
    track_id: String,
) -> Result<Option<local_source::LocalTrackDirectory>, String> {
    let store = Arc::clone(&runtime.store);
    tauri::async_runtime::spawn_blocking(move || {
        local_source::track_directory(&store, &server_key, &track_id)
    })
    .await
    .map_err(|err| err.to_string())?
}

#[tauri::command]
#[specta::specta]
pub(crate) async fn local_library_choose_root(
    app: tauri::AppHandle,
) -> Result<Vec<String>, String> {
    #[cfg(target_os = "ios")]
    {
        crate::mobile_local::choose(app).await
    }
    #[cfg(not(target_os = "ios"))]
    {
        let _ = app;
        Err("Use the platform directory picker".into())
    }
}

#[tauri::command]
#[specta::specta]
pub(crate) async fn local_library_set_entity_starred(
    runtime: State<'_, LibraryRuntime>,
    server_id: String,
    kind: String,
    id: String,
    starred: bool,
) -> Result<(), String> {
    let store = Arc::clone(&runtime.store);
    tauri::async_runtime::spawn_blocking(move || {
        local_source::set_entity_starred(&store, &server_id, &kind, &id, starred)
    })
    .await
    .map_err(|err| err.to_string())?
}

#[tauri::command]
#[specta::specta]
pub(crate) async fn local_library_set_entity_rating(
    runtime: State<'_, LibraryRuntime>,
    server_id: String,
    kind: String,
    id: String,
    rating: u8,
) -> Result<(), String> {
    let store = Arc::clone(&runtime.store);
    tauri::async_runtime::spawn_blocking(move || {
        local_source::set_entity_rating(&store, &server_id, &kind, &id, rating)
    })
    .await
    .map_err(|err| err.to_string())?
}

#[cfg(mobile)]
fn local_revision_same_content(old: &str, next: &str) -> bool {
    if old == next {
        return true;
    }
    old.split(':')
        .nth(2)
        .filter(|hash| hash.len() == 64)
        .is_some_and(|hash| next.split(':').nth(2) == Some(hash))
}

#[tauri::command]
#[specta::specta]
pub(crate) fn local_library_cancel_refresh(server_key: String) -> Result<(), String> {
    #[cfg(mobile)]
    if let Some(token) = REFRESH_TOKENS
        .lock()
        .map_err(|_| "Local refresh interrupted")?
        .remove(&server_key)
    {
        token.store(true, Ordering::Release);
    }
    #[cfg(not(mobile))]
    let _ = server_key;
    Ok(())
}
