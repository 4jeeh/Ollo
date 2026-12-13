# Plan: Phase 3 File Shelf, Productivity & Settings

- **Status:** `Done (CI Green — run 49054723912)`
- **Execution Mode:** `orca-workers` (Koordinator mengerjakan Pre-Flight & Step 0 secara berurutan di `phase3-coord`, lalu men-spawn Track A dan Track B secara paralel lewat `ORCA orchestration worker-start`)
- **Base Branch:** `main`
- **Target Branch / Worktree:** `phase3-coord`

### Cara Buka Chat Baru di Orca (Buat Phase 3)
- **Nama Worktree / Tab Chat Koordinator:** `phase3-coord` (buat worktree baru dari `main`)
- **Pilih Model Koordinator di Chat UI:** `Gemini 4 Neon` (`xhigh`) *(eskalasi ke `Gemini 4 Carbon` hanya jika Step 0 / Track A menemui bug COM OLE `IDropTarget`/`DoDragDrop`, lifecycle `CompositionSurface`, atau audit keamanan CWE-22/CWE-200)*
- **Worker Otomatis yang Dipanggil (`--agent opencode`):**
  - Track A (`Windows`): `phase3-win-a` -> `openai/gpt-6.3-astra-fast` (`variant: xhigh` dari `~/.config/opencode/opencode.json`, 1 langkah `--worktree new-child`)
  - Track B (`Android`): `phase3-android-b` -> `openai/gpt-6.2-sol-fast` (`reasoningEffort: high` dikunci di `opencode.json` repo; di-launch 2 langkah `orca worktree create` -> `worker-start --worktree "path:..." --model openai/gpt-6.2-sol-fast` tanpa `--effort`)
  - *(Eskalasi jika mentok: `openai/gpt-6.3-astra` `variant: max`; Fallback limit mengikuti `.agents/tooling/README.md`: Vikey Claude -> NVIDIA NIM Free `nemotron-3-ultra-550b-a55b` / `minimax-m3.1-flash` / `glm-5.3-flash` -> OpenCode Free -> Finisher `Gemini 4 Neon`)*
- **Prompt Awal di Chat `phase3-coord`:** `Terapkan @plans/phase-3.md`

---

## Ringkasan Tujuan

Menghidupkan tiga pilar utama Phase 3 di Windows dan Android di atas fondasi Phase 0 hingga Phase 2:
1. **File Shelf (Drag-In / Drag-Out & Share Sheet):** staging file aman ke direktori sandbox terkelola (`CWE-22` guarded), UI daftar file di tab `Shelf` + tampilan `DragTarget`, OLE `IDropTarget` + `DoDragDrop` di Windows, serta Share Sheet intake + `FileProvider` share-out di Android.
2. **Mini Productivity:** ticker Pomodoro event-driven 1 detik (pause = 0% CPU) + tombol `Reset`, Quick Scratch Notes dengan penyimpanan file atomik di luar UI thread, dan Clipboard History ringkas dengan filter konten sensitif/OTP (`privacy_redaction`).
3. **Desktop Settings Interaktif & Persistensi Config (`Destroy-on-Close`):** muat/simpan `OlloConfig` JSON secara atomik, jendela Desktop Settings dengan **1:1 live Island preview** plus kontrol interaktif bahasa/posisi/toggle fitur dan node `AccessKit` yang langsung membebaskan 100% HWND + GPU swapchain saat ditutup, serta penyelarasan layar Settings di Android (termasuk tombol izin opsional `RECORD_AUDIO` untuk Visualizer).

> **Spec Rujukan:** [docs/blueprint-v0.1.md](../docs/blueprint-v0.1.md) Section 5 & 7, [docs/os-capabilities-matrix.md](../docs/os-capabilities-matrix.md), [docs/orca-workflow.md](../docs/orca-workflow.md) Section 4, dan [AGENTS.md](../AGENTS.md).

---

## Worker Assignments (Eksekutor & Model per Track)

