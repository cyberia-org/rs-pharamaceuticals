# Software Design Document (SDD) — `rs-pharamaceuticals`

## 1. Architecture
- **`crates/pharma-core`**: Zero-dependency Rust library holding verified Google Maps metadata (`RS PHARMACEUTICALS`, `Mohunbagan Ave, B-Zone, Durgapur, West Bengal 713206`) and sample pharmacy catalog filtering/checklist logic.
- **`crates/pharma-wasm`**: Thin `wasm-bindgen` FFI layer compiled to `wasm32-unknown-unknown` (`cdylib`) and loaded by `web/app.js`.
- **`web/`**: Static zero-CDN frontend (`index.html`, `styles.css`, `app.js`, `cocomo.html`) deployed to `gh-pages`.
