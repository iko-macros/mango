use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Accent colors offered in the Appearance settings.
pub const ACCENTS: [(&str, &str); 6] = [
    ("Lime", "#c6f24a"),
    ("Mango", "#f9b234"),
    ("Cyan", "#59d8f5"),
    ("Rose", "#f472b6"),
    ("Violet", "#a78bfa"),
    ("Coral", "#ff7a5c"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    Dark,
    Light,
}

impl Default for Theme {
    fn default() -> Self {
        Theme::Dark
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub music_folder: Option<PathBuf>,
    pub volume: f32,
    pub theme: Theme,
    /// Accent color as `#rrggbb`.
    #[serde(default = "default_accent")]
    pub accent: String,
    /// Play a subtle click sound on UI interactions.
    #[serde(default = "default_true")]
    pub click_sounds: bool,
    /// Loudness of the click sound (0..=1).
    #[serde(default = "default_sfx_volume")]
    pub sfx_volume: f32,
}

fn default_accent() -> String {
    ACCENTS[0].1.to_string()
}

fn default_true() -> bool {
    true
}

fn default_sfx_volume() -> f32 {
    0.35
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            music_folder: None,
            volume: 0.8,
            theme: Theme::Dark,
            accent: default_accent(),
            click_sounds: true,
            sfx_volume: default_sfx_volume(),
        }
    }
}

impl Settings {
    fn file_path() -> Option<PathBuf> {
        let base = std::env::var_os("APPDATA")?;
        Some(PathBuf::from(base).join("Mango").join("settings.json"))
    }

    pub fn load() -> Self {
        if let Some(path) = Self::file_path() {
            if let Ok(text) = std::fs::read_to_string(&path) {
                if let Ok(settings) = serde_json::from_str(&text) {
                    return settings;
                }
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        if let Some(path) = Self::file_path() {
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Ok(text) = serde_json::to_string_pretty(self) {
                let _ = std::fs::write(path, text);
            }
        }
    }
}
