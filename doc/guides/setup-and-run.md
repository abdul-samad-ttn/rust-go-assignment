# Setup, run, and troubleshooting (clone-friendly)

**Audience:** Anyone who clones this repo on a **new laptop** (Windows, macOS, or Linux) or CI.  
**Related:** **D-2** (paths), **NFR-2** (README/runbook), **3rd** doc §6.

**Design goal:** One repo, same steps everywhere — no OS-specific branches. Rust **rustls** avoids OpenSSL on all platforms; **cwd = repo root** keeps `data/posts.json` in the same place.

---

## Cross-platform summary

| OS | Install Rust / Go | Run services | Notes |
|----|-------------------|--------------|--------|
| **Linux** (Ubuntu, Fedora, Arch, …) | [rustup.rs](https://rustup.rs) + [go.dev/dl](https://go.dev/dl/) | Bash/Zsh — commands below | No `libssl-dev` needed with committed **rustls** `reqwest` |
| **macOS** (Intel or Apple Silicon) | Same installers; Xcode CLT often enough for Rust linker | Terminal.app / iTerm | Same `curl` URLs; firewall may prompt first run |
| **Windows** | rustup + Go MSI; **Visual Studio Build Tools** (C++ workload) for Rust | PowerShell or **Git Bash** | Use `curl.exe` if PowerShell aliases confuse; paths use `\` in Explorer but Rust/Go accept `data/posts.json` with forward slashes |

**Ports:** **8081** (Rust) and **8080** (Go) must be free on every OS. If something already listens, stop it or change constants (document in README if you change ports).

**Network:** `GET /fetch` calls **https://jsonplaceholder.typicode.com** — needs outbound HTTPS on any OS (corporate proxy may require extra config; not part of this assignment).

---

## Prerequisites

| Tool | Version (minimum) | Check |
|------|-------------------|--------|
| **Rust** | 1.78+ (edition 2024 in `rust-fetch`) | `rustc --version` |
| **Cargo** | comes with Rust | `cargo --version` |
| **Go** | 1.22+ (for `GET` method on `ServeMux`) | `go version` |
| **curl** | any | manual tests **T-1**–**T-6** |

**Not required** for a normal build: `libssl-dev`, `pkg-config`, or system OpenSSL — see **§ Rust TLS** below.

---

## Clone and first build

Works the same in **Git Bash**, **WSL**, **macOS Terminal**, and **Linux** shells:

```bash
git clone https://github.com/abdul-samad-ttn/rust-go-assignment.git
cd rust-go-assignment

# Rust service
cargo build --manifest-path rust-fetch/Cargo.toml

# Go service
cd go-serve && go build && cd ..
```

**Windows (PowerShell)** — same logic, use `\` only if your shell requires it for `cd`:

```powershell
git clone https://github.com/abdul-samad-ttn/rust-go-assignment.git
cd rust-go-assignment
cargo build --manifest-path rust-fetch\Cargo.toml
go build .\go-serve\
```

**First Rust build** on any OS may take several minutes (downloads crates). Later builds are fast.

---

## How to run (recommended: repo root as cwd)

**D-2:** `data/posts.json` is resolved relative to the **repository root**. Start both services from the root so paths stay the same on every machine.

**Terminal 1 — Rust (port 8081):**

```bash
cd rust_go_assignment   # repo root
cargo run --manifest-path rust-fetch/Cargo.toml
```

**Terminal 2 — Go (port 8080):**

```bash
cd rust_go_assignment
go run ./go-serve
```

**Manual smoke test** (all platforms):

```bash
curl -i http://127.0.0.1:8081/fetch
curl -i http://127.0.0.1:8081/health
curl -i http://127.0.0.1:8080/serve
```

On **Windows PowerShell**, if `curl` is an alias, use `curl.exe` explicitly.

### File path **D-2** on every OS

Rust writes **`data/posts.json`** at repo root (**Step 3.5** done). Path in code: **`data/posts.json`** relative to **cwd** (forward slashes are fine on Windows in Rust/Go). **Always start** both servers with **cwd = repo root** as above so `data/` lands next to `rust-fetch/` and `go-serve/`, not inside a crate folder.

**Optional:** WSL on Windows — clone and run **inside Linux** (WSL); treat as Linux row in the table above.

---

## Rust TLS (`reqwest` and HTTPS)

### Problem we hit (2026-11-29)

`cargo build` failed on **`openssl-sys`**: missing **`pkg-config`** and/or **`libssl-dev`** on Linux when `reqwest` used its **default** native TLS (OpenSSL).

### Decision (portable default)

`rust-fetch/Cargo.toml` uses **reqwest** with **`rustls-tls`** and **`default-features = false`**. HTTPS to JSONPlaceholder works **without** installing OpenSSL development packages on **Linux, macOS, or Windows**.

| Approach | When to use |
|----------|-------------|
| **rustls** (this repo) | **Default** — portable clones on any OS |
| **native TLS + OpenSSL** | Only if you change `Cargo.toml` — then **Linux:** `pkg-config` + `libssl-dev`; **macOS:** Homebrew `openssl@3`; **Windows:** vcpkg/OpenSSL — avoid unless you have a reason |

If you see `Could not find directory of OpenSSL installation` (or `openssl-sys` on Windows/macOS), stay on **rustls** in the committed `Cargo.toml`.

---

## Common build / run issues

| Symptom | Likely cause | Fix |
|---------|----------------|-----|
| `openssl-sys` / `pkg-config` errors | reqwest using native TLS | Use committed **rustls** `reqwest` features; or install `pkg-config` + `libssl-dev` |
| `error: could not find \`mod\` ...` | Rust module not declared in `main.rs` | Each `src/foo/` folder needs `mod.rs` + `mod foo;` in `main.rs` |
| `use of moved value: router` | Axum `.route` consumes `Router` | Chain `.route(...).route(...)` and **return** the result; do not reuse old `router` |
| `Handler` not implemented | Sync handler or wrong return type | Use `pub async fn` and a type Axum accepts (`&str`, `Json<T>`, etc.) |
| Go **404** on `/serve` with correct URL | No `data/posts.json` yet | Run Rust `GET /fetch` first (**G-6** when file missing) |
| `data/posts.json` in wrong place | cwd not repo root | Run commands from **§ How to run** |
| Accidental binary in `go-serve/` | `go build` default name from module path | Use `go build -o bin/go-serve` or `go run .`; see root `.gitignore` |
| `link.exe` / `lld` not found (**Windows**) | Rust MSVC toolchain without C++ build tools | Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) → “Desktop development with C++” |
| `permission denied` on `data/posts.json` (**any OS**) | Read-only folder or antivirus lock | Fix folder permissions; see **R-E6** / **G-E2** |
| Firewall blocks **8080** / **8081** | OS security prompt declined | Allow the app or test only via `127.0.0.1` on localhost |

---

## Go module path

Module in `go-serve/go.mod` should **not** include `.git` (that was a mistaken remote URL). Preferred:

```text
module github.com/abdul-samad-ttn/rust-go-assignment/go-serve
```

Local-only is also fine: `module go-serve`.

---

## What we document elsewhere

| Topic | Doc |
|-------|-----|
| Requirements **R-x**, **G-x** | **2nd** `doc/01-requirements.md` |
| Error matrix **R-E*** | **3rd** `doc/02-design.md` §4 |
| Task checklists | **4th** `doc/03-milestone-tracker.md` |
| IDs and abbreviations | `doc/04-glossary-and-ids.md` |

---

*Last updated: 2026-11-29 — cross-platform runbook; rustls for Windows / macOS / Linux clones.*