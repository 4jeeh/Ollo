# Plan: <Judul Fase atau Fitur>

- **Status:** `Draft | Ready | In Progress | Done`
- **Execution Mode:** `orca-workers | inline`
- **Base Branch:** `main`
- **Target Branch / Worktree:** `<misal: feat/nama-fitur atau phase0-coord>`
- **Coordinator Model:** `Gemini 4 Neon` (atau `Gemini 4 Carbon` untuk spike OS/GPU & audit)
- **Worker Split:** `<Single Agent | sol-a + sol-b paralel via codex>`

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

- **Shared Contracts (Sequential — dikerjakan Koordinator dulu sebelum paralel):**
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
