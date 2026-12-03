# Ollo Architecture Blueprint (v0.1 MVP)

## 1. Product Goal & Design Lessons Applied

Ollo is a cross-platform Dynamic Island / notch-style overlay companion built in Rust for **Windows, Linux, macOS (prioritizing non-notch screens while respecting notched MacBooks), and Android**.

Lessons carried forward from Notchly v2 (without copying Notchly code or assets):
- **Keep pure state separate from OS glue early**: Never let UI rendering or Win32/AppKit window loops own business state.
- **Enforce module boundaries via scripts**: Keep every module under 800 lines and run deterministic static guards in CI so files never balloon into 3,000-line monoliths.
- **Event-driven idle discipline**: Resting idle CPU must stay near `0.00%` across all platforms; spring ticks stop completely once velocity and position settle within `spring_rest_epsilon`.
- **Resilient GPU recovery & no `.unwrap()`**: Sleep/wake, DPI changes, and monitor reconnects must recover swapchains cleanly without panicking.
- **Explicit capability fallbacks**: Desktop and mobile OSes differ wildly on audio loopback, brightness control, and drag-out; unsupported features degrade cleanly rather than faking support.

---

## 2. ADR-001: Desktop Shared GPU Renderer (`vello` + `wgpu` vs `skia-safe`)

**Status:** Accepted for Phase 0 (`crates/ollo-renderer`).

| Criterion | `vello` (0.12) + `wgpu` (30.0) + `parley` (0.14) | `skia-safe` (0.158) |
| --- | --- | --- |
| **Cross-Compile & Worktree Stability** | 100% pure Rust. Zero C++ build dependencies (`GN`, `Ninja`, `Clang`, `depot_tools`). Deterministic concurrent builds in parallel Orca worktrees. | Wraps C++ Skia (`skia-bindings`). Relies on `binary-cache` GitHub release downloads; mismatched targets/features fall back to 15–45 min C++ source builds. |
| **Per-Pixel Window Transparency** | Unified `raw-window-handle` + `wgpu::Surface` (`PreMultiplied`). Metal (`NSPanel`) and Wayland Vulkan work cleanly. **Windows DX12 caveat:** requires `Dx12SwapchainKind::DxgiFromVisual` / DirectComposition visual instead of `DxgiFromHwnd`. | Mature canvas alpha (`Color::TRANSPARENT`), but requires writing separate FFI surface glue per backend (D3D12 DComp, Metal, Wayland EGL/Vulkan, X11 GL). |
| **Release Binary Footprint** | Leaner (~8–15 MB stripped when constraining `wgpu` backends per OS and enabling `lto = true`, `strip = true`, `opt-level = "s"`). | Heavy (~30–80+ MB typical) due to static C++ Skia + HarfBuzz + embedded `icudtl.dat`. |
| **Text, Effects & Accessibility** | `parley` handles multi-script shaping (with `fluent` i18n); `vello 0.12` supports `draw_blurred_rounded_rect_in`; pairs naturally with `accesskit`. | Extremely mature (`SkParagraph`, rich filters/blurs), at the cost of binary weight and C++ FFI surface maintenance. |
| **Phase 0 Fallback / Headless CI** | `vello_cpu` (0.4) shares `kurbo`/`peniko` geometry for deterministic CPU `--render-preview` in headless CI and software fallback on VMs (`llvmpipe`/WARP) lacking GPU compute. | Has CPU raster backend (`surfaces::raster`), still carries large C++ link overhead. |

**Decision:** Adopt **`vello` + `wgpu` + `parley`**, wrapped behind a renderer abstraction in `crates/ollo-renderer`, with **`vello_cpu`** as the deterministic offscreen preview and software fallback backend.
- **Windows Phase 0 rule:** Configure DX12 swapchains via `DxgiFromVisual` (or explicit `IDCompositionVisual` via `SurfaceTargetUnsafe::CompositionVisual`) and dynamically verify `SurfaceCapabilities::alpha_modes` supports `PreMultiplied`.
- **Desktop Backdrop Blur rule:** OS-behind-window acrylic/vibrancy remains in the thin OS shell (`DwmSetWindowAttribute`/DComp on Windows, `NSVisualEffectView` on macOS, compositor protocol on Linux); `vello` renders the translucent glass fill, border highlights, album glows, and vector icons inside the surface.

---

## 3. Workspace Architecture

