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
| Web Frontend (`web/`) | 3 | 183 | 7 | 2 | **174** |
| Rust (`crates/*`) | 4 | 193 | 22 | 5 | **166** |
| Manifests, CI & Scripts | 3 | 66 | 6 | 0 | **60** |
| Markdown Docs | 4 | 39 | 9 | 0 | **30** |
| Other Config | 2 | 25 | 4 | 0 | **21** |
| **Code, Configs & Build Subtotal** | **10** | — | — | — | **400** |
| **All Tracked Text Total** | **16** | — | — | — | **451** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. Code, Configs & Build Only ($K = 0.400$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.400 | 0.92 | 139.4 | 2.42 | 0.38 | **$10,323** | **8,77,452** |
| Basic COCOMO 81 — Semi-Detached | 0.400 | 1.08 | 163.4 | 2.56 | 0.42 | **$12,102** | **10,28,674** |
| COCOMO II.2000 — Nominal | 0.400 | 1.07 | 163.1 | 3.75 | 0.29 | **$12,083** | **10,27,027** |
| COCOMO II.2000 — Classical Calibrated | 0.400 | 0.53 | 81.0 | 3.03 | 0.18 | **$6,001** | **5,10,125** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.400 | 0.25 | 38.0 | 2.45 | 0.10 | **$2,817** | **2,39,443** |

### B. All Tracked Text ($K = 0.451$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.451 | 1.04 | 158.1 | 2.54 | 0.41 | **$11,709** | **9,95,281** |
| Basic COCOMO 81 — Semi-Detached | 0.451 | 1.23 | 186.9 | 2.69 | 0.46 | **$13,843** | **11,76,653** |
| COCOMO II.2000 — Nominal | 0.451 | 1.22 | 186.2 | 3.91 | 0.31 | **$13,787** | **11,71,911** |
| COCOMO II.2000 — Classical Calibrated | 0.451 | 0.60 | 91.6 | 3.15 | 0.19 | **$6,787** | **5,76,935** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.451 | 0.28 | 42.7 | 2.54 | 0.11 | **$3,162** | **2,68,750** |

---

## 3. Executive Summary

| Key Metric | Code & Configs Only | All Tracked Text |
| :--- | ---: | ---: |
| **Codebase Size** | **400 SLOC** (`10` files) | **451 SLOC** (`16` files) |
| **COCOMO II.2000 — Nominal** | **1.07 PM** · 3.75 mo · **$12,083** (`10,27,027 INR`) | 1.22 PM · 3.91 mo · **$13,787** (`11,71,911 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | **0.53 PM** · 3.03 mo · **$6,001** (`5,10,125 INR`) | 0.60 PM · 3.15 mo · **$6,787** (`5,76,935 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.25 PM** · 2.45 mo · **$2,817** (`2,39,443 INR`) | 0.28 PM · 2.54 mo · **$3,162** (`2,68,750 INR`) |

---

## 4. AI Tools (Pro LLM) & 2-Laptop Depreciation Cost Analysis (USD & INR)

| Cost Scenario | LLM Share (USD / INR) | HW Depr. (USD / INR) | Total Direct (USD) | Total Direct (INR) | vs. Classical | vs. AI-Tools | Direct Savings |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-Month Actual Sprint (3.8% pro-rata HW) | $13 / 1,138 | $1 / 84 | **$14** | **1,222** | **417x** | **196x** | 99.49% |
| COCOMO II.2000 AI-Tools (2.45 mo, full 2 laptops) | $13 / 1,138 | $64 / 5,454 | **$78** | **6,592** | **77x** | **36x** | 97.25% |
| COCOMO II.2000 Classical (3.03 mo, full 2 laptops) | $13 / 1,138 | $79 / 6,740 | **$93** | **7,878** | **65x** | **30x** | 96.71% |
| Full 100% CapEx Upper Bound (3.8% of $941 / 80,000 INR) | $13 / 1,138 | $36 / 3,035 | **$49** | **4,173** | **122x** | **57x** | 98.26% |
