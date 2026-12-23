# COCOMO II.2000 & COCOMO 81 Engineering Report — `RS Pharmaceuticals`

- **Repository:** https://github.com/cyberia-org/rs-pharamaceuticals
- **Web Report (GitHub Pages):** https://cyberia-org.github.io/rs-pharamaceuticals/cocomo.html
- **Reference:** [Google Maps listing](https://maps.app.goo.gl/Dfd6LPc9EuDZjnA86?g_st=ac)
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **Excluded From SLOC:** `.git/`, `target/`, `pkg/`, `Cargo.lock`, `COCOMO-2000-REPORT.md`, `web/cocomo.html`, binary assets

---

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Web Frontend (`web/`) | 3 | 194 | 7 | 2 | **185** |
| Rust (`crates/*`) | 4 | 193 | 22 | 5 | **166** |
| Manifests, CI & Scripts | 3 | 66 | 6 | 0 | **60** |
| Markdown Docs | 4 | 39 | 9 | 0 | **30** |
| Other Config | 2 | 25 | 4 | 0 | **21** |
| **Code, Configs & Build Subtotal** | **10** | — | — | — | **411** |
| **All Tracked Text Total** | **16** | — | — | — | **462** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. Code, Configs & Build Only ($K = 0.411$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.411 | 0.94 | 143.4 | 2.45 | 0.39 | **$10,621** | **9,02,806** |
| Basic COCOMO 81 — Semi-Detached | 0.411 | 1.11 | 168.4 | 2.59 | 0.43 | **$12,475** | **10,60,409** |
| COCOMO II.2000 — Nominal | 0.411 | 1.11 | 168.1 | 3.79 | 0.29 | **$12,449** | **10,58,129** |
| COCOMO II.2000 — Classical Calibrated | 0.411 | 0.55 | 83.3 | 3.06 | 0.18 | **$6,171** | **5,24,517** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.411 | 0.26 | 39.0 | 2.47 | 0.10 | **$2,891** | **2,45,775** |

### B. All Tracked Text ($K = 0.462$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.462 | 1.07 | 162.2 | 2.56 | 0.42 | **$12,009** | **10,20,786** |
| Basic COCOMO 81 — Semi-Detached | 0.462 | 1.26 | 192.0 | 2.71 | 0.47 | **$14,222** | **12,08,842** |
| COCOMO II.2000 — Nominal | 0.462 | 1.26 | 191.2 | 3.95 | 0.32 | **$14,157** | **12,03,382** |
| COCOMO II.2000 — Classical Calibrated | 0.462 | 0.62 | 93.9 | 3.17 | 0.19 | **$6,957** | **5,91,371** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.462 | 0.29 | 43.7 | 2.56 | 0.11 | **$3,236** | **2,75,054** |

---

## 3. Executive Summary

| Key Metric | Code & Configs Only | All Tracked Text |
| :--- | ---: | ---: |
| **Codebase Size** | **411 SLOC** (`10` files) | **462 SLOC** (`16` files) |
| **COCOMO II.2000 — Nominal** | **1.11 PM** · 3.79 mo · **$12,449** (`10,58,129 INR`) | 1.26 PM · 3.95 mo · **$14,157** (`12,03,382 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | **0.55 PM** · 3.06 mo · **$6,171** (`5,24,517 INR`) | 0.62 PM · 3.17 mo · **$6,957** (`5,91,371 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.26 PM** · 2.47 mo · **$2,891** (`2,45,775 INR`) | 0.29 PM · 2.56 mo · **$3,236** (`2,75,054 INR`) |

---

## 4. AI Tools (Pro LLM) & 2-Laptop Depreciation Cost Analysis (USD & INR)

| Cost Scenario | LLM Share (USD / INR) | HW Depr. (USD / INR) | Total Direct (USD) | Total Direct (INR) | vs. Classical | vs. AI-Tools | Direct Savings |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-Month Actual Sprint (3.7% pro-rata HW) | $13 / 1,124 | $1 / 83 | **$14** | **1,207** | **434x** | **204x** | 99.51% |
| COCOMO II.2000 AI-Tools (2.47 mo, full 2 laptops) | $13 / 1,124 | $65 / 5,495 | **$78** | **6,620** | **79x** | **37x** | 97.31% |
| COCOMO II.2000 Classical (3.06 mo, full 2 laptops) | $13 / 1,124 | $80 / 6,797 | **$93** | **7,921** | **66x** | **31x** | 96.78% |
| Full 100% CapEx Upper Bound (3.7% of $941 / 80,000 INR) | $13 / 1,124 | $35 / 2,998 | **$48** | **4,122** | **127x** | **60x** | 98.32% |

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **3** attributed AI session(s) and enriched via `gh` for `cyberia-org/rs-pharamaceuticals`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`cyberia-org/rs-pharamaceuticals`](https://github.com/cyberia-org/rs-pharamaceuticals) (Public, `236 KB` on GitHub) |
| **Primary Language (`gh`)** | `HTML` |
| **Attributed AI Sessions** | **3** |
| **Deduplicated Brain Data** | **0.64 MB** (`660.3 KB`) |
| **Raw Brain On-Disk Footprint** | 1.02 MB (`1,041.8 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **21,351** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `1.61 KB/SLOC` (`51.9 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `2.80x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$2,891** (`2,45,775 INR`, `0.26 PM`) |
| **Brain-Weighted Pro LLM Allocation (0.76% share)** | **$3** (`227 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 158.4 KB | 0.15 MB | 24.0% |
| Steps, Tasks & Messages | 64.8 KB | 0.06 MB | 9.8% |
| Scratch Scripts (`scratch/`) | 262.4 KB | 0.26 MB | 39.7% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 174.7 KB | 0.17 MB | 26.5% |

<!-- END_BRAIN_DATA_ADDENDUM -->
