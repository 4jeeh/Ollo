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

Choose mode based on your role in the plan:

- **Single-Agent Inline Execution:** Follow steps in order, updating checklist items (`[x]`) only after verifying each step. Pair with `ponytail` (no bloat) and `test-driven-development` for non-trivial state/logic.
- **Orchestrator Execution (`Neon` / `Carbon` in Orca):**
  - Handle shared contracts (`tokens/*`, `crates/ollo-core/src/state/*`, `crates/ollo-ffi/*`, `Cargo.toml`) sequentially BEFORE dispatching parallel workers.
  - Dispatch at most **2 concurrent workers** (`sol-a`, `sol-b`) using the Task Brief format in `docs/orca-workflow.md` with strict **Allowed Paths** and **Forbidden Paths**.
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
