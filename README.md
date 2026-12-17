# Mango

A lightweight, local-first desktop music player written in Rust, with a frosted-glass ("glassmorphism") UI.

## Features (v1)

- **Local library** — point it at a folder and it scans recursively for audio files (`mp3`, `flac`, `wav`, `ogg`, `opus`, `m4a`, `aac`, `aiff`, `ape`, `wma`).
- **Playback** — play/pause, previous/next, seek, and volume.
- **Search** across title, artist, and album.
- **Settings** — music folder, volume, and dark/light theme (persisted under `%APPDATA%\Mango`).
- Matte/frosted glass UI: translucent panels, blurred ambient backdrop, pill controls, and an acid-lime accent.

## Stack

- **UI:** [egui](https://github.com/emilk/egui) / [eframe](https://github.com/emilk/egui/tree/main/crates/eframe) (glow backend)
- **Audio:** [rodio](https://github.com/RustAudio/rodio) + symphonia
- **Metadata:** [lofty](https://github.com/Serial-ATA/lofty-rs)
- **Settings:** serde + serde_json
- **File dialog:** [rfd](https://github.com/PolyMeilex/rfd)

## Build & run

Requires a stable Rust toolchain plus a C linker for the chosen target.

```sh
cargo run --release
```

## Notes

- Set your music folder under **Settings** (use **Browse…**), then it scans and populates the library.
- Audio files are read in place — nothing is copied, uploaded, or modified.
