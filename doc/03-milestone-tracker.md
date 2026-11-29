# [4th] Milestone tracker — Rust + Go hybrid assignment

| | |
|--|--|
| **Document rank** | **4th** of 4 · **3rd** in `doc/` (progress / all phases) |
| **Build step** | **Steps 0–6** — keep open while building |
| **Read after** | [01-requirements.md](./01-requirements.md) (**2nd**) on first pass |
| **Pairs with** | [02-design.md](./02-design.md) (**3rd**) on Step 1; **1st** README for layout |
| **Index** | [00-document-guide.md](./00-document-guide.md) · **IDs:** [04-glossary-and-ids.md](./04-glossary-and-ids.md) |

**Repository:** `rust_go_assignment` · **Remote:** `github.com/abdul-samad-ttn/rust-go-assignment` · **Last updated:** 2026-11-29 (E2E verified → Step 5 wrap-up / Step 6 submit)  
**How to use:** Work **Step 0 → Step 6** in order. Task IDs: `step.task` (e.g. **1.3** = Step 1, task 3).

---

## You are here

| Field | Value |
|-------|--------|
| **Current step** | **6** — Submission (Step **5** happy path done) |
| **Next task** | **6.3** — submit public GitHub URL per brief |
| **Then** | Optional **5.3** ( **T-4**–**T-6** ) · **3.6** Rust `userId` → `user_id` warning |
| **Last finished task** | **5.1** / **5.2** — root **`cargo run --manifest-path`**, **`go run ./go-serve`**, **`curl /fetch`** **200**, **`curl /serve`** **200** |

**Verified 2026-11-29:** **T-2**, **T-3**, **T-1** (earlier); **ACC-1**, **ACC-2**, **ACC-3**, **ACC-4** (README). **ACC-5** partial — basic errors in code; **5.3** edge tests optional.

*Update this box when you finish a step.*

---

## Master sequence (Steps 0–6)

| Step | Phase | Name | Status | Primary doc rank | Task range |
|------|-------|------|--------|------------------|------------|
| **0** | P0 | Requirements gathering | **Done** | **2nd** | 0.1 – 0.5 |
| **1** | P1 | Design & decisions | **Done** | **3rd** | 1.1 – 1.7 |
| **2** | P2 | Repository scaffold | **Done** | **4th** + **1st** | 2.1 – 2.5 |
| **3** | P3 | Rust `rust-fetch` | **Done** (core); **3.6** polish optional | **4th** + **2nd** §1 | 3.1 – 3.7 |
| **4** | P4 | Go `go-serve` | **Done** | **4th** + **2nd** §2 | 4.1 – 4.7 |
| **5** | P5 | Integration & acceptance | **Done** (happy path); **5.3** optional | **4th** + **2nd** §7 | 5.1 – 5.5 |
| **6** | P6 | Submission | **In progress** | **4th** + **1st** | 6.1 – 6.3 |

---

## Implementation log (what you have done)

