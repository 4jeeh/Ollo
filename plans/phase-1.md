# Plan: Phase 1 Core Shell & Transient HUD

- **Status:** `Completed (All Host & GitHub Actions CI Passed)`
- **Execution Mode:** `orca-workers` (Koordinator mengerjakan Pre-Flight & Step 0 secara berurutan di `phase1-coord`, lalu men-spawn Track A dan Track B secara paralel lewat `ORCA orchestration worker-start`)
- **Base Branch:** `main`
- **Target Branch / Worktree:** `phase1-coord`

### Cara Buka Chat Baru di Orca (Buat Phase 1)
- **Nama Worktree / Tab Chat Koordinator:** `phase1-coord` (buat worktree baru dari `main` di Orca, belum dibuat sekarang)
- **Pilih Model Koordinator di Chat UI:** `Gemini 4 Neon` (`xhigh`) *(eskalasi ke `Gemini 4 Carbon` hanya jika Step 0 / Merge menemukan bug DX12/GPU/hook yang mentok)*
- **Worker Otomatis yang Dipanggil (`--agent opencode`):**
  - Track A (`Windows`): `phase1-win-sol-a` -> `openai/gpt-6.2-sol` (`variant: xhigh` dari `~/.config/opencode/opencode.json`)
  - Track B (`Android`): `phase1-android-sol-b` -> `openai/gpt-6.2-sol` (`variant: xhigh` dari `~/.config/opencode/opencode.json`)
  - *(Eskalasi opsional bila mentok: `openai/gpt-6.2-astra` `Xhigh`)*
- **Prompt Awal di Chat `phase1-coord`:** `Terapkan @plans/phase-1.md`

---

## Ringkasan Tujuan

Mengubah pondasi overlay Phase 0 menjadi **Dynamic Island shell yang hidup dan interaktif** untuk mode `Collapsed`, `Compact`, `Peek`, dan `Expanded` beserta **Transient HUD real-time** (Volume, Brightness, Battery/Power, Mic/Camera Privacy), tetap menjaga **0% focus stealing**, **0.00% idle CPU**, dan kompatibilitas CI lintas-4 OS.

> **Spec Rujukan:** [docs/blueprint-v0.1.md](../docs/blueprint-v0.1.md) Section 4 & 7, [docs/os-capabilities-matrix.md](../docs/os-capabilities-matrix.md), [docs/orca-workflow.md](../docs/orca-workflow.md), dan [AGENTS.md](../AGENTS.md).

---

## Worker Assignments (Eksekutor & Model per Track)

> Default rutin (80%): **Koordinator `Gemini 4 Neon` (`xhigh`)** + **Worker `--agent opencode`** (tanpa `--model`/`--effort` saat `worker-start`, agar Orca membuat `--worktree new-child` dalam 1 langkah dan memakai default `~/.config/opencode/opencode.json`: `openai/gpt-6.2-sol` + `variant: "xhigh"`).
> Pakai **eskalasi (20%)** hanya bila perlu: **`Gemini 4 Carbon`** sebagai Koordinator jika muncul bug sinkronisasi GPU/DX12/`SetWinEventHook` yang rumit, dan **`--agent opencode --model openai/gpt-6.2-astra`** (2 langkah: `orca worktree create` dulu lalu `worker-start --worktree "path:<path>"` tanpa `--effort`, atau lewat tab Chat `OpenCode` pilih `GPT-6.2 Astra` + `Xhigh`).

| Scope / Track | Role | `--agent` | `--model` | `--effort` | Worktree Name (`new-child`) | Tujuan Utama |
| --- | --- | --- | --- | --- | --- | --- |
| **Step 0 & Merge** | Koordinator / Eksekutor Utama | *(chat Orca aktif)* | `Gemini 4 Neon` (`Carbon` jika spike/audit) | `xhigh` | `phase1-coord` | Kontrak `ollo-core` / `ollo-ffi` / `ollo-renderer` + PNG visual check + Merge Gate |
| **Track A (Windows)** | Worker A (`sol-a`) | `opencode` | `config default` (`openai/gpt-6.2-sol`) | `config variant: xhigh` *(omit CLI `--effort`)* | `phase1-win-sol-a` | Live Win32 shell + one-shot expiry + WASAPI/Privacy/Battery/Fullscreen watchers + hit-map |
| **Track B (Android)** | Worker B (`sol-b`) | `opencode` | `config default` (`openai/gpt-6.2-sol`) | `config variant: xhigh` *(omit CLI `--effort`)* | `phase1-android-sol-b` | Compose UI 4 mode (`Collapsed`–`Expanded`), DisplayCutout, & Android HUD/Privacy watchers |

