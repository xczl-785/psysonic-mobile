//! Read-only original bytes. Provider locator never leaves the native layer.
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::sync::Arc;

pub struct AuthorizedReader {
    file: Option<File>,
    len: u64,
    release: Option<Box<dyn FnOnce() + Send + Sync>>,
}
impl AuthorizedReader {
    pub fn new(
        file: File,
        release: Option<Box<dyn FnOnce() + Send + Sync>>,
    ) -> Result<Self, String> {
        let mut reader = Self {
            file: Some(file),
            len: 0,
            release,
        };
        reader.len = reader
            .file
            .as_mut()
            .unwrap()
            .seek(SeekFrom::End(0))
            .map_err(|_| "Original is not seekable")?;
        reader
            .file
            .as_mut()
            .unwrap()
            .seek(SeekFrom::Start(0))
            .map_err(|_| "Original is not seekable")?;
        Ok(reader)
    }
    pub fn len(&self) -> u64 {
        self.len
    }
}
impl Read for AuthorizedReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.file.as_mut().unwrap().read(buf)
    }
}
impl Seek for AuthorizedReader {
    fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> {
        self.file.as_mut().unwrap().seek(pos)
    }
}
impl Drop for AuthorizedReader {
    fn drop(&mut self) {
        drop(self.file.take());
        if let Some(release) = self.release.take() {
            release();
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderEntry {
    pub locator: String,
    pub relative_path: String,
    pub directory: bool,
    pub size: u64,
    pub modified_ms: i64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderSnapshot {
    pub name: String,
    pub entries: Vec<ProviderEntry>,
}

type List = dyn Fn(&str) -> Result<ProviderSnapshot, String> + Send + Sync;
type Open = dyn Fn(&str, &str) -> Result<AuthorizedReader, String> + Send + Sync;
#[derive(Clone)]
pub struct LocalProvider {
    list: Arc<List>,
    open: Arc<Open>,
}
impl LocalProvider {
    pub fn new(
        list: impl Fn(&str) -> Result<ProviderSnapshot, String> + Send + Sync + 'static,
        open: impl Fn(&str, &str) -> Result<AuthorizedReader, String> + Send + Sync + 'static,
    ) -> Self {
        Self {
            list: Arc::new(list),
            open: Arc::new(open),
        }
    }
    pub fn list(&self, root: &str) -> Result<ProviderSnapshot, String> {
        (self.list)(root)
    }
    pub fn open(&self, root: &str, locator: &str) -> Result<AuthorizedReader, String> {
        (self.open)(root, locator)
    }
}
type Query = dyn Fn(&str, &str) -> Result<Option<(AuthorizedReader, String)>, String> + Send + Sync;
#[derive(Clone)]
pub struct LocalTrackMediaQuery(Arc<Query>);
impl LocalTrackMediaQuery {
    pub fn new(
        query: impl Fn(&str, &str) -> Result<Option<(AuthorizedReader, String)>, String>
            + Send
            + Sync
            + 'static,
    ) -> Self {
        Self(Arc::new(query))
    }
    pub fn open(
        &self,
        server: &str,
        track: &str,
    ) -> Result<Option<(AuthorizedReader, String)>, String> {
        (self.0)(server, track)
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::fd::FromRawFd;
    use std::sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    };
    #[test]
    fn non_seekable_releases_native_lease_on_error() {
        let mut pipe = [-1; 2];
        assert_eq!(unsafe { libc::pipe(pipe.as_mut_ptr()) }, 0);
        let read = unsafe { File::from_raw_fd(pipe[0]) };
        let _write = unsafe { File::from_raw_fd(pipe[1]) };
        let released = Arc::new(AtomicBool::new(false));
        let flag = released.clone();
        assert!(AuthorizedReader::new(
            read,
            Some(Box::new(move || flag.store(true, Ordering::SeqCst)))
        )
        .is_err());
        assert!(released.load(Ordering::SeqCst));
    }
}
