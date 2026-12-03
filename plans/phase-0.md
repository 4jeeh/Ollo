# Plan: Phase 0 Foundation & Overlay Spikes

- **Status:** `Completed (Host Verified; macOS/Linux CI Ready)`
- **Execution Mode:** `orca-workers` (Koordinator menjalankan Pre-Flight & Step 0 di `phase0-coord`, lalu **wajib men-spawn worker paralel `codex` untuk Track A & Track B** lewat `ORCA orchestration worker-start --worktree new-child`)
- **Base Branch:** `main`
- **Target Branch / Worktree:** `phase0-coord` (`4jeeh/phase0-coord`) -> child worktrees `phase0-win-sol-a`, `phase0-android-sol-b`
- **Coordinator Model:** `Gemini 4 Carbon` (Phase 0 GPU/Compositor Spike & Orchestrator)
- **Worker Split:** Sequential contract check (`Step 0`), lalu paralel maks 2 worker `codex` (`phase0-win-sol-a` untuk Track A + `phase0-android-sol-b` untuk Track B)

---

## Tooling Requirements (Dibaca Otomatis Sebelum Mulai)

> Agent wajib memeriksa kecocokan tool terhadap [.agents/tooling/skills-plugins.md](../.agents/tooling/skills-plugins.md) dan [.agents/tooling/mcp-servers.md](../.agents/tooling/mcp-servers.md).

| Kategori | Nama Tool | Wajib / Opsional | Harness | Tujuan di Plan Ini |
| --- | --- | --- | --- | --- |
| **Skills** | `apply-plan`, `orchestration`, `orca-cli`, `verification-before-completion` | Wajib | Antigravity + Codex | Baca plan, atur worktree Orca, dan validasi Merge Gate |
| **Skills** | `ponytail`, `ponytail-review`, `systematic-debugging` | Wajib | Antigravity + Codex | Jaga diff tetap ramping dan lacak akar bug DX12 / FFI / UI |
| **Skills** | `android-cli`, `context7-mcp` | Wajib (Track B / GPU) | Antigravity + Codex | Toolchain Android (`cargo-ndk`) & docs `wgpu` / `vello` / `windows` / `uniffi` |
| **Skills / Plugins** | `coderabbit` (`code-review`), `android-device-hub` | Opsional | Antigravity Only | Review lokal CodeRabbit & inspeksi layar emulator/device |
| **MCP Servers** | `rust-anything`, `codegraph`, `ast-grep`, `context7` | Wajib | Antigravity + Codex | Build/lint/test Rust, analisis call-graph & AST, referensi crate |

---

## Kondisi Baseline `main` Saat Ini

Sudah tersedia di repo:
- Cargo workspace (`ollo-core`, `ollo-ffi`, `ollo-renderer`, `ollo-platform-win`, `ollo-platform-linux`, `ollo-platform-mac`, `apps/desktop` dengan `--selftest` dan `--render-preview`).
- Single source of truth tokens (`tokens/*.json` + `scripts/gen-tokens.py`) & guard deterministik (`scripts/check-guards.ps1`, `scripts/check-guards.sh`, `.github/workflows/ci.yml`).
- Kerangka native Android (`apps/android/`), macOS (`apps/macos/`), dan GNOME (`apps/gnome-extension/`).

Belum selesai di Phase 0:
1. Live transparent non-activating window + DX12 DirectComposition surface loop pada Windows (`ollo-platform-win` + `apps/desktop`).
2. Kompilasi native `libollo_ffi.so` via `cargo ndk` + binding Kotlin UniFFI nyata menggantikan `FallbackOlloCoreBridge` di Android.
3. Verifikasi build macOS/Linux (`swift build`, Wayland/X11) di CI / runner non-Windows.

---

## File Ownership Boundaries

- **Shared Contracts (Sequential oleh Koordinator di `phase0-coord` sebelum worker jalan):**
  - `Cargo.toml`, `crates/ollo-ffi/src/lib.rs`, `crates/ollo-core/src/*`, `tokens/*`
- **Track A (`sol-a` / `Carbon` — `feat/phase0-win-sol-a`):**
  - **Allowed Paths:** `crates/ollo-platform-win/**`, `apps/desktop/**` (plus membaca `crates/ollo-renderer/**` tanpa mengubah kontrak publik yang belum disetujui)
  - **Forbidden Paths:** `crates/ollo-core/**`, `crates/ollo-ffi/**`, `apps/android/**`, `apps/macos/**`, `tokens/*`, `AGENTS.md`
- **Track B (`sol-b` — `feat/phase0-android-sol-b`):**
  - **Allowed Paths:** `apps/android/**`
  - **Forbidden Paths:** `crates/ollo-core/**`, `crates/ollo-platform-win/**`, `crates/ollo-renderer/**`, `apps/desktop/**`, `tokens/*`, `AGENTS.md`

---

## Pre-Flight Checklist

