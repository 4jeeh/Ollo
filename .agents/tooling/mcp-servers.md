# Ollo MCP Servers & Runtime Availability

Verified against workstation configs on this Windows host:
- **Antigravity MCP config:** `C:\Users\Administrator\.gemini\config\mcp_config.json` (+ Antigravity plugin MCPs)
- **Ollo OpenCode MCP override:** `Ollo/opencode.json` menonaktifkan MCP non-Ollo (`figcraft`, `coderabbit`, `craft-anything`, `dart-mcp-server`, `supabase`, `railway`) agar worker OpenCode di Ollo hanya memuat 4 MCP Section 1 di bawah ini.
- **Orca Codex MCP config:** `C:\Users\Administrator\AppData\Roaming\orca\codex-runtime-home\home\config.toml`

## 1. Active in Both Antigravity & Orca Codex (Default ON)

| MCP Server | Primary Purpose for Ollo | Safe in `sol-a`/`sol-b`? |
| --- | --- | --- |
| `rust-anything` | Rust workspace analysis, Cargo build/test/bench/fuzz/gate & profiling | Yes |
| `codegraph` | Fast symbol/reference/call-graph exploration across Rust/Kotlin/Swift | Yes |
| `ast-grep` | Structural AST search and pattern verification across crates and platform shells | Yes |
| `context7` | Up-to-date docs for `vello`, `wgpu`, `windows`, `uniffi`, `accesskit`, Jetpack Compose | Yes |

## 2. Active in Antigravity Only (Not Enabled in Orca Codex by Default)

| MCP Server / Plugin MCP | Primary Purpose for Ollo | Status in Orca Codex | Action When Plan Needs It |
| --- | --- | --- | --- |
| `coderabbit` (Antigravity plugin) | Hosted PR threads, Deep Scan, review queries | `enabled = false` in Orca Codex | Run from Antigravity Chat, or enable `[mcp_servers.coderabbit]` / use CLI. |
| `figcraft` | Wireframes and UI design mockups (Island/Settings screens) | `enabled = false` in Orca Codex | Run UI design steps from Antigravity Chat or ask user to toggle on. |
| `vectorcraft` | Vector SVG icons and geometric artwork | Not in Orca Codex | Run in Antigravity Chat. |
| `rive` | Rive mascot `.riv` inspection, state machine playback, visual diff (Phase 4+) | Not in Orca Codex | Run in Antigravity Chat. |
| `effectcraft` / `blender` | Motion graphics / 3D showcase renders (marketing/demo assets) | Not in Orca Codex | Run in Antigravity Chat. |
| `earshot` | Local organic SFX generation and LUFS/peak verification | Not in Orca Codex | Run in Antigravity Chat. |
| `excalidraw` | Architecture & state-machine diagrams | Not in Orca Codex | Run in Antigravity Chat. |
| `craft-anything` | Clean-room software/binary investigation | Not in Orca Codex | Run in Antigravity Chat. |

## 3. Disabled by Default (Ask User Before Using)

These exist on the machine (`disabled: true` in Antigravity / `enabled = false` in Orca Codex) to keep context light:
- **Creative / Docs:** `filmcraft`, `photocraft`, `pdfcraft`, `deckcraft`, `wordcraft`, `penpot`, `generative-icons`, `lottiefiles`, `lottiefiles-creator`
- **Infra / Mobile / Web:** `dart-mcp-server`, `figma`, `postman`, `vercel`, `netlify`, `supabase`, `railway`

If a `plans/*.md` file lists one of these under `Required MCPs`, inform the user to enable it temporarily in **Plugins Manager / MCP Servers** (Antigravity) or `config.toml` (Orca Codex) before running that step.
