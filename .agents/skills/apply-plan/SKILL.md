---
name: apply-plan
description: Execute an Ollo plan file in plans/ with automatic skill, plugin, and MCP pre-flight resolution, Orca worktree coordination, and Merge Gate verification. Use whenever the user says terapkan plan, jalankan plan, apply plan, or references a plan markdown file.
---

# Apply Plan (Ollo Workflow)

Run any plan in `plans/*.md` cleanly without missing required tools or breaking `AGENTS.md` boundaries.

## 1. Load Plan & Project Context

1. Read the requested plan file (e.g., `plans/phase-0.md`).
2. Read `AGENTS.md` (mandatory architecture boundaries, anti-code-slop invariants, Merge Gate).
3. Consult `.agents/tooling/skills-plugins.md` and `.agents/tooling/mcp-servers.md`.

## 2. Pre-Flight Check (Mandatory Before Step 1)

Inspect the plan's **Worker Assignments** and **Tooling Requirements** tables:

1. **Executor & Model Check:**
   - Confirm who the plan assigns as **Coordinator / Eksekutor Utama** (for example `Gemini 4 Neon` for regular phases vs `Gemini 4 Carbon` for OS/GPU spikes or CWE audits) and which `--agent` / `--model` / `--effort` each Track uses.
   - If your current Coordinator session clearly differs from a heavy requirement (e.g. plan says `Gemini 4 Carbon` for a critical GPU/security gate while running on a light model), flag this to the user before proceeding.
   - Follow the plan's `Worker Assignments` table cleanly:
     - When `--agent` is `opencode` and the table specifies `config default` (`openai/gpt-6.3-astra-fast` + `variant: "xhigh"`): verify `~/.config/opencode/opencode.json` still pins `openai/gpt-6.3-astra-fast` + `variant: "xhigh"` (and run `opencode.cmd debug config` if changed recently), then **omit `--model` and `--effort`** on `worker-start` so Orca creates `--worktree new-child` in 1 step and OpenCode uses the configured `xhigh` default.
     - When `--agent` is `opencode` with an explicit track efficiency, escalation, or fallback `--model` (such as `openai/gpt-6.2-sol-fast` with `reasoningEffort: "high"` in `Ollo/opencode.json`, `openai/gpt-6.3-astra`, `vikey/anthropic/claude-opus-5.5`, `vikey/anthropic/claude-sonnet-5.5`, `nvidia/nvidia/nemotron-3-ultra-550b-a55b`, `nvidia/minimaxai/minimax-m3.1-flash`, `nvidia/z-ai/glm-5.3-flash`, `opencode/deepseek-v4.1-flash-free`, `opencode/mimo-v2.6-flash-free`, or `opencode/big-pickle`): Orca requires an **existing worktree** and rejects `--effort` (`effort is unsupported`). Create the child worktree first (`ORCA worktree create --name <worktree-name> --parent-worktree current --json`) or reuse the settled limited worker's child worktree path, then omit `--effort` on `worker-start --worktree "path:<path>" --model <model>`.
       - If the OpenAI worker hits usage limit mid-track: inspect existing worktree progress first (`worker-read` / `git status` / `git diff`). If progress is already `>70%` (only finishing, tests, review, or Merge Gate left), apply **Fallback #3 / Finisher**: release the limited worker and finish directly as Coordinator (`Gemini 4 Neon`) until Merge Gate passes and merges to `main`.
       - Otherwise, continue in the same child worktree along the verified ladder in `.agents/tooling/README.md`: **Fallback #1 (Vikey Claude only, no history trimming)** `vikey/anthropic/claude-opus-5.5` (backup `vikey/anthropic/claude-sonnet-5.5`; never `vikey/agent-coding`). If Vikey balance runs out (`402` / empty), fall back to **Fallback #2 (NVIDIA NIM Free -> OpenCode Free)**: `nvidia/nvidia/nemotron-3-ultra-550b-a55b` (Rust & reasoning), then `nvidia/minimaxai/minimax-m3.1-flash` or `nvidia/z-ai/glm-5.3-flash` (fast UI/Kotlin/tool-calls; avoid `nvidia/moonshotai/kimi-k3.1-pro` due to frequent `503 Overloaded` queue limits), and if NVIDIA hits ~40 RPM (`429`), use `opencode/deepseek-v4.1-flash-free` (`high`) -> `opencode/mimo-v2.6-flash-free` -> `opencode/big-pickle`.
     - For `codex`, keep `--agent opencode` as default in Orca unless PATH `codex` is upgraded from `0.174.0` to `>=0.177.1` (older `0.174.0` rejects `gpt-6.3-astra`).
2. **Skills:** Load (`read_file`) every skill needed for the active step so its instructions are followed, not guessed.
   - Keep `Ollo/AGENTS.md` as higher priority if any skill guideline conflicts (for example, `ponytail` simplicity must never bypass `ollo-core` isolation, Fluent `.ftl`, `tokens/*.json`, or 800/1000-line limits).
3. **MCP Servers & Plugins:** Check availability in the current harness (`Antigravity`, `OpenCode` via `~/.config/opencode/opencode.json`, or `Orca Codex`).
   - If a required MCP/plugin is `disabled: true` / `enabled = false` or unavailable in the worker harness:
     - **Do not fake or silently skip** the step.
     - Tell the user which MCP/plugin needs to be enabled (or route that step to `Antigravity Chat`).
4. **Git / Worktree Safety:**
   - Check current branch (`git status -sb`). Never implement large worker feature sets directly on dirty branches when the plan specifies `new-child` worker worktrees.

## 3. Execute Plan

