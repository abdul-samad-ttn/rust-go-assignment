# [Reference] Glossary, IDs, and abbreviations

| | |
|--|--|
| **Document rank** | **Reference** — not a build phase; look up anytime |
| **Read when** | You see an ID (`R-3`, **D-2**, `1.4`, **P3**) and need meaning |
| **Index** | [00-document-guide.md](./00-document-guide.md) |

*Last updated: 2026-11-29*

---

## §1 — Requirement IDs (2nd doc)

Defined in [01-requirements.md](./01-requirements.md).

| ID | Meaning |
|----|---------|
| **R-1** … **R-7** | **R**ust functional requirements (Axum, port 8081, `/fetch`, concurrent fetch, merge, write file, errors) |
| **G-1** … **G-7** | **G**o functional requirements (stdlib HTTP, port 8080, `/serve`, read file, JSON response, missing-file 404, errors) |
| **G-6** | Go only: fixed **404** JSON when `data/posts.json` is missing (exact `error` string in requirements) |
| **NFR-1** … **NFR-4** | **N**on-**f**unctional **r**equirements (public repo, README, layout, error handling) |
| **ACC-1** … **ACC-5** | **Acc**eptance checklist items for final evaluation (Step 5) |
| **EXT-1** | External API: JSONPlaceholder |
| **EXT-2** | Integration: local file `data/posts.json` |

---

## §2 — Design IDs (3rd doc)

Defined in [02-design.md](./02-design.md) §2.

| ID | Meaning |
|----|---------|
| **D-1** | On-disk JSON shape (array of 2 posts) |
| **D-2** | Path to `data/posts.json` (relative to repo root) |
| **D-3** | Rust: **Axum** (server) + **reqwest** (fetch) + **`std::thread`** (parallel calls) + **channels**, then one file write |
| **D-4** | Rust `/fetch` success HTTP status and body |
| **D-5** | Go: `ServeMux` + `HandleFunc` |
| **D-6** | Shared error JSON shape: `{"error":"..."}` |
| **D-7** | Git policy for `data/` and `posts.json` |

---

## §3 — Error scenario IDs (3rd doc §4)

| ID | Service | Meaning |
|----|---------|---------|
| **R-E1** … **R-E8** | Rust `/fetch` | Error matrix rows (network, upstream status, bad JSON, mkdir, write, encode, success) |
| **G-E1** … **G-E5** | Go `/serve` | Error matrix rows (missing file = G-6, read fail, invalid JSON, wrong shape, success) |

**G-E1** is the same case as requirement **G-6** / acceptance **ACC-3**.

---

## §4 — Manual test IDs (3rd doc §5)

| ID | Meaning |
|----|---------|
| **T-1** … **T-6** | Manual test steps (no automated test suite for this assignment) |

---

## §5 — Build steps, phases, and tasks

| Symbol | Meaning | Where |
|--------|---------|--------|
| **Step 0** … **Step 6** | Order of building the project (0 = requirements … 6 = GitHub) | README, **4th** doc |
| **P0** … **P6** | Same as Steps 0–6 as **p**hases (P0 = requirements gathering, etc.) | **4th** doc |
| **0.1**, **1.3**, **3.5**, … | **Tracker task ID** = `step.task` (Step 1, task 3) | [03-milestone-tracker.md](./03-milestone-tracker.md) |
| **§1**, **§7**, … | Section number inside a markdown doc | Headers in each doc |

**Examples:**

- **3.5** → Step 3 (Rust), task 5 → write `data/posts.json` (**R-6**)
- **1.1** → Step 1 (design), task 1 → path decision (**D-2**)

---

## §6 — Document ranks and filenames

| Label | File | Role |
|-------|------|------|
| **1st** | [README.md](../README.md) | Overview, build sequence |
| **2nd** | [01-requirements.md](./01-requirements.md) | Requirements & ACC-x |
| **3rd** | [02-design.md](./02-design.md) | Design D-x, errors, tests |
| **4th** | [03-milestone-tracker.md](./03-milestone-tracker.md) | Checklists, “You are here” |
| **00** | [00-document-guide.md](./00-document-guide.md) | Reading order index |
| **04** | This file | Glossary & IDs |

**Requirements spec in repo:** **2nd** doc (`01-requirements.md`) — not the original brief file.

---

## §7 — Services, paths, and endpoints

| Term | Refers to |
|------|-----------|
| **rust-fetch** | Rust crate/app folder; Axum server on port **8081** |
| **go-serve** | Go module/app folder; server on port **8080** |
| **`GET /fetch`** | Rust route that fetches upstream posts and writes the file |
| **`GET /serve`** | Go route that reads `data/posts.json` and returns JSON |
| **`data/posts.json`** | Shared persistence file (assignment spec filename; plural **posts**) |
| **repo root** | Top of `rust_go_assignment/` (parent of `rust-fetch/`, `go-serve/`, `data/`) |
| **`go.work`** | Go workspace file at **repo root**; `use ./go-serve` so `go run ./go-serve` works without `cd go-serve` (**D-2**) |
| **JSONPlaceholder** | `https://jsonplaceholder.typicode.com` — upstream for posts **1** and **2** |

---

## §8 — Technology abbreviations

| Abbr. | Stands for | Used in |
|-------|------------|---------|
| **API** | Application Programming Interface | HTTP endpoints |
| **HTTP** | Hypertext Transfer Protocol | Both services |
| **JSON** | JavaScript Object Notation | File format & responses |
| **cwd** | Current working directory | How relative paths resolve at runtime |
| **Axum** | Rust web framework | **R-1**, Rust server |
| **tokio** | Rust async runtime | **D-3** |
| **reqwest** | Rust HTTP client crate | **D-3** |
| **ServeMux** | Go 1.22+ request multiplexer | **D-5** |
| **HandleFunc** | Register a handler on a `ServeMux` | **D-5** |
| **stdlib** | Go standard library (`net/http`, etc.) | **G-1** |
| **Content-Type** | HTTP header for response body type | **G-5** (e.g. `application/json`) |

---

## §9 — Quick cross-reference

| If you see… | It points to… |
|-------------|----------------|
| **R-4** | Concurrent fetch of two posts |
| **ACC-1** | Rust fetch + file write works |
| **ACC-3** | Go 404 when file missing (**G-6** text) |
| **D-2** | Where `data/posts.json` lives |
| **R-E6** | Rust failed to write the file |
| **Step 4** | Go `GET /serve` (done) |
| **Step 5** | Integration / **ACC-x** / manual **T-x** tests |
| **Step 6** | Public GitHub + submit URL |
| **4th doc** | Milestone tracker |
| **2nd doc §7** | Acceptance checklist (with verified column) |
| **`go.work`** | Run Go from repo root — **1st** README · setup guide |

---

## §10 — Adding new IDs

When you introduce a new labeled item in docs:

1. Use a **short prefix** + **number** (e.g. **CFG-1** for config).  
2. Add one row to this file in the right §.  
3. Link from [03-milestone-tracker.md](./03-milestone-tracker.md) implementation log if it affects the build.