# Ollo Orca & Antigravity Tooling Registry

This folder is the shared map of installed **skills**, **plugins**, and **MCP servers** available on this workstation for **Antigravity** and **Orca (`Antigravity Chat` + `OpenCode` workers)** (`Codex` dipakai kembali hanya jika `codex login` aktif di akun ChatGPT Plus).

## How It Works With `plans/`

1. Every plan in `plans/*.md` starts with **Worker Assignments** (exact coordinator role + per-track `--agent`, `--model`, `--effort`, and `new-child` worktree name) and **Tooling Requirements** (`Skills`, `Plugins`, `MCPs`).
2. When the user says *"terapkan `plans/<name>.md`"*, the agent loads [apply-plan](../skills/apply-plan/SKILL.md), checks model/executor alignment + tooling readiness against:
   - [skills-plugins.md](skills-plugins.md)
   - [mcp-servers.md](mcp-servers.md)
3. **Pre-flight rule:**
   - **Never guess** an MCP server or plugin is active in the current harness. If a plan step needs an MCP marked `OFF` or `Antigravity-only` while running in OpenCode/Codex, either keep that step on Antigravity or ask the user to enable it before editing (`~/.config/opencode/opencode.json` sudah mengaktifkan `rust-anything`, `codegraph`, `ast-grep`, `context7`, `figcraft`, `coderabbit`, `dart-mcp-server`, dan `craft-anything`).
   - **Never guess worker models.** Untuk worker default `--agent opencode`, jangan kirim `--model` atau `--effort` agar Orca mengizinkan 1 langkah `--worktree new-child` dan OpenCode membaca default `~/.config/opencode/opencode.json` (`openai/gpt-6.2-sol` + `variant: "xhigh"`). Untuk eskalasi (`openai/gpt-6.2-astra`) atau fallback limit (`opencode/deepseek-v4.1-flash-free`, `opencode/mimo-v2.6-flash-free`, `opencode/big-pickle`) lewat CLI, gunakan alur 2 langkah (`orca worktree create` atau path child worktree existing, lalu `worker-start --worktree "path:<path>" --agent opencode --model <model>` tanpa `--effort`).
   - **Never copy global skills into the repo.** Keep global skills in user-level directories (`~/.agents/skills`, `~/.gemini/config/skills`, `~/.config/opencode/skills`, `~/.codex/skills`) so updates stay unified and context stays lean.
   - **Priority rule:** If any skill instruction (including `ponytail`) conflicts with [AGENTS.md](../../AGENTS.md), `AGENTS.md` wins (`ollo-core` isolation, Fluent `.ftl`, `tokens/*.json`, zero `.unwrap()`, `<800` lines).

## Ollo Model & Executor Roster (80 / 20 Split)

| Tier | Coordinator (Antigravity Chat) | Worker (`orca orchestration worker-start`) | Verified `--model` / Variant | When to Use |
| --- | --- | --- | --- | --- |
| **80% Reguler (Default)** | `Gemini 4 Neon` (`xhigh`) | `--agent opencode` *(omit `--model`/`--effort`; inherits `~/.config/opencode/opencode.json`)* | `openai/gpt-6.2-sol` (`variant: "xhigh"`) | Fitur Phase 1–3, HUD/media/shelf/UI/tokens/i18n rutin, integration wiring |
| **Fallback #1 (`gpt-6.2-sol` limit)** | `Gemini 4 Neon` (`xhigh`) | 2-step / existing worktree `--agent opencode --model opencode/deepseek-v4.1-flash-free` *(no `--effort`)* | `opencode/deepseek-v4.1-flash-free` (`variant: "high"`) | Saat `openai/gpt-6.2-sol` kena limit; utama untuk Rust & Kotlin |
| **Fallback #2 (`deepseek` padat/limit)** | `Gemini 4 Neon` (`xhigh`) | 2-step / existing worktree `--agent opencode --model opencode/mimo-v2.6-flash-free` *(tanpa thinking/effort)* | `opencode/mimo-v2.6-flash-free` *(tanpa effort/thinking)* | Saat `deepseek-v4.1-flash-free` padat/limit; cepat (309B MoE / 15B aktif, 1M context), cocok baca banyak file & UI Android |
| **Fallback #3 / Finisher** | `Gemini 4 Neon` (`xhigh`) *(ambil alih langsung)* | Release worker lama lalu Koordinator selesaikan di worktree coord / worker | `Gemini 4 Neon` | Jika masih mentok atau progres track sudah `>70%` (tinggal finishing, unit test, review, & Merge Gate sampai merge ke `main`) |
| **Jaring Pengaman Opsional (OpenCode)** | `Gemini 4 Neon` (`xhigh`) | 2-step / existing worktree `--agent opencode --model opencode/big-pickle` *(no `--effort`)* | `opencode/big-pickle` | Pilihan cadangan ringan terakhir di OpenCode bila seluruh fallback di atas tidak tersedia |
| **20% Eskalasi & Audit** | `Gemini 4 Carbon` (`xhigh` / `high`) | 2-step `--agent opencode --model openai/gpt-6.2-astra` *(existing worktree, no `--effort`; or Chat ACP `Xhigh`)* | `openai/gpt-6.2-astra` (`low..max` in Orca Chat ACP) | Spike GPU/compositor, bug sulit yang mentok di `Sol`, CWE Security Audit |

