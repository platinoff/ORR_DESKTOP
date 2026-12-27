# ORR Desktop Recorder — HANDOFF

## Банда T8 2026-12-27 — cargo-deny 0.22.3 scope pin (Muse Linux)

Власник сказав «Ок продовжуй»; T8 (захист перед покращенням) для
ORR_DESKTOP — найменший ризик/швидкий gate серед решти проєктів.
Гілка `band/t8-cargo-deny` від свіжого remote `master` `1bc82a8`;
доставка snapshot-комітом у ту саму гілку, за зеленого gate той самий
snapshot у `master`. Один коміт, файли: `deny.toml`,
`src/bin/orr_desktop_xtask.rs`, `SECURITY.md`, цей handoff.

- **Суть:** cargo-deny 0.22.0 звузив дефолт `advisories.unmaintained`
  з `all` до `workspace` і додав `unsound` з дефолтом `workspace`.
  У `deny.toml` тепер явно `unmaintained = "all"` + `unsound = "all"`
  з обґрунтуванням і піном інструмента 0.22.3
  (`cargo install cargo-deny --version 0.22.3 --locked`), як у GSV
  (main `a4022cc`). Політику не послаблено, ignore не додано.
- **Виміряно до/після (cargo-deny 0.22.3, обидва графи):** до — порожній
  `[advisories]` мовчки `advisories ok`, 0 warning; після —
  `cargo deny --target <triple> check advisories` чесно показує
  `error[unmaintained] number_prefix` (RUSTSEC-2025-0119, via
  `indicatif` ← `muxide`, обидва графи; відомий з аудиту 2026-12-18,
  safe upgrade нема) і виходить 1; warn-only радар:
  `cargo deny --target <triple> check -W unmaintained advisories` →
  warning + `advisories ok`, exit 0. Scope-ключі рівня не беруть,
  тому `-W` — частина команди радара, не обхід. Unsound знахідок нема.
- **Gate:** deny-крок як і раніше тільки `licenses bans` по графах
  (windows-gnu + linux-gnu), блокуюча поведінка gate не змінилась;
  xtask тепер друкує версію cargo-deny і попереджає, якщо вона не
  пін 0.22.3 (не фейлить). Контрактний тест
  `deny_toml_pins_advisory_scope_all` у xtask пінить обидва scope
  і запис піна в `deny.toml`.
- **Гейт Linux 2026-12-27** (`RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu`,
  `cargo xtask gate`): **PASS 1.7 с warm** (перший прогін 37.3 с,
  clippy 33.3 с) — fmt PASS, clippy PASS,
  тести **16 passed / 0 failed / 2 ignored** (15 + 1 новий контракт),
  deny PASS обидва графи (`bans ok, licenses ok`, cargo-deny 0.22.3
  pinned). loc-audit/ratio у проєкті нема — не вигадували.
  Windows/MSYS2 не перевірялось: зміни — конфіг + std-only xtask,
  приймальний MSYS2-гейт `cargo xtask gate` на боксі власника
  (`unset RUSTUP_TOOLCHAIN`, `cd /s/rust/ORR_DESKTOP`) вирішальний.
- **Лишилось тікетами:** T8 для решти 8 доступних проєктів (poolAI,
  LinFS, telenetis, llama-rs, rebook, rusty-engine, adoreble_wifi,
  gsv-fruttyfly; GSV і ORR_DESKTOP закрито); `number_prefix` вийде
  тільки з апгрейдом muxide/indicatif upstream; owner-рішення без
  змін: MPL-2.0 exception `option-ext` у `deny.toml`. RS27-5 не
  чіпався, owner-gate проєкти не чіпались, workflow не чіпались.

## Приймання `linux-port` 2026-12-20 (SubQ Windows, MSYS2): MERGED
- `linux-port` (snapshot `9c09cae`: Muse 2026-12-18..20 — xtask gate, deny.toml, cursor rules, README/SECURITY/SVG, OpenCode V2) → `master` merge `2e3c9c0` (`--no-ff`). `linux-port` видалено локально й на remote.
- Windows-гейт `cargo xtask gate`: **PASS 144.6s** — fmt PASS 4.1s · clippy PASS 96.7s · test PASS 20.4s (**34 passed / 0 failed / 2 ignored** perf probes; реальні WGC/GDI/OpenH264/muxide тести на Windows) · deny PASS обидва графи 10.0s+10.2s (windows-gnu + linux-gnu: `bans ok, licenses ok`).
- Owner-рішення без змін (MPL exception, ліцензія, тощо). RS27-5 не чіпався.

