# Plan: Phase 5 Single Source of Truth, Native Host FFI Tests & Repo Hygiene

- **Status:** `Selesai` (13 Desember 2026)
- **Execution Mode:** `orca-workers` (Koordinator mengerjakan Step 0 di `phase5-coord`, menjalankan Track A dan Track B secara paralel lewat `orca orchestration worker-start`, lalu menyatukan, melepas binary `.so` dari Git, dan menuntaskan Merge Gate di Step 3)
- **Base Branch:** `main`
- **Target Branch / Worktree:** `phase5-coord`

### Hasil verifikasi

Step 0 (`f3408e7`), Track A (`01fad24`), dan Track B (`db7f0f1`) masuk ke `main` bersama penghapusan tiga binary dari Git (`fdb054d`). Astra Fast `xhigh` menyelesaikan Track B setelah Sol Fast mengalami gangguan server.

- Seluruh 80 tes Rust dan 46 tes JVM lulus. Lint Android mencatat 0 error dan 18 peringatan. Fallback pasif kini 77 baris.
- Semua 16 PNG identik dengan baseline. Selftest dan smoke test overlay Windows lulus.
- Tanpa `.so`, `preReleaseBuild` menolak build dan menampilkan perintah pemulihan. Setelah build ulang, APK memuat `libollo_ffi.so` untuk `arm64-v8a`, `armeabi-v7a`, dan `x86_64`.
- Keenam job [CI](https://github.com/4jeeh/Ollo/actions/runs/49094034118) lulus. [Dry run `v0.1.0-verify`](https://github.com/4jeeh/Ollo/actions/runs/49094274212) menghasilkan APK dan checksum tanpa menerbitkan GitHub Release.

### Cara Buka Chat / Jalankan Otomatis di Orca
- **Nama Worktree Koordinator:** `phase5-coord` (dibuat dari `main`)
- **Model Koordinator (`--agent antigravity`):** `Gemini 4 Neon` (`--model gemini-4-neon --effort xhigh`) penuh dari Step 0 hingga Step 3
- **Worker Otomatis yang Dipanggil (`--agent opencode`):**
  - Track A (`Renderer, Scripts, CI & Docs`): `phase5-renderer-ci-a` -> `--agent opencode` (`config default`: `openai/gpt-6.3-astra-fast`, `variant: xhigh` dari `~/.config/opencode/opencode.json`, 1 langkah `--worktree new-child`)
  - Track B (`Android FFI Tests & Canvas`): `phase5-android-b` -> `--agent opencode --model openai/gpt-6.2-sol-fast` (`reasoningEffort: high` dikunci di `opencode.json` repo; 2 langkah `orca worktree create` -> `worker-start --worktree "path:..." --model openai/gpt-6.2-sol-fast` tanpa `--effort`)
  - **Urutan Fallback jika ChatGPT Business limit:** `vikey/anthropic/claude-opus-5.5` *(cadangan `vikey/anthropic/claude-sonnet-5.5`, tanpa `vikey/agent-coding`)* -> NVIDIA NIM Free (`nvidia/nvidia/nemotron-3-ultra-550b-a55b` untuk Rust/CI -> `nvidia/minimaxai/minimax-m3.1-flash` / `nvidia/z-ai/glm-5.3-flash` untuk Kotlin/Gradle) -> OpenCode Free (`opencode/deepseek-v4.1-flash-free` -> `opencode/mimo-v2.6-flash-free` -> `opencode/big-pickle`) -> Finisher `Gemini 4 Neon` bila progres sudah `>70%`.
- **Prompt Awal:** `Terapkan @plans/phase-5.md`

---

## Ringkasan Tujuan

Membereskan akar kode dan kebersihan repositori sebelum pengembangan fitur pro `v0.2`:
1. **Menutup `shortcut:` terakhir (`tokens/mascot-spec.json` -> `gen-tokens.py`):** memindahkan seluruh koefisien ekspresi dan modifikator aktivitas maskot `O ll o` ke token tunggal sehingga Rust (`crates/ollo-renderer/src/mascot.rs`) dan Android (`OlloMascotCanvas.kt`) identik 100% tanpa angka duplikat.
2. **Menguji Rust asli di Android JVM Test & memangkas `FallbackOlloCoreBridge.kt`:** menjalankan `NativeOlloCoreBridge` dengan `ollo_ffi` host (`.dll`/`.so`/`.dylib` dari `cargo build -p ollo-ffi`) via `-Djna.library.path` di Gradle test + CI `android-check`, sehingga `FallbackOlloCoreBridge.kt` tidak lagi menggandakan state machine `ollo-core` sepanjang ~658 baris dan menyusut menjadi fallback darurat minimal (`< 180` baris).
3. **Membersihkan kontrak pasif & CLI lintas OS:** merapikan pesan `--run` / `--help` pada `apps/desktop/src/main.rs` agar jujur menjelaskan dukungan OS aktif, serta mengaudit kode pasif yang belum terhubung (`weather.rs` / `SyncBridge`) supaya tidak menjadi kode mati.
4. **Mengeluarkan binary `.so` (~2.38 MB) dari Git & meluruskan status OS di `README.md`:** menyediakan skrip `scripts/build-android-ffi.ps1` dan `.sh`, membangun `.so` 3-ABI via `cargo-ndk` di `.github/workflows/release.yml`, menghapus blob `jniLibs/` dari tracking Git, dan menandai Windows/Android sebagai **Active v0.1** serta macOS/Linux sebagai **Scaffold / Developer Preview** secara jujur.

> **Spec Rujukan:** [docs/mascot-design.md](../docs/mascot-design.md), [docs/os-capabilities-matrix.md](../docs/os-capabilities-matrix.md), [AGENTS.md](../AGENTS.md), dan [.agents/tooling/README.md](../.agents/tooling/README.md).

---

## Worker Assignments (Eksekutor & Model per Track)

> Default rutin: Koordinator `Gemini 4 Neon` (`xhigh`) + Worker `--agent opencode` (Track A `config default` `openai/gpt-6.3-astra-fast` `xhigh` via `--worktree new-child`; Track B `openai/gpt-6.2-sol-fast` `high` 2-step). Fallback mengikuti [.agents/tooling/README.md](../.agents/tooling/README.md).

| Scope / Track | Role | `--agent` | `--model` | `--effort` | Worktree Name | Tujuan Utama |
| --- | --- | --- | --- | --- | --- | --- |
| **Step 0 & Step 3** | Koordinator / Eksekutor Utama | `antigravity` | `Gemini 4 Neon` | `xhigh` | `phase5-coord` | Token `expression`, pembersihan stub pasif `ollo-core` + CLI `main.rs`, integrasi track, keluarkan `jniLibs/*.so` dari Git, Merge Gate & verifikasi CI/release |
| **Track A (Renderer, CI & Docs)** | Worker A | `opencode` | `config default` (`openai/gpt-6.3-astra-fast`) | `config variant: xhigh` *(omit `--effort`)* | `phase5-renderer-ci-a` | Migrasi `mascot.rs` ke `mascot_expression`, skrip `build-android-ffi.*`, update `ci.yml` (`cargo build -p ollo-ffi`), update `release.yml` (`cargo-ndk`), & jujur status OS di `README.md` |
| **Track B (Android Bridge & Canvas)** | Worker B | `opencode` | `openai/gpt-6.2-sol-fast` *(2-step existing worktree)* | `high` *(dikunci di `opencode.json`; omit `--effort`)* | `phase5-android-b` | Migrasi `OlloMascotCanvas.kt` ke `MascotExpression` (hapus `shortcut:`), hubungkan JVM unit test ke host `ollo_ffi` via JNA, & pangkas `FallbackOlloCoreBridge.kt` (< 180 baris) |

---

## Tooling Requirements (Dibaca Otomatis Sebelum Mulai)

| Kategori | Nama Tool | Wajib / Opsional | Harness | Tujuan di Plan Ini |
| --- | --- | --- | --- | --- |
| **Skills** | `apply-plan`, `orchestration`, `orca-cli`, `verification-before-completion` | Wajib | Antigravity + OpenCode | Pre-flight, koordinasi worktree paralel, Merge Gate |
| **Skills** | `ponytail`, `ponytail-review`, `ponytail-debt`, `test-driven-development` | Wajib | Antigravity + OpenCode | Pangkas duplikasi tanpa merusak kontrak, pastikan `0` utang `shortcut:` |
| **Skills** | `humanizer`, `android-cli` | Opsional | Antigravity + OpenCode | Bahasa natural di `README.md`, pengecekan Gradle & lint |
| **MCP Servers** | `rust-anything`, `codegraph`, `ast-grep`, `context7` | Wajib | Antigravity + OpenCode | Audit dead code / call-graph lintas crate & konfigurasi Gradle/JNA |

---

## File Ownership Boundaries

- **Shared Contracts (Sequential Step 0 oleh Koordinator di `phase5-coord`):**
  - `tokens/mascot-spec.json`, `scripts/gen-tokens.py`
  - `crates/ollo-core/src/generated_tokens.rs`, `apps/android/app/src/main/java/dev/ollo/app/generated/DesignTokens.kt`, `apps/macos/Sources/OlloMac/Generated/DesignTokens.swift`
  - `crates/ollo-core/**`, `crates/ollo-ffi/**`
  - `apps/desktop/src/main.rs`
- **Track A (`phase5-renderer-ci-a`) Allowed Paths:**
  - `crates/ollo-renderer/src/mascot.rs` *(dan test terkait bila ada di `crates/ollo-renderer/src/`)*
  - `scripts/build-android-ffi.ps1`, `scripts/build-android-ffi.sh`
  - `.github/workflows/ci.yml`, `.github/workflows/release.yml`
  - `README.md`
- **Track B (`phase5-android-b`) Allowed Paths:**
  - `apps/android/app/build.gradle.kts`
  - `apps/android/app/src/main/java/dev/ollo/app/ui/OlloMascotCanvas.kt`
  - `apps/android/app/src/main/java/dev/ollo/app/bridge/**`
  - `apps/android/app/src/test/java/dev/ollo/app/**`
- **Step 3 Final Cleanup Paths (Koordinator di `phase5-coord`):**
  - `.gitignore`, penghapusan tracked blob `apps/android/app/src/main/jniLibs/**`, `plans/phase-5.md`, `plans/README.md`
- **Forbidden Paths (Untuk Kedua Worker Parallel):**
  - `tokens/*`, `scripts/gen-tokens.py`, `scripts/check-guards.*`, `AGENTS.md`, `Cargo.toml`, `Cargo.lock`, `crates/ollo-core/**`, `crates/ollo-ffi/**`, `crates/ollo-platform-*/**`, `apps/desktop/**`, `apps/macos/**`, `apps/gnome-extension/**`, `apps/android/app/src/main/generated/**`, `apps/android/app/src/main/jniLibs/**`, `.gitignore`, serta folder track lawan.

---

## Pre-Flight Checklist

- [x] Working tree `main` bersih dan lulus `python scripts/gen-tokens.py --check`, `check-guards.ps1`, dan `cargo test --workspace` di `phase5-coord`.
- [x] `~/.config/opencode/opencode.json` mengunci `"model": { "providerID": "openai", "model": "gpt-6.3-astra-fast", "variant": "xhigh" }`.
- [x] Verifikasi `cargo ndk --version` serta target Android (`aarch64-linux-android`, `armv7-linux-androideabi`, `x86_64-linux-android`) terpasang di host Windows.
- [x] Skill `apply-plan`, `orchestration`, `ponytail`, `ponytail-debt`, `test-driven-development`, dan `verification-before-completion` sudah dibaca.

---

## Langkah Eksekusi

### Step 0: Token Ekspresi Maskot, Audit Stub Pasif `ollo-core`, & CLI OS (Koordinator di `phase5-coord`)

- [x] **0.1 Blok `expression` di `tokens/mascot-spec.json` & Ekspor `scripts/gen-tokens.py`:**
  - Tambahkan objek `"expression"` ke `tokens/mascot-spec.json` yang menampung seluruh koefisien modifier mood dan activity dari `mascot.rs` / `OlloMascotCanvas.kt`:
    - Pulse & elusan: `squash_x_boost` (`0.08`), `squash_y_boost` (`0.06`), `playful_alt_base` (`0.50`), `playful_alt_scale` (`0.50`), `playful_alt_amp` (`0.14`), `playful_h2_damping` (`0.70`)
    - Moods: `curious_eye_scale` (`1.07`), `curious_right_lift` (`-0.09`), `curious_max_tilt_deg` (`8.0`), `focused_bar_scale` (`0.86`), `focused_or_alert_gap_scale` (`0.86`), `sleepy_bar_scale` (`0.46`), `sleepy_bar_y_offset` (`0.16`), `alert_eye_scale` (`1.05`), `alert_bar_scale` (`1.02`), `alert_ring_stroke_ratio` (`0.055`), `alert_ring_offset` (`0.06`), `proud_bar_scale` (`1.08`), `proud_bar_y_offset` (`-0.06`), `proud_sparkle_size` (`0.16`)
    - Gaze & activity: `gaze_shift_x` (`0.08`), `gaze_shift_y` (`0.06`), `detail_min_unit_h` (`24.0`), `music_bar_base` (`0.55`), `music_bar_gain` (`0.60`), `holding_file_gap_scale` (`3.15`), `wave_greet_*`, `wave_hold_eye`, `wave_think_*`
  - Perbarui `scripts/gen-tokens.py` untuk memancarkan modul `mascot_expression` (Rust), `MascotExpression` (Swift), dan `OlloDesignTokens.MascotExpression` (Kotlin). Jalankan `python scripts/gen-tokens.py` dan `--check`.

- [x] **0.2 Pembersihan Kontrak Pasif & Pesan CLI `apps/desktop/src/main.rs`:**
  - Audit penggunaan `WeatherSnapshot`, `WeatherCondition`, `SyncBridge`, `NoopSyncBridge`, dan `QrShareMetadata` di seluruh workspace via `rust-anything` / `codegraph`:
    - Jika tidak ada konsumen runtime selain placeholder, beri batas fitur / dokumentasi arsitektur yang jelas atau rapikan agar tidak meninggalkan field `weather` setengah jadi di `OlloAppState` / `RenderSnapshot` (pastikan seluruh test `ollo-core` dan `ollo-ffi` tetap hijau dan `cargo test --workspace` + `uniffi` signature di `ollo_ffi.kt` tetap cocok tanpa merusak `NativeOlloCoreBridge.kt`).
  - Perbarui `apps/desktop/src/main.rs`: pada `print_usage()` dan fallback non-Windows (`--run` / `--overlay-spike`), tampilkan pesan jujur bahwa live shell `--run` saat ini aktif di Windows sedangkan macOS/Linux masih memakai mode verifikasi `--selftest`, `--render-preview`, dan `--dump-state`.

- [x] **0.3 Checkpoint Step 0:**
  - Bangun host shared library `cargo build -p ollo-ffi` (pastikan `target/debug/ollo_ffi.dll` tersedia), jalankan `python scripts/gen-tokens.py --check`, `check-guards.ps1`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, dan `cargo test --workspace`, lalu commit ke `phase5-coord`.

---

### Step 1: Track A — Renderer Tokens, Android Build Scripts, CI/Release `cargo-ndk` & `README.md` (`phase5-renderer-ci-a`)

- [x] **1.1 Migrasi `crates/ollo-renderer/src/mascot.rs` ke `mascot_expression`:**
  - Ganti seluruh koefisien ekspresi literal di `draw_ollo_mascot` (`mascot.rs`) agar memakai konstanta dari `ollo_core::generated_tokens::mascot_expression` (`me::...`) sehingga sinkron 100% dengan token JSON.
  - Verifikasi `cargo test -p ollo-renderer` dan `--render-preview` menghasilkan visual identik.

- [x] **1.2 Skrip Helper `scripts/build-android-ffi.ps1` & `.sh` + Update CI & Release Workflow:**
  - Buat `scripts/build-android-ffi.ps1` (PowerShell 5.1) dan `scripts/build-android-ffi.sh` (POSIX) yang memanggil `cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -o apps/android/app/src/main/jniLibs build --release -p ollo-ffi` *(serta opsi `--host` untuk membangun `cargo build -p ollo-ffi` bagi tes JVM).*
  - Perbarui `.github/workflows/ci.yml`:
    - Di job `android-check`, tambahkan setup Rust (`dtolnay/rust-toolchain@stable` + `Swatinem/rust-cache@v2`), jalankan `cargo build -p ollo-ffi`, dan oper `-Djna.library.path=${{ github.workspace }}/target/debug` saat memanggil `gradle testDebugUnitTest lintDebug` agar unit test Android mengeksekusi **Rust `ollo_ffi` asli** di CI!
    - Catatan: karena commit penghapusan `jniLibs/*.so` baru dilakukan di Step 3 setelah `Track A` & `Track B` selesai, pastikan workflow tidak gagal baik saat `jniLibs/` sudah kosong maupun masih ada.
  - Perbarui `.github/workflows/release.yml`:
    - Di job `build-android`, ganti asumsi `.so` statis ter-commit menjadi build native sungguhan: siapkan Rust + target `aarch64-linux-android,armv7-linux-androideabi,x86_64-linux-android`, `Swatinem/rust-cache@v2`, pasang `cargo-ndk` (`taiki-e/install-action@cargo-ndk` atau fallback), bangun 3 ABI `.so` ke `apps/android/app/src/main/jniLibs/` + `cargo build -p ollo-ffi` (untuk host test), lalu jalankan `gradle testDebugUnitTest lintDebug assembleRelease`.

- [x] **1.3 Pembaruan Dokumentasi Status Platform (`README.md`):**
  - Gunakan skill `humanizer` untuk memperbarui tabel platform dan bagian Quickstart di `README.md`:
    - Tandai **Windows 10/11** dan **Android 12+** secara jujur sebagai **Active (v0.1.0)**, sedangkan **macOS (`apps/macos`)** dan **Linux (`ollo-platform-linux`, `apps/gnome-extension`)** sebagai **Scaffold / Developer Preview** (desktop CLI mendukung `--selftest` dan `--render-preview`).
    - Tambahkan langkah ringkas `scripts/build-android-ffi.ps1` / `.sh` untuk membangun APK Android lokal setelah `.so` tidak lagi disimpan di Git.

---

### Step 2: Track B — Android `MascotExpression`, Native Host FFI Tests, & Pemangkasan `FallbackOlloCoreBridge.kt` (`phase5-android-b`)

- [x] **2.1 Migrasi `OlloMascotCanvas.kt` & Hapus `shortcut:` #1:**
  - Ganti seluruh koefisien ekspresi literal di `OlloMascotCanvas.kt` agar memakai `OlloDesignTokens.MascotExpression` yang digenerate oleh Step 0.
  - Hapus komentar `// shortcut: Desktop expression coefficients live in mascot.rs...` pada baris 66 `OlloMascotCanvas.kt`.

- [x] **2.2 Eksekusi `NativeOlloCoreBridge` di JVM Unit Tests & Pangkas `FallbackOlloCoreBridge.kt`:**
  - Konfigurasi `tasks.withType<Test>` di `apps/android/app/build.gradle.kts` agar otomatis mendeteksi shared library host `ollo_ffi` di `../../target/debug` (atau `../../target/release`, atau properti Gradle/env `OLLO_FFI_LIB_DIR`), lalu mengoper `-Djna.library.path=<dir>` ke JVM test runner (dan menambahkan check jelas di task `preReleaseBuild` agar memberi instruksi menjalankan `scripts/build-android-ffi.ps1` / `.sh` jika `jniLibs/` kosong secara lokal).
  - Refactor `FallbackOlloCoreBridge.kt`: buang seluruh duplikasi logic priority queue, timer Pomodoro, kalkulator/asisten, dan parsing config JSON (pangkas dari ~658 baris menjadi **`< 180` baris** safe degraded emergency stub yang hanya mengembalikan state pasif aman jika `.so` gagal dimuat di perangkat nyata).
  - Perbarui `OlloCoreBridgeTest.kt` dan `MascotCompanionTest.kt` agar test perilaku core (HUD priority & TTL expiry, Privacy preemption, Pomodoro tick/reset, File Shelf, Clipboard redaction, Petting combo `Tap`/`Rub`, `LocalAssistantEngine`, `MascotTintMode`) berjalan langsung melalui `createOlloCoreBridge()` -> **`NativeOlloCoreBridge` (Rust asli)**, ditambah 1-2 unit test khusus memastikan `FallbackOlloCoreBridge` berperilaku aman sebagai degraded fallback!
  - Pastikan `cargo build -p ollo-ffi` dijalankan di host saat test lokal lalu verifikasi `.\gradlew.bat --no-daemon testDebugUnitTest lintDebug` lulus 100% dengan `NativeOlloCoreBridge` aktif.

---

### Step 3: Integrasi, Lepas Blob `jniLibs/*.so` dari Git & Verifikasi Final (Koordinator di `phase5-coord`)

- [x] **3.1 Integrasi Track A & Track B:**
  - Review diff `phase5-renderer-ci-a` dan `phase5-android-b` memakai `ponytail-review`, merge berurutan ke `phase5-coord`, release worker & hapus child worktrees (`orca worktree rm`).

- [x] **3.2 Hapus Blob `.so` dari Git Tracking & Update `.gitignore`:**
  - Tambahkan `apps/android/app/src/main/jniLibs/` ke `.gitignore`.
  - Jalankan `git rm -r --cached apps/android/app/src/main/jniLibs` agar ~2.38 MB file `.so` tidak lagi melacak diff di Git, lalu jalankan `powershell -ExecutionPolicy Bypass -File .\scripts\build-android-ffi.ps1` untuk memastikan `assembleRelease` lokal tetap bisa membangun APK.

- [x] **3.3 Mandatory Merge Gate, Push `main` & Verifikasi CI + Release Dry Run:**
  - Pastikan `git grep -nE '(#|//|/[*]) ?(shortcut|ponytail):' crates apps` menghasilkan **0 temuan**.
  - Jalankan seluruh Merge Gate lokal, merge `phase5-coord` ke `main`, push ke `origin/main`, pastikan `.github/workflows/ci.yml` (`guards-and-tokens`, `rust-matrix`, `macos-swift`, `android-check` dengan native host Rust!) hijau penuh, lalu jalankan dry run `.github/workflows/release.yml` via `gh workflow run release.yml --ref main -f tag=v0.1.0-verify` untuk membuktikan `build-android` memakai `cargo-ndk` sukses membentuk APK!
  - Perbarui status Phase 5 di `plans/phase-5.md` dan `plans/README.md`, lalu bersihkan worktree `phase5-coord`.

---

## Mandatory Merge Gate

- [x] `git grep -nE '(#|//|/[*]) ?(shortcut|ponytail):' crates apps` -> **0 markers**
- [x] `python scripts/gen-tokens.py --check`
- [x] `powershell -ExecutionPolicy Bypass -File .\scripts\check-guards.ps1` (Windows) / `./scripts/check-guards.sh` (Unix)
- [x] `cargo fmt --all --check`
- [x] `cargo clippy --workspace --all-targets -- -D warnings`
- [x] `cargo test --workspace`
- [x] `cargo build -p ollo-ffi`
- [x] `cargo run -p ollo-desktop -- --selftest`
- [x] `cargo run -p ollo-desktop -- --render-preview .preview` + inspeksi visual PNG (`read_file`)
- [x] `cargo run -p ollo-desktop -- --overlay-spike --smoke` (di host Windows)
- [x] Android: `.\scripts\build-android-ffi.ps1` lalu `.\gradlew.bat --no-daemon testDebugUnitTest lintDebug assembleRelease` (di `apps/android/`, membuktikan test memakai `NativeOlloCoreBridge` Rust asli & `assembleRelease` hijau!)
- [x] `.github/workflows/ci.yml` hijau penuh di GitHub + `release.yml` dry run hijau (`build-android` membangun `.so` via `cargo-ndk`)
- [x] `ponytail-review` pada diff final sebelum merge ke `main`