> Default rutin (80%): **Koordinator `Gemini 4 Neon` (`xhigh`)** + **Worker `--agent opencode`**: Track A memakai `config default` (1 langkah `--worktree new-child`, `openai/gpt-6.3-astra-fast` + `variant: "xhigh"` dari `~/.config/opencode/opencode.json`), sedangkan **Track B (`Android`)** memakai **jalur hemat-cepat `openai/gpt-6.2-sol-fast`** dengan **`reasoningEffort: "high"`** yang sudah dikunci di `opencode.json` repo (dipanggil lewat alur 2 langkah: `orca worktree create --name phase3-android-b --parent-worktree current --json` lalu `worker-start --worktree "path:<worktree-path>" --agent opencode --model openai/gpt-6.2-sol-fast --spec-file <brief.md>` tanpa `--effort`).
> Fallback limit OpenAI (lihat `.agents/tooling/README.md`): `#1` `vikey/anthropic/claude-opus-5.5` (cadangan `vikey/anthropic/claude-sonnet-5.5`, tanpa `vikey/agent-coding`) -> `#2` bila saldo Vikey habis: NVIDIA NIM Free (`nvidia/nvidia/nemotron-3-ultra-550b-a55b` untuk Rust/reasoning -> `nvidia/minimaxai/minimax-m3.1-flash` / `nvidia/z-ai/glm-5.3-flash` untuk Kotlin/Android UI; hindari `kimi-k3.1-pro` kecuali darurat) -> OpenCode Free bila NVIDIA kena ~40 RPM (`opencode/deepseek-v4.1-flash-free` -> `opencode/mimo-v2.6-flash-free` -> `opencode/big-pickle`) -> `#3 / Finisher` ambil alih langsung oleh `Gemini 4 Neon` bila progres sudah `>70%` / masih mentok sampai Merge Gate & merge ke `main`.
> Pakai **eskalasi (20%)** hanya bila perlu: **`Gemini 4 Carbon`** sebagai Koordinator jika muncul bug COM OLE `IDropTarget`/`DoDragDrop`, re-layout `CompositionSurface` Settings, atau review CWE-22/CWE-200, dan **`openai/gpt-6.3-astra` dengan `variant: "max"`** via `opencode`.

| Scope / Track | Role | `--agent` | `--model` | `--effort` | Worktree Name (`new-child`) | Tujuan Utama |
| --- | --- | --- | --- | --- | --- | --- |
| **Step 0 & Merge** | Koordinator / Eksekutor Utama | *(chat Orca aktif)* | `Gemini 4 Neon` (`Carbon` jika spike/audit) | `xhigh` | `phase3-coord` | Tokens Settings, kontrak Shelf/Pomodoro/Notes/Clipboard/Config di `ollo-core` + `ollo-ffi` + `ollo-renderer` + rebuild `.so`/Kotlin + PNG preview + Merge Gate |
| **Track A (Windows)** | Worker A | `opencode` | `config default` (`openai/gpt-6.3-astra-fast`, eskalasi `max` jika mentok) | `config variant: xhigh` *(omit CLI `--effort`)* | `phase3-win-a` | OLE `IDropTarget` + `DoDragDrop`, sandbox file copy, `AddClipboardFormatListener`, 1s Pomodoro timer event-driven, persistensi Notes/Config, & klik kontrol Settings |
| **Track B (Android)** | Worker B | `opencode` | `openai/gpt-6.2-sol-fast` *(2-step existing worktree; ganti `gpt-6.2-sol` setelah 31 Des 2026)* | `high` *(dikunci di `Ollo/opencode.json`; omit CLI `--effort`)* | `phase3-android-b` | Share Sheet intake (`ACTION_SEND`/`SEND_MULTIPLE`), `FileProvider` share-out, tab `Shelf` & `Focus` (Pomodoro live + Reset + Notes + Clipboard), plus Settings & tombol `RECORD_AUDIO` |

> Catatan Track C (macOS & Linux): Pengembangan host berjalan di Windows, jadi `crates/ollo-platform-mac`, `apps/macos`, `crates/ollo-platform-linux`, dan `apps/gnome-extension` dijaga kompatibel penuh dengan kontrak Step 0 (`cargo clippy`/`test` lintas crate, Swift token checks, dan GitHub Actions `rust-matrix` + `macos-swift`). Adapter OS native Cocoa `NSDragging` dan Wayland `wl_data_device`/XDND disiapkan kontraknya di `ollo-core` tanpa mematahkan kompilasi Linux/macOS.

---

## Tooling Requirements (Dibaca Otomatis Sebelum Mulai)

> Agent wajib mengecek daftar ini terhadap [.agents/tooling/skills-plugins.md](../.agents/tooling/skills-plugins.md) dan [.agents/tooling/mcp-servers.md](../.agents/tooling/mcp-servers.md).