> Catatan Track C (macOS & Linux): Pengembangan host berjalan di Windows, jadi `crates/ollo-platform-mac`, `apps/macos`, `crates/ollo-platform-linux`, dan `apps/gnome-extension` dijaga tetap kompatibel penuh dengan kontrak Step 0 dan diverifikasi via GitHub Actions (`.github/workflows/ci.yml`: `rust-matrix`, `macos-swift`). Adapter OS native macOS/Linux dipisah ke milestone lanjutan atau runner masing-masing.

---

## Tooling Requirements (Dibaca Otomatis Sebelum Mulai)

> Agent wajib mengecek daftar ini terhadap [.agents/tooling/skills-plugins.md](../.agents/tooling/skills-plugins.md) dan [.agents/tooling/mcp-servers.md](../.agents/tooling/mcp-servers.md).

| Kategori | Nama Tool | Wajib / Opsional | Harness | Tujuan di Plan Ini |
| --- | --- | --- | --- | --- |
| **Skills** | `apply-plan`, `orchestration`, `orca-cli`, `verification-before-completion` | Wajib | Antigravity + OpenCode | Pre-flight, koordinasi worktree paralel, dan Merge Gate |
| **Skills** | `ponytail`, `ponytail-review`, `test-driven-development`, `systematic-debugging` | Wajib | Antigravity + OpenCode | TDD state/HUD logic, diff ramping, dan lacak akar bug OS watcher |
| **Skills** | `android-cli`, `context7-mcp` | Wajib | Antigravity + OpenCode | Uji unit/lint Android (`gradle --no-daemon`) & docs API `windows`/`vello`/`uniffi` |
| **Plugins** | `coderabbit` (`code-review`), `android-device-hub` | Opsional | Antigravity Only | Review lokal CodeRabbit & inspeksi layar emulator bila tersedia |
| **MCP Servers** | `rust-anything`, `codegraph`, `ast-grep`, `context7` | Wajib | Antigravity + OpenCode | Analisis Rust, call-graph lintas-crate, pencarian AST, referensi crate |

---

## Kondisi Baseline `main` & Celah Menuju Phase 1

Yang sudah selesai di Phase 0 (`main`):
- `crates/ollo-core`: 3-layer state (`ShellGeometryState`, `PrioritySlotQueue`, `MascotState`), `OlloCore`, Fluent `en-US`/`id-ID`, dan tokens codegen (`tokens/design-tokens.json`).
- `crates/ollo-ffi`: `OlloCoreHandle`, `FfiAction`, `FfiSnapshot`, dan `libollo_ffi.so` + Kotlin bindings terpasang di `apps/android`.
- `crates/ollo-renderer`: baru menggambar kapsul obsidian + lingkaran aura + 6 bar equalizer media (`scene.rs`), dan AccessKit tree dasar (`a11y.rs`). **Belum ada rendering teks, progress bar HUD (`Volume`/`Brightness`/`Battery`), badge privacy, maupun tab/konten `Expanded`.**
- `crates/ollo-platform-win` & `apps/desktop`: baru memiliki DX12 DirectComposition spike (`--overlay-spike --smoke`), **belum ada** one-shot timer untuk auto-dismiss `TransientHud` maupun OS watchers nyata (WASAPI volume, Registry mic/cam privacy, Power/Battery, fullscreen suppression, hit-testing tab `Expanded`).
- `apps/android`: `OlloIslandOverlay` baru menggambar lingkaran aura + 1 baris teks (`summaryText`), masih memakai workaround lokal `hudExpiresAtMs` di `NativeOlloCoreBridge.kt`, dan belum memiliki OS watchers untuk volume/baterai/privasi mic & kamera maupun penyesuaian `DisplayCutout`.