```text
                +-------------------------------------------+
                |              tokens/*.json                |
                |  (gen-tokens.py -> Rust, Swift, Kotlin)   |
                +---------------------+---------------------+
                                      |
                                      v
+-----------------------------------------------------------------------------+
|                         crates/ollo-core (MIT OR Apache-2.0)                |
|  1. ShellGeometryState + Spring Solver                                      |
|  2. PrioritySlotQueue (preemption, TTL, restore stack)                      |
|  3. MascotState + MascotAdapter + AssistantEngine + SyncBridge traits       |
|  4. Fluent i18n (en-US, id-ID) + Config + LRC Lyrics + Pomodoro + Shelf     |
+--------------------+----------------------------------+---------------------+
                     |                                  |
                     v                                  v
+------------------------------------+    +-----------------------------------+
|      crates/ollo-renderer          |    |       crates/ollo-ffi (UniFFI)    |
|  - vello / wgpu scene builder      |    |  - FFI-safe Actions & Snapshots   |
|  - vello_cpu offscreen previewer   |    |  - Panic-safe Mutex guard         |
|  - accesskit semantic tree builder |    +-----------------+-----------------+
+--+---------------+--------------+--+                      |
   |               |              |                         v
   v               v              v         +---------------------------------+
+------+       +-------+      +-------+     |          apps/android           |
| Win  |       | Linux |      | macOS |     | Kotlin + Jetpack Compose        |
| DComp|       | X11 / |      |NSPanel|     | AccessibilityService Overlay    |
| HWND |       | Wayl. |      | Swift |     | NotificationListener + MediaSes.|
+------+       +-------+      +-------+     +---------------------------------+
```

---

## 4. Three-Layer State Machine Specification

### Layer 1: Shell Geometry (`crates/ollo-core/src/state/geometry.rs`)
- **Modes:**
  - `Hidden`: completely unmapped or 0-alpha when user hides or fullscreen suppression activates.
  - `Collapsed`: resting ambient pill (`126 x 36 dp`).
  - `Compact`: active live capsule (`248 x 38 dp`) — e.g. spinning album art + 6-band visualizer or timer badge. On notched MacBooks (`ShellStyle::NotchSplit`), renders left/right ears flanking the physical camera notch.
  - `Peek`: temporary wider HUD banner (`324 x 52 dp`) for volume, brightness, privacy alerts, or quick OTP/notification preview.
  - `Expanded`: interactive multi-tab surface (`412 x 196 dp`) hosting Media/Lyrics, Shelf, Productivity, Notifications, and Mascot/Assistant.
  - `DragTarget`: responsive drop-zone expansion (`340 x 84 dp`) when a file hovers near the top screen edge.
- **Physics:** Critically-damped / slightly snappy 1D spring (`stiffness: 340`, `damping: 28`, `rest_epsilon: 0.05`). Once `|current - target| <= epsilon` and `|velocity| <= epsilon`, `is_animating` drops to `false` and the host stops scheduling frame ticks.

### Layer 2: Priority Slot Queue (`crates/ollo-core/src/state/queue.rs`)
Each incoming activity is normalized into a `SlotItem` with deterministic priority tiers (highest to lowest):
1. `CriticalCall` (100): active phone/voice/video call or meeting pill with quick mute toggle.
2. `PrivacyAlert` (90): camera/mic hardware activation alert.
3. `DragHover` (85): active OS drag-over targeting the File Shelf.
4. `TransientHud` (75): volume, brightness, battery low, network change (`hud_auto_dismiss_ms = 1800` TTL).
5. `SmartNotification` (60): prioritized toast / OTP snippet with configurable TTL.
6. `MediaLive` (40): playing/paused media session + live LRC line + audio visualizer bands.
7. `FocusTimer` (35): active Pomodoro or countdown timer.
8. `AmbientIdle` (10): quiet clock, weather pill, or idle mascot glance.

**Preemption & Restore Rule:**
- Updating an existing `slot_key` refreshes TTL and payload in place without duplicating queue entries.
- When a `TransientHud` (e.g. Volume 64%) expires, the queue prunes it and automatically restores the highest active persistent slot (e.g. `MediaLive` or `FocusTimer`), smoothly springing back from `Peek` to `Compact`.
- **Auto-Shrink / Fullscreen Policy:** When an external fullscreen game or video enters foreground, `ShellMode` respects user suppression rules (collapse/hide or drop priority to `CriticalCall` / `PrivacyAlert` only).

### Layer 3: Mascot & Assistant (`crates/ollo-core/src/state/mascot.rs`)
Visual artwork and animation format (Rive, Lottie, Spine, procedural vector, or sprite sheet) are intentionally **deferred and decoupled**.
- `MascotState` tracks semantic state:
  - `mood`: `Calm | Curious | Focused | Sleepy | Playful | Alert | Proud`
  - `activity`: `Idle | ListeningMusic | WorkingFocus | Greeting | HoldingFile | Thinking`
  - `energy: u8` (`0..=100`), `affection: u8` (`0..=100`), `focus_streak: u32`
- `MascotAdapter` trait converts `(MascotState, elapsed_ms, audio_energy)` into a `MascotFrameIntent` (expression ID, normalized gaze `(x, y)` clamped to `[-1.0, 1.0]`, normalized bounce offset, pulse scale clamped to `mascot_bounds.max_scale_pulse`, and optional localized speech key).
- `AssistantEngine` trait provides an async-ready/non-blocking local command + pluggable provider slot (`LocalQuickCommandEngine` built into v0.1 for math, timers, shelf queries, and status summaries, with external LLM adapters gated behind explicit user config).