| # | When | What | Step / refs |
|---|------|------|-------------|
| 1 | 2026-11-26 | Initial docs scaffold | Step 0 |
| 2 | 2026-11-26 | Steps 0–6 + requirement IDs | Step 0 |
| 3 | 2026-11-26 | Numbered doc ranks + `00–03` filenames | Step 0 |
| 4 | 2026-11-27 | Owner Step 1 decisions + error matrix in **3rd** doc | Step 1 |
| 5 | 2026-11-27 | Owner signed off **3rd** §3 data contract, §4 errors, §5 tests, §6 tooling | Step 1 |
| 6 | 2026-11-29 | `rust-fetch/` Cargo project; root `.gitignore`; `data/.gitkeep` | Step 2 |
| 7 | 2026-11-29 | Git `main`, `origin`, initial commit; docs + scaffold pushed to GitHub | Step 2 **2.5** |
| 8 | 2026-11-29 | Assignment PDF gitignored; spec lives in **2nd** doc only | Step 2 **2.4** |
| 9 | 2026-11-29 | `go-serve/`: `go mod init`, stub `main.go`; `go run` prints Hello World | Step 2 **2.2** — **Step 2 complete** |
| 10 | 2026-11-29 | `rust-fetch`: Axum + Tokio on **8081**; `src/constants.rs`; curl reaches server | Step 3 **3.1** |
| 11 | 2026-11-29 | `register_routes`; **GET `/fetch`** + `/health` stubs; `curl` **200** on `/fetch` | Step 3 **3.2** |
| 12 | 2026-11-29 | **GET `/fetch`**: `std::thread` + **mpsc** + **reqwest blocking**; merge + sort; **`Json`** response (**D-4**); route → `fetch_posts_handler` | Step 3 **3.3**–**3.4** |
| 13 | 2026-11-29 | **reqwest** `rustls-tls`; **guides/setup-and-run.md**; README run commands | Portable clone / **NFR-2** |
| 14 | 2026-11-29 | **`util/file_system`**: `create_dir_all` + `fs::write`; **`to_string_pretty`** → file + HTTP body (**R-6**, **D-4**) | Step 3 **3.5** |
| 15 | 2026-11-29 | Run from **repo root** (**D-2**); **`data/posts.json`** next to `rust-fetch/` / `go-serve/` | Step 3 **3.7** |
| 16 | 2026-11-29 | **1st** README: root **`cargo run --manifest-path`** + **`curl`** + **`cat data/posts.json`** | **NFR-2** / Step 6 **6.2** (partial) |
| 17 | 2026-11-29 | **`go-serve`**: `ServeMux` **GET /serve**, `internal/handler` (routes + read file), **G-6** **404** | Step 4 **4.1**–**4.6** |
| 18 | 2026-11-29 | Root **`go.work`** (`use ./go-serve`); **`go run ./go-serve`** from clone root (**D-2**) | Step 4 **4.7** |
| 19 | 2026-11-29 | Manual **T-1** / **T-3**: Go **404** then **200** after **`/fetch`**; **1st** README + setup guide updated | Step 5 **5.1** · **6.2** |
| 20 | 2026-11-29 | E2E from root: **`/fetch`** **200** (2 posts) → **`/serve`** **200** (JSON matches file); docs synced | Step 5 **5.1**–**5.2** · **ACC-1**–**ACC-3** |
| 21 | 2026-11-29 | All project docs updated (run commands, `go.work`, acceptance status) | Step **6** prep |

---

## Step 0 — P0: Requirements gathering

**Goal:** Everyone agrees what “done” means before code.  
**Doc:** **2nd** — [01-requirements.md](./01-requirements.md) §1–§6.

| ID | Task | Done |
|----|------|------|
| 0.1 | Read assignment brief (local); captured in **2nd** doc | [x] |
| 0.2 | Capture Rust + Go + layout → **2nd** doc §1–§3 | [x] |
| 0.3 | Capture NFR + acceptance → **2nd** doc §4, §7 | [x] |
| 0.4 | List open questions → **2nd** doc §6 | [x] |
| 0.5 | Confirm submission format (public GitHub URL) | [x] |

**Exit criteria (Step 0):** **2nd** doc complete; open items for **3rd** doc.

---

## Step 1 — P1: Design & decisions

**Goal:** Decide paths, JSON, errors, run commands.  
**Doc:** **3rd** — [02-design.md](./02-design.md) §2–§5.

| ID | Task | Maps to | Done |
|----|------|---------|------|
| 1.1 | Path to `data/posts.json` | D-2 | [x] |
| 1.2 | On-disk JSON structure | D-1 | [x] |
| 1.3 | Rust concurrency + HTTP client | D-3 | [x] |
| 1.4 | Rust `/fetch` success response | D-4 | [x] |
| 1.5 | Go routing + error style | D-5, D-6 | [x] |
| 1.6 | Error-handling matrix | **3rd** §4 | [x] |
| 1.7 | Manual test plan | **3rd** §5 | [x] |

**Exit criteria (Step 1):** No blocking TBD in **3rd** doc §2.

---

## Step 2 — P2: Repository scaffold

**Goal:** Empty structure ready for your implementations.

| ID | Task | Done |
|----|------|------|
| 2.1 | Create `rust-fetch/` (Cargo) | [x] |
| 2.2 | Create `go-serve/` (`go mod init`, etc.) | [x] |
| 2.3 | Create `data/` + policy (commit vs gitignore) | [x] |
| 2.4 | Root `.gitignore` for Rust + Go + `data/` | [x] |
| 2.5 | Initialize git; public `origin`; push to GitHub | [x] |