- [x] Jalankan `python scripts/gen-tokens.py --check`, `powershell -ExecutionPolicy Bypass -File .\scripts\check-guards.ps1`, dan `cargo test --workspace` di `phase0-coord` untuk memastikan baseline hijau.
- [x] Pastikan `rust-anything`, `codegraph`, `ast-grep`, dan `context7` aktif sebelum mulai.
- [x] Cek apakah `crates/ollo-ffi` sudah cukup mengekspor simbol UniFFI yang dibutuhkan Track B (Android) sebelum memecah worker paralel.

---

## Langkah Eksekusi

### Step 0: Sequential Contract Check (Koordinator di `phase0-coord`)
- [x] Verifikasi `crates/ollo-ffi` (`crate-type = ["lib", "cdylib", "staticlib"]` dan `uniffi-bindgen`) siap menghasilkan `libollo_ffi.so` + Kotlin bindings tanpa mengubah `ollo-core`.
- [x] Jika perlu menambah feature flags atau kontrak FFI baru untuk Android/Desktop spike, selesaikan dan test di `phase0-coord` terlebih dahulu sebelum men-spawn worker paralel lewat `ORCA orchestration worker-start --worktree new-child`.

### Step 1: Track A — Windows DirectComposition & Non-Activating Overlay Spike (`sol-a` / `Carbon`)
- [x] Implementasikan pembuatan `HWND` overlay transparan di `crates/ollo-platform-win` memakai `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST`, `WM_MOUSEACTIVATE -> MA_NOACTIVATE`, dan `WM_NCHITTEST` pass-through di luar kotak pill.
- [x] Hubungkan `IDCompositionVisual` + `transparent_instance_descriptor()` (`Dx12SwapchainKind::DxgiFromVisual`) dari `ollo-renderer` dan verifikasi `alpha_modes` memakai `PreMultiplied` / fallback aman tanpa panic.
- [x] Gunakan loop pesan event-driven (`GetMessageW` / wakeup terarah) agar CPU tetap `0.00%` saat `snapshot.is_animating == false`.
- [x] Tambahkan mode spike CLI di `apps/desktop` (mis. `--overlay-spike` yang mudah diuji & tetap menjaga `--selftest` dan `--render-preview` berjalan bersih) serta uji pemulihan resize/DPI dan Destroy-on-Close window Settings.
- [x] Patuhi batas maks 800 baris per file, nol `.unwrap()`/`.expect()` di jalur produksi, dan nol `thread::sleep` di thread UI/render.

### Step 2: Track B — Android Native `libollo_ffi.so` & Overlay Verification (`sol-b`)
- [x] Siapkan build JNI via `cargo-ndk` untuk menghasilkan `libollo_ffi.so` ke `apps/android/app/src/main/jniLibs/` + generate kode Kotlin UniFFI (`OlloCoreHandle`, `FfiAction`, `FfiSnapshot`).
- [x] Hubungkan `OlloCoreBridge.kt` agar memanggil `OlloCoreHandle` nyata (tetap simpan fallback aman jika library native gagal dimuat di environment unit test JVM).
- [x] Pastikan `OlloAccessibilityService.kt` mempertahankan `FLAG_NOT_FOCUSABLE`, `TYPE_ACCESSIBILITY_OVERLAY`, dan ukuran overlay mengikuti animasi pill dari `DesignTokens`.
- [x] Tambahkan Gradle wrapper jika dibutuhkan untuk dev lokal atau verifikasi `gradle testDebugUnitTest lintDebug` (selaras `.github/workflows/ci.yml`), dan uji UI di emulator lewat `android-cli` / `android-device-hub` (Antigravity) bila emulator tersedia.

### Step 3: Track C — Platform Non-Windows & Integrasi
- [x] Catat bahwa build `apps/macos` (`swift build`) dan Wayland (`zwlr_layer_shell_v1`) tidak dapat dieksekusi native di host Windows; verifikasi lewat `.github/workflows/ci.yml` (push/PR ke GitHub Actions) atau runner macOS/Linux.
- [x] Review kedua diff (`sol-a` dan `sol-b`) memakai `/ponytail-review` / `$ponytail-review`, cek caller di luar diff, lalu merge berurutan ke `phase0-coord` dan `main`.

---

## Mandatory Merge Gate

- [x] `python scripts/gen-tokens.py --check`
- [x] `powershell -ExecutionPolicy Bypass -File .\scripts\check-guards.ps1`
- [x] `cargo fmt --all --check`
- [x] `cargo clippy --workspace --all-targets -- -D warnings`
- [x] `cargo test --workspace`
- [x] `cargo run -p ollo-desktop -- --selftest`
- [x] `cargo run -p ollo-desktop -- --render-preview .preview` + inspeksi visual PNG (`read_file`) bila renderer berubah
- [x] Track B: unit test & lint Android (`gradle testDebugUnitTest lintDebug`)
- [ ] Track C: status CI `.github/workflows/ci.yml` (`guards-and-tokens`, `rust-matrix`, `macos-swift`, `android-check`) — menunggu push/PR ke GitHub Actions untuk runner Linux/macOS native