| Kategori | Nama Tool | Wajib / Opsional | Harness | Tujuan di Plan Ini |
| --- | --- | --- | --- | --- |
| **Skills** | `apply-plan`, `orchestration`, `orca-cli`, `verification-before-completion` | Wajib | Antigravity + OpenCode | Pre-flight, koordinasi worktree paralel, dan Merge Gate |
| **Skills** | `ponytail`, `ponytail-review`, `test-driven-development`, `systematic-debugging` | Wajib | Antigravity + OpenCode | TDD Shelf/Pomodoro/Clipboard/Notes, diff ramping, dan debugging COM OLE / Settings |
| **Skills** | `android-cli`, `context7-mcp` | Wajib | Antigravity + OpenCode | Uji Gradle Android (`--no-daemon`) & referensi API `windows` OLE/Clipboard & Android `FileProvider` |
| **Skills** | `security-audit`, `ui-ux-pro-max`, `impeccable` | Opsional | Antigravity + OpenCode | Audit CWE-22/CWE-200 File Shelf & Clipboard + tata letak Settings sesuai token |
| **Plugins** | `coderabbit` (`code-review`), `android-device-hub` | Opsional | Antigravity Only | Review lokal CodeRabbit & inspeksi visual perangkat Android bila tersedia |
| **MCP Servers** | `rust-anything`, `codegraph`, `ast-grep`, `context7` | Wajib | Antigravity + OpenCode | Analisis Rust, call-graph lintas-crate, pencarian AST, referensi API crate |

---

## Kondisi Baseline `main` & Celah Menuju Phase 3

Yang sudah tersedia dari Phase 0 hingga Phase 2 di `main`:
- `tokens/design-tokens.json`:
  - Token warna, geometri Island (`collapsed` hingga `drag_target`), spacing, typography, dan motion sudah ada; belum ada token dimensi jendela `settings_width_dp` / `settings_height_dp`.
- `crates/ollo-core`:
  - `ShelfStore` di `features/shelf.rs` sudah punya `stage_entry`, `remove`, `resolve_inside_sandbox`, dan `sanitize_shelf_filename`, serta `AppAction::SetDragHover`. **Belum ada:** batas kapasitas item, validasi canonical symlink agar tidak keluar sandbox, aksi `StageShelfItem`/`RemoveShelfItem`/`ClearShelf`/`ExportShelfItem`, maupun daftar `shelf_items: Vec<ShelfEntry>` pada `RenderSnapshot`.
  - `PomodoroState` (`Focus 25m -> ShortBreak 5m -> LongBreak 15m`) sudah ada di `features/timer.rs`. **Belum ada:** akumulasi `dt_ms` pada `AppAction::Tick` agar countdown berjalan otomatis saat `is_running == true`, maupun `MascotMood::Proud` saat selesai sesi fokus.
  - `OlloConfig` di `config.rs` sudah mendukung serialisasi JSON (`to_json_pretty` / `from_json`). **Belum ada:** action mengubah flag fitur (`SetFeatureFlag`) / `SetAutoShrinkFullscreen`, maupun modul persistensi file atomik (`config`, `notes`) + `NotesStore` + `ClipboardHistory` dengan filter OTP/sensitif.
- `crates/ollo-ffi`:
  - Baru mengekspos `shelf_count: u32`, `TogglePomodoro`, `ResetPomodoro`, dan `SetDragHover`; belum mengekspos `FfiShelfEntry`, `FfiClipboardEntry`, `FfiConfigState`, aksi Notes/Clipboard/Shelf/Settings, maupun `take_clipboard_requests` / `take_shelf_exports`.
- `crates/ollo-renderer`:
  - `ShellMode::DragTarget` baru menggambar kotak sederhana (`scene.rs`), tab `Shelf` hanya menulis angka `shelf_count` (`expanded.rs`), tab `Focus` belum punya tombol `Reset` maupun panel Notes/Clipboard, dan `Settings` belum punya scene/hit-test/AccessKit sendiri.
- `crates/ollo-platform-win`:
  - `crates/ollo-platform-win/Cargo.toml` belum mengaktifkan fitur `Win32_System_Ole`, `Win32_UI_Shell`, `Win32_UI_Shell_Common`, `Win32_System_DataExchange`, `Win32_System_Memory`, dan `Win32_Storage_FileSystem`.
  - `window.rs` & `shell/mod.rs` sudah membuka dan menghancurkan HWND + `CompositionSurface` Settings pada klik kanan (`open_settings` + `WM_CLOSE`), tetapi Settings belum menampilkan kontrol interaktif dan belum ada OLE `IDropTarget`/`DoDragDrop` maupun clipboard watcher.
