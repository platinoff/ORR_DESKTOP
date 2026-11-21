# ORR_DESKTOP — FUNCTION_MANAGEMENT (симбіоз)

**Companion:** `S:/rust/GSV/docs/gsv/GSV_FUNCTION_MANAGEMENT.md` · [`GSV_ECOSYSTEM_SYMBIOSIS.md`](../../GSV/docs/gsv/GSV_ECOSYSTEM_SYMBIOSIS.md) · [`GSV_AGI_PATH.md`](../../GSV/docs/gsv/GSV_AGI_PATH.md)  
**Шар:** plugin (private, capture) · **Repo:** `https://github.com/platinoff/ORR_DESKTOP` · **Branch:** `master`

## 1. Оголошені функції

| Функція | Модулі/шляхи | Статус | Примітка |
|---------|--------------|--------|----------|
| Tray screen recorder (WGC/GDI) | capture/runtime modules | active | Windows desktop capture product |
| OpenH264/MP4 encoding | encode/mux modules | active | Product-specific media pipeline |
| Desktop UI/tray controls | UI/tray modules | active | Private plugin; keep product scope local |

## 2. Звірка / gates

- Rust gates: `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` (as applicable), `cargo test`.
- Capture/codec behavior requires Windows runtime validation.

## 3. Дублі / межі (посилання на master §3)

- No GSV inference/mesh ownership overlap; ORR owns capture product runtime.
- Per-repo logging/ratio gates only where adopted.

## 4. Owner-рішення / наступні кроки

- Keep private repo boundaries/secrets policy intact.
- Update skeleton on capture/encoding pipeline changes.
