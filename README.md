<p align="center">
  <img src="docs/assets/hero.svg" alt="ORR Desktop — Windows tray screen recorder in Rust. Animated record dot inside capture-frame corners." width="100%">
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-yellow.svg" alt="MIT"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/rust-95%E2%80%93100%25-orange?logo=rust" alt="Rust 95–100%"></a>
  <a href="https://github.com/sponsors/platinoff"><img src="https://img.shields.io/badge/sponsor-GitHub-ea4aaa?logo=github-sponsors" alt="Sponsor"></a>
</p>

# ORR Desktop Recorder

Windows screen recorder that lives in the system tray. Pick fullscreen or
rubber-band a region, choose quality/CPU/FPS, hit record — output is MP4.

Built in **Rust** (`edition 2024`). The default record path is a **native
in-process pipeline**: Windows.Graphics.Capture (GDI fallback) → OpenH264 →
MP4 — zero external processes. A legacy `ffmpeg.exe` child-process path is
still available behind `ORR_LEGACY=1`.

ORR Desktop is a sibling product of the
[GSV hub](https://github.com/platinoff/GSV) (Galaxy StarWalker Vision) and
follows the same Rust-first canon: 95–100% Rust, one band = one commit,
fmt → clippy → test gate.

## Features

- Tray icon menu: record fullscreen / select region, quality presets,
  CPU usage, FPS, output folder.
- Rubber-band region selector overlay (Win32 layered window).
- Pause / resume with tray state change.
- Audio: microphone and/or system loopback (WASAPI) mixed into the MP4.
- Graceful stop (flushes the encoder, valid MP4 every time).
- Persisted settings (`%APPDATA%\ORR_DESKTOP\config.json` via `dirs`).
- Scriptable CLI for automation (`probe`, `cli-rec`, `cli-area`).

## Platforms — honestly

| | Windows 10/11 x64 | Linux |
|---|---|---|
| Tray app, region selector | ✅ | ❌ cfg-gated out |
| Recording (`cli-rec`, `cli-area`) | ✅ native WGC/GDI pipeline | ❌ — bails with a clear message |
| `--help` / `--version` / `probe` | ✅ | ✅ (`--help` advertises only what runs) |
| Pure pipeline modules + tests | ✅ | ✅ build & test green |

The tray/capture/audio stack (`tray-icon`, `muda`, `cpal`, `winit`, `rfd`,
`windows`) is behind `cfg(windows)` in `Cargo.toml`, so the pure pipeline
(encode/mux/settings) compiles and tests on Linux. That is a build/test
port, **not** a Linux recorder — there is no Linux capture backend.

## Quickstart

<p align="center">
  <img src="docs/assets/quickstart.svg" alt="ORR Desktop quickstart: cargo build --release, run target\release\orr_desktop.exe, or orr_desktop cli-rec 10 out.mp4" width="100%">
</p>

Requirements: Windows 10/11 x64 to record (Windows.Graphics.Capture; older
builds fall back to GDI); Rust `stable-x86_64-pc-windows-gnu` to build
(`rust-toolchain.toml` pins it). No external dependencies for the default
native path. Legacy ffmpeg path only: `ffmpeg` in `%PATH%` or `ORR_FFMPEG`
pointing at `ffmpeg.exe` (e.g. `winget install Gyan.FFmpeg`).

```powershell
cargo build --release
# binary: target\release\orr_desktop.exe
target\release\orr_desktop.exe          # tray app
target\release\orr_desktop.exe cli-rec 10 out.mp4
```

Portable zip (bundles MinGW runtime DLLs):

```bash
bash scripts/build_release.sh   # dist/orr_desktop_portable.zip
```

Tests / gate (Windows canon; the same commands run on Linux for the pure
pipeline):

```bash
cargo fmt -- --check
cargo clippy --all-targets
cargo test
```

If linking fails with dlltool errors, replace rustup's self-contained
binutils with w64devkit's (`dlltool.exe`, `x86_64-w64-mingw32-dlltool.exe`,
`as.exe`) copied into `%USERPROFILE%\.cargo\bin`.

## Usage