- `apps/android`:
  - `OlloCoreBridgeTest.kt` membangun `FfiSnapshot(...)` secara langsung sehingga perubahan signature `FfiSnapshot` di Step 0 wajib ikut diselaraskan sebelum Track B berjalan.
  - `AndroidManifest.xml` belum mendeklarasikan `FileProvider` maupun `ACTION_SEND`/`ACTION_SEND_MULTIPLE`; tab `Shelf` Compose baru menampilkan counter; `MainActivity.kt` belum punya layar/panel Settings maupun tombol runtime permission opsional `RECORD_AUDIO`.

---

## Review Focus (Edge Cases & Failure Modes Wajib Dites)

1. **CWE-22 Keamanan Path & Symlink File Shelf:** Semua nama file dari OLE drop atau Android `OpenableColumns.DISPLAY_NAME` wajib disanitasi (tolak `..`, pemisah path, `:`, karakter kontrol, nama kosong) dan hasil copy/staging wajib melalui canonicalisasi yang membuktikan path berada di dalam folder sandbox shelf (tolak symlink/junction keluar sandbox) dengan batas jumlah item dan batas ukuran file.
2. **CWE-200 Privasi Clipboard & Redaction:** Saat `config.features.privacy_redaction == true` atau konten terdeteksi sebagai OTP/token/kredensial atau bertanda sensitif OS (`ClipboardManager` Android API 33+ `EXTRA_IS_SENSITIVE` / clipboard format exclusion Windows seperti `ExcludeClipboardContentFromMonitorProcessing`), jangan simpan isi mentah ke log maupun riwayat; tampilkan mask/redaksi (`ollo-clipboard-redacted`) atau skip pencatatan.
3. **0.00% Idle CPU (Pomodoro, Drag-Drop, Clipboard, Settings):**
   - Pomodoro saat pause/idle tidak boleh menyalakan timer (`POMODORO_TIMER_ID` mati, 0% CPU). Saat berjalan, gunakan timer **1 detik (`1000 ms`)**, bukan frame loop 60 FPS!
   - Clipboard watcher wajib event-driven (`AddClipboardFormatListener` di Windows; on-foreground / explicit action di Android), nol polling loop.
   - Desktop Settings saat ditutup (`WM_CLOSE`) wajib melepas total HWND, `CompositionSurface`, texture, dan state UI Settings (`0 MB` tambahan, `0%` CPU).
4. **Zero Focus Stealing & I/O Non-Blocking:**
   - Hover file (`IDropTarget`), klik tombol tab `Shelf` / `Focus` / `Clipboard`, dan pembaruan Pomodoro/Clipboard pada overlay tidak boleh mencuri fokus (`MA_NOACTIVATE` di Windows, `FLAG_NOT_FOCUSABLE` di Android kecuali saat pengguna mengetik note di jendela Settings / dialog Android lalu dikembalikan saat selesai).
   - Penyalinan file drop besar ke sandbox shelf serta penyimpanan atomik config/notes (`write .tmp -> flush -> rename`) dijalankan di worker / background I/O, tidak boleh memblokir `Win32` message loop atau thread render GPU/UI (`crates/ollo-core/src/state/` tetap 100% bebas `std::fs` dan `thread::sleep`).
5. **Batas Ukuran Modul (`AGENTS.md`):** Semua file renderer, platform shell, state, dan Kotlin tetap di bawah 800 baris (`layout.rs`, `expanded.rs`, `window.rs`, `settings_ui.rs`). Pecah ke modul baru daripada menumpuk satu file monolit.

---

## File Ownership Boundaries

- **Shared Contracts (Sequential: dikerjakan Koordinator dulu di `phase3-coord` sebelum paralel):**
  - `tokens/design-tokens.json` *(bila menambah `settings_width_dp` / `settings_height_dp` -> jalankan `python scripts/gen-tokens.py`)*
  - `crates/ollo-core/**`
  - `crates/ollo-ffi/**`
  - `crates/ollo-renderer/**`
  - `crates/ollo-platform-win/Cargo.toml` *(pre-add feature Win32 OLE, Shell, DataExchange, Memory, FileSystem)*
  - `apps/android/app/src/main/generated/**`, `apps/android/app/src/main/jniLibs/**`, `apps/android/app/src/main/java/dev/ollo/app/generated/DesignTokens.kt`, `apps/macos/Sources/OlloMac/Generated/DesignTokens.swift`
  - `apps/android/app/src/main/java/dev/ollo/app/bridge/**` & `apps/android/app/src/test/java/dev/ollo/app/OlloCoreBridgeTest.kt` *(sinkronkan signature `FfiSnapshot` di Step 0 agar checkpoint Android hijau; Track B nanti bebas memperluas atau menambah wrapper/repository di `apps/android/app/src/main/java/**`)*
