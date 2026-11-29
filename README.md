# [1st] Hybrid assignment — Rust fetch + Go serve

| | |
|--|--|
| **Document rank** | **1st** of 4 — start here |
| **Full index** | [doc/00-document-guide.md](./doc/00-document-guide.md) |
| **Runbook (troubleshooting)** | [doc/guides/setup-and-run.md](./doc/guides/setup-and-run.md) |

**Repository:** `rust_go_assignment`  
**Requirements:** [doc/01-requirements.md](./doc/01-requirements.md) · **Progress:** [doc/03-milestone-tracker.md](./doc/03-milestone-tracker.md)

---

## Quick start (after clone)

**You need:** Rust, Go, and a terminal. **Always work from the repo root** (the folder that contains `rust-fetch/`, `go-serve/`, and `data/`).

### In plain English

1. **Rust** fetches two posts from the internet and saves them to a file: `data/posts.json`.
2. **Go** reads that same file and returns it when you call `GET /serve`.
3. If Go runs **before** Rust has created the file, Go returns **404** with a message asking you to call Rust first.

No database. No Go→Rust HTTP. Just one shared file on disk.

### Commands (copy from repo root)

**Terminal 1 — start Rust (keeps running):**

```bash
cd rust_go_assignment
cargo run --manifest-path rust-fetch/Cargo.toml
```

**Terminal 2 — create the file, then start Go:**

```bash
cd rust_go_assignment
curl -i http://127.0.0.1:8081/fetch
go run ./go-serve
```

**Terminal 2 (or a third window) — test Go:**

```bash
curl -i http://127.0.0.1:8080/serve
```

| What you call | Port | What you get |
|---------------|------|----------------|
| `http://127.0.0.1:8081/fetch` | Rust **8081** | **200** + JSON; creates `data/posts.json` |
| `http://127.0.0.1:8081/health` | Rust **8081** | **200** health check |
| `http://127.0.0.1:8080/serve` | Go **8080** | **200** if file exists; **404** if not (see below) |

**404 body when the file is missing (exact spec):**

```json
{"error": "Data file not found. Please call the Rust /fetch API first."}
```

### Do not do this

| Mistake | Why it breaks |
|---------|----------------|
| `cd rust-fetch` then `cargo run` | Writes `rust-fetch/data/posts.json` — Go won’t see it |
| `cd go-serve` then `go run .` | Server looks for `go-serve/data/posts.json` — wrong path |
| Run `go run ./go-serve` **without** root `go.work` on a fresh clone | See **Go workspace** below |

### Go workspace (`go.work`)

The Go module lives in `go-serve/`, but we run commands from the **repo root** (same as Rust). The file **`go.work`** at the root tells Go where the module is. **It is committed** so clones work with:

```bash
go run ./go-serve
```

You do **not** need `go work init` after clone unless someone deleted `go.work`.

---

## What we are building

| Service | Stack | Port | Endpoint | Role |
|---------|--------|------|----------|------|
| **rust-fetch** | Axum (Rust) | **8081** | `GET /fetch` | Fetch posts 1 & 2 concurrently → write `data/posts.json` |
| **go-serve** | `net/http` (Go) | **8080** | `GET /serve` | Read `data/posts.json` → JSON response |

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
           data/posts.json   ← one file at repo root
```

### Folder layout

```
rust_go_assignment/
├── go.work                 # run Go from root (committed)
├── doc/
├── rust-fetch/             # Rust app (Step 3 — done)
├── go-serve/               # Go app (Step 4 — done)
│   ├── main.go
│   └── internal/
│       ├── constants/
│       └── handler/
└── data/
    └── posts.json          # created by Rust; gitignored
```

---

## What is implemented (status)

| Step | What | State |
|------|------|--------|
| 0–2 | Docs, scaffold, GitHub | **Done** |
| 3 | Rust `GET /fetch`, threads + blocking HTTP, pretty JSON to file + response | **Done** (optional **3.6** error-message polish) |
| 4 | Go `GET /serve`, read file, **G-6** 404, run from root + `go.work` | **Done** |
| 5 | Integration (**T-1**–**T-3**, **ACC-1**–**ACC-4**) | **Done** (optional **T-4**–**T-6**) |
| 6 | Submit public GitHub URL | **Next** |

**Last verified (2026-11-29):** From repo root — Rust `/fetch` **200** (2 posts) → Go `/serve` **200**; Go with no file → **404** + G-6. If Rust fails with *address already in use*, stop the old process on **8081** and run again (see setup guide).

Details and checkboxes: [doc/03-milestone-tracker.md](./doc/03-milestone-tracker.md).

---

## Build sequence (Steps 0–6)

| Step | Phase | What |
|------|-------|------|
| **0** | P0 | Requirements — **2nd** doc |
| **1** | P1 | Design — **3rd** doc |
| **2** | P2 | Scaffold |
| **3** | P3 | Rust `rust-fetch` |
| **4** | P4 | Go `go-serve` |
| **5** | P5 | Integration / acceptance |
| **6** | P6 | Submission |

Documents in order: **1st** README → **2nd** requirements → **4th** tracker → **3rd** design when needed.

---

## Clone and first build

```bash
git clone https://github.com/abdul-samad-ttn/rust-go-assignment.git
cd rust-go-assignment
cargo build --manifest-path rust-fetch/Cargo.toml
go build -C go-serve .                # optional compile check (from root)
```

**Windows PowerShell:** same commands; use `curl.exe` if `curl` is aliased. More detail: [doc/guides/setup-and-run.md](./doc/guides/setup-and-run.md).

---

## How we work on this repo

- Owner implements application code; assistants coach and update docs when asked.
- Keep **“You are here”** updated in the **4th** doc when a step finishes.

---

*Last updated: 2026-11-29 — Steps 3–5 happy path verified; root run commands + `go.work` documented.*