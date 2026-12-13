# Ollo v0.1.0 security and CWE audit

This report records the pre-release security review for Ollo v0.1.0 against a seven-point CWE hardening checklist (path traversal, OS command injection, uncaught panics, cleartext secrets, information exposure, resource exhaustion, and permissions minimization). The assumed deployment is a single local user running Ollo on their own desktop (Windows, Linux, macOS) or Android phone, with untrusted input arriving from dropped/shared files, clipboard entries, media metadata, LRCLIB HTTP responses, and the offline assistant prompt.

## Audit summary

| Checklist item | Status | Primary evidence |
| --- | --- | --- |
| CWE-22 Path traversal (File Shelf) | Pass (hardened in this audit) | `crates/ollo-core/src/features/shelf.rs`, `crates/ollo-core/src/features/storage.rs`, `crates/ollo-platform-win/src/shell/storage.rs`, `apps/android/app/src/main/java/dev/ollo/app/storage/OlloStorageRepository.kt` |
| CWE-78 OS command injection | Pass | `crates/ollo-core/src/features/assistant.rs`, `crates/ollo-platform-win/src/shell/shelf.rs`, `apps/android/app/src/main/java/dev/ollo/app/storage/OlloStorageRepository.kt` |
| CWE-248 Uncaught panics across FFI / COM | Pass | `Cargo.toml` lints, `scripts/check-guards.ps1`, `scripts/check-guards.sh`, `crates/ollo-ffi/src/lib.rs`, `crates/ollo-platform-win/src/shell/{window,a11y,shelf}.rs` |
| CWE-312 / CWE-311 Cleartext secrets and backups | Pass (hardened in this audit) | `crates/ollo-core/src/config.rs`, `apps/android/app/src/main/AndroidManifest.xml`, `apps/android/app/src/main/res/xml/data_extraction_rules.xml` |
| CWE-200 Information exposure | Pass (hardened in this audit) | `crates/ollo-core/src/features/clipboard.rs`, `crates/ollo-core/src/i18n.rs`, `crates/ollo-platform-win/src/shell/watchers/clipboard.rs`, `apps/android/app/src/main/java/dev/ollo/app/watchers/ClipboardHelper.kt` |
| CWE-400 Resource exhaustion | Pass | `crates/ollo-core/src/features/{lyrics,assistant,shelf,notes,clipboard}.rs`, `crates/ollo-platform-win/src/shell/watchers/lyrics.rs`, `apps/android/app/src/main/java/dev/ollo/app/media/LrclibClient.kt` |
| Permissions minimization | Pass | `apps/android/app/src/main/AndroidManifest.xml`, `apps/android/app/src/main/res/xml/ollo_accessibility_service.xml`, `apps/android/app/src/main/java/dev/ollo/app/watchers/AudioVisualizerWatcher.kt` |

## Detailed findings by checklist item

### 1. CWE-22: Path traversal in the File Shelf

- `crates/ollo-core/src/features/shelf.rs` enforces single-segment filenames (`sanitize_shelf_filename`, max 200 chars), blocking `/`, `\`, `:`, `..`, trailing dots, control bytes, shell wildcard characters (`<>"|?*`), and Windows reserved device names.
- `crates/ollo-core/src/features/storage.rs` (`copy_into_shelf_sandbox`) copies source files without modifying originals, caps reads via `take(MAX_SHELF_FILE_BYTES + 1)`, writes atomically with `create_new(true)` sibling temp files, and runs `ShelfStore::verify_canonical_inside_sandbox` before returning.
- `crates/ollo-platform-win/src/shell/storage.rs` checks `FILE_ATTRIBUTE_REPARSE_POINT` on both `%LOCALAPPDATA%\Ollo` and `%LOCALAPPDATA%\Ollo\shelf` (`unredirected` / `safe_shelf`) so NTFS junctions cannot redirect writes outside the sandbox.
- `apps/android/app/src/main/java/dev/ollo/app/storage/OlloStorageRepository.kt` restricts `FileProvider` exports strictly to `files/shelf/` (`res/xml/file_paths.xml`), stages temp files outside the provider root, rejects symlinks, and verifies `toRealPath()` containment.

