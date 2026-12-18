use std::f32::consts::TAU;
use std::fs::File;
use std::path::Path;
use std::time::Duration;

use rodio::source::Source;
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player};

struct Inner {
    _sink: MixerDeviceSink,
    player: Player,
    /// Separate player for UI click sounds, so they mix over the music.
    sfx: Player,
}

/// Thin wrapper around rodio that keeps the audio device alive and exposes the
/// small control surface the UI needs.
pub struct Audio {
    inner: Option<Inner>,
    pub current: Option<String>,
    pub volume: f32,
    pub sfx_volume: f32,
}

/// A tiny synthesized click: a short decaying sine blip with a quiet high
/// harmonic so the click doesn't sound like a pure beep.
struct Click {
    sample: u32,
    total: u32,
    freq: f32,
}

impl Click {
    fn new(sample_rate: u32, freq: f32, duration_ms: u32) -> Self {
        let total = (sample_rate as f32 * duration_ms as f32 / 1000.0) as u32;
        Self {
            sample: 0,
            total: total.max(1),
            freq,
        }
    }
}

impl Iterator for Click {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.sample >= self.total {
            return None;
        }
        let sr = 44100.0;
        let t = self.sample as f32 / sr;
        let progress = self.sample as f32 / self.total as f32;
        // quick attack (2ms), exponential decay
        let attack = (t / 0.002).min(1.0);
        let decay = (1.0 - progress).powf(2.4);
        let env = attack * decay;
        // main tone pitched slightly upward + subtle second harmonic
        let phase = TAU * self.freq * t;
        let s = phase.sin() * 0.8 + (phase * 2.0).sin() * 0.2;
        self.sample += 1;
        Some(s * env * 0.55)
    }
}

impl Source for Click {
    fn current_span_len(&self) -> Option<usize> {
        Some(self.total as usize)
    }
    fn channels(&self) -> rodio::ChannelCount {
        std::num::NonZero::new(1).unwrap()
    }
    fn sample_rate(&self) -> rodio::SampleRate {
        std::num::NonZero::new(44100).unwrap()
    }
    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_millis(80))
    }
}

impl Audio {
    pub fn new() -> Self {
        let inner = DeviceSinkBuilder::open_default_sink().ok().map(|sink| {
            let player = Player::connect_new(&sink.mixer());
            let sfx = Player::connect_new(&sink.mixer());
            Inner {
                _sink: sink,
                player,
                sfx,
            }
        });

        Self {
            inner,
            current: None,
            volume: 0.8,
            sfx_volume: 0.35,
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

    pub fn set_sfx_volume(&mut self, volume: f32) {
        self.sfx_volume = volume.clamp(0.0, 1.0);
    }

    /// Play a subtle UI click sound. `pitch` picks the tone:
    /// 1.0 = normal buttons/nav, 1.35 = primary/toggled action.
    pub fn click(&self, pitch: f32) {
        let Some(inner) = &self.inner else {
            return;
        };
        if self.sfx_volume <= 0.0 {
            return;
        }
        // stop any previous click so rapid clicking doesn't pile up
        inner.sfx.stop();
        inner.sfx.append(Click::new(44100, 720.0 * pitch, 60));
        inner.sfx.set_volume(self.sfx_volume);
    }

    /// True when a track was playing and its queue has drained (track ended).
    pub fn finished(&self) -> bool {
        match &self.inner {
            Some(inner) => inner.player.empty() && self.current.is_some(),
            None => false,
        }
    }
}
