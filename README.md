# Ollo

**Ollo** is an open-source, cross-platform Dynamic Island and notch-style companion for **Windows**, **Linux**, **macOS** (built primarily for non-notch displays while staying notch-safe), and **Android**.

A single pure-Rust core powers all four targets: media playback with live synced lyrics, transient system HUDs, smart notifications and call/meeting pills, a drag-in/drag-out file shelf, mini productivity tools, and a format-agnostic Tamagotchi mascot and assistant slot.

## Platform Targets

| Platform | Minimum Target | Shell Layer | Rendering |
| --- | --- | --- | --- |
| Windows | Windows 10 2004 (Build 19041)+ / Windows 11 (`x86_64`, `arm64`) | Win32 `HWND` + DirectComposition | Shared `ollo-renderer` (`vello` / `wgpu`) + `accesskit` |
| macOS | macOS 13 Ventura+ (Universal `arm64` + `x86_64`) | Non-activating `NSPanel` | Shared `ollo-renderer` (`wgpu` Metal) + `accesskit` |
| Linux | `glibc >= 2.35` (X11, Wayland `zwlr_layer_shell_v1`, GNOME 45+ bridge) | Wayland layer-shell / X11 / GNOME Shell extension | Shared `ollo-renderer` (`wgpu` Vulkan/GLES) + `accesskit` |
| Android | Android 12+ (API 31+, `arm64-v8a` & `armeabi-v7a`) | `AccessibilityService` (`TYPE_ACCESSIBILITY_OVERLAY`) | Kotlin + Jetpack Compose via UniFFI (`ollo-ffi`) |

## Core Architecture Principles

1. **Shared Rust Core (`crates/ollo-core`)**: Houses the 3-layer state machine (Shell Geometry, Priority Slot Queue, Mascot & Assistant state), configuration, Fluent i18n, and local feature utilities (LRCLIB parser, Pomodoro timer, safe file shelf metadata).
2. **Event-Driven 0% Idle CPU**: No permanent idle polling timers. Platforms wake only on OS events (WinRT/WinEvent, AppKit/CoreAudio notifications, Wayland/D-Bus events, Android callbacks) or active spring/visualizer frames.
3. **Zero Focus Stealing**: Overlay windows never steal keyboard focus on passive HUDs, media updates, or notifications.
4. **Destroy-on-Close Desktop Settings**: The desktop settings window renders through `ollo-renderer` with a 1:1 live island preview when open, and tears down its window and GPU swapchain completely when closed.
5. **Local-First by Default**: Desktop and Android run independently in v0.1, with an optional `SyncBridge` trait slot and local Wi-Fi QR transfer path reserved for future opt-in pairing.

## Localization (i18n)

Ollo uses **Project Fluent (`.ftl`)** in `crates/ollo-core/locales/` with built-in defaults for:
- `en-US` (English, fallback locale)
- `id-ID` (Bahasa Indonesia)

All user-facing UI strings live in `.ftl` files rather than hardcoded platform strings. See `crates/ollo-core/locales/` to contribute new locales.

## Repository Layout

```text
Ollo/
├── tokens/                  # Single source of truth JSON (design tokens & mascot spec)
├── scripts/                 # Token codegen + deterministic CI guard scripts
├── docs/                    # Blueprint v0.1, OS capability matrix, Orca workflow
├── crates/
│   ├── ollo-core/           # Pure-Rust core state machine, i18n, local utilities (MIT OR Apache-2.0)
│   ├── ollo-ffi/            # UniFFI bindings crate for Android Kotlin / Swift (Apache-2.0 / MPL boundary)
│   ├── ollo-renderer/       # Shared vello/wgpu + vello_cpu + accesskit desktop renderer
│   ├── ollo-platform-win/   # Thin Win32 + DirectComposition shell adapter
│   ├── ollo-platform-linux/ # Thin X11 + Wayland wlr-layer-shell + GNOME bridge adapter
│   └── ollo-platform-mac/   # Thin macOS NSPanel adapter
└── apps/
    ├── desktop/             # Desktop binary entrypoint (--selftest, --render-preview, shell loop)
    ├── macos/               # Swift AppKit NSPanel host package
    ├── gnome-extension/     # GNOME Shell 45+ D-Bus geometry/input bridge
    └── android/             # Kotlin + Jetpack Compose Android host (APK release target)
```

## Quickstart

```powershell
# 1. Verify token generation (Rust, Swift, Kotlin)
python scripts/gen-tokens.py --check

# 2. Run deterministic static guards
powershell -ExecutionPolicy Bypass -File .\scripts\check-guards.ps1

# 3. Check & test the Rust workspace
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p ollo-desktop -- --selftest
```

On Linux/macOS, use `./scripts/check-guards.sh` in place of `check-guards.ps1`.

## Documentation

- [Blueprint v0.1](docs/blueprint-v0.1.md) — Renderer ADR, 3-layer state machine, MVP scope, and milestone plan
- [OS Capabilities Matrix](docs/os-capabilities-matrix.md) — Verified API surfaces and hard OS limits per platform
- [Orca Workflow](docs/orca-workflow.md) — Multi-agent orchestration SOP, task brief template, and CWE audit checklist
- [AGENTS.md](AGENTS.md) — Strict repository rules and merge gate contract

## License

- Repository applications and platform shells: **Apache-2.0** (see [LICENSE](LICENSE) and [NOTICE](NOTICE)).
- `crates/ollo-core` library crate: dual-licensed under **`MIT OR Apache-2.0`** (see `crates/ollo-core/LICENSE-MIT` and `crates/ollo-core/LICENSE-APACHE`).
