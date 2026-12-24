# DexTube Music (`dtm-rs`)

A fast, native **YouTube Music** desktop client built in **Rust** with `egui` and `eframe`.

DexTube Music uses a clean YouTube Music-inspired dark layout, the classic red YouTube Music icon as its default, and has the built-in auto-updater completely removed so you stay in full control of your builds.

## Highlights

- **YouTube Music layout**: pure black (`#030303`) canvas, docked `#212121` bottom player bar with full-width `#ff0000` top progress bar and hover knob, left-aligned playback controls (`song_middle` layout), collapsible sidebar with labelled icon rail, **+ New playlist** pill button, and rounded search bar.
- **Native performance**: lightweight Rust binary with hardware-accelerated UI (`glow` / optional `wgpu`), audio playback via `rodio`, and local SQLite listening history.
- **Default YouTube Music icon**: red circle with white ring and play triangle across window, taskbar, tray, and installer builds.
- **No auto-updater**: all background update checks, release-notes dialogs, and update prompts are removed.
- **Rich playback features**:
  - Synced karaoke lyrics & optional music video playback
  - Equalizer, speed/pitch controls, reverb, and audio caching
  - Playlists, Library, Explore, Moods & Genres, Charts, and Radio
  - Downloads (M4A, Opus, MP3)
  - Discord Rich Presence, Last.fm & ListenBrainz scrobbling
  - System media controls, global hotkeys, tray icon, and mini player
  - AirPlay & Chromecast casting
  - 20+ built-in interface languages (`locales/`)

## Built-in Themes

- **YouTube Music** (`youtube-music`) — default theme matching music.youtube.com
- **YouTube Music Dark** (`classic`) — accent-gradient variant

## Building from Source

### Prerequisites

- Rust (stable toolchain, edition 2024)
- **Windows**: Visual Studio Build Tools (MSVC C++ workload)
- **Linux**:
  ```bash
  sudo apt-get install -y libasound2-dev libgtk-3-dev libwebkit2gtk-4.1-dev libxdo-dev libdbus-1-dev
  ```
- **macOS**: Xcode Command Line Tools

### Build & Run

```bash
# Run in debug mode
cargo run --locked

# Build optimized release binary
cargo build --locked --release

# Run checks & tests
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

> **Optional Last.fm keys**: Set `YTM_LASTFM_API_KEY` and `YTM_LASTFM_API_SECRET` at build time to enable Last.fm scrobbling. Without them, the app builds and runs cleanly with Last.fm disabled.

## Building on GitHub Actions

This repository includes ready-to-use workflows in `.github/workflows/`:

- **`tests.yml`** — runs `cargo test --locked` and `cargo clippy --locked --all-targets -- -D warnings` on Windows, Linux, and macOS on pushes to `main` (or manual dispatch).
- **`release.yml`** — builds packaged release artifacts for Windows, Linux, and macOS.

## Keyboard Shortcuts

| Action | Shortcut |
| :--- | :--- |
| Play / Pause | `Space` |
| Next / Previous | `Ctrl` + `→` / `←` or `Shift` + `N` / `P` |
| Seek | `←` / `→` |
| Volume | `Ctrl` + `↑` / `↓` |
| Search | `Ctrl` + `F` |
| Command palette | `Ctrl` + `K` |
| Now Playing | `N` |
| Lyrics | `L` |
| Queue | `Q` |
| Mini player | `Ctrl` + `M` |
| Fullscreen | `F` / `F11` |
| Quit | `Ctrl` + `Q` |

## License

Licensed under the [GPL-3.0-only](LICENSE) license.
