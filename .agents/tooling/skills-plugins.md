# Ollo Relevant Skills & Plugins Map

Only skills and plugins relevant to **Ollo** (Rust core/renderer, Windows/macOS/Linux/Android shells, UI/audio assets, multi-agent Orca orchestration, review, and security) are listed here. Unrelated web-agency skills (`fastapi`, `nestjs`, `postgresql`, `supabase`, etc.) are omitted intentionally.

> **Invoke syntax:** Use `/<skill-name>` (or automatic task matching) in **Antigravity / Orca Antigravity Chat**, and `$<skill-name>` (or plain trigger phrases) in **Codex / Orca Codex**.

## 1. Plan & Orca Multi-Agent Workflow

| Skill | Availability | When a Plan Needs It | Notes |
| --- | --- | --- | --- |
| `apply-plan` | Repo `.agents/skills/apply-plan` | Default entry point when user says *"terapkan plan.md"* | Orchestrates pre-flight checks, tooling routing, and Merge Gate. |
| `orchestration` | Antigravity + Codex (Global & Orca) | Orchestrating Orca worktrees, agent handoffs, and multi-agent checks | Run `orca skills get orchestration` for full live Orca CLI guide. |
| `orca-cli` | Antigravity + Codex | Managing Orca worktrees, terminals, child agents, or handoffs | Prefer over raw `git worktree` when Orca workspace state is involved. |
| `writing-plans` | Antigravity + Codex (`superpowers`) | Creating new `plans/*.md` files from specs | Output plans into `plans/` using [TEMPLATE.md](../../plans/TEMPLATE.md). |
| `executing-plans` | Antigravity + Codex (`superpowers`) | Executing a plan inline in the current agent session | Pair with `verification-before-completion`. |
| `subagent-driven-development` / `dispatching-parallel-agents` | Antigravity + Codex (`superpowers`) | Splitting independent tasks across parallel workers (`sol-a`, `sol-b`) | Respect `Ollo/AGENTS.md` disjoint path ownership rules. |
| `using-git-worktrees` / `finishing-a-development-branch` | Antigravity + Codex (`superpowers`) | Creating isolated feature branches and merging back to `main` | Must pass Section 4 Mandatory Merge Gate before merge. |

## 2. Coding Discipline, Debugging & Testing

| Skill | Availability | When a Plan Needs It | Notes |
| --- | --- | --- | --- |
| `ponytail` | Antigravity + Codex (`skills/ponytail*`) | Preventing unrequested abstractions, extra crates, or code bloat | Skills-only install (no global hooks). Obeys `Ollo/AGENTS.md` boundaries first. |
| `ponytail-review` | Antigravity + Codex | Pre-merge diff review checking callers outside the diff, bugs, safety, scale, and bloat | Ideal for Neon reviewing `sol-a` / `sol-b` branches. |
| `ponytail-audit` | Antigravity + Codex | Full-repo ranked audit before milestones | Read-only report, edits nothing. |
| `ponytail-debt` | Antigravity + Codex | Collecting `shortcut: <limit>, <upgrade trigger>` comments into a ledger | Run before release or Phase cleanup. |
| `test-driven-development` | Antigravity + Codex (`superpowers`) | Adding core state/parser/queue features or bug fixes | Write failing test first, verify red then green. |
| `systematic-debugging` | Antigravity + Codex (`superpowers`) | Diagnosing DX12 black background, swapchain loss, FFI/JNI crashes, or CI failures | Root-cause trace before proposing fixes. |
| `verification-before-completion` | Antigravity + Codex (`superpowers`) | Final sign-off on any task or PR | Never claim pass without running checks after the final edit. |

## 3. Code Review & Security Audit

| Skill / Plugin | Availability | When a Plan Needs It | Notes |
| --- | --- | --- | --- |
| `code-review` / `autofix` (`coderabbit` plugin) | Antigravity plugin ON; skills linked in Codex home | Local/PR CodeRabbit review before commit or release | Antigravity `coderabbit` MCP + CLI authenticated (`4jeeh`). Codex MCP `coderabbit` is OFF by default. |
| `security-audit` | Antigravity + Codex | Pre-release CWE-22/78/248/311/312/200/400 review (`docs/orca-workflow.md`) | Escalate release audit to Carbon / Astra. |
| `requesting-code-review` / `receiving-code-review` | Antigravity + Codex (`superpowers`) | Structuring peer review feedback between orchestrator and workers | Verify suggestions technically before applying. |

## 4. Platform, UI, Motion, Audio & Docs

| Skill / Plugin | Availability | When a Plan Needs It | Notes |
| --- | --- | --- | --- |
| `android-cli` | Antigravity (`android-cli-plugin`) + Codex | Building/running Android project, AVD/device setup, SDK checks | Works in both Antigravity and Codex. |
| `android-device-hub` / `compose-preview` | Antigravity `android-cli-plugin` ONLY | Mirroring live Android device or rendering Jetpack `@Preview` panes | Run from Antigravity Chat / Desktop IDE, not headless Codex. |
| `ui-ux-pro-max` / `impeccable` | Antigravity + Codex | Desktop Settings UI, Android Compose surface polish, palette/a11y critique | Ollo palette/geometry values must still flow through `tokens/design-tokens.json`. |
| `rive-design-guidelines` | Antigravity home ONLY | Designing/rigging Rive Mascot assets when Mascot visuals are added (Phase 4+) | Pair with `rive` MCP in Antigravity. |
| `earshot` / `real-sound` | Antigravity home ONLY | Generating organic UI/notification/mascot SFX without raw synth oscillators | Save reusable assets per global audio rules. |
| `context7-mcp` | Antigravity + Codex | Looking up exact APIs for `wgpu`, `vello`, `accesskit`, `uniffi`, `windows-rs`, Compose | Requires `context7` MCP (`ON` in both). |
| `craft-anything` | Antigravity home ONLY | Clean-room behavioral/binary research when checking OS internals | Uses `craft-anything` MCP (Antigravity only). |
| `humanizer` | Antigravity + OpenCode + Codex (Global & Orca) | Polishing README, release notes, user-facing docs, and copywriting | Keep technical identifiers exact. |
