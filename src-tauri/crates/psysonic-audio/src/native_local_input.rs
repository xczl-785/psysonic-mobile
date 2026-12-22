use psysonic_core::local_media::{AuthorizedReader, LocalTrackMediaQuery};
use std::io::{Read, Seek, SeekFrom};
use symphonia::core::io::MediaSource;
use tauri::{AppHandle, Manager};

pub(crate) const PREFIX: &str = "psysonic-library-local://";
const MISSING: &str = "Local audio file is missing or no longer in the library.";

fn split_locator(url: &str) -> Option<(&str, &str)> {
    let (server, track) = url.strip_prefix(PREFIX)?.split_once('/')?;
    if !server.starts_with("local-")
        || !track.starts_with("local-track-")
        || !server
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-')
        || !track
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-')
    {
        return None;
    }
    Some((server, track))
}

/// Resolves only this source scheme. Other URLs (including downloaded files)
/// retain their pre-existing provenance.
pub(crate) fn resolve_native_local_input(
    app: &AppHandle,
    url: String,
    provenance: Option<bool>,
) -> Result<(String, Option<bool>), String> {
    if !url.starts_with(PREFIX) {
        return Ok((url, provenance));
    }
    let _ = open_native(app, &url)?;
    Ok((url, Some(true)))
}

pub(crate) struct NativeMedia(pub(crate) AuthorizedReader);
impl Read for NativeMedia {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(buf)
    }
}
impl Seek for NativeMedia {
    fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> {
        self.0.seek(pos)
    }
}
impl MediaSource for NativeMedia {
    fn is_seekable(&self) -> bool {
        true
    }
    fn byte_len(&self) -> Option<u64> {
        Some(self.0.len())
    }
}

pub(crate) fn open_native(
    app: &AppHandle,
    url: &str,
) -> Result<(AuthorizedReader, String), String> {
    let (server, track) = split_locator(url).ok_or_else(|| MISSING.to_string())?;
    let query = app
        .try_state::<LocalTrackMediaQuery>()
        .ok_or_else(|| MISSING.to_string())?;
    query
        .open(server, track)?
        .ok_or_else(|| MISSING.to_string())
}
pub(crate) fn is_native(url: &str) -> bool {
    url.starts_with(PREFIX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_locator_carries_keys_not_paths() {
        assert_eq!(
            split_locator("psysonic-library-local://local-123/local-track-abc"),
            Some(("local-123", "local-track-abc"))
        );
        assert!(
            split_locator("psysonic-library-local://local-123/local-track-abc/secret").is_none()
        );
        assert!(split_locator("psysonic-local:///some/cached/file").is_none());
    }
}