---

## Review Focus (Edge Cases & Failure Modes Wajib Dites)

1. **Auto-Dismiss Wakeup & 0.00% Idle CPU:** Saat `TransientHud` (`1800ms`) muncul di `Peek`, spring berhenti dulu setelah ~400ms (`is_animating == false`). Host wajib menjadwalkan one-shot wakeup dari `next_expiry_ms`, membangunkan core tepat saat TTL habis agar kapsul kembali ke `Collapsed`, lalu mematikan semua timer (`0` polling saat diam).
2. **Burst Input & Deduplikasi In-Place:** Perubahan volume/brightness cepat beruntun (`10% -> 80%`) meng-upsert `hud:volume` tanpa duplikat antrean, tanpa flicker, dan selalu memperpanjang deadline TTL.
3. **Fullscreen Suppression vs Privacy Priority:** Saat jendela fullscreen aktif (`auto_shrink_fullscreen = true`), `TransientHud` dan `MediaLive` tertekan ke `Collapsed`, tetapi `PrivacyAlert` (mic/kamera aktif) dan `CriticalCall` tetap menembus tampil.
4. **Hardware / Permission Tidak Tersedia:** Desktop tanpa baterai, monitor eksternal tanpa kontrol kecerahan, mesin headless tanpa audio device, atau Android tanpa izin opsional harus terdegradasi aman tanpa `.unwrap()`, panic COM/FFI, atau pesan error palsu.
5. **Zero Focus Stealing & Selective Hit-Testing:** Klik kiri di luar bounds kapsul tembus (`HTTRANSPARENT`), klik pada kapsul/tab `Expanded` memicu aksi tanpa mencuri fokus keyboard (`MA_NOACTIVATE` di Windows, `FLAG_NOT_FOCUSABLE` di Android), dan `WM_NCHITTEST` di Windows mengikuti ukuran kapsul terbaru setiap animasi berhenti.

---

## File Ownership Boundaries

- **Shared Contracts (Sequential: dikerjakan Koordinator dulu di `phase1-coord` sebelum worker jalan):**
  - `Cargo.toml`, `Cargo.lock` *(hanya bila menambah/menyelaraskan crate rendering teks `ollo-renderer`)*
  - `crates/ollo-core/**`
  - `crates/ollo-ffi/**`
  - `crates/ollo-renderer/**`
  - `apps/android/app/src/main/generated/**` *(regenerasi UniFFI Kotlin bindings jika kontrak `ollo-ffi` berubah)*
- **Track A (`phase1-win-sol-a`) Allowed Paths:**
  - `crates/ollo-platform-win/**`
  - `apps/desktop/**`
- **Track B (`phase1-android-sol-b`) Allowed Paths:**
  - `apps/android/**` *(selain `src/main/generated/`)*
- **Forbidden Paths (Untuk Kedua Worker):**
  - `tokens/*`, `AGENTS.md`, `crates/ollo-core/**`, `crates/ollo-ffi/**`, `crates/ollo-renderer/**`, `crates/ollo-platform-mac/**`, `crates/ollo-platform-linux/**`, `apps/macos/**`, `apps/gnome-extension/**`, serta folder track lawan.

---

## Pre-Flight Checklist

- [x] Working tree `main` bersih dan `check-guards.ps1` + `cargo test --workspace` hijau di `phase1-coord`.
- [x] `~/.config/opencode/opencode.json` mengunci `"model": { "providerID": "openai", "model": "gpt-6.2-sol", "variant": "xhigh" }` (verifikasi lewat `opencode.cmd debug config`).
- [x] MCP wajib (`rust-anything`, `codegraph`, `ast-grep`, `context7`) terverifikasi aktif di harness aktif (`opencode.cmd mcp list` / Antigravity).
- [x] Skill `apply-plan`, `ponytail`, `test-driven-development`, `verification-before-completion`, dan `docs/os-capabilities-matrix.md` sudah dibaca.

---

## Langkah Eksekusi

### Step 0: Shared Core, UniFFI & Renderer Upgrades (Koordinator di `phase1-coord`)