## Банда 2026-12-20 — OpenCode конфіг V1→V2 (Muse Linux)

Власник сказав продовжувати. Кореневий `opencode.json` переведено з
V1-форми на native V2 за зразком LinFS/telenetis/llama-rs — тільки
формат, значення й Windows-шляхи дослівно без змін: `skills.paths` →
`skills` масивом `["S:/rust/GSV/.agents/skills"]`, плоский
`mcp.gsv_mcp_openbot` → `mcp.servers.gsv_mcp_openbot`
(`type: local`, `command` `S:/rust/GSV/target/live/gsv-mcp.exe
--repo-root S:/rust/GSV`, `cwd` `S:/rust/GSV`); `$schema` та
`instructions` (`S:/rust/GSV/AGENTS.md`, `AGENTS.md`,
`docs/NEXT_SESSION_PROMPT.md`) ті самі. Локальних OpenCode-плагінів у
дереві нема (`.opencode/` відсутній), портувати нічого. JSON валідний
(`python3 -m json.tool`). Код не чіпався, тільки конфіг + цей handoff.
Гейт Linux 2026-12-20 (`RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu`,
`cargo xtask gate`): PASS — fmt 0.1s, clippy 0.2s, тести 15 passed /
0 failed / 2 ignored, deny обидва графи (`bans ok, licenses ok`),
total 2.0s warm (перший прогін 5.6s). Гілка `linux-port`, remote head
до банди `668ca02`; ця банда їде snapshot-комітом у ту саму гілку.
Приймання SubQ — як нижче: MSYS2-гейт `cargo xtask gate` вирішальний,
плюс перезапустити OpenCode (конфіг читається на старт) і перевірити,
що skills і `mcp.servers.gsv_mcp_openbot` піднялись. Відкрите рішення
власника без змін: MPL-2.0 exception option-ext у `deny.toml`;
RS27-5 не чіпався.

## Банда 2026-12-19 — власні Cursor rules (Muse Linux)

Власник явно сказав «Так, продовжуй в ORR_DESKTOP» — остання банда
автоматизації екосистеми. Додано власні правила, не копію GSV-кіта:
`.cursor/rules/orr-session.mdc` (alwaysApply: MSYS2, одна банда —
один коміт, `cargo xtask gate`, handoff) і
`.cursor/rules/orr-recorder.mdc` (native pipeline дефолт, ffmpeg
тільки діагностика `probe`, cfg(windows) стек дослівно, perf/MP4
контракти). Твердження правил звірено з кодом цього дерева.
Тепер власні Cursor rules у **10 з 10** доступних проєктів екосистеми.
Гілка `linux-port` уже на remote (snapshot `2b1e838`); ця банда їде
наступним snapshot-комітом у ту саму гілку. Приймання SubQ — як нижче,
MSYS2-гейт вирішальний. Відкрите рішення власника без змін: MPL-2.0
exception option-ext у `deny.toml`.

## 🔴 ПРИЙМАННЯ 2026-12-18 — Muse (Linux) → SubQ (Windows S:/rust)

Власник скаже: **«продовжуй згідно планів»** — це і є інструкція прийняти цю гілку.
Автор роботи нижче: **Muse у Linux** (2026-12-18), Windows-збірка НЕ перевірялась — її перевіряє **SubQ під Windows**.

- **Гілка:** `linux-port` поверх `master`; пуш у GitHub заблокований, доки власник не вибере репозиторії для GitHub App (403 Resource not accessible by integration). Коли гілка з'явиться на remote — `git fetch origin && git checkout linux-port`.
- **Коміти Muse (від бази до HEAD, без цього handoff-коміту):**
  - `2734aca` cfg-gate tray/capture stack, pure pipeline тести на Linux
  - `3a30797` --help на Linux рекламує тільки те, що працює
  - `dcf7ff3` deps unyank owned_ttf_parser
  - `61ed044` README/SVG/SECURITY
- **Що зроблено:** Linux збірка замість exit 101 на GTK; Windows-код дослівний, diff тільки додавання; help чесний по платформах.
- **Гейт на Linux (Muse):** 15/0 тестів (2 ignored), clippy 0, ratio ~99.3%.
- **Ризики саме Windows-збірки:** tray/capture стек компілюється тільки на Windows — MSYS2 гейт вирішальний; ризик мінімальний (additions-only).
- **Наступні банди за планом:** за планом проєкту; deny.toml/LICENSE дрібниці з SECURITY.md.

