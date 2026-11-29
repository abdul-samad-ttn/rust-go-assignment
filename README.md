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
| **3rd** | [doc/02-design.md](./doc/02-design.md) | Step 1 — design (**done**) |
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

**You are here:** **Step 3** (Rust) core **done** → active **Step 4** (Go `go-serve`) → see **4th** doc **“You are here”**.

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

Run both services with **cwd = repo root** (see **Clone, build, and run** below).

1. Start Rust on **8081** → `GET /fetch` → writes **`data/posts.json`** at repo root  
2. Start Go on **8080** → `GET /serve` → reads the same file  

---

## Clone, build, and run (any machine)

**Full runbook:** [doc/guides/setup-and-run.md](./doc/guides/setup-and-run.md) — prerequisites, commands, **troubleshooting** (e.g. OpenSSL / `pkg-config` errors).

**Important (path D-2):** `data/posts.json` is resolved relative to the **repository root**. Run **all** commands below after `cd` into the clone root (`rust_go_assignment/`). Do **not** `cd rust-fetch` before `cargo run` — that writes `rust-fetch/data/posts.json` instead of the shared file Go expects.

**Terminal 1 — Rust** (port **8081**):

```bash
cd rust_go_assignment   # repo root — required
cargo run --manifest-path rust-fetch/Cargo.toml
```

**Terminal 2 — populate file, then check** (still from repo root):

```bash
curl -i http://127.0.0.1:8081/fetch
curl -i http://127.0.0.1:8081/health
ls -la data/posts.json
cat data/posts.json
```

Expect **200** on `/fetch`, and `data/posts.json` **next to** `rust-fetch/` and `go-serve/` (not inside `rust-fetch/`).

**Terminal 3 — Go** (port **8080**, after `posts.json` exists):

```bash
cd rust_go_assignment   # repo root — required
go run ./go-serve
curl -i http://127.0.0.1:8080/serve
```

**Cross-platform:** Same steps on **Windows, macOS, and Linux** — `reqwest` uses **rustls** (no system OpenSSL dev packages). On Windows PowerShell, use `curl.exe` if `curl` is aliased. See the setup guide for OS-specific tips (PowerShell, WSL, MSVC).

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
| 1 | Design (**3rd** doc) | **Done** |
| 2 | Scaffold | **Done** |
| 3 | `rust-fetch` — `GET /fetch`, threads, root **`data/posts.json`** | **Done** (optional **3.6** error-string polish) |
| 4 | `go-serve` — `GET /serve` | **Next** |
| 5 | Integration | Not started |
| 6 | GitHub + README submit | **In progress** (repo public; README runbook for Rust) |

*Last updated: 2026-11-29 — Rust fetch + file write verified from repo root (**D-2**).*

**Detail:** [doc/03-milestone-tracker.md](./doc/03-milestone-tracker.md) implementation log + task checkboxes.