- [x] **0.1 Core HUD Localization & Wakeup Deadline (`crates/ollo-core`):**
  - Tambah key Fluent yang kurang di `crates/ollo-core/locales/en-US/main.ftl` dan `id-ID/main.ftl` (mis. `ollo-hud-network`, `ollo-mode-collapsed`, `ollo-mode-expanded`, serta label status ringkas Phase 1).
  - Tambah helper `PrioritySlotQueue::next_expiry_ms(&self) -> Option<u64>` dan field `pub next_expiry_ms: Option<u64>` pada `RenderSnapshot` (`crates/ollo-core/src/state/app.rs`) yang menghitung deadline `expires_at_ms` terdekat di antrean.
  - Tambah resolver label HUD terlokalisasi di `OlloCore` (mis. `format_hud_label(&self, metric: &str, percent: u8) -> String` memakai `ollo-hud-volume`, `ollo-hud-brightness`, `ollo-hud-battery`, `ollo-hud-network` dengan fallback rapi).
  - Tambah unit test (TDD): `next_expiry_ms` berubah saat `TriggerHud`, hilang saat `prune_expired`, serta test `SetFullscreenSuppressed(true)` tetap meloloskan `PrivacyAlert` tetapi menekan `TransientHud`.

- [x] **0.2 UniFFI Surface Update (`crates/ollo-ffi` + Android bindings):**
  - Tambah field ke `FfiSnapshot` di `crates/ollo-ffi/src/lib.rs`: `next_expiry_ms: Option<u64>`, `slot_kind: Option<FfiSlotKind>`, `hud_percent: Option<u8>`, `privacy_mic_active: bool`, `privacy_cam_active: bool`.
  - Ganti hardcoded `format!("{metric}: {percent}%")` di `build_snapshot` dengan resolver Fluent dari `ollo-core`.
  - Pastikan action `UpdatePrivacy` juga punya helper method/roundtrip test di `OlloCoreHandle`, lalu regenerate Kotlin bindings ke `apps/android/app/src/main/generated/uniffi/ollo_ffi/ollo_ffi.kt`. *(Catatan: cek apakah `libollo_ffi.so` perlu rebuild `cargo ndk`; jika ya, lakukan di Step 0 agar Track B bisa langsung menguji/menggunakan ABI terbaru).*

- [x] **0.3 Renderer Konten HUD, Teks & Expanded Shell (`crates/ollo-renderer`):**
  - Tambah rendering teks & ikon vektor di `crates/ollo-renderer/src/scene.rs` (serta helper layout hit-box `ShellLayoutRegions` agar `a11y.rs` dan platform shell bisa mengetahui koordinat tiap tab di `Expanded`):
    - **Collapsed:** aura maskot + status indicator dot.
    - **Compact:** ringkas timer/media/call icon + label pendek.
    - **Peek:** ikon kategori (`Volume`/`Brightness`/`Battery`/`Privacy`), teks Fluent terlokalisasi, dan bar persentase horizontal (`ACCENT_EMERALD` / `ACCENT_AMBER` / `ACCENT_CRIMSON` dari `generated_tokens::colors`).
    - **Expanded:** bar 5 tab (`Media`, `Shelf`, `Focus`, `Alerts`, `Companion` dengan highlight tab aktif) + panel isi Phase 1 (mis. status ringkas, tombol aksi Focus/Mascot, atau pesan kosong terlokalisasi).
  - Jaga paritas antara `build_gpu_scene` dan `render_offscreen_png` (`vello_cpu`), serta perbarui `build_accesskit_tree` di `crates/ollo-renderer/src/a11y.rs` agar mengekspos tab & label HUD terlokalisasi.
  - Jalankan `cargo run -p ollo-desktop -- --render-preview .preview` dan **inspeksi visual seluruh PNG hasil render** dengan `read_file` sebelum lanjut ke worker paralel.

- [x] **0.4 Checkpoint Baseline Step 0:**
  - Jalankan `python scripts/gen-tokens.py --check`, `check-guards.ps1`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, dan `cargo run -p ollo-desktop -- --selftest` di `phase1-coord`, lalu commit ke branch `phase1-coord`.

---