**Кроки приймання SubQ (MSYS2 bash, канон):**
```bash
export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"
unset RUSTUP_TOOLCHAIN  # rust-toolchain.toml пінить stable-x86_64-pc-windows-gnu; ${USER} в MSYS порожній
cd /s/rust/ORR_DESKTOP
git fetch origin && git checkout linux-port && git status -sb
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
# ratio: канонічний loc-audit проєкту/GSV --stretch-96, де він є
git checkout master && git merge --no-ff linux-port
git push origin master && git branch -d linux-port && git push origin --delete linux-port
```

**Критерії готовності приймання:** MSYS2-гейт зелений на Windows, merge у базову гілку, гілку `linux-port` видалено локально й на remote, цей handoff оновлено одним рядком про merge (дата, merge-коміт). Якщо гейт червоний — не мерджити, зафіксувати першу помилку тут і окремою бандою фіксити; Windows-гілки коду не переписувати заради Linux.
**Не чіпати без власника:** RS27-5 рішення, owner-gate проєкти, секрети/`.env*`/`data/*`, `git add -A` заборонено.

---

Windows system-tray screen recorder in Rust. **Default record path is now the
native in-process pipeline** (WGC/GDI → OpenH264 → muxide MP4, zero external
processes). The legacy ffmpeg child-process path remains behind
`ORR_LEGACY=1` (ffmpeg located via `ORR_FFMPEG`, then `%PATH%`).

## State (last session)

- **P6 SW perf band** (measured on dev host, 1080p, release):
  - BGRA→I420 rewritten: bounds-check-free loops + horizontal row bands on
    `std::thread::scope` (no deps). 4.86 → **1.52 ms/frame (3.2×)**;
    bit-exactness vs serial path is test-enforced.
  - **Slice multithreading unlocked**: openh264-0.9.x pins SM_SINGLE_SLICE,
    but `max_slice_len(64 KiB)` switches to SM_SIZELIMITED_SLICE whose
    THREAD_FULLY_FIRE_MODE really threads (verified in bundled source,
    encoder_ext.cpp:3751). Enabled with 2–4 threads at ≥1280×720 only.
  - Encoder stage alone: static content ~14–15 ms/frame (threading barely
    helps), worst-case full-motion gradient **55 → 25 ms/frame (2.2×)**.
  - End-to-end `cli-rec 8` static desktop: 19.5 → **22.3 fps**; the win is
    mostly that scrolling/video content no longer collapses under 20 fps.
  - Corrected diagnosis: the converter was never the main wall — OpenH264
    single-slice encode is. Hardware encoders remain the primary fix.
  - Committed probes (`--ignored --nocapture`): `perf_1080p_conversion_throughput`,
    `perf_encode_1080p_stage`.
- Publication band (Phase 1) shipped: MIT `LICENSE` + Cargo.toml metadata
  (`license`, `repository`, `description`); CI workflow
  `.github/workflows/ci.yml` (fmt --check → clippy --all-targets → cargo test
  on `stable-x86_64-pc-windows-gnu` at windows-latest, MSYS2 MinGW on PATH);
  README rewritten for the native-default reality; ARCHITECTURE status banner;
  empty root `ORR_DESKTOP.md` removed. First CI runs: run 1 failed (minimal
  profile lacks rustfmt/clippy components), run 2 green after adding them.
- Clippy zero-warnings: fixed 4× `unsafe_op_in_unsafe_fn` (`selector.rs`
  virtual_bounds), `ok_or_else` → `ok_or`, unused imports/vars; intentional
  API surface (audio device listing, menu ids, legacy `Quality::cq`) marked
  `#[allow(dead_code)]`.
- **Fixed release profile bug:** `[profile-release]` table (ignored by cargo)
  → `[profile.release]`; LTO+strip now actually apply to release builds.
- Native pipeline live end-to-end (P4): `native::run_blocking/spawn_session`
  wires `capture::wgcap::native_source` → `encode::sw::SwH264Encoder` →
  `mux::mp4::Mp4Muxer`. Tray + both CLI commands use it by default.
- Acceptance green: 32/32 tests — ftyp-first / moov-before-mdat / duration ==
  frames/fps ±1 box-walk test, duplicate-PTS bump, Annex-B keyframe-first,
  BT.601 fixed-point I420 vectors, and an ffmpeg.exe process-count-stability
  e2e (no child spawned or leaked). fmt --check clean; clippy 0 warnings.
- Known perf gap (documented, P6 follow-up): SW encode sustains ~18–20 fps at
  1080p release on the dev host — single-slice OpenH264 (SM_SINGLE_SLICE
  blocks its internal threading) + scalar BGRA→I420. Candidates: slice-based
  multithreading via `max_slice_len`, converter SIMD. Legacy path unaffected.
