# Ollo Agent & Contributor Rules (`AGENTS.md`)

Rules in this file apply to all contributors and Orca agents (`Gemini 4 Neon`, `GPT-6.3 Astra` / `Sol`, `Gemini 4 Carbon`) working in `Ollo`.

## 1. Architecture Boundaries (4-OS Discipline)

1. **`crates/ollo-core` stays 100% OS-agnostic and pure Rust.**
   - Zero window handles, Win32/AppKit/Wayland/Android imports, or blocking OS I/O in state transitions.
   - All user-visible copy goes through Fluent `.ftl` (`crates/ollo-core/locales/`), never hardcoded UI strings.
2. **`crates/ollo-ffi` is the UniFFI boundary.**
   - Isolates `uniffi` (`MPL-2.0`) from `ollo-core` (`MIT OR Apache-2.0`).
   - Exposes coarse-grained actions and snapshots (`dispatch`, `snapshot`), never chatty per-frame pointer callbacks across JNI/Swift.
3. **`crates/ollo-renderer` owns desktop drawing and accessibility tree generation.**
   - Uses `vello` + `wgpu` for GPU rendering, `vello_cpu` for headless `--render-preview` / CPU fallback, and `accesskit` for semantic UI trees.
   - Both the Island overlay and the Desktop Settings window share `ollo-renderer`.
4. **Thin Platform Shells Only (`ollo-platform-*`, `apps/macos`, `apps/gnome-extension`, `apps/android`).**
   - Platform shells translate OS events (media, volume, brightness, privacy, drag-and-drop, display geometry) into `ollo-core` actions and render the resulting snapshot.
   - Never duplicate priority queues, spring physics, LRC parsing, or mascot state logic in Swift, Kotlin, JS, or OS-specific Rust crates.
5. **Destroy-on-Close Desktop Settings.**
   - Desktop Settings creates its OS window and GPU swapchain only when opened, shows a 1:1 live Island preview, and drops all window/GPU resources immediately on close (0 MB extra RAM, 0% CPU when closed).
6. **Design Tokens Single Source of Truth.**
   - Never hardcode palette hexes, island widths/heights, corner radii, spring constants, or mascot bounds in Rust, Swift, or Kotlin.
   - Edit `tokens/design-tokens.json` or `tokens/mascot-spec.json` and run `python scripts/gen-tokens.py`.

## 2. Anti-"Code Slop" Engineering Invariants

1. **Zero `.unwrap()` / `.expect()` in production paths.**
   - Forbidden in `crates/*/src/**` and `apps/desktop/src/**` outside `#[cfg(test)]`.
   - Use `?`, typed `OlloError`, explicit fallbacks, and `std::panic::catch_unwind` at every OS callback, COM `IDropTarget`/`IDataObject`, or FFI boundary.
2. **0.00% Idle CPU (Event-Driven Only).**
   - No permanent polling loops or background timers ticking while the Island is resting.
   - Spring ticks (`dt`), visualizer updates, and countdowns activate only while running and stop immediately once at rest.
3. **Never Steal Foreground Focus.**
   - Passive HUDs, media transitions, incoming notifications, and drag hover states must NEVER activate or steal keyboard focus (`WS_EX_NOACTIVATE` on Windows, non-activating `NSPanel` on macOS, `zwlr_layer_surface_v1` keyboard interactivity `NONE` on Linux unless a text input inside Expanded mode is explicitly clicked, `FLAG_NOT_FOCUSABLE` on Android unless explicitly toggled for input).
4. **No Blocking on UI/Render Threads.**
   - `std::thread::sleep` is forbidden in `ollo-renderer`, `ollo-platform-*`, `ollo-core/src/state`, and `apps/desktop`. Network (LRCLIB, weather), audio capture, and file hashing run on bounded background workers with clean shutdown signals.
5. **Strict Module Size Ceilings.**
   - UI, renderer, platform, state, and native Kotlin/Swift files: **max 800 lines**.
   - Any other Rust module: **max 1,000 lines**. Split by responsibility before reaching the limit.
6. **Graphics & Resource Balance.**
   - Every clip/layer/save operation in `ollo-renderer` and every OS handle/observer registration in platform shells must be RAII-scoped or symmetrically balanced. Reuse cached brushes/pipelines rather than allocating per frame.
7. **Windows Host Shell Rule.**
   - On Windows hosts using PowerShell 5.1, never chain commands with `&&`; use `; if ($LASTEXITCODE -eq 0) { ... }` or separate lines, and call `npm.cmd`/`npx.cmd` instead of `.ps1` shims.

## 3. Parallel Worktree Rules (Orca Multi-Model Setup)

- **Orchestrator:** Gemini 4 Neon (daily planning, contract ownership, integration, merge gate).
- **Parallel Workers:** At most **2 concurrent worker worktrees** (`astra-a`/`sol-a`, `astra-b`/`sol-b`, default `openai/gpt-6.3-astra-fast` via OpenCode).
- **Disjoint Ownership:** Two parallel workers must never edit the same crate or directory simultaneously.
  - Good split: `worker-a` -> `crates/ollo-platform-win` while `worker-b` -> `apps/android`.
  - Shared contracts (`tokens/`, `crates/ollo-core/src/state/`, `crates/ollo-ffi/src/lib.rs`, `AGENTS.md`) are owned sequentially by Neon (or one designated PR merged before the next starts).
- **Escalation Path:** Gemini 4 Carbon & GPT-6.3 Astra (`max` effort) handle OS/GPU spikes, tricky OS compositor/permission bugs, and pre-release CWE security audits.

## 4. Mandatory Merge Gate

Every branch or worktree MUST pass all applicable checks before merging to `main`:

1. `python scripts/gen-tokens.py --check`
2. `powershell -ExecutionPolicy Bypass -File .\scripts\check-guards.ps1` (Windows) or `./scripts/check-guards.sh` (Linux/macOS)
3. `cargo fmt --all --check`
4. `cargo clippy --workspace --all-targets -- -D warnings`
5. `cargo test --workspace`
6. `cargo run -p ollo-desktop -- --selftest`
7. **Platform builds when touched:**
   - Android (`apps/android/`): Gradle unit tests + lint (`./gradlew testDebugUnitTest lintDebug`).
   - macOS (`apps/macos/`): `swift build` / `swift test`.
   - Desktop UI changes: render offscreen previews (`--render-preview`) and visually inspect before sign-off.

## 5. Plan Execution & Tooling Registry

- Execution plans live in `plans/` (e.g., `plans/phase-0.md`, template at `plans/TEMPLATE.md`).
- Project skill, model roster, & MCP routing maps live in `.agents/tooling/` (`README.md`, `skills-plugins.md`, `mcp-servers.md`).
- When the user asks to apply/run a plan (*"terapkan `plans/...`"*, *"apply plan"*), read `.agents/skills/apply-plan/SKILL.md` first: verify the plan's **Worker Assignments** (Coordinator role plus exact `--agent`, `--model`, `--effort` flags) and every listed **Skill**, **Plugin**, and **MCP Server** against `.agents/tooling/` before editing code, and flag any disabled or mismatched tool upfront.
