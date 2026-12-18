use std::path::{Path, PathBuf};
use std::time::Duration;

use lofty::picture::PictureType;
use lofty::prelude::*;
use lofty::probe::Probe;

const AUDIO_EXTS: &[&str] = &[
    "mp3", "flac", "wav", "ogg", "opus", "m4a", "aac", "aiff", "ape", "wma",
];

#[derive(Debug, Clone)]
pub struct Track {
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration: Duration,
    /// Raw bytes of the embedded front cover image, if any.
    pub cover: Option<Vec<u8>>,
}

impl Track {
    pub fn from_path(path: PathBuf) -> Option<Self> {
        let tagged = Probe::open(&path).ok()?.read().ok()?;

        let tag = tagged.primary_tag().or_else(|| tagged.first_tag());

        let title = tag
            .and_then(|t| t.title())
            .map(|s| s.into_owned())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| {
                path.file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Unknown")
                    .to_string()
            });

        let artist = tag
            .and_then(|t| t.artist())
            .map(|s| s.into_owned())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "Unknown Artist".to_string());

        let album = tag
            .and_then(|t| t.album())
            .map(|s| s.into_owned())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_default();

        let duration = tagged.properties().duration();

        // Prefer the front cover; fall back to any embedded picture.
        let cover = tag.and_then(|t| {
            let pics = t.pictures();
            pics.iter()
                .find(|p| matches!(p.pic_type(), PictureType::CoverFront))
                .or_else(|| pics.first())
                .map(|p| p.data().to_vec())
        });

        Some(Self {
            path,
            title,
            artist,
            album,
            duration,
            cover,
        })
    }

    pub fn matches(&self, query: &str) -> bool {
        self.title.to_lowercase().contains(query)
            || self.artist.to_lowercase().contains(query)
            || self.album.to_lowercase().contains(query)
    }
}

pub fn scan(folder: &Path) -> Vec<Track> {
    let mut tracks = Vec::new();
    walk(folder, &mut tracks);
    tracks.sort_by(|a, b| {
        a.artist
            .to_lowercase()
            .cmp(&b.artist.to_lowercase())
            .then(a.title.to_lowercase().cmp(&b.title.to_lowercase()))
    });
    tracks
}

fn walk(dir: &Path, out: &mut Vec<Track>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, out);
        } else if is_audio(&path) {
            if let Some(track) = Track::from_path(path) {
                out.push(track);
            }
        }
    }
}

fn is_audio(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    let ext = ext.to_lowercase();
    AUDIO_EXTS.contains(&ext.as_str())
}