- **Track A (`phase3-win-a`) Allowed Paths:**
  - `crates/ollo-platform-win/src/**`
  - `apps/desktop/**`
- **Track B (`phase3-android-b`) Allowed Paths:**
  - `apps/android/app/src/main/java/**`
  - `apps/android/app/src/main/res/**`
  - `apps/android/app/src/main/AndroidManifest.xml`
  - `apps/android/app/src/test/**`
- **Forbidden Paths (Untuk Kedua Worker):**
  - `tokens/*`, `AGENTS.md`, `Cargo.toml`, `Cargo.lock`, `crates/ollo-core/**`, `crates/ollo-ffi/**`, `crates/ollo-renderer/**`, `crates/ollo-platform-mac/**`, `crates/ollo-platform-linux/**`, `apps/macos/**`, `apps/gnome-extension/**`, `apps/android/app/src/main/generated/**`, `apps/android/app/src/main/jniLibs/**`, serta folder track lawan.

---

## Pre-Flight Checklist

- [x] Working tree `main` bersih dan `check-guards.ps1` + `cargo test --workspace` hijau di `phase3-coord`.
- [x] `~/.config/opencode/opencode.json` mengunci `"model": { "providerID": "openai", "model": "gpt-6.3-astra-fast", "variant": "xhigh" }` (`opencode.cmd debug config`).
- [x] MCP wajib (`rust-anything`, `codegraph`, `ast-grep`, `context7`) terverifikasi aktif (`opencode.cmd mcp list` / Antigravity).
- [x] Skill `apply-plan`, `ponytail`, `test-driven-development`, `verification-before-completion`, dan `docs/os-capabilities-matrix.md` sudah dibaca.

---

## Langkah Eksekusi

### Step 0: Shared Tokens, Core Contracts, UniFFI, Renderer & Cargo Deps (Koordinator di `phase3-coord`)

- [x] **0.1 Design Tokens & Fluent Locales:**
  - Tambah `settings_width_dp` (`460.0`) dan `settings_height_dp` (`460.0`) di `tokens/design-tokens.json`, lalu jalankan `python scripts/gen-tokens.py` dan verifikasi `--check`.
  - Tambah string Fluent di `crates/ollo-core/locales/en-US/main.ftl` dan `id-ID/main.ftl` untuk Shelf (`ollo-shelf-drop-hint`, `ollo-shelf-clear`, `ollo-shelf-remove`, `ollo-shelf-share`, `ollo-shelf-drag-count`), Productivity (`ollo-action-focus-reset`, `ollo-notes-title`, `ollo-notes-empty`, `ollo-clipboard-title`, `ollo-clipboard-empty`, `ollo-clipboard-copy`, `ollo-clipboard-clear`, `ollo-clipboard-redacted`), dan Settings (`ollo-settings-locale`, `ollo-settings-placement`, `ollo-settings-features`, `ollo-settings-placement-notch`, `ollo-settings-placement-floating`, `ollo-settings-placement-split`, `ollo-settings-autoshrink`, `ollo-settings-feature-media`, `ollo-settings-feature-visualizer`, `ollo-settings-feature-hud`, `ollo-settings-feature-shelf`, `ollo-settings-feature-pomodoro`, `ollo-settings-feature-privacy-redaction`, `ollo-settings-feature-mascot`, `ollo-action-mic-permission`).

