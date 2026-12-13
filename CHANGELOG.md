# Changelog

All notable changes to Ollo are documented in this file. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and Ollo uses [Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-12-13

First public milestone release of Ollo across Windows, Linux, macOS, and Android.

### Added

- Shared pure-Rust core (`crates/ollo-core`) with a three-layer state machine (spring shell geometry, priority slot queue, and procedural mascot/assistant engine), Project Fluent localization (`en-US` and `id-ID`), and local feature stores.
- Procedural vector `O ll o` mascot (Variation B: Quirky Companion) rendered identically in `ollo-renderer` (`vello` / `vello_cpu`) and Android Jetpack Compose `Canvas` from single-source JSON design tokens (`tokens/design-tokens.json`, `tokens/mascot-spec.json`).
- Seven mascot moods (`Calm`, `Curious`, `Focused`, `Sleepy`, `Playful`, `Alert`, `Proud`) with organic mood tinting or monochrome mode, six parallel activities, two-tier petting (`Tap` and `Rub` with 3-tap warm combo), pointer hover/gaze tracking, and one-shot wake scheduling that keeps idle CPU at 0.00%.
- Stage-first Companion tab with four quick chips (`Focus 25m`, `File Shelf`, `Status`, `Ask...`) and a 100% offline `LocalAssistantEngine` supporting focus toggle, shelf lookup, status summary, and a safe recursive-descent arithmetic parser.
- Media controls and live synced lyrics via SMTC (Windows) and `MediaSession` (Android) paired with bounded LRCLIB HTTP clients and 6-band audio visualizers (WASAPI loopback on Windows, `Visualizer` with graceful synthetic fallback on Android).
- Active call and meeting pill with live elapsed timer and one-tap microphone mute/unmute.
- Temporary File Shelf with CWE-22 sandboxed copy containment (OLE drag-in/drag-out on Windows, Android Share Sheet and `FileProvider` export on Android), bounded to 24 files and 100 MiB per file.
- Focus timer (25-minute Pomodoro with 1-second timer discipline), 16 KiB quick scratch notes, and 12-item clipboard history with automatic OTP/secret redaction.
- Destroy-on-Close Desktop Settings window rendered through `ollo-renderer` with a 1:1 live Island preview, language switching, placement switching, mascot tint mode toggle, and feature toggles.
- Full Accessibility pass: `accesskit` semantic trees wired to Windows UI Automation (`accesskit_windows::Adapter`) for both the overlay and Settings windows, plus Android TalkBack roles, live regions, and 44dp minimum touch targets.
- Pre-release seven-point CWE security audit (`docs/security-audit-v0.1.md`) and automated multi-OS release packaging workflow (`.github/workflows/release.yml`).