Determine execution mode from the plan's `Execution Mode` / `Worker Assignments` metadata (unless the user explicitly overrides with *"inline"* or *"kerjakan sendiri"*):

- **Mode A: `orca-workers` (Coordinator in Orca):**
  1. Resolve the Orca executable (`ORCA_CLI_COMMAND` env var if set, else `orca`) and load Orca's live orchestration guide once:
     `ORCA skills get orchestration` and `ORCA skills get orchestration --reference references/parallel-start.md`.
  2. Complete any **Pre-Flight** & **Sequential Shared Contract (`Step 0`)** tasks directly in the coordinator worktree first.
  3. If Orca is reachable (`ORCA status --json` -> `result.app.running: true`), **do NOT implement worker tracks inline**. Instead:
     - Write one self-contained Task Brief `.md` file per independent Track (max **2 concurrent workers**), containing: objective, exact **Allowed Paths** / **Forbidden Paths**, required skills & MCPs, contracts/fallbacks, local verification commands, and clean-exit constraints (use `--no-daemon` for Gradle, avoid slow KB downloads like `android docs search`, stop any emulator/ADB/daemon holding pipes or worktree CWD before `worker_done`).
     - Spawn workers in parallel in one shell command using `--spec-file` (never heredocs), matching the table in `Worker Assignments`:
       - **Default `--agent opencode` (`config default` = `openai/gpt-6.3-astra-fast`, `variant: "xhigh"`):**
         `ORCA orchestration worker-start --environment local --spec-file <brief.md> --worktree new-child --name <worktree-name> --agent opencode`
       - **Track Efficiency, Escalation, or Fallback `--agent opencode --model <model>` (2-step existing worktree, no `--effort`):**
         `ORCA worktree create --name <worktree-name> --parent-worktree current --json` (or reuse the limited worker's child worktree after `worker-release`) then `ORCA orchestration worker-start --environment local --spec-file <brief.md> --worktree "path:<worktree-path>" --agent opencode --model <model>` *(where `<model>` is `openai/gpt-6.2-sol-fast`, `openai/gpt-6.3-astra`, `vikey/anthropic/claude-opus-5.5`, `vikey/anthropic/claude-sonnet-5.5`, `nvidia/nvidia/nemotron-3-ultra-550b-a55b`, `nvidia/minimaxai/minimax-m3.1-flash`, `nvidia/z-ai/glm-5.3-flash`, `opencode/deepseek-v4.1-flash-free`, `opencode/mimo-v2.6-flash-free`, or `opencode/big-pickle`)*.
       - **If using `--agent codex` (only when PATH `codex` >= `0.177.1` on Business/Plus):**
         `ORCA orchestration worker-start --environment local --spec-file <brief.md> --worktree new-child --name <worktree-name> --agent <agent> --model <model> --effort <effort>`
     - End your turn after spawning and checking receipts so Orca wakes you when workers send `question`, `escalation`, or `worker_done`.
  4. When woken by rate-limit failure or `worker_done`:
     - If the OpenAI worker stopped due to usage/rate limit, check `git status` / `git diff` in its worktree: if `>70%` done, release it and finish directly as `Gemini 4 Neon`; otherwise release the stopped dispatch and resume on the **same child worktree** via **Fallback #1** (`vikey/anthropic/claude-opus-5.5`, backup `vikey/anthropic/claude-sonnet-5.5`, never `vikey/agent-coding`), then if Vikey balance is exhausted (`402` / empty) via **Fallback #2** (`nvidia/nvidia/nemotron-3-ultra-550b-a55b` -> `nvidia/minimaxai/minimax-m3.1-flash` / `nvidia/z-ai/glm-5.3-flash` -> `opencode/deepseek-v4.1-flash-free` / `opencode/mimo-v2.6-flash-free` / `opencode/big-pickle`).
     - Once a track is done, review each worker's diff (`ponytail-review` + `docs/os-capabilities-matrix.md`), integrate/merge cleanly, and run Section 4.
     - Release each settled child worker (`ORCA orchestration worker-release --environment local --dispatch <dispatch_id> --json`) and clean up merged child worktrees (`ORCA worktree rm --environment local --worktree "path:<path>" --delete-branch --json`) so Orca UI never keeps stale `working` / `retained` worker tabs.
  - If Orca is unavailable (`ORCA status --json` fails or `running: false`), report the block and ask the user whether to open Orca or switch to inline execution.

- **Mode B: `inline` (Single-Agent Execution or Inside a Dispatched Worker):**
  - Stay strictly inside your **Allowed Paths**.
  - Follow steps in order, updating `[x]` only after verification. Pair with `ponytail` minimalism and `test-driven-development` for non-trivial logic.
  - Never leave hung shell tool calls, background daemons (`gradlew --no-daemon`, stop started emulators/`adb kill-server`), or open handles inside the worktree before ending a turn.
  - Escalate DX12 DirectComposition / Wayland / `NSPanel` / Android overlay focus / CWE security blocks to `Gemini 4 Carbon` or `openai/gpt-6.3-astra` (`max`).

## 4. Mandatory Merge Gate & Handoff

Before marking a plan or track `[x]` done, run and report actual observed output from:

1. `python scripts/gen-tokens.py --check`
2. `powershell -ExecutionPolicy Bypass -File .\scripts\check-guards.ps1` (or `./scripts/check-guards.sh` on Unix)
3. `cargo fmt --all --check`
4. `cargo clippy --workspace --all-targets -- -D warnings`
5. `cargo test --workspace`
6. `cargo run -p ollo-desktop -- --selftest`
7. Any plan-specific checks (such as `--render-preview` + visual image inspection, Gradle unit tests/lint, or `ponytail-review`).