- [x] **0.2 Core Shelf, Productivity, Clipboard, Config & Atomic Storage (`crates/ollo-core`):**
  - Perluas `features/shelf.rs`: batas jumlah entri (`MAX_SHELF_ITEMS = 24`), helper validasi symlink/canonical boundary inside sandbox, dan helper format ukuran file (`format_bytes_compact`).
  - Tambah `features/notes.rs` (`NotesStore`, batas `MAX_NOTES_BYTES`, normalisasi teks aman) dan `features/clipboard.rs` (`ClipboardEntry`, `ClipboardHistory` kapasitas `12`, deduplikasi, deteksi heuristik sensitif/OTP, serta penghormatan `privacy_redaction`).
  - Tambah `features/storage.rs` (di luar `src/state/` agar `state/` tetap pure): helper atomik `save_config_atomic` / `load_config_or_default`, `save_notes_atomic` / `load_notes_or_empty`, dan `copy_into_shelf_sandbox` (copy bounded + cleanup file saat entry dihapus; jangan pernah memindahkan/cut file asli pengguna).
  - Tambah `FeatureFlagKind` dan perluas `AppAction` + `RenderSnapshot` (`config`, `shelf_items`, `notes_text`, `clipboard`) di `state/app.rs`:
    - `AppAction::StageShelfItem(ShelfEntry)`, `RemoveShelfItem { id }`, `ClearShelf`, `RequestShelfExport { id }`
    - `AppAction::UpdateNotes { text }`
    - `AppAction::PushClipboardEntry { text, sensitive, now_ms }`, `CopyClipboardEntry { id }`, `ClearClipboard`
    - `AppAction::SetAutoShrinkFullscreen(bool)`, `SetFeatureFlag { flag, enabled }`
    - Integrasikan sub-second accumulator Pomodoro di `OlloAppState::tick` agar `pomodoro.remaining_secs` berkurang setiap 1 detik penuh saat `is_running == true` (dan set `MascotMood::Proud` saat fokus selesai).
    - Sediakan antrean outbound non-blocking `take_clipboard_requests()`, `take_shelf_exports()`, dan flag `take_config_dirty()` / `take_notes_dirty()` agar host platform mengeksekusi I/O tanpa memblokir state.
  - Tambah unit test (TDD) di `ollo-core` untuk setiap kontrak di atas termasuk CWE-22 symlink/traversal, OTP/privacy redaction, atomic save/reload, dan Pomodoro countdown via `AppAction::Tick`.

- [x] **0.3 UniFFI Surface & Android Bindings Alignment (`crates/ollo-ffi` + `apps/android`):**
  - Perluas `crates/ollo-ffi/src/lib.rs` dengan `FfiShelfEntry`, `FfiClipboardEntry`, `FfiFeatureFlag`, `FfiConfigState`, `FfiAction` baru, getter/take queues (`take_clipboard_requests`, `take_shelf_exports`), serta perluas `FfiSnapshot`.
  - Sinkronkan `OlloCoreBridge.kt`, `NativeOlloCoreBridge.kt`, `FallbackOlloCoreBridge.kt`, dan `OlloCoreBridgeTest.kt` di `apps/android` agar kompilasi & unit test bridge hijau.
  - Regenerate Kotlin bindings (`apps/android/app/src/main/generated/uniffi/ollo_ffi/ollo_ffi.kt` dengan `--config apps/android/uniffi.toml`) dan rebuild 3 ABI `libollo_ffi.so` via `cargo ndk`.

- [x] **0.4 Renderer Shelf, Productivity & Interactive Desktop Settings (`crates/ollo-renderer`):**
  - Pecah modul baru `crates/ollo-renderer/src/settings_ui.rs` agar `expanded.rs`, `layout.rs`, dan `scene.rs` tetap ringkas (`< 800` baris).
  - Perluas `icons.rs` dengan ikon bersih (`folder_shelf`, `trash_clear`, `reset_timer`, `copy_clip`, `check_toggle`).
  - Perluas `layout.rs` / `expanded.rs` / `scene.rs` / `a11y.rs`:
    - `ShellMode::DragTarget`: tampilkan ikon file drop + jumlah/hint `ollo-shelf-drop-hint`.
    - `ActiveTab::Shelf`: tampilkan hingga 3 baris file aktif (`display_name` + ukuran), tombol hapus/export per item, dan tombol `Clear` (`ShellHitAction::RemoveShelfItem(usize)`, `ExportShelfItem(usize)`, `ClearShelf`).
    - `ActiveTab::Focus`: tambah tombol `ResetPomodoro`, ringkasan `Notes`, serta 2 entri terbaru `Clipboard` + tombol `Copy` / `Clear`.
    - `settings_ui.rs`: fungsi `build_settings_scene`, `render_settings_offscreen_png`, `SettingsLayoutRegions` + `SettingsHitAction` (`SetLocale`, `SetPlacement`, `ToggleAutoShrink`, `ToggleFeature`), serta `build_settings_accesskit_tree` yang menampilkan **1:1 live Island preview** di bagian atas dan kontrol interaktif di bagian bawah.
  - Tambah preview `--render-preview` (`ollo_drag_target.png`, `ollo_expanded_shelf.png`, `ollo_settings.png`) di `apps/desktop/src/main.rs` lalu **inspeksi visual seluruh PNG** via `read_file`.

- [x] **0.5 Pre-Add Win32 Crate Features & Checkpoint Step 0:**
  - Tambah feature `Win32_System_Ole`, `Win32_UI_Shell`, `Win32_UI_Shell_Common`, `Win32_System_DataExchange`, `Win32_System_Memory`, `Win32_Storage_FileSystem` ke `crates/ollo-platform-win/Cargo.toml`.
  - Jalankan `python scripts/gen-tokens.py --check`, `check-guards.ps1`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `--selftest`, dan `.\gradlew.bat --no-daemon testDebugUnitTest lintDebug`, lalu commit ke `phase3-coord`.

