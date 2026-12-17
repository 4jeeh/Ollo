# Ollo

[![Version 0.1.0](https://img.shields.io/badge/Version-0.1.0-0F172A?style=flat-square)](CHANGELOG.md)
[![Rust 1.89+](https://img.shields.io/badge/Rust-1.89%2B-DEA584?style=flat-square&logo=rust&logoColor=111111)](Cargo.toml)
[![Platforms](https://img.shields.io/badge/Platforms-Windows_%7C_Android-2563EB?style=flat-square)](#platform-targets)
[![License](https://img.shields.io/badge/License-Apache--2.0_%2F_MIT-15803D?style=flat-square)](LICENSE)

[Features](#features-in-v010) · [Platforms](#platform-targets) · [Privacy](#privacy-and-security-posture) · [Layout](#repository-layout) · [Quickstart](#quickstart-and-build-checks) · [Localization](#localization) · [Documentation](#documentation) · [License](#license)

Ollo is an open-source, notch-style companion for Windows and Android. Developer previews are available for macOS and Linux.

The shared Rust core drives the `O ll o` mascot, which responds to focus sessions, music, privacy sensors, file drags, and offline assistant queries.

## Features in v0.1.0

- Procedural `O ll o` mascot rendered from shared JSON tokens (`tokens/mascot-spec.json`) across seven moods (`Calm`, `Curious`, `Focused`, `Sleepy`, `Playful`, `Alert`, `Proud`) and six parallel activities, with Organic Mood or Monochrome tinting, hover/gaze tracking, two-tier petting (`Tap` and `Rub`), and one-shot wake timers that stay silent while you focus or idle.
- Stage-first Companion tab with four quick chips (`Focus 25m`, `File Shelf`, `Status`, `Ask...`) and an on-demand prompt backed by `LocalAssistantEngine`, including a safe recursive-descent arithmetic parser (`+ - * / ( )`) with zero network calls and zero shell execution.
- Media controls and live synced lyrics via SMTC (Windows) and `MediaSession` (Android), bounded LRCLIB lookups, and a 6-band audio visualizer (WASAPI loopback on Windows, Android `Visualizer` with synthetic fallback when microphone permission is absent).
- Active call and meeting pill showing a live elapsed timer and one-tap microphone mute/unmute at top priority.
- Temporary File Shelf with sandboxed drag-in/drag-out on Windows (OLE) and Share Sheet / `FileProvider` export on Android, capped at 24 files and 100 MiB per file without modifying original source files.
- Focus timer (25-minute Pomodoro), 16 KiB quick scratch notes, and 12-item clipboard history that redacts OTP codes, tokens, and OS-marked sensitive entries automatically.
- Destroy-on-Close Desktop Settings window rendering a 1:1 live Island preview through `ollo-renderer` while open, then releasing its window and GPU swapchain immediately on close.
- Full `accesskit` semantic trees wired to Windows UI Automation (`accesskit_windows`) and Android TalkBack roles/live regions, localized via Project Fluent (`.ftl`) in `en-US` and `id-ID`.

## Platform targets

| Platform | Status | Minimum target | Shell and rendering |
| --- | --- | --- | --- |
| Windows | **Active (v0.1.0)** | Windows 10 2004 (Build 19041)+ / Windows 11 (`x86_64`, `arm64`) | Win32, DirectComposition, `ollo-renderer` (DX12), `accesskit_windows` |
| Android | **Active (v0.1.0)** | Android 12+ (API 31+, `arm64-v8a`, `armeabi-v7a`, `x86_64`) | `AccessibilityService` overlay, Jetpack Compose and UniFFI (`ollo-ffi`) |
| macOS | **Scaffold / Developer Preview** | macOS 13 Ventura+ (`arm64`, `x86_64`) | `apps/macos` (`NSPanel`) |
| Linux | **Scaffold / Developer Preview** | `glibc >= 2.35` | `ollo-platform-linux` (X11, Wayland) and `apps/gnome-extension` (GNOME 45+) |

On macOS and Linux, the desktop CLI supports `--selftest` and `--render-preview` today. Live overlays are planned for v0.2.

## Privacy and security posture

Ollo runs locally by default with no user account, no analytics, and no cloud sync in v0.1.0.

- The only outbound network request is optional LRCLIB lyrics lookup (`https://lrclib.net/api/get`), pinned to HTTPS with redirects disabled, a 5-second timeout, and a 256 KiB response ceiling.
- Overlay windows never steal foreground focus for passive HUDs, notifications, or media updates (`WS_EX_NOACTIVATE` on Windows, non-activating `NSPanel` on macOS, `FLAG_NOT_FOCUSABLE` on Android except while the user explicitly opens `Ask...`).
- On Android, `ollo_accessibility_service.xml` keeps `android:canRetrieveWindowContent="false"`, `android:allowBackup="false"`, and explicit `data_extraction_rules.xml` exclusions so Ollo never inspects third-party window trees or exports shelf files to backups.
- See [Security Audit v0.1](docs/security-audit-v0.1.md) for the full seven-point CWE verification report.

## Repository layout

```text
Ollo/
├── tokens/                  # Single source of truth JSON (design tokens & mascot spec)
├── scripts/                 # Token codegen + deterministic CI guard scripts
├── docs/                    # Blueprint v0.1, mascot spec, OS matrix, CWE security audit
├── crates/
│   ├── ollo-core/           # Pure-Rust core state machine, i18n, local utilities (MIT OR Apache-2.0)
│   ├── ollo-ffi/            # UniFFI bindings crate for Android Kotlin / Swift (Apache-2.0 / MPL boundary)
│   ├── ollo-renderer/       # Shared vello/wgpu + vello_cpu + accesskit desktop renderer
│   ├── ollo-platform-win/   # Thin Win32 + DirectComposition + UIA shell adapter
│   ├── ollo-platform-linux/ # Thin X11 + Wayland wlr-layer-shell + GNOME bridge adapter
│   └── ollo-platform-mac/   # Thin macOS NSPanel adapter
└── apps/
    ├── desktop/             # Desktop binary entrypoint (--selftest, --render-preview, --run)
    ├── macos/               # Swift AppKit NSPanel host package
    ├── gnome-extension/     # GNOME Shell 45+ D-Bus geometry/input bridge
    └── android/             # Kotlin + Jetpack Compose Android host (APK release target)
```

## Quickstart and build checks

On Windows PowerShell 5.1:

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

# 4. Render offscreen visual previews (Collapsed, Companion, Settings, mascot moods)
cargo run -p ollo-desktop -- --render-preview .preview

# 5. Run Windows DirectComposition overlay smoke test or live shell
cargo run -p ollo-desktop -- --overlay-spike --smoke
cargo run -p ollo-desktop -- --run
```

On Linux and macOS, run `./scripts/check-guards.sh` instead of `check-guards.ps1`. On macOS, check the Swift shell package with `swift build` inside `apps/macos/`.

### Android

Use JDK 17, the Android SDK and NDK, and stable Rust. From the repository root, install the Android build tools once:

```sh
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
cargo install cargo-ndk
```

JVM tests load the host library from `target/debug`. Before building the APK, run the helper without flags to generate `libollo_ffi.so` for all three Android ABIs in `apps/android/app/src/main/jniLibs/`.

Windows PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\build-android-ffi.ps1 -HostOnly
powershell -ExecutionPolicy Bypass -File .\scripts\build-android-ffi.ps1
.\apps\android\gradlew.bat -p apps/android --no-daemon testDebugUnitTest lintDebug assembleRelease
```

Linux and macOS:

```sh
./scripts/build-android-ffi.sh --host
./scripts/build-android-ffi.sh
./apps/android/gradlew -p apps/android --no-daemon testDebugUnitTest lintDebug assembleRelease
```

## Localization

All user-facing copy lives in Project Fluent (`.ftl`) bundles under `crates/ollo-core/locales/`:

- `en-US` (English, fallback locale)
- `id-ID` (Bahasa Indonesia)

## Documentation

- [Blueprint v0.1](docs/blueprint-v0.1.md): renderer architecture, three-layer state machine, and milestone scope
- [Mascot Design](docs/mascot-design.md): procedural `O ll o` geometry ratios, organic mood palette, and interaction rules
- [OS Capabilities Matrix](docs/os-capabilities-matrix.md): verified API surfaces and OS constraints per platform
- [Security Audit v0.1](docs/security-audit-v0.1.md): seven-point CWE audit sign-off and deferred debt ledger
- [CHANGELOG.md](CHANGELOG.md): release history
- [AGENTS.md](AGENTS.md): contributor invariants and mandatory merge gate

## License

- Repository applications and platform shells: Apache-2.0 (see [LICENSE](LICENSE) and [NOTICE](NOTICE)).
- `crates/ollo-core` library crate: dual-licensed under `MIT OR Apache-2.0` (see `crates/ollo-core/LICENSE-MIT` and `crates/ollo-core/LICENSE-APACHE`).
