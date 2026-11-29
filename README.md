# [1st] Hybrid assignment — Rust fetch + Go serve

| | |
|--|--|
| **Document rank** | **1st** of 4 — start here |
| **Build step** | Overview for **Steps 0–6** |
| **Next doc** | [doc/01-requirements.md](./doc/01-requirements.md) (**2nd**) |
| **Full index** | [doc/00-document-guide.md](./doc/00-document-guide.md) |

**Repository:** `rust_go_assignment`  
**Requirements:** [doc/01-requirements.md](./doc/01-requirements.md) (**2nd**)  
**Progress:** [doc/03-milestone-tracker.md](./doc/03-milestone-tracker.md) (**4th**)

---

## Documents in order (1st → 4th)

| Rank | File | Phase |
|------|------|--------|
| **1st** | README (this file) | Overview |
| **2nd** | [doc/01-requirements.md](./doc/01-requirements.md) | Step 0 — requirements (**done**) |
| **3rd** | [doc/02-design.md](./doc/02-design.md) | Step 1 — design (**next**) |
| **4th** | [doc/03-milestone-tracker.md](./doc/03-milestone-tracker.md) | Steps 0–6 — checklists |
| **Ref** | [doc/04-glossary-and-ids.md](./doc/04-glossary-and-ids.md) | IDs (**R-x**, **D-x**) and abbreviations |

---

## Build sequence (how we proceed)

Follow **Steps 0 → 6**. Each step maps to a phase in the **4th** doc (`P0` … `P6`).

| Step | Phase | What you do | Primary doc (rank) |
|------|-------|-------------|-------------------|
| **0** | P0 | Requirements | **2nd** §1–§4 |
| **1** | P1 | Design | **3rd** §2–§5 |
| **2** | P2 | Scaffold `rust-fetch/`, `go-serve/`, `data/` | **4th** Step 2 |
| **3** | P3 | Rust `GET /fetch` | **4th** Step 3 · **R-1**–**R-7** |
| **4** | P4 | Go `GET /serve` | **4th** Step 4 · **G-1**–**G-7** |
| **5** | P5 | Integration | **2nd** §7 **ACC-x** |
| **6** | P6 | Public GitHub + README | **4th** Step 6 |

**You are here:** **Step 0** complete → next **Step 1** → open **3rd** doc.

Task IDs: **1.3** = Step 1, task 3. Acceptance: **ACC-1** … **ACC-5** in **2nd** doc §7.

### First-time reading path

1. **1st** — this README  
2. **2nd** — requirements  
3. **4th** — milestone tracker (keep open)  
4. **3rd** — design when you begin Step 1  

---

## What we are building

| Service | Stack | Port | Endpoint | Role |
|---------|--------|------|----------|------|
| **rust-fetch** | Axum (Rust) | **8081** | `GET /fetch` | Concurrent fetch two posts → `data/posts.json` |
| **go-serve** | `net/http` (Go) | **8080** | `GET /serve` | Read `data/posts.json` → JSON response |

Rust **writes**; Go **reads** — shared file only, no service-to-service HTTP.

```
  Client                    Client
     │                          │
     ▼                          ▼
┌─────────────┐           ┌─────────────┐
│ rust-fetch  │           │  go-serve   │
│   :8081     │           │   :8080     │
│ GET /fetch  │           │ GET /serve  │
└──────┬──────┘           └──────┬──────┘
       │                         │
       └──────────┬──────────────┘
                  ▼
           data/posts.json
```

### Target directory layout

```
rust_go_assignment/         # repo root
├── doc/                    # 00-guide, 01-req, 02-design, 03-tracker
├── rust-fetch/             # Step 3
├── go-serve/               # Step 4
└── data/
    └── posts.json
```

### Runtime workflow (Steps 3–5)

1. Start Rust on **8081** → `GET /fetch`  
2. Start Go on **8080** → `GET /serve`  

---

## Clone, build, and run (any machine)

**Full runbook:** [doc/guides/setup-and-run.md](./doc/guides/setup-and-run.md) — prerequisites, commands, **troubleshooting** (e.g. OpenSSL / `pkg-config` errors).

**Quick start** (from repo root after clone):

```bash
cargo run --manifest-path rust-fetch/Cargo.toml    # :8081
go run ./go-serve                                   # :8080
```

**Cross-platform:** Same steps on **Windows, macOS, and Linux** — `reqwest` uses **rustls** (no system OpenSSL dev packages). See the setup guide for OS-specific tips (PowerShell, WSL, MSVC).

---

## Submission (evaluation)

Public GitHub URL; README with setup/run; layout as above (or documented equivalent).

---

## How we work

- **You drive** which step to do and when to code or commit.  
- **Assistant** explains, reviews, updates docs when asked — **no app code** unless you say so explicitly.  
- Update **“You are here”** in the **4th** doc when you finish a step.

---

## Status by build step

| Step | Area | State |
|------|------|--------|
| 0 | Requirements (**2nd** doc) | **Done** |
| 1 | Design (**3rd** doc) | Not started |
| 2 | Scaffold | Not started |
| 3 | `rust-fetch` | Not started |
| 4 | `go-serve` | Not started |
| 5 | Integration | Not started |
| 6 | GitHub | Not started |

*Last updated: 2026-11-26 — ranked docs `00`–`03` in `doc/`; no service code yet.*