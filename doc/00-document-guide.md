# Document guide — what to read 1st, 2nd, 3rd

Use this list so filenames and ranks always match the build order.

---

## All project documents (ranked)

| Rank | Document | Build step | When to use |
|------|----------|------------|-------------|
| **1st** | [README.md](../README.md) | All | Start here; overview, Steps 0–6, submission |
| **2nd** | [01-requirements.md](./01-requirements.md) | **Step 0** (done) | What Rust, Go, and layout must do (**R-x**, **G-x**, **ACC-x**) |
| **3rd** | [02-design.md](./02-design.md) | **Step 1** (done) | Decisions **D-1 … D-7** before any code |
| **4th** | [03-milestone-tracker.md](./03-milestone-tracker.md) | **Steps 0–6** | Check off tasks daily; update **“You are here”** |
| **Ref** | [04-glossary-and-ids.md](./04-glossary-and-ids.md) | Anytime | What **R-x**, **D-x**, **P3**, **1.4**, abbrs mean |
| **Runbook** | [guides/setup-and-run.md](./guides/setup-and-run.md) | Step 2+ / **6** | Clone, build, run, **troubleshooting** for new machines |

The assignment brief is **not** in this repository; use **2nd** doc as the spec for build and submission.

---

## Build steps vs documents

| Step | Phase | Primary doc (rank) | Also open |
|------|-------|-------------------|-----------|
| 0 | P0 Requirements | **2nd** — `01-requirements` | **4th** tracker Step 0 |
| 1 | P1 Design | **3rd** — `02-design` | **4th** tracker Step 1 |
| 2 | P2 Scaffold | **4th** tracker Step 2 | **1st** README layout |
| 3 | P3 Rust | **4th** tracker Step 3 | **2nd** R-1–R-7 |
| 4 | P4 Go | **4th** tracker Step 4 | **2nd** G-1–G-7 |
| 5 | P5 Integration | **4th** tracker Step 5 | **2nd** §7 ACC-x |
| 6 | P6 Submit | **4th** tracker Step 6 | **1st** README |

---

## `doc/` folder sort order

Files are prefixed so your editor lists them in phase order:

```
doc/
├── 00-document-guide.md    ← this file (index)
├── 01-requirements.md      ← 2nd overall · Step 0
├── 02-design.md            ← 3rd overall · Step 1
├── 03-milestone-tracker.md ← 4th overall · all steps
└── 04-glossary-and-ids.md  ← reference · IDs & abbreviations
```

---

## First-time reading path

1. **1st** — README  
2. **2nd** — `01-requirements` (skim §1–§4, §7)  
3. **4th** — `03-milestone-tracker` (bookmark; check tasks as you go)  
4. **3rd** — `02-design` when you start **Step 1** (reference during implementation)

**Build progress (2026-11-29):** Steps **0–5** complete for evaluation happy path (**ACC-1**–**ACC-4**, **T-1**–**T-3**) · **Step 6** — submit repo URL.

**New clone?** Start with **1st** README **Quick start** or [guides/setup-and-run.md](./guides/setup-and-run.md).

*Last updated: 2026-11-29 (post E2E curl verification).*