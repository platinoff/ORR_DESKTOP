# Security Policy — ORR Desktop

## Reporting

- Preferred: GitHub **private vulnerability reporting** on
  [platinoff/ORR_DESKTOP](https://github.com/platinoff/ORR_DESKTOP/security)
  if enabled, otherwise open an issue **without** exploit details and ask
  for a private channel.
- Please include: affected version/commit, Windows build, and a minimal
  reproduction. Never attach a screen recording that contains personal data.
- Small open-source project, best-effort response, no SLA.

## What this app touches (honest status)

ORR Desktop is a local, single-user Windows tray recorder.

- **Screen + audio capture** is the whole point of the app: fullscreen or a
  selected region, optionally microphone and/or system loopback (WASAPI).
  Recordings are written as MP4 files to the output folder you choose
  (default: your Videos folder, `ORR_DESKTOP` subfolder). Treat recordings
  as sensitive — they can contain anything that was on screen.
- **No network code.** There is no HTTP client, listener, telemetry or
  update check in the tree; nothing is uploaded anywhere.
- **Settings** are plain JSON in the per-user config dir
  (`ORR_DESKTOP/config.json` via `dirs`), sanitized on load (FPS allow-list,
  non-empty output dir). No credentials are stored.
- **Legacy ffmpeg path** (`ORR_LEGACY=1`, and `probe` diagnostics) spawns
  the binary named by `ORR_FFMPEG` or found as `ffmpeg` on `%PATH%`, with
  argv built from presets — no shell. Whoever controls that env var / PATH
  controls what runs, as with any local tool; don't set `ORR_FFMPEG` to an
  untrusted binary. The default native pipeline spawns no child processes.
- **Open output folder** spawns `explorer` with the configured directory as
  a single argument (no shell).

## Audit summary — 2026-12-18 (Linux port branch)

- `cargo deny check advisories` (cargo-audit not installed on the audit
  host): **no known vulnerabilities, no yanked crates, no unsound
  advisories.** Three *unmaintained* transitive crates are flagged:
  `ttf-parser` (RUSTSEC-2026-0192, under `owned_ttf_parser 0.25.3` ←
  `ab_glyph 0.2.33` ← `sctk-adwaita` ← `winit`), `number_prefix`
  (RUSTSEC-2025-0119) and `proc-macro-error` (RUSTSEC-2024-0370), the
  latter two via the GTK/tray stack. `owned_ttf_parser` itself is at the
  un-yanked 0.25.3. No safe upgrade exists upstream yet; re-check when
  `winit`/`tray-icon` move. Note the flagged GTK stack is Windows-gated in
  `Cargo.toml` — it is in the lockfile, not in the Linux build.
  Update 2026-12-27 (T8, cargo-deny 0.22.3): `deny.toml` now pins
  `advisories.unmaintained = "all"` and `unsound = "all"` explicitly
  (0.22.0 narrowed the defaults to `workspace`). Per-graph
  `cargo deny --target <triple> check advisories` surfaces exactly one
  finding on both shipping graphs: `number_prefix` (RUSTSEC-2025-0119,
  via `indicatif` ← `muxide`); the other two 2026-12-18 findings are
  not in either shipping graph. No unsound advisories. Warn-only
  radar run: add `-W unmaintained`. The gate deny step remains
  licenses/bans only.
- Secret scan of the tracked tree: no credentials, keys or `.env` files;
  `.gitignore` covers `*.pem`/`*.key`.
- `unsafe`: 32 sites, concentrated in the Windows capture/selector FFI
  (`src/capture/wgcap.rs`, `src/capture/gdi.rs`, `src/selector.rs`, one in
  `src/native.rs`) — all behind `cfg(windows)`. This is the surface to
  review first; keep new `unsafe` wrapped with a `// SAFETY:` note.
- `unwrap`/`expect`: ~75 sites, mostly `expect` in the Windows capture
  path — a failure there aborts the recording instead of degrading.
  Recommended future band: convert capture-path `expect`s to `Result`
  propagation so a device loss stops the session cleanly.
- CI exists (fmt → clippy → test on Windows) but has no advisory job yet.
  Recommended: add `cargo deny check advisories` with the unmaintained
  list above as explicit, dated ignores.

## Supported versions

Only the latest commit on the default branch is supported. The
`linux-port` branch is pre-merge until the canonical Windows/MSYS2 gate
passes on the owner's machine; Linux builds are for pipeline development
and tests, not recording.

**T3 update — 2026-12-29:** `.config/nextest.toml` pins
`nextest-version = "0.9.150"`, the security floor for cargo-nextest
(RUSTSEC-2026-0412 / GHSA-vc25-qg58-w57c: 0.9.125..=0.9.149 allow
arbitrary code execution via a malicious portable recording under the
experimental record feature; fixed in 0.9.150). Older nextest refuses
to run in this repo (exit 92). The floor only moves up. sccache, if
used, must be 0.23.0+ (GHSA-cq5h-xgh7-v798 / GHSA-gr75-9mh4-3p26,
sccache-dist path traversal, fixed in 0.23.0; dist not enabled before
upgrade); sccache is not installed or configured by this repo.