**Exit criteria (Step 2):** Both projects build (stubs OK); layout matches spec.

---

## Step 3 — P3: Rust — `rust-fetch`

**Goal:** `GET :8081/fetch` → `data/posts.json`.  
**Doc:** **2nd** — **R-1** – **R-7**.

| ID | Task | Req | Done |
|----|------|-----|------|
| 3.1 | Axum server on **8081** | R-2 | [x] |
| 3.2 | **GET `/fetch`** | R-3 | [x] |
| 3.3 | Concurrent GET posts **1** and **2** | R-4 | [x] |
| 3.4 | Merge into one collection | R-5 | [x] |
| 3.5 | Write **`data/posts.json`** | R-6 | [x] |
| 3.6 | HTTP / JSON / I/O errors | R-7 | [ ] |
| 3.7 | Manual verify (curl → file) | — | [x] |

**Step 3 acceptance:** **ACC-1** satisfied for happy path (concurrent fetch, root file, **200** response).

**Notes:** **3.6** optional polish — basic **502** / **500** + `ErrorBody` in place; tighten messages to **3rd** §4 (**R-E1**–**R-E7**, e.g. `{e}` in `file_system` write errors) before Step 5. Success body is pretty-printed JSON (`to_string_pretty`), same bytes written to disk.

---

## Step 4 — P4: Go — `go-serve`

**Goal:** `GET :8080/serve`; missing file = **G-6**.  
**Doc:** **2nd** — **G-1** – **G-7**.

| ID | Task | Req | Done |
|----|------|-----|------|
| 4.1 | Server on **8080** | G-2 | [x] |
| 4.2 | **GET `/serve`** | G-3 | [x] |
| 4.3 | Read `data/posts.json` | G-4 | [x] |
| 4.4 | JSON + **Content-Type** | G-5 | [x] |
| 4.5 | Missing file → **404** + exact error JSON | G-6 | [x] |
| 4.6 | Read / encode errors | G-7 | [x] |
| 4.7 | Manual verify (with / without fetch) | — | [x] |

**Step 4 acceptance:** **ACC-2**, **ACC-3**.

---

## Step 5 — P5: Integration & acceptance

| ID | Task | Done |
|----|------|------|
| 5.1 | Rust `/fetch` → Go `/serve` | [x] |
| 5.2 | Go before fetch → **ACC-3** | [x] |
| 5.3 | Error paths (network, corrupt file) — **T-4**–**T-6** | [ ] |
| 5.4 | **2nd** doc §7 — **ACC-1** – **ACC-5** | [x] |
| 5.5 | **1st** README — setup/run commands | [x] |

**Run commands (repo root):** Rust — `cargo run --manifest-path rust-fetch/Cargo.toml` · Go — `go run ./go-serve` (requires root **`go.work`**).

**Exit criteria (Step 5):** Happy-path **ACC-1**–**ACC-4** verified; **ACC-5** satisfied for main flows (**G-6**, read errors); **5.3** optional stress tests.

**ACC snapshot:** **ACC-1** ✓ · **ACC-2** ✓ · **ACC-3** ✓ · **ACC-4** ✓ · **ACC-5** partial (see **2nd** doc §7).

---

## Step 6 — P6: Submission

| ID | Task | Done |
|----|------|------|
| 6.1 | Repository **public** on GitHub | [x] |
| 6.2 | **1st** README: clone, build, curl | [x] |
| 6.3 | Submit repo URL per brief | [ ] |

**Note:** **6.3** — submit public GitHub URL per brief when ready.

---

## Quick reference: requirement IDs

| Group | IDs | Step | Doc rank |
|-------|-----|------|----------|
| Rust | R-1 … R-7 | 3 | **2nd** §1 |
| Go | G-1 … G-7 | 4 | **2nd** §2 |
| Non-functional | NFR-1 … NFR-4 | 5–6 | **2nd** §4 |
| Acceptance | ACC-1 … ACC-5 | 5 | **2nd** §7 |

When you are ready, say **“Step N”**—you implement; the assistant coaches on request.