- Pure-Rust rewrite state: P1 seam, P2 GDI source, P3 WGC source
  (`capture/wgcap.rs`, free-threaded pool + D3D11 staging readback, DEVMODE
  physical-crop mapping, cursor toggle, WGC→GDI fallback), P4 SW encode +
  MP4 mux + native default. HW encoders = P6.

## Layout

| File | Role |
|------|------|
| `src/main.rs` | tray + winit loop; `RunningSession::{Legacy,Native}`; native default with `ORR_LEGACY=1` escape hatch |
| `src/native.rs` | native session orchestration: rect even-ing, desktop bounds, stop-flag source wrapper, `run_blocking`/`spawn_session` |
| `src/recorder.rs` | legacy ffmpeg detect/probe/build_command/start/graceful stop; `Quality` presets (cq + bitrate_mbps) |
| `src/pipeline.rs` | pure-Rust seam: `FrameSource`/`VideoEncoder`/`Muxer` traits + `run()` pump |
| `src/capture/gdi.rs` | BitBlt frame source (P2) |
| `src/capture/wgcap.rs` | Windows.Graphics.Capture source (P3) + WGC→GDI `native_source()` picker |
| `src/encode/sw.rs` | OpenH264 encoder stage (P4): in-house BGRA→I420, bitrate RC from Quality preset, screen-content usage |
| `src/mux/mp4.rs` | muxide MP4 muxer stage (P4): fast-start, strictly-increasing PTS guard |
| `src/selector.rs` | Win32 `WS_EX_LAYERED` rubber-band overlay |
| `src/settings.rs` | persisted settings |

## CLI

```
orr_desktop.exe                     # GUI (tray)
  probe                             # legacy ffmpeg encoder report
  cli-rec [seconds] [out.mp4]       # fullscreen (native by default)
  cli-area X Y W H [seconds] [out]  # region crop (area rounded to even)
  --version / --help
```

Env: `ORR_LEGACY=1` → ffmpeg child-process path; `ORR_FFMPEG` → legacy binary;
`ORR_PRINT_CMD=1` prints the generated legacy argv instead of running.

## Build

Rust GNU toolchain (`stable-x86_64-pc-windows-gnu`). Broken rustup self-contained
dlltool was replaced by w64devkit v2.9.1 binutils copied to
`C:\Users\plati\.cargo\bin` (`dlltool.exe`, `x86_64-w64-mingw32-dlltool.exe`,
`as.exe`) — keep those if linking breaks.

ffmpeg for testing currently lives under `%TEMP%\opencode\ff\...` (volatile).
If missing: `winget install Gyan.FFmpeg` or set `ORR_FFMPEG` to any ffmpeg.exe.

## Encoders

Runtime probe order after sort: NVENC(0), QSV(1), AMF(2), x264(3). Hardware
encoders are validated with a real test encode (`color` lavfi source → null
muxer) before use. This machine (AMD iGPU only) auto-picks **AMF**.

- **Linux cfg-gate band (2026-12-18)**: tray/capture/audio stack
  (muda/tray-icon/cpal/windows/windows-sys/winit/rfd deps +
  `audio/capture/native/selector` modules + tray/CLI-recording items in
  `main.rs`) is `cfg(windows)`; Windows code unchanged verbatim. Pure
  modules (pipeline/encode/mux/recorder/settings) now compile and test
  on Linux: fmt 0, clippy 0 warnings, 14 passed / 2 ignored (perf probes).
  Non-Windows binary keeps `--help/--version/probe`; recording bails
  honestly. Before: clippy died in `gdk-sys` (no GTK on the Linux box).

## Known gaps (NEXT candidates)

See `docs/NEXT_SESSION_PROMPT.md`.

- **Gate automation (2026-12-18, linux-port)**: `cargo xtask gate` (alias in
  `.cargo/config.toml` → `run --bin orr_desktop_xtask --`, std-only
  `src/bin/orr_desktop_xtask.rs`). Steps: `fmt --all -- --check` →
  `clippy --all-targets` → `test` → deny per graph
  (`cargo deny --target <triple> check licenses bans` for each `[graph]`
  target in `deny.toml`; honest SKIP when cargo-deny is not installed).
  Per-step timing, PASS/FAIL summary, non-zero exit on any failure. No
  loc-audit in this project — not invented. SubQ on Windows (MSYS2 bash):
  `unset RUSTUP_TOOLCHAIN`, `cd /s/rust/ORR_DESKTOP`, `cargo xtask gate`.
  Linux verification 2026-12-18: gate PASS (15 passed / 2 ignored, deny
  both graphs green).
