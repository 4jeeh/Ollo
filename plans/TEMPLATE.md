# Plan: <Judul Fase atau Fitur>

- **Status:** `Draft | Ready | In Progress | Done`
- **Execution Mode:** `orca-workers | inline`
- **Base Branch:** `main`
- **Target Branch / Worktree:** `<misal: feat/nama-fitur atau phase1-coord>`

### Cara Buka Chat Baru di Orca (Isi Sebelum Mulai)
- **Nama Worktree / Tab Chat Koordinator:** `<misal: phase2-coord>` (buat dari `main`)
- **Pilih Model Koordinator di Chat UI:** `Gemini 4 Neon` (`xhigh`) *(ganti `Gemini 4 Carbon` hanya bila fase butuh arsitektur lintas-OS/spike GPU/audit pra-rilis)*
- **Worker Otomatis yang Dipanggil:**
  - Track A: `<phase>-<scope>-a` -> `--agent opencode` (`openai/gpt-6.3-astra-fast`, `xhigh` dari `~/.config/opencode/opencode.json`)
  - Track B: `<phase>-<scope>-b` -> `--agent opencode` (`openai/gpt-6.3-astra-fast`, `xhigh` dari `~/.config/opencode/opencode.json`)
  - **Urutan Fallback jika ChatGPT Business limit:** `vikey/anthropic/claude-opus-5.5` *(Vikey Claude tanpa pemangkasan; cadangan `vikey/anthropic/claude-sonnet-5.5`)* -> jika saldo Vikey habis: NVIDIA NIM Free (`nvidia/nvidia/nemotron-3-ultra-550b-a55b` untuk Rust/logika berat -> `nvidia/minimaxai/minimax-m3.1-flash` / `nvidia/z-ai/glm-5.3-flash` untuk UI/Android/tool-call cepat) -> OpenCode Free bila NVIDIA kena limit (`opencode/deepseek-v4.1-flash-free` -> `opencode/mimo-v2.6-flash-free` -> `opencode/big-pickle`) -> Finisher `Gemini 4 Neon` bila progres sudah `>70%`.
- **Prompt Awal:** `Terapkan @plans/<nama-file>.md`

---

## Worker Assignments (Eksekutor & Model per Track)

> Default rutin (80%): **Koordinator `Gemini 4 Neon` (`xhigh`)** + **Worker `--agent opencode`** (tanpa `--model`/`--effort` saat `worker-start`, agar Orca membuat `--worktree new-child` dalam 1 langkah dan memakai default `~/.config/opencode/opencode.json`: `openai/gpt-6.3-astra-fast` + `variant: "xhigh"` — promo `1.5x` Business tanpa penalti kuota sampai 31 Des 2026 & kuota 3x lipat).
> Fallback limit OpenAI (lihat `.agents/tooling/README.md`): `#1` `vikey/anthropic/claude-opus-5.5` (Vikey Claude tanpa pemangkasan; cadangan `vikey/anthropic/claude-sonnet-5.5`) -> `#2` bila saldo Vikey habis: NVIDIA NIM Free (`nvidia/nvidia/nemotron-3-ultra-550b-a55b` untuk Rust/reasoning -> `nvidia/minimaxai/minimax-m3.1-flash` / `nvidia/z-ai/glm-5.3-flash` untuk Kotlin/UI cepat; hindari `kimi-k3.1-pro` kecuali darurat) -> OpenCode Free bila NVIDIA kena ~40 RPM (`opencode/deepseek-v4.1-flash-free` `high` -> `opencode/mimo-v2.6-flash-free` -> `opencode/big-pickle`) -> `#3 / Finisher` ambil alih langsung oleh Koordinator `Gemini 4 Neon` bila progres sudah `>70%` / masih mentok sampai Merge Gate & merge ke `main`.
> Pakai **eskalasi (20%)** hanya bila perlu: **`Gemini 4 Carbon`** sebagai Koordinator untuk arsitektur lintas-OS/spike GPU/review audit pra-rilis, dan **`openai/gpt-6.3-astra` dengan `variant: "max"`** (via Chat ACP `OpenCode` -> `Max`, `opencode.json`, atau `--model openai/gpt-6.3-astra` 2-step; atau `vikey/anthropic/claude-opus-5.5` bila ChatGPT limit) untuk bug compositor/DX12/Wayland/`NSPanel`/JNI sulit atau saat CWE Security Audit (`docs/orca-workflow.md`).
> *(Catatan: PATH `codex` CLI masih `0.174.0` yang menolak `gpt-6.3-astra`; tetap pakai `--agent opencode` di Orca kecuali PATH `codex` diperbarui ke `>=0.177.1`.)*

| Scope / Track | Role | `--agent` | `--model` | `--effort` | Worktree Name (`new-child`) | Tujuan Utama |
| --- | --- | --- | --- | --- | --- | --- |
| **Step 0 & Merge** | Koordinator / Eksekutor Utama | *(chat Orca aktif)* | `Gemini 4 Neon` (`Carbon` jika spike/audit) | `xhigh` | *(coord worktree)* | Shared contracts, dispatch, review, Merge Gate |
| **Track A** | Worker A | `opencode` | `config default` (`openai/gpt-6.3-astra-fast`, atau `--model openai/gpt-6.3-astra` + `max` jika spike/audit) | `config variant: xhigh` *(omit CLI `--effort`)* | `<phase>-<scope>-a` | `<ringkasan tugas Track A>` |
| **Track B** | Worker B | `opencode` | `config default` (`openai/gpt-6.3-astra-fast`) | `config variant: xhigh` *(omit CLI `--effort`)* | `<phase>-<scope>-b` | `<ringkasan tugas Track B>` |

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
- [ ] `~/.config/opencode/opencode.json` tetap mengunci `"model": { "providerID": "openai", "model": "gpt-6.3-astra-fast", "variant": "xhigh" }` sebelum dispatch worker `--agent opencode` (ubah ke non-fast `gpt-6.3-astra` setelah promo 31 Des 2026 jika perlu)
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
