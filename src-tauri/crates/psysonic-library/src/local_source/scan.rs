use super::*;
use lofty::config::{ParseOptions, ParsingMode};
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::probe::Probe;
use lofty::tag::{Accessor, ItemKey};

pub(super) struct LocalTrack {
    pub id: String,
    pub root_id: String,
    pub path: String,
    pub relative_path: String,
    pub title: String,
    pub album: String,
    pub artist: String,
    pub album_artist: String,
    pub album_id: String,
    pub artist_id: String,
    pub album_artist_id: String,
    pub duration_ms: i64,
    pub track: Option<u32>,
    pub disc: Option<u32>,
    pub year: Option<u32>,
    pub genre: Option<String>,
    pub bit_rate: Option<u32>,
    pub suffix: String,
    pub size: i64,
    pub modified_ms: i64,
    pub revision: String,
}

pub(super) fn collect(
    folders: &[LocalFolder],
    known: &BTreeMap<PathBuf, usize>,
) -> Result<(Vec<LocalTrack>, Vec<(String, String)>, usize), String> {
    let mut tracks = Vec::new();
    let mut directories = Vec::new();
    let mut skipped = 0;
    for (root_index, root) in folders.iter().enumerate() {
        let root_path = Path::new(&root.path);
        let mut stack = vec![root_path.to_path_buf()];
        while let Some(directory) = stack.pop() {
            let entries =
                fs::read_dir(&directory).map_err(|e| format!("{}: {e}", directory.display()))?;
            for entry in entries {
                let entry = entry.map_err(|e| format!("{}: {e}", directory.display()))?;
                let path = entry.path();
                let kind = entry
                    .file_type()
                    .map_err(|e| format!("{}: {e}", path.display()))?;
                if kind.is_dir() {
                    if known.get(&path).is_none_or(|owner| *owner == root_index) {
                        if let Some(relative) =
                            path.strip_prefix(root_path).ok().and_then(Path::to_str)
                        {
                            directories.push((
                                root.id.clone(),
                                relative.replace(std::path::MAIN_SEPARATOR, "/"),
                            ));
                        }
                        stack.push(path);
                    }
                } else if kind.is_file() {
                    let suffix = path
                        .extension()
                        .and_then(|s| s.to_str())
                        .unwrap_or_default()
                        .to_ascii_lowercase();
                    if matches!(
                        suffix.as_str(),
                        "flac"
                            | "mp3"
                            | "m4a"
                            | "m4b"
                            | "aac"
                            | "alac"
                            | "wav"
                            | "ogg"
                            | "oga"
                            | "opus"
                            | "aif"
                            | "aiff"
                            | "aifc"
                    ) {
                        if let Some(track) = read_track(&path, root_path, root, suffix) {
                            tracks.push(track);
                        } else {
                            skipped += 1;
                        }
                    }
                }
            }
        }
    }
    tracks.sort_unstable_by(|a, b| a.id.cmp(&b.id));
    Ok((tracks, directories, skipped))
}

fn read_track(
    path: &Path,
    root_path: &Path,
    root: &LocalFolder,
    suffix: String,
) -> Option<LocalTrack> {
    if !authorized_file(path, root_path) {
        return None;
    }
    let meta = fs::metadata(path).ok()?;
    let properties = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    let relative_path = path
        .strip_prefix(root_path)
        .ok()?
        .to_str()?
        .replace(std::path::MAIN_SEPARATOR, "/");
    let original = path.to_str()?;
    let reader = fs::File::open(path).ok()?;
    parse_track(
        reader,
        root,
        original,
        &relative_path,
        suffix,
        meta.len(),
        properties.as_millis().try_into().ok()?,
        format!("{}:{}", meta.len(), properties.as_nanos()),
    )
}

pub(super) fn parse_track(
    reader: impl std::io::Read + std::io::Seek,
    root: &LocalFolder,
    original: &str,
    relative_path: &str,
    suffix: String,
    size: u64,
    modified_ms: i64,
    revision: String,
) -> Option<LocalTrack> {
    let path = Path::new(relative_path);
    let tagged = Probe::new(reader)
        .guess_file_type()
        .ok()?
        .options(
            ParseOptions::new()
                .parsing_mode(ParsingMode::Relaxed)
                .read_cover_art(false),
        )
        .read()
        .ok()?;
    let duration_ms = tagged.properties().duration().as_millis().try_into().ok()?;
    if duration_ms == 0 {
        return None;
    }
    let tag = tagged.primary_tag().or_else(|| tagged.first_tag());
    let fallback_title = path.file_stem()?.to_str()?;
    let parent = path.parent()?;
    let title = tag
        .and_then(|tag| tag.title())
        .filter(|value| !value.trim().is_empty())
        .map(|v| v.into_owned())
        .unwrap_or_else(|| fallback_title.to_owned());
    let artist = tag
        .and_then(|tag| tag.artist())
        .filter(|value| !value.trim().is_empty())
        .map(|v| v.into_owned())
        .unwrap_or_default();
    let album_artist = tag
        .and_then(|tag| tag.get_string(ItemKey::AlbumArtist))
        .filter(|value| !value.trim().is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| artist.clone());
    let album = tag
        .and_then(|tag| tag.album())
        .filter(|value| !value.trim().is_empty())
        .map(|v| v.into_owned())
        .unwrap_or_else(|| {
            parent
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(&root.name)
                .to_owned()
        });
    let album_group = if album_artist.is_empty() {
        parent.to_str()?
    } else {
        &album_artist
    };
    Some(LocalTrack {
        id: stable_id("track", &[original]),
        root_id: root.id.clone(),
        path: original.to_owned(),
        relative_path: relative_path.to_owned(),
        artist_id: stable_id("artist", &[&artist.to_lowercase()]),
        album_artist_id: stable_id("artist", &[&album_artist.to_lowercase()]),
        album_id: stable_id(
            "album",
            &[&root.id, &album_group.to_lowercase(), &album.to_lowercase()],
        ),
        title,
        album,
        artist,
        album_artist,
        duration_ms,
        track: tag.and_then(|tag| tag.track()),
        disc: tag.and_then(|tag| tag.disk()),
        year: tag
            .and_then(|tag| tag.date())
            .map(|date| u32::from(date.year)),
        genre: tag.and_then(|tag| tag.genre()).map(|v| v.into_owned()),
        bit_rate: tagged.properties().audio_bitrate(),
        suffix,
        size: size.try_into().ok()?,
        modified_ms,
        revision,
    })
}
