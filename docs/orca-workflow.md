# Ollo Orca Multi-Agent Workflow SOP

This repository is operated using a structured multi-model workflow in Orca:
- **Gemini 4 Neon (~80% Orchestration):** Owns planning, token changes, `ollo-core` contract merges, worktree coordination, code review, Merge Gate enforcement, and **Fallback #3 / Finisher** takeover whenever a worker track is already >70% complete or stalls near finishing.
- **GPT-6.3 Astra Fast (Parallel Workers, max 2 worktrees):** Primary worker (`openai/gpt-6.3-astra-fast`, `variant: xhigh` via OpenCode on ChatGPT Business Standard seat) implementing well-scoped features in isolated git worktrees (`astra-a`/`sol-a`, `astra-b`/`sol-b`). If OpenAI hits usage limits mid-track, switch cleanly in the same child worktree via the fallback ladder in `.agents/tooling/README.md`: **#1** `vikey/anthropic/claude-opus-5.5` (Vikey Claude only, no history trimming; backup `vikey/anthropic/claude-sonnet-5.5`) -> **#2 (if Vikey balance is empty/`402`)** NVIDIA NIM Free (`nvidia/nvidia/nemotron-3-ultra-550b-a55b` for Rust & heavy reasoning -> `nvidia/minimaxai/minimax-m3.1-flash` / `nvidia/z-ai/glm-5.3-flash` for Kotlin/UI/tool calls), then OpenCode Free if NVIDIA hits ~40 RPM (`opencode/deepseek-v4.1-flash-free` -> `opencode/mimo-v2.6-flash-free` -> `opencode/big-pickle`) -> **#3 / Finisher** `Gemini 4 Neon`.
- **Gemini 4 Carbon & GPT-6.3 Astra (`max`) (~20% Escalation):** Reserved for OS/GPU architecture spikes, tricky OS compositor/permission bugs, and pre-release CWE security audits.

---

## 1. Worktree Isolation Rules

1. **Max 2 Sol workers in parallel.**
   - Branch naming: `feat/<topic>-sol-a` and `feat/<topic>-sol-b` branched from clean `main`.
2. **Strict Disjoint File Ownership:**
   - Every task brief MUST list **Allowed Paths** and **Forbidden Paths**.
   - Never run two Sol workers touching the same crate or directory simultaneously.
   - Shared contract files (`tokens/*`, `crates/ollo-core/src/state/*`, `crates/ollo-ffi/src/lib.rs`, `AGENTS.md`, `Cargo.toml`) are modified sequentially by Neon (or one single-owner task merged into `main` before workers rebase).
3. **Escalation Triggers (Hand to Carbon / Astra):**
   - Win32 DX12 DirectComposition black-background / device-lost (`DXGI_ERROR_DEVICE_REMOVED`) bugs.
   - Wayland `zwlr_layer_shell_v1` input region or GNOME Shell extension sandbox issues.
   - macOS `NSPanel` Space / fullscreen / notch geometry bugs.
   - Android `AccessibilityService` overlay focus/touch-passthrough issues or JNI/UniFFI memory leaks.
   - Pre-release CWE audit before tagging any milestone release.

---

## 2. Standard Handoff Protocol

1. **Neon (Pre-flight):**
   - Verifies `main` passes `check-guards` + `cargo test --workspace`.
   - Updates `tokens/*.json` + runs `python scripts/gen-tokens.py` (if task needs new tokens) BEFORE spawning workers.
   - Writes a Task Brief (template below) with unambiguous acceptance criteria and disjoint paths.