---

## 5. v0.1 MVP Feature Scope

1. **Media + Live Lyrics (LRCLIB) + Audio Visualizer:**
   - Normalized `MediaSnapshot` (title, artist, album, duration_ms, position_ms, is_playing, artwork_id, source_app).
   - Pure-Rust LRC parser (`[mm:ss.xx]`) with millisecond lookup and latency compensation.
   - 6-band frequency spectrum array (`[f32; 6]`) clamped `[0.0, 1.0]`, sleeping cleanly when paused/silent.
2. **Transient HUD & System Peeks:**
   - Volume %, Brightness %, Mic/Camera active status, Battery %, Network transition peeks — wired per OS within `os-capabilities-matrix.md` constraints.
3. **Smart Notifications + Call/Meeting Mode:**
   - Categorized alerts (`Call`, `Message`, `Download`, `System`), privacy redaction toggle on lock/screen-share, active call/meeting timer + quick mute trigger.
4. **File Shelf (Drag-In / Drag-Out):**
   - Safe path canonicalization & filename sanitization in `ollo-core` (`ShelfStore`, rejecting `..` traversal or symlink escapes).
   - Desktop: OLE `IDropTarget`/`DoDragDrop` (Windows), `NSDragging` (macOS), `wl_data_device`/XDND (Linux).
   - Android: Share Sheet target + local shelf list & Share-out intent (respecting Android overlay drag limitations).
5. **Mini Productivity:**
   - Pomodoro state machine (`Focus -> ShortBreak -> LongBreak`, pause/resume/reset), quick scratch notes (atomic local file persistence), and ringkas clipboard history (excluding sensitive/OTP entries when configured).
6. **Tamagotchi Mascot & Assistant Slot + Optional Sync Stub:**
   - Interactive pet reacts to Pomodoro completions, music beats, and dropped files via `MascotAdapter`.
   - `SyncBridge` trait stub + local Wi-Fi QR share metadata model reserved for post-v0.1 opt-in LAN pairing.

---

## 6. UniFFI Data Flow (`ollo-ffi`)

1. Host OS listener (e.g. Android `MediaSessionManager` callback or Swift `NSPanel` pointer handler) constructs an `FfiAction` (`MediaUpdated`, `HudTriggered`, `PointerClick`, `TimerCommand`, `SetLocale`, `Tick(dt_ms)`).
2. Calls `OlloCoreHandle::dispatch(action)` over UniFFI.
3. `ollo-core` updates Layer 1–3 state deterministically and returns an `FfiSnapshot` containing:
   - Target `ShellMode`, spring-interpolated `width_dp` / `height_dp`, `is_animating` (telling host whether to schedule next vsync frame or go back to 0% idle sleep!)
   - Active `SlotSummary` + localized Fluent strings
   - `FfiMascotFrame` intent
4. Host renders via Jetpack Compose (Android) or `ollo-renderer` (Desktop).

---

## 7. Phased Execution Plan (Phase 0 to v0.1)

| Phase | Goal | Key Deliverables & Verification |
| --- | --- | --- |
| **Phase 0: Foundation & Overlay Spikes** | Prove transparent, non-focus-stealing overlays + UniFFI across all 4 OSes | Cargo workspace, tokens codegen, `ollo-core` 3-layer state tests, `vello`/`wgpu` DX12 DComp + Metal `NSPanel` + Wayland `wlr-layer-shell` + Android `TYPE_ACCESSIBILITY_OVERLAY` spikes, CI green. |
| **Phase 1: Core Shell & Transient HUD** | Working Compact/Peek/Expanded spring transitions + HUD peeks | Volume/brightness/privacy/battery OS watchers -> Priority Slot Queue -> live GPU/Compose animations with `0.00%` idle CPU check. |
| **Phase 2: Media, Lyrics & Meetings** | Full media controls, LRCLIB sync, 6-band visualizer, Call/Meeting mode | SMTC/MPRIS/AppleScript-or-NowPlaying/MediaSession adapters, LRC timestamp sync tests, call/meeting pill preemption. |
| **Phase 3: File Shelf, Productivity & Settings** | Drag-in/out shelf, Pomodoro/notes/clipboard, Destroy-on-Close Settings | Path-safety tests, native D&D adapters, Settings live 1:1 preview + memory drop verification on close. |
| **Phase 4: Mascot/Assistant, A11y & Release** | Plug-in mascot & assistant adapters, full `accesskit` pass, CWE audit, v0.1 packages | `accesskit` tree verification across 3 desktop OSes, CWE checklist sign-off, GitHub Releases (APK + desktop installers). |