### Step 1: Track A — Windows Live Shell, Watchers & Interactive Controls (`phase1-win-sol-a`)

- [x] **1.1 Refaktor Ringkas Struktur Shell Windows (`crates/ollo-platform-win` + `apps/desktop`):**
  - Pisahkan komponen `spike` yang stabil menjadi modul shell Phase 1 yang rapi per tanggung jawab (tetap jaga `crates/ollo-platform-win` & `apps/desktop` masing-masing `< 800` baris/file dan `0` `.unwrap()`/`thread::sleep`).
  - Pertahankan flag CLI `ollo-desktop`: `--selftest`, `--render-preview`, `--dump-state`, `--overlay-spike [--smoke]`, dan sediakan mode run live (`ollo-desktop --run` atau default live shell) yang memakai event loop non-blocking.

- [x] **1.2 One-Shot Expiry Timer (`0.00%` Idle CPU):**
  - Ganti logika frame timer supaya selain animasi spring (`FRAME_TIMER_ID`), host menjadwalkan **one-shot Win32 timer** (`EXPIRY_TIMER_ID`) hanya ketika `snapshot.next_expiry_ms` bernilai `Some(deadline)` dan langsung memanggil `KillTimer` saat `None` atau setelah `Tick` memangkas slot expired.
  - Tambah verifikasi di smoke/unit test bahwa setelah HUD `1800ms` selesai auto-dismiss ke `Collapsed`, tidak ada timer aktif tersisa (`last_frame.is_none()` dan tidak ada expiry timer).

- [x] **1.3 Real Windows System Watchers (Background Worker + Wakeup Message, RAII Shutdown):**
  - **Audio Master Volume (WASAPI):** dengarkan perubahan endpoint volume/mute via `IAudioEndpointVolume` + callback (`AppAction::TriggerHud` `hud:volume`); fallback aman jika host tidak punya perangkat output audio.
  - **Privacy Mic / Camera Watcher:** pantau Registry `ConsentStore\microphone` dan `ConsentStore\webcam` via `RegNotifyChangeKeyValue` pada thread background bernama dengan event handle pembatalan saat drop -> `AppAction::UpdatePrivacy`.
  - **Battery / Power & Display State:** `RegisterPowerSettingNotification` untuk perubahan persen baterai / status AC-DC -> `AppAction::TriggerHud` (`hud:battery`), plus deteksi layar fullscreen pada monitor target via `SetWinEventHook` -> `AppAction::SetFullscreenSuppressed`.
  - Pastikan semua callback COM/Win32 dibungkus `std::panic::catch_unwind` dan deregister di `Drop`.

- [x] **1.4 Hit-Testing Tab & Aksi di Mode `Expanded`:**
  - Hubungkan klik kiri di area tab strip (`ShellLayoutRegions` dari `ollo-renderer`) ke `AppAction::SelectTab`, klik area tombol Focus/Mascot ke `TogglePomodoro` / `PetMascot`, dan klik tombol collapse / klik luar saat expanded ke `ToggleExpanded` tanpa pernah mengambil fokus aktif (`WM_MOUSEACTIVATE -> MA_NOACTIVATE`).
  - Perbarui `apps/desktop` & `--overlay-spike --smoke` agar menguji juga skenario HUD `TriggerHud` -> `Peek` -> auto-dismiss -> `Collapsed`, `SelectTab`, serta klik luar pass-through.

---

### Step 2: Track B — Android Island Modes, DisplayCutout & HUD Watchers (`phase1-android-sol-b`)

- [x] **2.1 Upgrade Bridge & Hapus Workaround Timer Lokal:**
  - Perbarui `OlloCoreBridge.kt`, `NativeOlloCoreBridge.kt`, dan `FallbackOlloCoreBridge` memakai field baru `FfiSnapshot` (`nextExpiryMs`, `slotKind`, `hudPercent`, `privacyMicActive`, `privacyCamActive`), tambah `selectTab`, `togglePomodoro`, `petMascot`, `updatePrivacy`, `triggerBatteryHud`.
  - Hapus field `hudExpiresAtMs` manual di `NativeOlloCoreBridge.kt` dan langsung gunakan `snapshot.nextExpiryMs` dari Rust core (`rememberOlloIslandState.kt`).