2. **Sol Worker (Execution in Worktree):**
   - Reads `AGENTS.md`, `docs/os-capabilities-matrix.md`, and referenced `ollo-core` traits before coding.
   - Implements small, cohesive modules (< 800 lines, zero production `.unwrap()`/`.expect()`).
   - Runs the local Merge Gate commands (`check-guards`, `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, `gradlew --no-daemon`) and stops any started emulator/`adb`/daemon before `worker_done` so no live tool-call or directory lock stays open.
3. **Neon (Review & Merge):**
   - Reviews diff against `AGENTS.md` anti-slop rules and `os-capabilities-matrix.md`.
   - Re-runs full Merge Gate on the merged tree, then releases settled child workers (`orca orchestration worker-release`) before deleting their worktrees.

---

## 3. Worker Task Brief Template

Copy and fill out every field before dispatching a parallel worker:

```markdown
### Task Brief: <Short Feature Name>
- **Worktree / Branch:** `<worktree-name>` (`feat/<slug>`)
- **Owner Role:** GPT-6.3 Astra Fast `xhigh` (or Carbon / `gpt-6.3-astra` `max` for escalation)
- **Phase / Milestone:** Phase <N>

#### 1. Objective
<1-3 sentences describing what this task implements and why.>

#### 2. File Ownership Boundaries
- **Allowed Paths (Read/Write):**
  - `crates/ollo-platform-win/...`
- **Read-Only Reference Paths:**
  - `crates/ollo-core/src/state/...`
  - `docs/os-capabilities-matrix.md`
- **Forbidden Paths (Do Not Modify):**
  - `tokens/*`, `crates/ollo-ffi/*`, `AGENTS.md`, other OS crates

#### 3. Contracts & Edge Cases
- Exact `ollo-core` traits / `FfiAction` variants to consume: `<list>`
- Required fallback when OS capability/permission is absent: `<behavior>`
- Focus-stealing & 0% idle CPU requirements: `<specify>`

#### 4. Acceptance Criteria & Verification Commands
- [ ] Unit/integration tests added for happy path + failure/fallback path
- [ ] `python scripts/gen-tokens.py --check` passes
- [ ] `check-guards.ps1` / `check-guards.sh` passes
- [ ] `cargo fmt --all --check` passes
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` passes
- [ ] `cargo test --workspace` passes
- [ ] Platform-specific checks (`--selftest` / `./gradlew testDebugUnitTest` / `swift test`) pass
```

---

## 4. Pre-Release Security & CWE Audit Checklist (Carbon / Astra Gate)

Before tagging `v0.1` or any public release:

- [ ] **CWE-22 (Path Traversal — File Shelf):** All dropped/shared filenames and paths pass canonicalization and stay strictly confined inside Ollo's managed shelf sandbox directory; symlinks escaping the sandbox are rejected.
- [ ] **CWE-78 (OS Command Injection):** No shell interpolation (`sh -c`, `cmd /C`, PowerShell strings) with user data, media titles, or filenames; app launchers use direct `Command::new` with argument arrays and allowlisted schemes.
- [ ] **CWE-248 (Uncaught Panic Across FFI / COM):** UniFFI calls (`ollo-ffi`), Win32 `WndProc`/COM callbacks, and macOS/Linux FFI callbacks catch/convert panics and contain zero `.unwrap()` / `.expect()`.
- [ ] **CWE-312 / CWE-311 (Cleartext Secrets & Sensitive Data):** Optional API keys or tokens use OS secure vaults (Windows DPAPI/Credential Manager, macOS Keychain, Linux Secret Service, Android Keystore) — never plaintext `config.json`.
- [ ] **CWE-200 (Information Exposure):** Smart notifications redaction works during screen-share/lock; logs never print clipboard contents, OTPs, or secrets; optional Wi-Fi QR local transfer binds strictly to explicitly initiated session tokens with short expiry and LAN validation.
- [ ] **CWE-400 (Resource Exhaustion):** LRCLIB HTTP client enforces strict timeouts and max response size caps; image decoding (album art / shelf thumbnails) enforces pixel dimension caps; background worker pools cap inflight tasks.
- [ ] **Permissions Minimization:** Android `ollo_accessibility_service.xml` keeps `canRetrieveWindowContent="false"`, and optional runtime permissions (`RECORD_AUDIO`, `WRITE_SETTINGS`) degrade gracefully when denied.