Fixes applied during this audit:
1. `sanitize_shelf_filename` in `crates/ollo-core/src/features/shelf.rs` now trims trailing spaces on the filename stem before matching reserved Windows device names and adds `CONIN$`, `CONOUT$`, `COM0`, `LPT0`, and superscript `COM`/`LPT` variants (`¹`, `²`, `³`) to match the stricter Android check.
2. `ShelfStore::verify_canonical_inside_sandbox` now also rejects a symlinked `sandbox_root` directly via `symlink_metadata(sandbox_root)` so Linux and macOS callers receive the same protection as Windows.

### 2. CWE-78: OS command injection

- A full workspace search across `crates/` and `apps/` confirms zero calls to `Command::new`, `cmd.exe`, `powershell`, `sh -c`, `Runtime.getRuntime().exec`, or `ProcessBuilder`.
- `LocalAssistantEngine` in `crates/ollo-core/src/features/assistant.rs` never spawns subprocesses or evaluates shell syntax. Arithmetic queries run through a self-contained recursive-descent parser (`eval_safe_math`) accepting only digits, decimal points, parentheses, and `+ - * / × ÷`.
- On Windows, File Shelf reveal (`crates/ollo-platform-win/src/shell/shelf.rs:263-276`) invokes `explorer.exe` directly via `ShellExecuteW` with a path previously verified inside the shelf sandbox (`safe_rel_path` rejects `"` and control characters).
- On Android, File Shelf sharing (`OlloStorageRepository.kt:165-175`) uses `FileProvider.getUriForFile` with `Intent.ACTION_SEND` and `FLAG_GRANT_READ_URI_PERMISSION`, never raw `file://` URIs or shell wrappers.

### 3. CWE-248: Uncaught panics across FFI and COM boundaries

- Workspace lints in `Cargo.toml` deny `unwrap_used`, `expect_used`, `dbg_macro`, and `unsafe_op_in_unsafe_fn`. Both `scripts/check-guards.ps1` and `scripts/check-guards.sh` scan every production Rust file outside `#[cfg(test)]` for `.unwrap()` and `.expect()`.
- `crates/ollo-platform-win/src/shell/window.rs` wraps the entire `window_proc` in `std::panic::catch_unwind` and exits cleanly via `PostQuitMessage(1)` on fault.
- Every COM and WinRT callback in `crates/ollo-platform-win/src/shell/{shelf,a11y}.rs` and `watchers/{audio,call,media,lyrics,fullscreen}.rs` wraps execution in `catch_unwind` (`boundary` / `callback_boundary`), returning `E_UNEXPECTED` or no-oping rather than unwinding across C ABI frames.
- `crates/ollo-ffi/src/lib.rs` recovers poisoned mutex locks via `lock_recovered`, returns typed `FfiError` on initialization failure, and uses `uniffi` 0.33 scaffolding to isolate panics from Kotlin/Swift callers.

### 4. CWE-312 and CWE-311: Cleartext secrets and local data protection

- `OlloConfig` (`crates/ollo-core/src/config.rs`) stores only local UI preferences (locale, placement, fullscreen auto-shrink, lyrics latency offset, mascot tint mode, and boolean feature flags). No API keys, OAuth tokens, passwords, or remote credentials exist in v0.1.0.
- `crates/ollo-core/src/features/storage.rs` writes `config.json` and `notes.txt` atomically via unique `.tmp` files synced before rename.
- Fix applied during this audit: added `apps/android/app/src/main/res/xml/data_extraction_rules.xml` referenced from `AndroidManifest.xml` (`android:dataExtractionRules`) to exclude `root`, `file`, and `sharedpref` domains from both Android 12+ cloud backups and device-to-device transfers, complementing `android:allowBackup="false"`.

### 5. CWE-200: Information exposure and privacy redaction

- `ClipboardHistory` (`crates/ollo-core/src/features/clipboard.rs`) never retains raw text when `privacy_redaction` is enabled, when the OS flags the clip as sensitive, or when heuristics detect OTPs, JWTs, PEM blocks, API token prefixes, or credential assignments (`password=`, `api_key=`, etc.).
- Windows (`watchers/clipboard.rs`) checks `ExcludeClipboardContentFromMonitorProcessing` and `CanIncludeInClipboardHistory` before reading text from the clipboard, never calling `GetClipboardData(CF_UNICODETEXT)` on excluded entries.
- Android (`watchers/ClipboardHelper.kt`) checks `ClipDescription.EXTRA_IS_SENSITIVE` before reading clipboard text and marks sensitive captures without passing raw text into core history.
- Android call notifications (`OlloNotificationListenerService.kt:75`) blank out caller names when `Notification.VISIBILITY_SECRET` is set.
- Windows `diagnostic(...)` messages and Android `Log.w(...)` calls emit only static status strings or exception types, never clipboard payloads, notes, filenames, or prompts.
- Fix applied during this audit: `I18nCatalog::format_slot_summary` in `crates/ollo-core/src/i18n.rs` now honors `redacted: true` on `SlotPayload::Notification`, replacing the title with the localized `ollo-clipboard-redacted` string so redacted notification titles cannot leak through summary strings.