---

### Step 1: Track A — Windows OLE Drag-Drop, Clipboard, Notes/Config Persistence & Interactive Settings (`phase3-win-a`)

- [x] **1.1 OLE `IDropTarget` & `DoDragDrop` File Shelf (`crates/ollo-platform-win/src/shell/shelf.rs`):**
  - Gunakan `OleInitialize` (dengan RAII `Drop` `OleUninitialize`) dan `RegisterDragDrop` / `RevokeDragDrop` pada overlay HWND (seluruh metode COM `DragEnter`, `DragOver`, `DragLeave`, `Drop` dibungkus `callback_boundary` / `catch_unwind`).
  - Saat drag masuk ke area pill (`CF_HDROP`), kirim `AppAction::SetDragHover { active: true, ... }` tanpa mencuri fokus; saat drop, salin file secara bounded di background worker ke `%LOCALAPPDATA%\Ollo\shelf\` lewat helper `ollo-core` (`copy_into_shelf_sandbox`) -> `StageShelfItem`.
  - Implementasikan drag-out (`DoDragDrop` + `IDataObject` dengan `CF_HDROP`) atau fallback `Shell` open/export dari aksi `ExportShelfItem` di tab `Shelf`, serta hapus file salinan di sandbox saat `RemoveShelfItem`/`ClearShelf`.

- [x] **1.2 Event-Driven Clipboard Watcher & Pomodoro 1s Timer (`crates/ollo-platform-win/src/shell/watchers/clipboard.rs` + `timers.rs`):**
  - Daftarkan `AddClipboardFormatListener` / `RemoveClipboardFormatListener` (`WM_CLIPBOARDUPDATE`) untuk menangkap perubahan teks clipboard (`CF_UNICODETEXT`) secara event-driven (`0%` idle CPU), menghormati `ExcludeClipboardContentFromMonitorProcessing` / `privacy_redaction`, dan melayani `take_clipboard_requests()` kembali ke Windows clipboard.
  - Tambah `POMODORO_TIMER_ID` (`1000 ms`) di `timers.rs` yang aktif **hanya** saat `snapshot.pomodoro.is_running == true` dan langsung `KillTimer` saat jeda/berhenti.

- [x] **1.3 Persistensi Atomik Config/Notes & Interactive Destroy-on-Close Settings (`crates/ollo-platform-win/src/shell/`):**
  - Muat `OlloConfig` dan `NotesStore` saat startup dari `%LOCALAPPDATA%\Ollo\` (bila ada) dan simpan atomik saat berubah (`config_dirty` / `notes_dirty`) di luar hot path render.
  - Hubungkan `window.rs`, `gpu.rs`, dan `shell/mod.rs` ke `build_settings_scene` + `SettingsLayoutRegions` (`!state.overlay`): klik kontrol bahasa, penempatan pill, auto-shrink fullscreen, dan toggle fitur di jendela Settings langsung memperbarui `OlloCore` dan **1:1 live Island preview** di atasnya, termasuk dukungan drag/paste scratch notes atau toggle fitur tanpa merusak **Destroy-on-Close** (`WM_CLOSE` tetap menjatuhkan 100% HWND + `CompositionSurface` + layout Settings).
  - Perluas unit test (`cargo test -p ollo-platform-win`) dan `--overlay-spike --smoke` (`crates/ollo-platform-win/src/shell/smoke.rs`) untuk memverifikasi alur Pomodoro tick/reset + timer mati saat pause, drag-hover/stage/remove shelf, clipboard redaction, dan klik toggle di jendela Settings + teardown bersih.

---

### Step 2: Track B — Android Share Sheet, Shelf UI, Productivity & Settings (`phase3-android-b`)

- [x] **2.1 Sandbox Shelf Repository, `FileProvider` & Share Sheet Intake (`apps/android`):**
  - Tambah `res/xml/file_paths.xml` yang hanya mengekspose direktori internal `files/shelf/` + daftarkan `<provider android:name="androidx.core.content.FileProvider" ...>` serta intent-filter `ACTION_SEND` & `ACTION_SEND_MULTIPLE` di `AndroidManifest.xml`.
  - Buat `OlloStorageRepository.kt` untuk menyimpan `config.json` & `notes.txt` secara atomik (`write tmp -> rename`), menyalin URI intake Share Sheet ke `files/shelf/` dengan sanitasi nama file + batas ukuran (`MAX_FILE_BYTES`), dan mengekspor URI `FileProvider` untuk share-out dari tab `Shelf`.
  - Sinkronkan lifecycle `OlloAccessibilityService`, `MainActivity`, dan `OlloCoreBridge` memakai store bersama tersebut.

- [x] **2.2 Pomodoro 1s Loop, Notes & Clipboard History (`apps/android`):**
  - Jalankan coroutine ticker 1 detik yang hanya aktif selama `uiState.pomodoroRunning == true` (`0%` CPU saat pause/idle), plus tombol `Reset` di UI tab `Focus`.
  - Tambah panel **Scratch Notes** & **Clipboard History** (mengambil teks clipboard atas aksi user / foreground tanpa melanggar batasan background clipboard Android 10+, dan memfilter `ClipDescription.EXTRA_IS_SENSITIVE` + heuristic OTP saat `privacy_redaction` aktif).
  - Pastikan semua overlay input tetap menjaga `FLAG_NOT_FOCUSABLE` saat tidak mengetik dan tidak pernah memicu fokus nyasar.

- [x] **2.3 Compose UI `Shelf`, `Focus`, `DragTarget` & Layar Settings (`apps/android/.../ui/` & `MainActivity.kt`):**
  - Buat sub-komponen ringkas (tiap file `< 300` baris, memakai `OlloDesignTokens`) seperti `IslandShelfContent.kt`, `IslandFocusContent.kt`, dan `OlloSettingsPanel.kt`:
    - Tab `Shelf`: daftar file tersimpan, tombol **Share out**, tombol hapus satu per satu / bersihkan semua, serta info hint Share-in ke Ollo.
    - Tab `Focus`: countdown Pomodoro + `Start/Pause` + `Reset`, ringkas Notes & entri Clipboard terbaru (Copy / Clear).
    - `MainActivity.kt` / `OlloSettingsPanel.kt`: kontrol interaktif untuk Bahasa (`en-US` / `id-ID`), Placement, Auto-Shrink, Feature Toggles (tersimpan persisten), plus tombol izin runtime opsional **`RECORD_AUDIO`** untuk Audio Visualizer agar pengguna tidak perlu membuka App Info secara manual.
  - Tambah unit test JVM untuk sanitasi filename Android, redaksi clipboard sensitif (`EXTRA_IS_SENSITIVE`), persistensi config/notes, dan mapping bridge/UI baru, lalu jalankan `.\gradlew.bat --no-daemon testDebugUnitTest lintDebug` (tutup emulator/daemon sebelum selesai).

---

### Step 3: Integrasi, Visual Review & Push (`phase3-coord`)

- [x] Review diff kedua worker (`phase3-win-a` dan `phase3-android-b`) memakai `ponytail-review`, `security-audit` fokus CWE-22 & CWE-200, dan `docs/os-capabilities-matrix.md`.
- [x] Merge berurutan ke `phase3-coord`, selesaikan konflik kecil (jika ada), lalu rilis worker & hapus child worktrees (`ORCA orchestration worker-release` & `ORCA worktree rm`).
- [x] Jalankan seluruh Mandatory Merge Gate di bawah sebelum merge ke `main` dan verifikasi status CI GitHub Actions (`.github/workflows/ci.yml`: `guards-and-tokens`, `rust-matrix`, `macos-swift`, `android-check`).

---

## Mandatory Merge Gate

- [x] `python scripts/gen-tokens.py --check`
- [x] `powershell -ExecutionPolicy Bypass -File .\scripts\check-guards.ps1` (Windows) / `./scripts/check-guards.sh` (Unix)
- [x] `cargo fmt --all --check`
- [x] `cargo clippy --workspace --all-targets -- -D warnings`
- [x] `cargo test --workspace`
- [x] `cargo run -p ollo-desktop -- --selftest`
- [x] `cargo run -p ollo-desktop -- --render-preview .preview` + inspeksi visual semua PNG (`read_file`, termasuk `ollo_drag_target.png`, `ollo_expanded_shelf.png`, dan `ollo_settings.png`)
- [x] `cargo run -p ollo-desktop -- --overlay-spike --smoke` (di host Windows)
- [x] Android: `.\gradlew.bat --no-daemon testDebugUnitTest lintDebug` (di `apps/android/`)
- [x] `.github/workflows/ci.yml` hijau penuh di GitHub (`ubuntu-latest`, `macos-latest`, `windows-latest`) — run `49054723912`
- [x] Jalankan `ponytail-review` pada diff final sebelum merge ke `main`
