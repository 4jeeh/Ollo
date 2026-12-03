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

## 2. Pre-Flight Tooling Check (Mandatory Before Step 1)

Inspect the plan's **Tooling Requirements** (`Skills`, `Plugins`, `MCPs`, `Target Harness`):

1. **Skills:** Load (`read_file`) every skill needed for the active step so its instructions are followed, not guessed.
   - Keep `Ollo/AGENTS.md` as higher priority if any skill guideline conflicts (for example, `ponytail` simplicity must never bypass `ollo-core` isolation, Fluent `.ftl`, `tokens/*.json`, or 800/1000-line limits).
2. **MCP Servers & Plugins:** Check availability in the current harness (`Antigravity` vs `Orca Codex`).
   - If a required MCP/plugin is `disabled: true` / `enabled = false` or Antigravity-only while you are inside Codex:
     - **Do not fake or silently skip** the step.
     - Tell the user which MCP/plugin needs to be enabled (or route that step to `Antigravity Chat`).
3. **Git / Worktree Safety:**
   - Check current branch (`git status -sb`). Never implement large worker feature sets directly on dirty branches when the plan specifies `sol-a` / `sol-b` worktrees.

## 3. Execute Plan

Determine execution mode from the plan's `Execution Mode` / `Worker Split` metadata (unless the user explicitly overrides with *"inline"* or *"kerjakan sendiri"*):

- **Mode A — `orca-workers` (Coordinator in Orca):**
  1. Resolve the Orca executable (`ORCA_CLI_COMMAND` env var if set, else `orca`) and load Orca's live orchestration guide once:
     `ORCA skills get orchestration` and `ORCA skills get orchestration --reference references/parallel-start.md`.
  2. Complete any **Pre-Flight** & **Sequential Shared Contract (`Step 0`)** tasks directly in the coordinator worktree first.
  3. If Orca is reachable (`ORCA status --json` -> `result.app.running: true`), **do NOT implement worker tracks inline**. Instead:
     - Write one self-contained Task Brief `.md` file per independent Track (max **2 concurrent workers**: `sol-a`, `sol-b`), containing: objective, exact **Allowed Paths** / **Forbidden Paths**, required Codex `$skills` & MCPs, contracts/fallbacks, and local verification commands.
     - Spawn them in parallel in one shell command using `--spec-file` (never heredocs):
       `ORCA orchestration worker-start --environment local --spec-file <brief.md> --worktree new-child --name <worker-name> --agent codex`
     - End your turn after spawning and checking receipts so Orca wakes you when workers send `question`, `escalation`, or `worker_done`.
  4. When woken by `worker_done`, review each worker's diff (`ponytail-review` + `docs/os-capabilities-matrix.md`), integrate/merge cleanly, and run Section 4.
  - If Orca is unavailable (`ORCA status --json` fails or `running: false`), report the block and ask the user whether to open Orca or switch to inline execution.

- **Mode B — `inline` (Single-Agent Execution or Inside a Dispatched Worker):**
  - Stay strictly inside your **Allowed Paths**.
  - Follow steps in order, updating `[x]` only after verification. Pair with `ponytail` minimalism and `test-driven-development` for non-trivial logic.
  - Escalate DX12 DirectComposition / Wayland / `NSPanel` / Android overlay focus / CWE security blocks to `Carbon` or `Astra`.

## 4. Mandatory Merge Gate & Handoff

Before marking a plan or track `[x]` done, run and report actual observed output from:

1. `python scripts/gen-tokens.py --check`
2. `powershell -ExecutionPolicy Bypass -File .\scripts\check-guards.ps1` (or `./scripts/check-guards.sh` on Unix)
3. `cargo fmt --all --check`
4. `cargo clippy --workspace --all-targets -- -D warnings`
5. `cargo test --workspace`
6. `cargo run -p ollo-desktop -- --selftest`
7. Any plan-specific checks (such as `--render-preview` + visual image inspection, Gradle unit tests/lint, or `ponytail-review`).