### 6. CWE-400: Resource exhaustion

- LRCLIB HTTP clients on both Windows (`watchers/lyrics.rs`) and Android (`LrclibClient.kt`) pin host/scheme to `https://lrclib.net/api/get`, disable HTTP redirects, enforce 5-second timeouts (`LRCLIB_TIMEOUT_MS = 5_000`), cap response reads at 256 KiB (`LRCLIB_MAX_RESPONSE_BYTES`), and store results in bounded LRU caches (64 entries in Rust, 16 on Android).
- `LocalAssistantEngine` (`features/assistant.rs`) caps prompts at 128 UTF-8 bytes (`MAX_ASSISTANT_PROMPT_BYTES`), parser recursion depth at 16 (`MAX_MATH_DEPTH`), token count at 64 (`MAX_MATH_TOKENS`), and rejects non-finite or division-by-near-zero values.
- File Shelf enforces 24 items (`MAX_SHELF_ITEMS`) and 100 MiB per file (`MAX_SHELF_FILE_BYTES`) during streaming copy, not just via metadata pre-checks.
- Scratch notes cap at 16 KiB (`MAX_NOTES_BYTES`), clipboard entries cap at 12 items of 4 KiB each (`MAX_CLIPBOARD_ITEMS`, `MAX_CLIPBOARD_ENTRY_BYTES`), and outbound action queues use `push_bounded`.
- v0.1.0 renders pure vector scenes (`vello`/`vello_cpu` and Jetpack Compose `Canvas`) without decoding external album art bitmaps, avoiding image-decoder decompression bombs.
- Background workers on Windows use bounded `sync_channel` queues and join cleanly on `Drop`. Idle timers disarm when no animation, countdown, or mascot deadline is pending.

### 7. Permissions minimization

- `apps/android/app/src/main/res/xml/ollo_accessibility_service.xml` keeps `android:canRetrieveWindowContent="false"`. Ollo uses `AccessibilityService` solely to host `TYPE_ACCESSIBILITY_OVERLAY` without reading third-party app screen hierarchies.
- `AndroidManifest.xml` declares `android.hardware.microphone` as `required="false"`. When `RECORD_AUDIO` is denied, `AudioVisualizerWatcher` falls back to a smooth synthetic waveform without crashing or retrying continuously.
- Notification listener access is optional; `OlloNotificationListenerService` catches `SecurityException` via `withSessionAccess` and degrades to an empty media/call state with an explicit Settings shortcut.
- `FLAG_NOT_FOCUSABLE` remains set on the Android overlay at all times except when the user explicitly opens `Ask...` input inside Expanded Companion mode, and is restored on submit, cancel, Back, outside touch (`ACTION_OUTSIDE`), tab change, collapse, or service teardown.

## Deferred shortcut ledger (`ponytail-debt`)

Scan command: `git grep -nE '(#|//|/[*]) ?(shortcut|ponytail):'`

1. `apps/android/app/src/main/java/dev/ollo/app/ui/OlloMascotCanvas.kt:66`
   Desktop expression modifier coefficients are mirrored locally in Kotlin. Ceiling: 7 moods and 6 activities in v0.1. Upgrade trigger: move shared expression curves into `tokens/mascot-spec.json` before adding new expressions or a third renderer.

Total: 1 marker, 0 without an upgrade trigger.

## Scope not verified on live hardware

- Physical Android device IME focus, TalkBack gesture navigation, and battery profiling were not run on hardware during this audit; JVM unit tests, Android Lint, and static analysis were run instead.
- Physical macOS (`swift build` / AppKit `NSPanel`) and Linux (Wayland layer-shell / GNOME Shell 45+ extension) runtimes are verified through GitHub Actions CI runners rather than local hardware on this Windows host.
- Live Windows Narrator/NVDA navigation and long-duration Task Manager idle CPU profiling remain recommended manual QA checks alongside the automated DX12 UIA and timer smoke tests.
