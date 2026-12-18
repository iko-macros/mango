# Mango

A lightweight, local-first desktop audio player written in Rust, with a frosted-glass ("glassmorphism") UI.

## Install (Windows)

Pick whichever is easiest:

**Option 1 — one command (recommended).** Open PowerShell and run:

```powershell
irm https://raw.githubusercontent.com/iko-macros/mango/main/install.ps1 | iex
```

It downloads the latest release, installs Mango to `%LOCALAPPDATA%\Mango`, adds it to your user PATH, and creates a Start Menu shortcut. No admin rights needed. After that you can launch it by typing `mango` in any terminal or from the Start Menu.

**Option 2 — portable exe.** Download the latest `mango.exe` (or the zip) from the [Releases page](https://github.com/iko-macros/mango/releases) and run it directly. The executable is self-contained — no installer or runtime needed. Only Windows 10 (1809+) / 11 is required.

> Mango is not code-signed yet, so Windows SmartScreen may show a warning the first time: click **More info → Run anyway**, or choose **Properties → Unblock** on the file.

## Usage

1. Launch Mango.
2. Open **Settings**, click **Browse…** and pick the folder that holds your music. It scans subfolders for `mp3`, `flac`, `wav`, `ogg`, `opus`, `m4a`, `aac`, `aiff`, `ape`, and `wma`.
3. Go back to **Library**, double-click a track to play it.

### Features

- **Local library** — scans a folder recursively and reads tags/duration plus **embedded album art**.
- **Album grid view** — cover tiles grouped by album; click a tile to filter, or switch to the **List** view with sortable column headers.
- **Playback** — play/pause, previous/next, seek (with hover timestamp preview), and volume.
- **Animated now-playing bars** on the playing track, **cover art** in rows and the player bar.
- **Search** across title, artist, and album.
- **Settings** — music folder, volume, dark/light theme, accent color, and click sound; all persisted under `%APPDATA%\Mango`.
- Frosted-glass UI: translucent panels with inner highlights, saturated blurred backdrop, an **accent-colored glow**, pill controls, animated hover/press transitions, an animated empty-state illustration, scanning skeleton shimmer, and a subtle UI click sound.

## Build from source

Requires a stable Rust toolchain and a C linker (MSVC Build Tools, or MinGW-w64 GCC).

```sh
cargo run --release
```

To build a release and stage `dist\mango.exe` + `dist\mango-windows-x64.zip`:

```powershell
.\package.ps1
```

## Releases

Pushing a `v*` tag (for example `v0.1.0`) runs [`.github/workflows/release.yml`](.github/workflows/release.yml), which builds the Windows executable on GitHub's runners and publishes it to the GitHub **Releases** page.

```sh
git tag v0.1.0
git push origin v0.1.0
```

## Notes

- Audio files are read in place — nothing is copied, uploaded, or modified.
- Settings live in `%APPDATA%\Mango\settings.json`.
