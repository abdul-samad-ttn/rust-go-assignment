# [2nd] Requirements — Rust + Go hybrid application

| | |
|--|--|
| **Document rank** | **2nd** of 4 · **1st** in `doc/` (requirements phase) |
| **Build step** | **Step 0** — complete |
| **Read after** | [README.md](../README.md) (**1st**) |
| **Read before** | [03-milestone-tracker.md](./03-milestone-tracker.md) (**4th**), then [02-design.md](./02-design.md) (**3rd**) at Step 1 |
| **Index** | [00-document-guide.md](./00-document-guide.md) · **IDs:** [04-glossary-and-ids.md](./04-glossary-and-ids.md) |

**Source of truth:** This document (requirements captured from the team assignment brief).  
**Tasks:** [03-milestone-tracker.md](./03-milestone-tracker.md) · **Status:** Steps **0–5** (happy path) done · **Next:** Step **6** submit URL — 2026-11-29.

**Run from repo root:** Rust — `cargo run --manifest-path rust-fetch/Cargo.toml` · Go — `go run ./go-serve` (needs root **`go.work`**). See **1st** README · [guides/setup-and-run.md](./guides/setup-and-run.md).

---

## §1 — Functional requirements — Rust (`rust-fetch`)

Implement in **Step 3**. Tracker tasks **3.1** – **3.6**. **Status:** Implemented (core) — 2026-11-29.

| ID | Requirement |
|----|-------------|
| **R-1** | HTTP server using **Axum** |
| **R-2** | Listen on port **8081** |
| **R-3** | Expose **GET `/fetch`** |
| **R-4** | **Concurrently** fetch `…/posts/1` and `…/posts/2` (JSONPlaceholder) |
| **R-5** | Combine both into **one collection** (vector/slice) |
| **R-6** | Write combined data to **`data/posts.json`** |
| **R-7** | Handle HTTP, JSON, and file I/O errors (clear status + messages where applicable) |

---

## §2 — Functional requirements — Go (`go-serve`)

Implement in **Step 4**. Tracker tasks **4.1** – **4.7**. **Status:** Implemented — 2026-11-29.

| ID | Requirement |
|----|-------------|
| **G-1** | HTTP server using **`net/http`** (stdlib) |
| **G-2** | Listen on port **8080** |
| **G-3** | Expose **GET `/serve`** |
| **G-4** | Read Rust output from **`data/posts.json`** |
| **G-5** | Return file contents as JSON with correct **`Content-Type`** |
| **G-6** | If file missing: **404** with body below (exact string) |
| **G-7** | Handle file read and JSON encode/parse errors appropriately |

**G-6 response body (fixed by spec):**

```json
{
  "error": "Data file not found. Please call the Rust /fetch API first."
}
```

---

## §3 — Shared layout

**Step 2** scaffold.

- Repo root: `rust-fetch/`, `go-serve/`, `data/` (`posts.json` from Rust).

---

## §4 — Non-functional / evaluation requirements

Mostly verified in **Steps 5–6**.

| ID | Requirement |
|----|-------------|
| **NFR-1** | Public GitHub repo; cloneable without private access |
| **NFR-2** | README with setup and run instructions |
| **NFR-3** | Directory structure matches spec or documented equivalent |
| **NFR-4** | Network, JSON, and filesystem errors handled in **both** services |

---

## §5 — External dependencies

| ID | Dependency | Usage |
|----|------------|--------|
| **EXT-1** | JSONPlaceholder | Upstream HTTP for posts 1 and 2 |
| **EXT-2** | Local filesystem | `data/posts.json` integration contract |

---

## §6 — Open questions (resolve in Step 1 → **3rd** doc)

Track answers in [02-design.md](./02-design.md) as **D-1** … **D-7**.

| # | Question | Design ID |
|---|----------|-----------|
| 1 | Path to `data/posts.json` from each binary | D-2 |
| 2 | JSON on disk: array vs wrapped object | D-1 |
| 3 | `data/` committed vs gitignored | D-7 |
| 4 | Rust `/fetch` success body | D-4 |
| 5 | Shared error JSON shape (non-404) | D-6 |

---

## §7 — Acceptance checklist (Step 5)

Cross-check with tracker **5.4**. IDs match evaluation wording.

| ID | Criterion | Step | Verified (2026-11-29) |
|----|-----------|------|-------------------------|
| **ACC-1** | Rust: `GET /fetch` on **8081**, concurrent fetch, writes `data/posts.json` | 3 | **Yes** — `curl /fetch` **200**; 2 posts; root `data/posts.json` |
| **ACC-2** | Go: `GET /serve` on **8080** returns JSON from file | 4 | **Yes** — `curl /serve` **200** after fetch |
| **ACC-3** | Go: missing file → **404** + **G-6** payload | 4 | **Yes** — Go before Rust / no file (**T-1**) |
| **ACC-4** | Repository layout + README | 2, 5, 6 | **Yes** — layout + **1st** README + setup guide |
| **ACC-5** | Error handling both services (**NFR-4**) | 3, 4, 5 | **Partial** — **G-6**, read **500**; optional **T-4**–**T-6** in tracker **5.3** |