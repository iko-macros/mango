use std::fs::File;
use std::path::Path;
use std::time::Duration;

use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player};

struct Inner {
    _sink: MixerDeviceSink,
    player: Player,
}

/// Thin wrapper around rodio that keeps the audio device alive and exposes the
/// small control surface the UI needs.
pub struct Audio {
    inner: Option<Inner>,
    pub current: Option<String>,
    pub volume: f32,
}

impl Audio {
    pub fn new() -> Self {
        let inner = DeviceSinkBuilder::open_default_sink().ok().map(|sink| {
            let player = Player::connect_new(&sink.mixer());
            Inner {
                _sink: sink,
                player,
            }
        });

        Self {
            inner,
            current: None,
            volume: 0.8,
        }
    }

    pub fn play_file(&mut self, path: &Path) {
        let Some(inner) = &self.inner else {
            return;
        };

        let Ok(file) = File::open(path) else {
            return;
        };
        let Ok(source) = Decoder::try_from(file) else {
            return;
        };

        inner.player.stop();
        inner.player.append(source);
        inner.player.set_volume(self.volume);
        self.current = Some(path.to_string_lossy().into_owned());
    }

    pub fn toggle_pause(&self) {
        if let Some(inner) = &self.inner {
            if inner.player.is_paused() {
                inner.player.play();
            } else {
                inner.player.pause();
            }
        }
    }

    pub fn is_paused(&self) -> bool {
        self.inner
            .as_ref()
            .map_or(false, |inner| inner.player.is_paused())
    }

    pub fn position(&self) -> Duration {
        self.inner
            .as_ref()
            .map_or(Duration::ZERO, |inner| inner.player.get_pos())
    }

    pub fn seek(&self, pos: Duration) {
        if let Some(inner) = &self.inner {
            let _ = inner.player.try_seek(pos);
        }
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
        if let Some(inner) = &self.inner {
            inner.player.set_volume(self.volume);
        }
    }

    /// True when a track was playing and its queue has drained (track ended).
    pub fn finished(&self) -> bool {
        match &self.inner {
            Some(inner) => inner.player.empty() && self.current.is_some(),
            None => false,
        }
    }
}
