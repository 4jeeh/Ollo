# Ollo Orca & Antigravity Tooling Registry

This folder is the shared map of installed **skills**, **plugins**, and **MCP servers** available on this workstation for **Antigravity** and **Orca (`Antigravity Chat` + `Codex` workers)**.

## How It Works With `plans/`

1. Every plan in `plans/*.md` starts with a **Tooling Requirements** block (`Skills`, `Plugins`, `MCPs`, `Target Harness`).
2. When the user says *"terapkan `plans/<name>.md`"*, the agent loads [apply-plan](../skills/apply-plan/SKILL.md), reads the plan's tooling block, and resolves each tool against:
   - [skills-plugins.md](skills-plugins.md)
   - [mcp-servers.md](mcp-servers.md)
3. **Pre-flight rule:**
   - **Never guess** an MCP server or plugin is active in the current harness. If a plan step needs an MCP marked `OFF` or `Antigravity-only` while running in Codex, either keep that step on Antigravity or ask the user to enable it before editing.
   - **Never copy global skills into the repo.** Keep global skills in user-level directories (`~/.agents/skills`, `~/.gemini/config/skills`, `~/.codex/skills`, `%APPDATA%\orca\codex-runtime-home\home\skills`) so updates stay unified and context stays lean.
   - **Priority rule:** If any skill instruction (including `ponytail`) conflicts with [AGENTS.md](../../AGENTS.md), `AGENTS.md` wins (`ollo-core` isolation, Fluent `.ftl`, `tokens/*.json`, zero `.unwrap()`, `<800` lines).
