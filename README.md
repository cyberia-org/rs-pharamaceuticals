# RS Pharmaceuticals — Rust + WASM Landing Page

Landing page and interactive pharmacy checklist for **RS PHARMACEUTICALS** (`Mohunbagan Ave, B-Zone, Durgapur, West Bengal 713206`), built with **Rust + WebAssembly (`wasm-bindgen` / `wasm-pack`)** and published via GitHub Pages.

- **Live Site:** https://cyberia-org.github.io/rs-pharamaceuticals/
- **COCOMO II.2000 Web Report:** https://cyberia-org.github.io/rs-pharamaceuticals/cocomo.html
- **Google Maps:** https://maps.app.goo.gl/Dfd6LPc9EuDZjnA86?g_st=ac

## Workspace Structure

- `crates/pharma-core` — Pure-Rust listing metadata, category filtering, checklist counter, JSON serializer, and unit tests.
- `crates/pharma-wasm` — `wasm-bindgen` WebAssembly bindings exported to the browser.
- `web/` — Zero-CDN HTML5/CSS3/ESM frontend (`index.html`, `styles.css`, `app.js`, `cocomo.html`).
- `docs/` — Engineering documentation (`SDD.md`, `SDLC.md`, `AGILE-SPRINTS.md`, `COCOMO-2000-REPORT.md`).

## Build & Test

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
wasm-pack build crates/pharma-wasm --release --target web --out-dir ../../web/pkg
```