- [x] **2.2 Android Transient HUD & Privacy Watchers:**
  - **Volume Watcher:** observe `Settings.System` / `VOLUME_CHANGED_ACTION` (`STREAM_MUSIC`, hanya saat volume berubah, tanpa polling) -> `bridge.triggerVolumeHud(...)`.
  - **Battery Watcher:** dynamic `BroadcastReceiver` (`ACTION_BATTERY_CHANGED` hanya saat persen berubah pada status charging/low threshold atau `ACTION_POWER_CONNECTED`/`DISCONNECTED`) -> HUD baterai.
  - **Mic & Camera Privacy Watcher (API 31+):** `AudioManager.AudioRecordingCallback` & `CameraManager.AvailabilityCallback` -> `bridge.updatePrivacy(...)` (tanpa menambah izin sensitif di `AndroidManifest.xml`, dan `canRetrieveWindowContent` tetap `"false"`).
  - Pastikan seluruh receiver/callback didaftarkan di `onServiceConnected` dan wajib dilepas bersih di `onDestroy`.

- [x] **2.3 Compose Island UI 4 Mode & DisplayCutout Alignment:**
  - Kembangkan `OlloIslandOverlay.kt` (pecah sub-komponen bila mendekati batas file agar tetap ringkas `< 300` baris/file) mengikuti `OlloDesignTokens`:
    - `Collapsed` & `Compact` pill.
    - `Peek` strip dengan ikon + label Fluent + progress bar untuk `Volume`/`Battery` atau indikator dot privasi `Mic`/`Camera`.
    - `Expanded` card dengan 5 tab (`Media`, `Shelf`, `Focus`, `Alerts`, `Companion`) + tombol kontrol cepat Focus & Mascot serta gesture collapse.
  - Perhitungkan `DisplayCutout` (`WindowInsets.displayCutout` / `OverlayBounds.kt`) agar overlay tidak menabrak atau terpotong lubang kamera depan, sambil tetap mempertahankan `FLAG_NOT_FOCUSABLE`.
  - Tambah unit tests JUnit untuk state mapping (`OlloCoreBridgeTest.kt`), `OverlayBoundsTest.kt` (skenario cutout & orientasi), dan jalankan `gradle --no-daemon testDebugUnitTest lintDebug` (tutup emulator/daemon sebelum selesai).

---

### Step 3: Integrasi, Visual Review & Push (`phase1-coord`)

- [x] Review diff kedua worker (`phase1-win-sol-a` dan `phase1-android-sol-b`) memakai `ponytail-review` + `docs/os-capabilities-matrix.md`.
- [x] Merge berurutan ke `phase1-coord`, selesaikan konflik kecil (jika ada), lalu rilis worker & hapus child worktrees (`ORCA orchestration worker-release` & `ORCA worktree rm`).
- [x] Jalankan seluruh Mandatory Merge Gate di bawah sebelum merge ke `main` dan verifikasi status CI GitHub Actions (`.github/workflows/ci.yml`: `guards-and-tokens`, `rust-matrix`, `macos-swift`, `android-check`).

---

## Mandatory Merge Gate

- [x] `python scripts/gen-tokens.py --check`
- [x] `powershell -ExecutionPolicy Bypass -File .\scripts\check-guards.ps1`
- [x] `cargo fmt --all --check`
- [x] `cargo clippy --workspace --all-targets -- -D warnings`
- [x] `cargo test --workspace`
- [x] `cargo run -p ollo-desktop -- --selftest`
- [x] `cargo run -p ollo-desktop -- --render-preview .preview` + inspeksi visual PNG (`read_file`)
- [x] `cargo run -p ollo-desktop -- --overlay-spike --smoke` (di host Windows)
- [x] Android: `gradle --no-daemon testDebugUnitTest lintDebug` (di `apps/android/`)
- [x] `.github/workflows/ci.yml` hijau penuh di GitHub (`ubuntu-latest`, `macos-latest`, `windows-latest`) — seluruh 6 job lulus di GitHub Actions Run `47751024941`
- [x] Jalankan `ponytail-review` pada diff final sebelum merge ke `main`
