# Ollo Orca & Antigravity Tooling Registry

This folder is the shared map of installed **skills**, **plugins**, and **MCP servers** available on this workstation for **Antigravity** and **Orca (`Antigravity Chat` + `Codex` workers)**.

## How It Works With `plans/`

1. Every plan in `plans/*.md` starts with **Worker Assignments** (exact coordinator role + per-track `--agent`, `--model`, `--effort`, and `new-child` worktree name) and **Tooling Requirements** (`Skills`, `Plugins`, `MCPs`).
2. When the user says *"terapkan `plans/<name>.md`"*, the agent loads [apply-plan](../skills/apply-plan/SKILL.md), checks model/executor alignment + tooling readiness against:
   - [skills-plugins.md](skills-plugins.md)
   - [mcp-servers.md](mcp-servers.md)
3. **Pre-flight rule:**
   - **Never guess** an MCP server or plugin is active in the current harness. If a plan step needs an MCP marked `OFF` or `Antigravity-only` while running in Codex, either keep that step on Antigravity or ask the user to enable it before editing.
   - **Never guess worker models.** Pass exact `--agent`, `--model`, and `--effort` flags from the plan's `Worker Assignments` table to `ORCA orchestration worker-start`.
   - **Never copy global skills into the repo.** Keep global skills in user-level directories (`~/.agents/skills`, `~/.gemini/config/skills`, `~/.codex/skills`, `%APPDATA%\orca\codex-runtime-home\home\skills`) so updates stay unified and context stays lean.
   - **Priority rule:** If any skill instruction (including `ponytail`) conflicts with [AGENTS.md](../../AGENTS.md), `AGENTS.md` wins (`ollo-core` isolation, Fluent `.ftl`, `tokens/*.json`, zero `.unwrap()`, `<800` lines).

## Ollo Model & Executor Roster (80 / 20 Split)

| Tier | Coordinator (Antigravity Chat) | Worker (`orca orchestration worker-start`) | Verified `--model` Slugs (`Codex`) | When to Use |
| --- | --- | --- | --- | --- |
| **80% Reguler** | `Gemini 4 Neon` | `--agent codex --model gpt-6.2-sol --effort high` | `gpt-6.2-sol` (`low..ultra`) | Fitur Phase 1–3, UI/tokens/i18n rutin, integration wiring |
| **20% Berat / Audit** | `Gemini 4 Carbon` | `--agent codex --model gpt-6.2-astra --effort high` (atau `xhigh`) | `gpt-6.2-astra` (`low..ultra`) | Spike GPU/compositor DX12/Wayland/NSPanel, bug deadlock/FFI, CWE Security Audit |
