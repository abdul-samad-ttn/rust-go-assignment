# Setup, run, and troubleshooting (clone-friendly)

**Who this is for:** Anyone cloning the repo — developers, reviewers, or evaluators — on **Linux, macOS, or Windows**.

**One rule everywhere:** Open a terminal in the **repo root** (the folder named `rust_go_assignment` or `rust-go-assignment` after clone). Both apps use the path `data/posts.json` relative to **that** folder.

---

## Simple workflow (read this first)

```text
1. Start Rust server  (port 8081)  — leave it running
2. Call GET /fetch once            — creates data/posts.json
3. Start Go server     (port 8080) — leave it running
4. Call GET /serve                 — returns the file as JSON
```

Rust and Go are **two separate programs**. They do not call each other over HTTP. They only share the file on disk.

---

## Prerequisites

| Tool | Minimum | Check |
|------|---------|--------|
| **Rust** | 1.78+ | `rustc --version` |
| **Cargo** | (with Rust) | `cargo --version` |
| **Go** | 1.22+ (`GET` on `ServeMux`) | `go version` |
| **curl** | any | for smoke tests |

Install Rust: [rustup.rs](https://rustup.rs) · Install Go: [go.dev/dl](https://go.dev/dl/)

**Ports:** **8081** (Rust) and **8080** (Go) must be free.  
**Network:** Rust `/fetch` needs HTTPS to `jsonplaceholder.typicode.com`.

---

## Clone (first time)

```bash
git clone https://github.com/abdul-samad-ttn/rust-go-assignment.git
cd rust-go-assignment
```

Optional compile check (still from repo root):

```bash
cargo build --manifest-path rust-fetch/Cargo.toml
go build -C go-serve .
```

First Rust build may take several minutes (downloads crates).

---

## Run the servers (official commands)

All commands below assume your shell’s current directory is the **repo root**.

### Terminal 1 — Rust (port 8081)

```bash
cargo run --manifest-path rust-fetch/Cargo.toml
```

Leave this terminal open. You should see the server listening on **8081**.

### Terminal 2 — populate data, then Go (port 8080)

```bash
curl -i http://127.0.0.1:8081/fetch
go run ./go-serve
```

Leave this terminal open. You should see Go listening on **8080**.

### Test both endpoints

```bash
curl -i http://127.0.0.1:8081/health
curl -i http://127.0.0.1:8080/serve
```

**Expected:**

| Call | If `data/posts.json` exists? | Result |
|------|------------------------------|--------|
| `/fetch` | (network OK) | **200**, file written/updated at repo root |
| `/serve` | No | **404** + JSON error (G-6) |
| `/serve` | Yes | **200** + JSON array of posts |

Check the file:

```bash
ls -la data/posts.json
cat data/posts.json
```

---

## Why `go.work` is at the repo root

| Piece | Location |
|-------|----------|
| Go module (`go.mod`) | `go-serve/` |
| Where we run `go run` | **Repo root** (same as `cargo run --manifest-path`) |
| How Go finds the module from root | Root file **`go.work`** (committed in git) |

**Correct:**

```bash
cd rust_go_assignment
go run ./go-serve
```

**Wrong for normal use:**

```bash
cd go-serve
go run .
```

The second option changes the working directory so `data/posts.json` is looked up in the wrong place.

If `go run ./go-serve` fails with *“cannot find main module”*, ensure `go.work` exists at the repo root (it should after clone). Do **not** run `go mod init` at the repo root unless you know you need a second module.

---

## Rust project note (`cargo` from root)

Rust’s project is in `rust-fetch/`. From the repo root we use:

```bash
cargo run --manifest-path rust-fetch/Cargo.toml
```

That keeps the current directory at the root so `data/posts.json` is written next to `rust-fetch/` and `go-serve/`, not inside `rust-fetch/`.

---

## Cross-platform tips

| OS | Notes |
|----|--------|
| **Linux** | Commands as written; no OpenSSL dev packages needed (Rust uses **rustls**) |
| **macOS** | Same; firewall may ask to allow incoming on first run |
| **Windows** | PowerShell or Git Bash; use `curl.exe` if needed; install [VS Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) for Rust if linker errors appear |

---

## Rust TLS (why clones build without OpenSSL)

`rust-fetch` uses **reqwest** with **`rustls-tls`** so HTTPS works without installing `libssl-dev` on Linux. If you see `openssl-sys` errors, use the committed `Cargo.toml` (do not switch to native TLS unless you intend to).

---

## Verified integration (2026-11-29)

Run from **repo root** in this order; results below were checked manually:

| Step | Command | Result |
|------|---------|--------|
| 1 | `cargo run --manifest-path rust-fetch/Cargo.toml` | Server on **8081** |
| 2 | `curl -i http://127.0.0.1:8081/fetch` | **200**; JSON array length **2** |
| 3 | `go run ./go-serve` | Server on **8080** |
| 4 | `curl -i http://127.0.0.1:8080/serve` | **200**; body matches `data/posts.json` |

**Before fetch:** `curl -i http://127.0.0.1:8080/serve` → **404** + G-6 JSON (see **1st** README).

---

## Common problems

| Symptom | Cause | Fix |
|---------|--------|-----|
| Go: *cannot find main module* at repo root | Missing `go.work` | Pull latest; file should be at repo root |
| Go **404** on `/serve` but Rust ran | File in wrong folder | Re-run Rust from **repo root** with `--manifest-path`; check `ls data/posts.json` at root |
| `data/posts.json` under `rust-fetch/` | Ran `cargo run` inside `rust-fetch/` | Use `cargo run --manifest-path rust-fetch/Cargo.toml` from root |
| Go **404** after starting from `go-serve/` | Wrong cwd | Stop server; start with `go run ./go-serve` from **root** |
| `Address already in use` / port **8081** (Rust) | Previous `rust-fetch` still running | Stop it or `npx kill-port 8081`; then `cargo run --manifest-path` again |
| Port already in use (**8080** Go) | Old Go server still running | Stop the process on 8080 or 8081 (e.g. `npx kill-port 8080`) |
| `structure field userId should have a snake case name` (Rust) | JSON uses camelCase `userId` | Harmless warning; optional fix with `user_id` + `serde(rename)` (**3.6**) |
| `openssl-sys` / `pkg-config` (Rust) | Native TLS | Use repo’s rustls `reqwest` setup |
| Firewall blocks localhost | OS prompt declined | Use `127.0.0.1` URLs as in this doc |

---

## Where to read more

| Topic | Document |
|-------|----------|
| Requirements **R-x**, **G-x** | [01-requirements.md](../01-requirements.md) |
| Errors **R-E***, **G-E*** | [02-design.md](../02-design.md) §4 |
| Task checklists | [03-milestone-tracker.md](../03-milestone-tracker.md) |
| Overview | [README.md](../../README.md) |

---

*Last updated: 2026-11-29 — Steps 3–5 happy path verified; root run commands, `go.work`, integration table.*