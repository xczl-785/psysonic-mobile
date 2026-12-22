//! Write native-library artwork only into the existing, managed cover tier cache.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use psysonic_library::{local_source, LibraryRuntime};
use tauri::AppHandle;

use super::disk::{replace_file, tier_path};
use super::dto::CoverCacheEnsureResult;

fn native_entity(id: &str) -> bool {
    let body = id
        .strip_prefix("local-track-")
        .or_else(|| id.strip_prefix("local-album-"));
    body.is_some_and(|s| {
        !s.is_empty()
            && s.len() <= 96
            && s.bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
    })
}

fn prepare_cache_dir(root: &Path, server: &str, entity: &str) -> Result<PathBuf, String> {
    // Validate each component before descending. No recursive creation or file
    // writes through a link into an imported music folder.
    let mut dir = root.canonicalize().map_err(|e| e.to_string())?;
    for name in [server, "album", entity] {
        let next = dir.join(name);
        match std::fs::create_dir(&next) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.to_string()),
        }
        let meta = std::fs::symlink_metadata(&next).map_err(|e| e.to_string())?;
        if !meta.file_type().is_dir() || next.canonicalize().ok().as_ref() != Some(&next) {
            return Err("local cover cache is not a plain directory".into());
        }
        dir = next;
    }
    Ok(dir)
}

fn file_is_regular(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_file())
}

fn stamp(bytes: &[u8]) -> u64 {
    // Non-cryptographic freshness identity; never used to grant access. Keep
    // the value exact across the WebView IPC JSON number representation.
    let mut hash = DefaultHasher::new();
    bytes.hash(&mut hash);
    (hash.finish() & ((1u64 << 53) - 1)).max(1)
}

fn cache_one_tier(
    dir: &Path,
    tier: u32,
    bytes: Option<&[u8]>,
) -> Result<CoverCacheEnsureResult, String> {
    let path = tier_path(dir, tier);
    let tag = dir.join(format!(".{tier}.local-version"));
    let Some(bytes) = bytes else {
        for candidate in [&path, &tag] {
            if file_is_regular(candidate) {
                std::fs::remove_file(candidate).map_err(|e| e.to_string())?;
            }
        }
        return Ok(CoverCacheEnsureResult::miss(tier));
    };
    let fingerprint = stamp(bytes);
    let previous = file_is_regular(&tag)
        .then(|| std::fs::read_to_string(&tag).ok())
        .flatten()
        .and_then(|text| {
            let (fingerprint, version) = text.split_once(' ')?;
            Some((
                fingerprint.parse::<u64>().ok()?,
                version.parse::<u64>().ok()?,
            ))
        });
    let version = match previous {
        Some((previous_fingerprint, version))
            if previous_fingerprint == fingerprint && file_is_regular(&path) =>
        {
            version
        }
        previous => {
            let mut reader = image::ImageReader::new(Cursor::new(bytes))
                .with_guessed_format()
                .map_err(|e| e.to_string())?;
            let mut limits = image::Limits::default();
            limits.max_image_width = Some(8192);
            limits.max_image_height = Some(8192);
            limits.max_alloc = Some(128 * 1024 * 1024);
            reader.limits(limits);
            let image = match reader.decode() {
                Ok(img) => img,
                Err(_) => return cache_one_tier(dir, tier, None),
            };
            // Long-edge fit bounds the encoded allocation even for panoramic art.
            let resized = super::encode::resize_tier_contain(&image, tier);
            let encoded = super::encode::encode_webp(&resized, tier)?;
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_micros() as u64)
                .unwrap_or_default();
            let version = now.max(previous.map_or(1, |(_, v)| v.saturating_add(1)));
            replace_file(&path, &encoded)?;
            replace_file(&tag, format!("{fingerprint} {version}").as_bytes())?;
            version
        }
    };
    Ok(CoverCacheEnsureResult {
        hit: true,
        path: path.to_string_lossy().into_owned(),
        tier,
        path_version: version,
    })
}

pub(crate) async fn ensure_native_local_cover(
    app: &AppHandle,
    runtime: &LibraryRuntime,
    server_key: String,
    entity_id: String,
    cache_entity_id: String,
    tier: u32,
) -> Result<CoverCacheEnsureResult, String> {
    let is_local_key = server_key
        .strip_prefix("local-")
        .is_some_and(|id| id.len() == 36 && id.bytes().all(|c| c.is_ascii_hexdigit() || c == b'-'));
    if !is_local_key
        || !native_entity(&entity_id)
        || !native_entity(&cache_entity_id)
        || ![64, 128, 256, 512, 800, 2000].contains(&tier)
    {
        return Err("invalid native cover identity or tier".into());
    }
    super::ensure_migration_write_allowed(app)?;
    let state = super::state(app)?;
    let (root, cpu, flight) = {
        let state = state.lock().await;
        let dir = super::cover_dir(&state.root, &server_key, "album", &cache_entity_id);
        (
            state.root.clone(),
            state.cpu_sem_for(false),
            super::inflight_dir_flight(&state.inflight_dirs, &dir),
        )
    };
    let _flight = flight.lock().await;
    let _cpu = cpu.acquire().await.map_err(|e| e.to_string())?;
    let store = Arc::clone(&runtime.store);
    let key_for_usage = server_key.clone();
    #[cfg(mobile)]
    let provider = {
        use tauri::Manager;
        app.state::<psysonic_core::local_media::LocalProvider>()
            .inner()
            .clone()
    };
    let result = tauri::async_runtime::spawn_blocking(move || {
        #[cfg(mobile)]
        let cover = local_source::provider_cover(&store, &provider, &server_key, &entity_id)?;
        #[cfg(not(mobile))]
        let cover = local_source::cover(&store, &server_key, &entity_id)?;
        let dir = prepare_cache_dir(&root, &server_key, &cache_entity_id)?;
        cache_one_tier(&dir, tier, cover.as_ref().map(|data| data.bytes.as_slice()))
    })
    .await
    .map_err(|e| e.to_string())?;
    super::invalidate_dir_usage_cache(&key_for_usage);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::ImageFormat;

    fn tiny_png(value: u8) -> Vec<u8> {
        let mut out = Cursor::new(Vec::new());
        image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(
            8,
            8,
            image::Rgb([value, 0, 0]),
        ))
        .write_to(&mut out, ImageFormat::Png)
        .unwrap();
        out.into_inner()
    }

    #[test]
    fn replaces_and_clears_only_derived_native_cover_tier() {
        let dir = super::super::test_support::fresh_tmpdir("native_local_cache_tier");
        let source = dir.join("source.png");
        let original = tiny_png(22);
        std::fs::write(&source, &original).unwrap();
        let cover_1 = cache_one_tier(&dir, 128, Some(&original)).unwrap();
        let cover_2 = cache_one_tier(&dir, 128, Some(&tiny_png(187))).unwrap();
        assert_eq!(cover_1.path, cover_2.path);
        assert_ne!(cover_1.path_version, cover_2.path_version);
        assert!(image::open(&cover_2.path).is_ok());
        assert!(!cache_one_tier(&dir, 128, None).unwrap().hit);
        assert!(!Path::new(&cover_2.path).exists());
        assert_eq!(std::fs::read(source).unwrap(), original);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
