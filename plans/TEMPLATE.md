# Plan: <Judul Fase atau Fitur>

- **Status:** `Draft | Ready | In Progress | Done`
- **Execution Mode:** `orca-workers | inline`
- **Base Branch:** `main`
- **Target Branch / Worktree:** `<misal: feat/nama-fitur atau phase1-coord>`

---

## Worker Assignments (Eksekutor & Model per Track)

> Default rutin (80%): **Koordinator `Gemini 4 Neon` (`xhigh`)** + **Worker `codex / gpt-6.2-sol / xhigh`**.
> Pakai **eskalasi (20%)** hanya bila perlu: **`Gemini 4 Carbon`** sebagai Koordinator untuk arsitektur lintas-OS/spike GPU/review audit pra-rilis, dan **`gpt-6.2-astra` (`xhigh`)** sebagai Worker untuk bug compositor/DX12/Wayland/`NSPanel`/JNI sulit atau saat CWE Security Audit (`docs/orca-workflow.md`).

| Scope / Track | Role | `--agent` | `--model` | `--effort` | Worktree Name (`new-child`) | Tujuan Utama |
| --- | --- | --- | --- | --- | --- | --- |
| **Step 0 & Merge** | Koordinator / Eksekutor Utama | *(chat Orca aktif)* | `Gemini 4 Neon` (`Carbon` jika spike/audit) | `xhigh` | *(coord worktree)* | Shared contracts, dispatch, review, Merge Gate |
| **Track A** | Worker A | `codex` | `gpt-6.2-sol` (`gpt-6.2-astra` jika spike/audit) | `xhigh` | `<phase>-<scope>-a` | `<ringkasan tugas Track A>` |
| **Track B** | Worker B | `codex` | `gpt-6.2-sol` | `xhigh` | `<phase>-<scope>-b` | `<ringkasan tugas Track B>` |

---

## Tooling Requirements (Dibaca Otomatis Sebelum Mulai)

> Agent wajib mengecek daftar ini terhadap [.agents/tooling/skills-plugins.md](../.agents/tooling/skills-plugins.md) dan [.agents/tooling/mcp-servers.md](../.agents/tooling/mcp-servers.md).

| Kategori | Nama Tool | Wajib / Opsional | Harness | Tujuan di Plan Ini |
| --- | --- | --- | --- | --- |
| **Skills** | `apply-plan`, `ponytail`, `verification-before-completion` | Wajib | Antigravity + Codex | Eksekusi terstruktur, anti-bloat, verifikasi akhir |
| **Skills** | `<misal: test-driven-development, systematic-debugging>` | Opsional | Antigravity + Codex | `<alasan>` |
| **Plugins** | `<misal: android-cli-plugin / coderabbit>` | Opsional | `<Antigravity / Codex>` | `<alasan>` |
| **MCP Servers** | `rust-anything`, `codegraph`, `ast-grep`, `context7` | Wajib | Antigravity + Codex | Analisis Rust, call-graph, pencarian AST, docs API |
| **MCP Servers** | `<misal: figcraft / rive / earshot / coderabbit>` | `<Wajib / Opsional>` | Antigravity Only | Jika saat ini jalan di Codex, beritahu user atau kerjakan di Antigravity Chat |

---

## File Ownership Boundaries

- **Shared Contracts (Sequential: dikerjakan Koordinator dulu sebelum paralel):**
  - `<misal: tokens/*.json, crates/ollo-core/src/state/*, crates/ollo-ffi/src/lib.rs>`
- **Track A (`sol-a`) Allowed Paths:**
  - `<path>`
- **Track B (`sol-b`) Allowed Paths:**
  - `<path>`
- **Forbidden Paths (Untuk Worker):**
  - `<path di luar kepemilikan track masing-masing>`

---

## Pre-Flight Checklist

- [ ] Working tree bersih dan `main` lulus `check-guards` + `cargo test --workspace`
- [ ] Semua MCP wajib di tabel Tooling Requirements terverifikasi aktif di harness yang dipakai
- [ ] Skill relevan sudah dibaca sebelum menulis kode

---

## Langkah Eksekusi

### Step 1: <Nama Langkah>
- [ ] `<detail tugas spesifik & batasan>`

### Step 2: <Nama Langkah>
- [ ] `<detail tugas spesifik & batasan>`

---

## Mandatory Merge Gate

- [ ] `python scripts/gen-tokens.py --check`
- [ ] `powershell -ExecutionPolicy Bypass -File .\scripts\check-guards.ps1` (Windows) / `./scripts/check-guards.sh` (Unix)
- [ ] `cargo fmt --all --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] `cargo run -p ollo-desktop -- --selftest`
- [ ] `<cek platform spesifik atau --render-preview + inspeksi visual bila ada perubahan UI>`
- [ ] Jalankan `ponytail-review` pada diff sebelum merge ke `main`
