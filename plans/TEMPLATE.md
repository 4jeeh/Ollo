# Plan: <Judul Fase atau Fitur>

- **Status:** `Draft | Ready | In Progress | Done`
- **Execution Mode:** `orca-workers | inline`
- **Base Branch:** `main`
- **Target Branch / Worktree:** `<misal: feat/nama-fitur atau phase1-coord>`

### Cara Buka Chat Baru di Orca (Isi Sebelum Mulai)
- **Nama Worktree / Tab Chat Koordinator:** `<misal: phase2-coord>` (buat dari `main`)
- **Pilih Model Koordinator di Chat UI:** `Gemini 4 Neon` (`xhigh`) *(ganti `Gemini 4 Carbon` hanya bila fase butuh arsitektur lintas-OS/spike GPU/audit pra-rilis)*
- **Worker Otomatis yang Dipanggil:**
  - Track A: `<phase>-<scope>-a` -> `--agent opencode` (`openai/gpt-6.2-sol`, `xhigh` dari `~/.config/opencode/opencode.json`)
  - Track B: `<phase>-<scope>-b` -> `--agent opencode` (`openai/gpt-6.2-sol`, `xhigh` dari `~/.config/opencode/opencode.json`)
  - **Urutan Fallback jika `gpt-6.2-sol` limit:** `vikey/anthropic/claude-opus-5.5` *(Vikey Claude tanpa pemangkasan; cadangan `vikey/anthropic/claude-sonnet-5.5`)* -> jika saldo Vikey habis: `opencode/deepseek-v4.1-flash-free` (`variant: high`, Rust & Kotlin) -> `opencode/mimo-v2.6-flash-free` (tanpa effort/thinking, cepat, 1M context, baca banyak file / UI Android) -> Finisher `Gemini 4 Neon` bila progres sudah `>70%` / masih mentok (opsional terakhir di OpenCode: `opencode/big-pickle`).
- **Prompt Awal:** `Terapkan @plans/<nama-file>.md`

---

## Worker Assignments (Eksekutor & Model per Track)

> Default rutin (80%): **Koordinator `Gemini 4 Neon` (`xhigh`)** + **Worker `--agent opencode`** (tanpa `--model`/`--effort` saat `worker-start`, agar Orca membuat `--worktree new-child` dalam 1 langkah dan memakai default `~/.config/opencode/opencode.json`: `openai/gpt-6.2-sol` + `variant: "xhigh"`).
> Fallback limit `gpt-6.2-sol` (lihat `.agents/tooling/README.md`): `#1` `vikey/anthropic/claude-opus-5.5` (Vikey Claude tanpa pemangkasan; cadangan `vikey/anthropic/claude-sonnet-5.5`) -> `#2` bila saldo Vikey habis: `opencode/deepseek-v4.1-flash-free` (`variant: "high"`, Rust & Kotlin) -> `opencode/mimo-v2.6-flash-free` (tanpa effort/thinking, cepat, 1M context untuk baca banyak file / UI Android) -> `#3 / Finisher` ambil alih langsung oleh Koordinator `Gemini 4 Neon` bila progres sudah `>70%` / masih mentok sampai Merge Gate & merge ke `main` (cadangan opsional terakhir di OpenCode: `opencode/big-pickle`).
> Pakai **eskalasi (20%)** hanya bila perlu: **`Gemini 4 Carbon`** sebagai Koordinator untuk arsitektur lintas-OS/spike GPU/review audit pra-rilis, dan **`--agent opencode --model openai/gpt-6.2-astra`** (atau `vikey/anthropic/claude-opus-5.5` bila ChatGPT Plus limit; 2 langkah: `orca worktree create` dulu lalu `worker-start --worktree "path:<path>"` tanpa `--effort`, atau lewat tab Chat `OpenCode`) untuk bug compositor/DX12/Wayland/`NSPanel`/JNI sulit atau saat CWE Security Audit (`docs/orca-workflow.md`).
> *(Catatan: gunakan `--agent codex --model gpt-6.2-sol --effort xhigh` hanya bila `codex` CLI sedang login ke akun ChatGPT Plus.)*

| Scope / Track | Role | `--agent` | `--model` | `--effort` | Worktree Name (`new-child`) | Tujuan Utama |
| --- | --- | --- | --- | --- | --- | --- |
| **Step 0 & Merge** | Koordinator / Eksekutor Utama | *(chat Orca aktif)* | `Gemini 4 Neon` (`Carbon` jika spike/audit) | `xhigh` | *(coord worktree)* | Shared contracts, dispatch, review, Merge Gate |
| **Track A** | Worker A (`sol-a`) | `opencode` | `config default` (`openai/gpt-6.2-sol`, atau `--model openai/gpt-6.2-astra` 2-step jika spike/audit) | `config variant: xhigh` *(omit CLI `--effort`)* | `<phase>-<scope>-a` | `<ringkasan tugas Track A>` |
| **Track B** | Worker B (`sol-b`) | `opencode` | `config default` (`openai/gpt-6.2-sol`) | `config variant: xhigh` *(omit CLI `--effort`)* | `<phase>-<scope>-b` | `<ringkasan tugas Track B>` |

---

## Tooling Requirements (Dibaca Otomatis Sebelum Mulai)

> Agent wajib mengecek daftar ini terhadap [.agents/tooling/skills-plugins.md](../.agents/tooling/skills-plugins.md) dan [.agents/tooling/mcp-servers.md](../.agents/tooling/mcp-servers.md).

| Kategori | Nama Tool | Wajib / Opsional | Harness | Tujuan di Plan Ini |
| --- | --- | --- | --- | --- |
| **Skills** | `apply-plan`, `ponytail`, `verification-before-completion` | Wajib | Antigravity + OpenCode | Eksekusi terstruktur, anti-bloat, verifikasi akhir |
| **Skills** | `<misal: test-driven-development, systematic-debugging>` | Opsional | Antigravity + OpenCode | `<alasan>` |
| **Plugins** | `<misal: android-cli-plugin / coderabbit>` | Opsional | `<Antigravity / OpenCode>` | `<alasan>` |
| **MCP Servers** | `rust-anything`, `codegraph`, `ast-grep`, `context7` | Wajib | Antigravity + OpenCode | Analisis Rust, call-graph, pencarian AST, docs API |
| **MCP Servers** | `<misal: rive / earshot / effectcraft>` | `<Wajib / Opsional>` | Antigravity Only | Jika tidak aktif di OpenCode/worker, beritahu user atau kerjakan di Antigravity Chat |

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
- [ ] `~/.config/opencode/opencode.json` tetap mengunci `"model": { "providerID": "openai", "model": "gpt-6.2-sol", "variant": "xhigh" }` sebelum dispatch worker `--agent opencode`
- [ ] Semua MCP wajib di tabel Tooling Requirements terverifikasi aktif di harness yang dipakai (`opencode.cmd mcp list` / Antigravity)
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