### Kapan Pakai `Carbon` vs `Astra`

- **Pakai `Gemini 4 Carbon` (Koordinator):** saat fase/fitur membuka arsitektur baru lintas-crate/lintas-OS, spike GPU/overlay (`DX12` / `Metal` / `Wayland`), bug sinkronisasi/`wgpu` device-lost yang rumit, atau review sign-off audit keamanan pra-rilis. Untuk koordinasi fitur harian Phase 1–3, cukup pakai `Gemini 4 Neon` (`xhigh`).
- **Pakai `openai/gpt-6.2-astra` (Worker `--agent opencode --model openai/gpt-6.2-astra` di worktree existing, atau pilih `GPT-6.2 Astra` + `Xhigh` di tab Chat `OpenCode`):** saat Track menyentuh DirectComposition DX12 / `zwlr_layer_shell_v1` / `NSPanel` / Android `AccessibilityService` passthrough / leak JNI-UniFFI, eskalasi kalau `gpt-6.2-sol` mentok, atau saat menjalankan checklist CWE Security Audit di `docs/orca-workflow.md` Section 4.

### Catatan Teknis `opencode` vs `opencode2` & `codex`

- **`--agent opencode` (Jalur Worker Utama saat ini):** memakai login ChatGPT Plus yang tersimpan di OpenCode (`OpenAI: stored`). Karena `~/.config/opencode/opencode.json` mengunci `"model": { "providerID": "openai", "model": "gpt-6.2-sol", "variant": "xhigh" }`, memanggil `worker-start --agent opencode --worktree new-child` tanpa `--model`/`--effort` berjalan 1 langkah sekaligus mengunci `xhigh` agar tidak turun ke `low`.
- **Saat butuh `--model` eksplisit di `--agent opencode` (misalnya fallback `opencode/deepseek-v4.1-flash-free`, `opencode/mimo-v2.6-flash-free`, `opencode/big-pickle`, atau eskalasi `openai/gpt-6.2-astra`):** Orca melarang `--worktree new-child` digabung `--model` serta menolak `--effort` pada OpenCode (`effort is unsupported`). Buat worktree child dulu via `orca worktree create --name <name> --parent-worktree current --json` (atau pakai ulang path worktree child yang sudah ada setelah worker yang terkena limit di-release), lalu panggil `orca orchestration worker-start --environment local --worktree "path:<worktree-path>" --agent opencode --model <model> --spec-file <brief.md>` tanpa `--effort`.
- **Menjaga `variant` pada `opencode`:** Untuk `opencode/deepseek-v4.1-flash-free`, `variant: "high"` dapat diset melalui tab Chat `OpenCode` (`Variant: High`), `opencode.cmd run -m opencode/deepseek-v4.1-flash-free#high`, atau sementara di `~/.config/opencode/opencode.json`. Untuk `opencode/mimo-v2.6-flash-free`, jalankan tanpa effort/thinking.
- **Aturan Finisher (`>70%`):** Saat worker terkena limit dengan progres track sudah melewati `~70%` (implementasi inti sudah tertulis dan tinggal melengkapi edge case, test, `ponytail-review`, atau Merge Gate), jangan membuang giliran re-brief panjang: release worker tersebut dan ambil alih langsung oleh Koordinator (`Gemini 4 Neon`) sampai lolos Merge Gate dan merge ke `main`.
- **`--agent opencode2`:** tidak dipakai untuk `worker-start --model`, karena Orca menolaknya (`capability_unsupported: Agent opencode2 does not support --model at launch`).
- **`--agent codex`:** sementara dicadangkan karena `~/.codex/auth.json` saat ini berada di plan `free` (`gpt-6-luna` / `gpt-5.6-luna`). Bila suatu saat `codex login` diisi akun ChatGPT Plus lagi, `--agent codex --model gpt-6.2-sol --effort xhigh` dapat dipakai langsung.
- **Cadangan non-Orca:** OpenCode CLI (`opencode.cmd` di PowerShell 5.1) atau desktop app OpenCode memakai config dan MCP yang sama secara langsung.