Run without arguments for the tray app (Windows). CLI subcommands:

| Command | Effect | Platforms |
|---------|--------|-----------|
| `probe` | List detected legacy ffmpeg encoders + the auto pick | Windows, Linux |
| `cli-rec [seconds] [out.mp4]` | Record fullscreen | Windows |
| `cli-area X Y W H [seconds] [out.mp4]` | Record a region crop | Windows |
| `--version` / `--help` | Meta | Windows, Linux |

Environment: `ORR_LEGACY=1` forces the ffmpeg child-process path;
`ORR_FFMPEG` locates the legacy binary; `ORR_PRINT_CMD=1` prints the
generated ffmpeg argv instead of recording.

## Architecture

| Module | Role |
|---|---|
| `src/main.rs` | Tray + winit loop, CLI dispatch, honest per-platform `--help` |
| `src/native.rs` | Native session orchestration (capture → encode → mux) |
| `src/capture/` | `wgcap.rs` Windows.Graphics.Capture + D3D11 readback; `gdi.rs` BitBlt fallback |
| `src/encode/sw.rs` | OpenH264 software encode, in-house BGRA→I420 |
| `src/mux/mp4.rs` | muxide MP4 muxer (fast-start, monotonic PTS) |
| `src/pipeline.rs` | Pure-Rust seam: `FrameSource`/`VideoEncoder`/`Muxer` traits |
| `src/recorder.rs` | Legacy ffmpeg detect/probe/command building |
| `src/selector.rs` | Win32 layered-window region selector |
| `src/settings.rs` | Persisted settings (serde JSON, sanitized on load) |
| `src/audio.rs` | WASAPI mic/loopback capture (Windows) |

Docs: [concept](docs/CONCEPT.md) · [roadmap](docs/ROADMAP.md) ·
[native pipeline architecture](docs/ARCHITECTURE_PURE_RUST.md) ·
[handoff](docs/HANDOFF_NEW_SESSION.md).

## Status

Pre-1.0 (`0.1.0`). The native pipeline shipped: capture, software encode,
mux, pause/resume, audio, portable release packaging. Known perf gap
(software encode frame rate at 1080p) and hardware encoders are tracked in
the [roadmap](docs/ROADMAP.md).

**Linux port (`linux-port` branch):** cfg-gated tray/capture stack, honest
`--help`, pure-pipeline tests green on Linux. The canonical Windows/MSYS2
gate on the owner's machine is still ahead before this branch merges; CI
(`.github/workflows/ci.yml`) runs fmt → clippy → test on
`windows-latest` + GNU toolchain.

## Security

A screen recorder sees everything on your screen — read
[SECURITY.md](SECURITY.md) for what ORR Desktop does and does not do with
that data (short version: local MP4 files only, no network code), the
latest audit summary, and how to report issues.

## ❤️ Support / Donate

ORR Desktop is MIT and maintained in the open. If the tool saves you a
session, here is how to keep it independent — pick whatever fits.

<p align="center">
  <a href="https://github.com/platinoff/ORR_DESKTOP/stargazers"><img src="https://img.shields.io/badge/⭐_Star_the_repo-black?style=for-the-badge" alt="Star"></a>
  <a href="https://github.com/sponsors/platinoff"><img src="https://img.shields.io/badge/GitHub_Sponsors-ea4aaa?style=for-the-badge&logo=github-sponsors&logoColor=white" alt="GitHub Sponsors"></a>
</p>

| | |
|---|---|
| ⭐ **Star** | Free, and it actually helps people find the repo |
| 🐙 **[GitHub Sponsors](https://github.com/sponsors/platinoff)** | One-off or monthly · [github.com/sponsors/platinoff](https://github.com/sponsors/platinoff) |
| 💰 **Solana (SOL)** | `GcdgNtdE8NEk3z9sQ5jXv2tqguZjSYqPqNAtjsjPNJx8` |
| 🐛 **Issues** | Bugs and ideas: [github.com/platinoff/ORR_DESKTOP/issues](https://github.com/platinoff/ORR_DESKTOP/issues) |

---

License: [MIT](LICENSE).
