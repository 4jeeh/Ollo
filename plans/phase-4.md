# Plan: Phase 4 Mascot, Local Assistant, Accessibility & v0.1 Release

- **Status:** `Done (CI Green — run 49087324942)`
- **Execution Mode:** `orca-workers` (Koordinator mengerjakan Pre-Flight & Step 0 secara berurutan di `phase4-coord`, lalu menjalankan Track A dan Track B secara paralel lewat `orca orchestration worker-start`, diikuti Step 3 audit keamanan & rilis)
- **Base Branch:** `main`
- **Target Branch / Worktree:** `phase4-coord`

### Cara Buka Chat Baru di Orca (Buat Phase 4)
- **Nama Worktree / Tab Chat Koordinator:** `phase4-coord` (buat worktree baru dari `main`)
- **Pilih Model Koordinator di Chat UI:** `Gemini 4 Neon` (`xhigh`) penuh dari Step 0 hingga Step 3 *(tanpa perlu berpindah ke `Gemini 4 Carbon`; untuk Audit Keamanan CWE di Step 3.2, Koordinator `Gemini 4 Neon` bisa mendelegasikan audit ke worker `openai/gpt-6.3-astra` `max` atau menjalankan langsung dengan skill `security-audit`, `ponytail-audit`, dan MCP `ast-grep` / `rust-anything`)*
- **Worker Otomatis yang Dipanggil (`--agent opencode`):**
  - Track A (`Windows`): `phase4-win-a` -> `openai/gpt-6.3-astra-fast` (`variant: xhigh` dari `~/.config/opencode/opencode.json`, 1 langkah `--worktree new-child`)
  - Track B (`Android`): `phase4-android-b` -> `openai/gpt-6.2-sol-fast` (`reasoningEffort: high` dikunci di `opencode.json` repo; 2 langkah `orca worktree create` -> `worker-start --worktree "path:..." --model openai/gpt-6.2-sol-fast` tanpa `--effort`)
  - Audit Keamanan Pra-Rilis (Step 3.2, opsional bila didelegasikan): `openai/gpt-6.3-astra` (`variant: max`, 2 langkah) untuk audit mendalam 7 poin CWE, atau langsung oleh Koordinator `Gemini 4 Neon` (`xhigh`)
  - **Urutan Fallback jika ChatGPT Business limit:** `vikey/anthropic/claude-opus-5.5` *(cadangan `vikey/anthropic/claude-sonnet-5.5`, tanpa `vikey/agent-coding`)* -> NVIDIA NIM Free (`nvidia/nvidia/nemotron-3-ultra-550b-a55b` untuk Rust/audit -> `nvidia/minimaxai/minimax-m3.1-flash` / `nvidia/z-ai/glm-5.3-flash` untuk Kotlin/Android UI) -> OpenCode Free (`opencode/deepseek-v4.1-flash-free` -> `opencode/mimo-v2.6-flash-free` -> `opencode/big-pickle`) -> Finisher `Gemini 4 Neon` bila progres sudah `>70%`.
- **Prompt Awal di Chat `phase4-coord`:** `Terapkan @plans/phase-4.md`

---

## Ringkasan Tujuan

Menyelesaikan target akhir `v0.1` Ollo yang mencakup empat pilar:
1. **Maskot Vektor Prosedural `O ll o` (`Variasi B: Quirky Companion`):** menggantikan placeholder orb di Desktop (`vello`/`vello_cpu`) dan Android (Compose `Canvas`) dengan geometri ternormalisasi dari `tokens/mascot-spec.json`, palet tint organik anti-tabrak wallpaper (plus opsi `Monochrome`), mesin mood 3 lapis deterministik (prioritas, auto-decay TTL, elusan 2 tingkat *tap/rub*, hover/gaze), dan disiplin `0.00%` Idle CPU berbasis *one-shot wake*.
2. **Tab `Companion` (`Stage-first`) dan `LocalAssistantEngine`:** membangun ulang tab `Companion` (`412 x 196 dp`) dengan panggung maskot interaktif di kiri (klik/usap langsung + baris status mikro `Mood · Streak N`) dan asisten offline di kanan (balasan terlokalisasi + chip aksi cepat `Fokus 25m`, `Rak File`, `Status`, plus input `Tanya...` on-demand agar tidak mencuri fokus keyboard).
3. **Pass Aksesibilitas Penuh (`accesskit` & TalkBack):** melengkapi node semantik, label terlokalisasi, bounds, dan aksi untuk semua kontrol (termasuk maskot `Collapsed`, panggung Companion, quick chips, input on-demand, dan Settings) serta memverifikasi kompatibilitas build/test lintas Windows, macOS, Linux, dan Android.
4. **Audit Keamanan CWE Pra-Rilis & Paket Rilis `v0.1.0`:** menuntaskan seluruh 7 poin audit di [docs/orca-workflow.md](../docs/orca-workflow.md) Section 4, menuliskan laporan audit, menyiapkan workflow GitHub Releases (`.github/workflows/release.yml` untuk desktop binaries + Android APK + checksums), serta memoles `README.md` dan `CHANGELOG.md`.

> **Spec Rujukan:** [docs/mascot-design.md](../docs/mascot-design.md), [docs/blueprint-v0.1.md](../docs/blueprint-v0.1.md) Section 4 & 7, [docs/os-capabilities-matrix.md](../docs/os-capabilities-matrix.md), [docs/orca-workflow.md](../docs/orca-workflow.md) Section 4, dan [AGENTS.md](../AGENTS.md).

---

## Worker Assignments (Eksekutor & Model per Track)

> Default rutin (80%): Koordinator `Gemini 4 Neon` (`xhigh`) + Worker `--agent opencode` (Track A `config default` `openai/gpt-6.3-astra-fast` `xhigh` via `--worktree new-child`; Track B jalur hemat-cepat 2 langkah `openai/gpt-6.2-sol-fast` dengan `reasoningEffort: "high"` di `Ollo/opencode.json`).
> Escalation Gate (20%): Koordinator tetap `Gemini 4 Neon` (`xhigh`) sampai rilis selesai; untuk Audit CWE pra-rilis (Step 3.2), Koordinator bisa mendelegasikan pemeriksaan mendalam ke worker `openai/gpt-6.3-astra` (`max`, atau `vikey/anthropic/claude-opus-5.5` bila limit) maupun menjalankannya langsung. Fallback limit mengikuti [.agents/tooling/README.md](../.agents/tooling/README.md).

| Scope / Track | Role | `--agent` | `--model` | `--effort` | Worktree Name (`new-child`) | Tujuan Utama |
| --- | --- | --- | --- | --- | --- | --- |
| **Step 0 & Merge** | Koordinator / Eksekutor Utama | *(chat Orca aktif)* | `Gemini 4 Neon` | `xhigh` | `phase4-coord` | Tokens geometri/tint maskot, mesin mood + `LocalAssistantEngine` di `ollo-core` + `ollo-ffi`, `ollo-renderer/src/mascot.rs`, tab Companion, AccessKit, preview PNG |
| **Track A (Windows)** | Worker A | `opencode` | `config default` (`openai/gpt-6.3-astra-fast`, eskalasi `max` bila perlu) | `config variant: xhigh` *(omit CLI `--effort`)* | `phase4-win-a` | Timer one-shot `MASCOT_WAKE_TIMER_ID` (`0.00%` idle), hover/gaze/tap-rub di Win32, input on-demand `Tanya...` tanpa curi fokus pasif, UIA/AccessKit & smoke test |
| **Track B (Android)** | Worker B | `opencode` | `openai/gpt-6.2-sol-fast` *(2-step existing worktree)* | `high` *(dikunci di `Ollo/opencode.json`; omit CLI `--effort`)* | `phase4-android-b` | `OlloMascotCanvas.kt`, `IslandCompanionContent.kt` (tap/rub, quick chips, on-demand `FLAG_NOT_FOCUSABLE` toggle), one-shot wake, Settings `Mascot Tint`, TalkBack a11y & JVM tests |
| **Step 3 (Audit & Release)** | Koordinator (+ Opsional Worker Audit) | *(chat Orca aktif)* / `opencode` | `Gemini 4 Neon` *(audit 3.2 opsional ke `openai/gpt-6.3-astra` `max`)* | `xhigh` / `max` | `phase4-coord` | Audit 7 poin CWE (`docs/security-audit-v0.1.md`), `ponytail-audit` + `ponytail-debt`, `.github/workflows/release.yml`, `README.md` / `CHANGELOG.md`, Merge Gate final |

> Catatan Track C (macOS & Linux): Pengembangan host berjalan di Windows, sehingga `crates/ollo-platform-mac`, `apps/macos`, `crates/ollo-platform-linux`, dan `apps/gnome-extension` dijaga tetap hijau terhadap semua perubahan token (`DesignTokens.swift`), `AppAction`, `RenderSnapshot`, dan `build_accesskit_tree` lewat `cargo clippy --workspace`, `cargo test --workspace`, serta GitHub Actions (`rust-matrix` 3 OS + `macos-swift`).

---

## Tooling Requirements (Dibaca Otomatis Sebelum Mulai)

> Agent wajib mengecek daftar ini terhadap [.agents/tooling/skills-plugins.md](../.agents/tooling/skills-plugins.md) dan [.agents/tooling/mcp-servers.md](../.agents/tooling/mcp-servers.md). Karena Phase 4 memakai vektor prosedural murni, MCP `rive` tidak dibutuhkan untuk `v0.1`.

| Kategori | Nama Tool | Wajib / Opsional | Harness | Tujuan di Plan Ini |
| --- | --- | --- | --- | --- |
| **Skills** | `apply-plan`, `orchestration`, `orca-cli`, `verification-before-completion` | Wajib | Antigravity + OpenCode | Pre-flight, koordinasi worktree paralel, dan Merge Gate |
| **Skills** | `ponytail`, `ponytail-review`, `test-driven-development`, `systematic-debugging` | Wajib | Antigravity + OpenCode | TDD mesin mood & asisten lokal, modul `< 800` baris, debugging focus/UIA |
| **Skills** | `security-audit`, `android-cli`, `context7-mcp`, `humanizer` | Wajib | Antigravity + OpenCode | Audit CWE pra-rilis, verifikasi Gradle Android, referensi `accesskit`/`vello`/Compose, penulisan `README.md` & `CHANGELOG.md` |
| **Skills** | `ponytail-audit`, `ponytail-debt`, `impeccable` | Opsional | Antigravity + OpenCode | Cek utang `shortcut:` pra-rilis dan poles akhir tata letak Companion |
| **Plugins** | `coderabbit` (`code-review`), `android-device-hub` | Opsional | Antigravity Only | Review akhir CodeRabbit dan inspeksi live device Android bila terhubung |
| **MCP Servers** | `rust-anything`, `codegraph`, `ast-grep`, `context7` | Wajib | Antigravity + OpenCode | Analisis workspace Rust, call-graph lintas crate, verifikasi pola AST CWE, referensi API |

---

## Kondisi Baseline `main` & Celah Menuju Phase 4

Kondisi codebase setelah Phase 3 (`CI Green`):
- `tokens/design-tokens.json` & `tokens/mascot-spec.json` & `scripts/gen-tokens.py`:
  - Belum memiliki token warna tint organik per mood (`mascot_tint_*`) maupun blok `geometry` untuk proporsi `Variasi B` (`rx_left`, `bar_h1`, `bar_h2`, dst.). `gen-tokens.py` baru mengekspor `mascot_bounds`.
- `crates/ollo-core`:
  - `state/mascot.rs` memiliki enum 7 mood, 6 activity, `MascotState`, `MascotFrameIntent`, `DefaultTamagotchiAdapter`, dan stub `LocalAssistantEngine`. Belum ada `MascotTintMode` di `OlloConfig`, belum ada `PetIntensity` (`Tap`/`Rub`), belum ada `blink_progress` / `pet_boost` / `next_wake_ms`, dan belum ada parser aritmetika aman maupun perintah status pada `LocalAssistantEngine`.
  - `state/app.rs` baru memicu `Focused`, `Proud`, `Alert`, `Playful`, `HoldingFile`, dan `ListeningMusic`, tanpa prioritas terpusat, tanpa auto-decay TTL (`Playful`/`Proud`/`Curious`), serta belum pernah memicu `Curious`, `Sleepy`, `Greeting`, atau `Thinking`.
- `crates/ollo-ffi`:
  - Belum mengekspos `FfiPetIntensity`, `FfiMascotTintMode`, `FfiAssistantReply`, `blink_progress`/`pet_boost`/`next_wake_ms` pada `FfiMascotIntent`, maupun aksi `QueryAssistant`, `SetMascotTintMode`, `SetPointerHover`, dan `SetMascotGaze`.
- `crates/ollo-renderer`:
  - `canvas.rs` masih menggambar lingkaran placeholder `draw_mascot_orb` dengan mapping warna yang tidak seragam dengan `tokens/mascot-spec.json`.
  - `scene.rs` masih menampilkan ikon orb + teks `"Ollo"` di `Collapsed`, sedangkan `expanded.rs` baru menampilkan 1 baris sapaan + tombol `Elus Maskot` pada tab `Companion`.
  - `a11y.rs` sudah mengekspos node dasar, namun belum mencakup panggung maskot interaktif, chip cepat Companion, input on-demand, dan beberapa label status maskot pada `Collapsed`.
- `crates/ollo-platform-win`:
  - Belum ada timer one-shot `MASCOT_WAKE_TIMER_ID` dari `next_wake_ms`, belum ada tracking hover/gaze dan tap/rub pada area maskot, dan belum ada mode input on-demand sementara untuk `Tanya...` yang otomatis mengembalikan `WS_EX_NOACTIVATE`.
- `apps/android`:
  - `OlloIslandOverlay.kt` masih memakai placeholder `MascotOrb` (`16dp` lingkaran) + teks `"Ollo"` di `Collapsed`, dan `IslandExpandedContent.kt` belum memiliki panggung `O ll o` interaktif, quick chips, input on-demand `FLAG_NOT_FOCUSABLE`, maupun pengaturan `Mascot Tint`.
- Release & Security:
  - `.github/workflows/ci.yml` sudah hijau di 3 OS + Android, namun belum ada `.github/workflows/release.yml`, belum ada laporan sign-off CWE (`docs/security-audit-v0.1.md`), dan `README.md` / `CHANGELOG.md` belum disiapkan untuk rilis `v0.1.0`.

---

## Review Focus (Edge Cases & Failure Modes Wajib Dites)

1. **Identitas Visual & Anti-Tabrak Wallpaper ([docs/mascot-design.md](../docs/mascot-design.md)):**
   - Keempat elemen `O`, `l1`, `l2`, `o` tetap terbaca dan tajam pada `unit_h = 16dp` (`Collapsed 126x36dp`) maupun `42dp` (`Companion 412x196dp`) di semua 7 mood dan 6 activity.
   - Nol outer glow berwarna di luar kapsul obsidian; mode `Monochrome` menjaga wajah `#F4F6F9` kecuali `Alert` (`#FAD57A`).
2. **Disiplin `0.00%` Idle CPU:**
   - Pada `Collapsed` saat `Focused`, `WorkingFocus`, atau `Sleepy`, `next_wake_ms` bernilai `None` dan timer animasi/wake wajib mati total.
   - Pada `Collapsed` saat `Calm`, host hanya memasang satu *one-shot timer* sesuai `next_wake_ms` (kedip singkat `~210 ms` lalu kembali tidur `0%` CPU). Tidak boleh ada loop 60fps permanen.
3. **Zero Focus Stealing pada Hover, Petting, dan On-Demand `Tanya...`:**
   - Hover pill `Collapsed`, klik/usap wajah Ollo, dan klik chip cepat (`Fokus 25m`, `Rak File`, `Status`) tidak boleh mencuri fokus foreground OS.
   - Fokus keyboard diminta hanya saat chip `Tanya...` diklik secara eksplisit, lalu langsung dikembalikan ke `WS_EX_NOACTIVATE` (Windows) atau `FLAG_NOT_FOCUSABLE` (Android) begitu input dikirim, dibatalkan (`Esc`), atau overlay ditutup.
4. **Keamanan `LocalAssistantEngine` & 7 Poin CWE Audit:**
   - Parser matematika di `LocalAssistantEngine` memakai parser ekspresi rekursif murni dengan batas panjang input (`<= 128` byte), batas kedalaman tanda kurung, dan pencegahan overflow/division-by-zero; tidak pernah memanggil shell atau `eval`.
   - Seluruh 7 item di `docs/orca-workflow.md` Section 4 (`CWE-22`, `CWE-78`, `CWE-248`, `CWE-312/311`, `CWE-200`, `CWE-400`, dan `Permissions Minimization`) diverifikasi dengan bukti kode/test nyata sebelum tagging.
5. **Batas Ukuran Modul (`AGENTS.md`):**
   - Semua file baru dan tersentuh (`mascot.rs`, `mascot_engine.rs`, `expanded.rs`, `expanded_tabs.rs`, `a11y.rs`, `settings_ui.rs`, `OlloMascotCanvas.kt`, `IslandCompanionContent.kt`) wajib tetap di bawah 800 baris dengan nol `.unwrap()` / `.expect()` di jalur produksi.

---

## File Ownership Boundaries

- **Shared Contracts (Sequential: dikerjakan Koordinator dulu di `phase4-coord` sebelum paralel):**
  - `tokens/design-tokens.json`, `tokens/mascot-spec.json`, `scripts/gen-tokens.py`
  - `crates/ollo-core/**`
  - `crates/ollo-ffi/**`
  - `crates/ollo-renderer/**`
  - `apps/desktop/src/main.rs` *(update `--render-preview` untuk maskot & Companion)*
  - `apps/android/app/src/main/generated/**`, `apps/android/app/src/main/jniLibs/**`, `apps/android/app/src/main/java/dev/ollo/app/generated/DesignTokens.kt`, `apps/macos/Sources/OlloMac/Generated/DesignTokens.swift`
  - `apps/android/app/src/main/java/dev/ollo/app/bridge/**` & `apps/android/app/src/test/java/dev/ollo/app/OlloCoreBridgeTest.kt` *(sinkronkan signature FFI di Step 0 agar checkpoint Android hijau)*
- **Track A (`phase4-win-a`) Allowed Paths:**
  - `crates/ollo-platform-win/src/**`
- **Track B (`phase4-android-b`) Allowed Paths:**
  - `apps/android/app/src/main/java/dev/ollo/app/ui/**`
  - `apps/android/app/src/main/java/dev/ollo/app/overlay/**`
  - `apps/android/app/src/main/java/dev/ollo/app/storage/**`
  - `apps/android/app/src/main/java/dev/ollo/app/MainActivity.kt`
  - `apps/android/app/src/main/res/**`
  - `apps/android/app/src/test/**`
- **Step 3 Release & Audit Paths (Koordinator di `phase4-coord` setelah Track A & B selesai):**
  - `docs/security-audit-v0.1.md`, `.github/workflows/release.yml`, `README.md`, `CHANGELOG.md`, `plans/README.md`, plus perbaikan terarah bila audit CWE atau cross-OS CI menemukan celah.
- **Forbidden Paths (Untuk Kedua Worker Parallel):**
  - `tokens/*`, `scripts/*`, `AGENTS.md`, `Cargo.toml`, `Cargo.lock`, `crates/ollo-core/**`, `crates/ollo-ffi/**`, `crates/ollo-renderer/**`, `crates/ollo-platform-mac/**`, `crates/ollo-platform-linux/**`, `apps/macos/**`, `apps/gnome-extension/**`, `apps/android/app/src/main/generated/**`, `apps/android/app/src/main/jniLibs/**`, serta folder track lawan.

---

## Pre-Flight Checklist

- [x] Working tree `main` bersih dan lulus `python scripts/gen-tokens.py --check`, `check-guards.ps1`, dan `cargo test --workspace` di `phase4-coord`.
- [x] `~/.config/opencode/opencode.json` mengunci `"model": { "providerID": "openai", "model": "gpt-6.3-astra-fast", "variant": "xhigh" }` (`opencode.cmd debug config`).
- [x] MCP wajib (`rust-anything`, `codegraph`, `ast-grep`, `context7`) terverifikasi aktif (`opencode.cmd mcp list` / Antigravity).
- [x] Dokumen [docs/mascot-design.md](../docs/mascot-design.md), [docs/orca-workflow.md](../docs/orca-workflow.md) Section 4, dan skill `apply-plan`, `ponytail`, `test-driven-development`, `security-audit`, `verification-before-completion`, `humanizer` sudah dibaca.

---

## Langkah Eksekusi

### Step 0: Shared Tokens, Core Mascot Engine, `LocalAssistantEngine`, UniFFI & Renderer (Koordinator di `phase4-coord`)

- [x] **0.1 Design Tokens, Mascot Geometry & Fluent Locales:**
  - Tambah 7 warna tint organik (`mascot_tint_calm` `#C5EDE6`, `mascot_tint_curious` `#BCE4FA`, `mascot_tint_focused` `#C3EEDB`, `mascot_tint_sleepy` `#8E97A6`, `mascot_tint_playful` `#AEF0D4`, `mascot_tint_alert` `#FAD57A`, `mascot_tint_proud` `#D6F0B8`) di `tokens/design-tokens.json`.
  - Tambah blok `geometry` (`Variasi B: Quirky Companion`) dan konstanta TTL mood (`playful_ttl_ms: 4000`, `playful_focused_ttl_ms: 2000`, `proud_ttl_ms: 12000`, `curious_ttl_ms: 4000`, `greeting_ttl_ms: 1500`, `thinking_ttl_ms: 400`, `sleepy_idle_ms: 900000`, `blink_duration_ms: 210`) di `tokens/mascot-spec.json`.
  - Perluas `scripts/gen-tokens.py` untuk menghasilkan modul `mascot_geometry` / `MascotGeometry` dan `mascot_timing` / `MascotTiming` secara sinkron ke Rust (`generated_tokens.rs`), Swift (`DesignTokens.swift`), dan Kotlin (`DesignTokens.kt`), lalu jalankan `python scripts/gen-tokens.py` dan `--check`.
  - Lengkapi copy Fluent di `crates/ollo-core/locales/en-US/main.ftl` dan `id-ID/main.ftl` untuk label 7 mood, chip Companion (`ollo-assistant-chip-focus`, `ollo-assistant-chip-shelf`, `ollo-assistant-chip-status`, `ollo-assistant-chip-ask`, `ollo-assistant-input-placeholder`), balasan `LocalAssistantEngine`, variasi sapaan akrab (`affection >= 70`), dan pengaturan `Mascot Tint` (`ollo-settings-mascot-tint`, `ollo-settings-mascot-tint-organic`, `ollo-settings-mascot-tint-mono`).

- [x] **0.2 Mesin Mood 3 Lapis, Interaksi Elusan & `LocalAssistantEngine` (`crates/ollo-core`):**
  - Tambah `MascotTintMode` (`OrganicMood` | `Monochrome`) di `config.rs` (`OlloConfig` dengan `#[serde(default)]` agar file config lama tetap kompatibel) dan aksi `AppAction::SetMascotTintMode(MascotTintMode)`.
  - Tambah modul `crates/ollo-core/src/state/mascot_engine.rs` (memecah logika transisi agar `app.rs` tetap `< 800` baris):
    - Implementasikan `PetIntensity` (`Tap` | `Rub`), deteksi combo 3 tap dalam `1500 ms` -> `Rub`, serta evaluasi prioritas `Alert > Focused > Reactive TTL (Proud/Playful/Curious) > Baseline (Calm <-> Sleepy >= 15 menit idle)`.
    - Implementasikan deadline deterministik (`next_wake_ms: Option<u64>`) untuk auto-decay TTL, micro-blink `Calm`, dan transisi `Sleepy`, serta pastikan `next_wake_ms == None` pada `Focused` / `WorkingFocus` / `Sleepy` saat tidak ada deadline reaktif.
    - Perluas `MascotFrameIntent` dengan `blink_progress: f32`, `pet_boost: f32`, `next_wake_ms: Option<u64>`, `mood_tint_monochrome: bool`.
  - Tingkatkan `LocalAssistantEngine` di `state/mascot.rs` (atau modul `features/assistant.rs`):
    - Dukung perintah offline terlokalisasi: mulai/jeda Pomodoro, buka Rak File / lapor jumlah file, ringkasan status (`focus_streak`, `mood`, sisa timer, jumlah file), dan kalkulator aritmetika aman berbasis parser ekspresi murni (`+ - * / ( )`, batas 128 byte, batas kedalaman, aman dari overflow/div-by-zero).
  - Tambah `AppAction::PetMascotWithIntensity { intensity, now_ms }`, `SetPointerHover { hovered, now_ms }`, `SetMascotGaze { x_norm, y_norm }`, `QueryAssistant { prompt, now_ms }`, `ToggleAssistantInput(bool)` serta `assistant_reply: Option<AssistantResponse>` dan `assistant_input_open: bool` pada `RenderSnapshot`.
  - Tulis unit test TDD lengkap untuk prioritas mood, auto-decay TTL, `Sleepy` -> `Greeting` wake, elusan `Tap`/`Rub` combo, `next_wake_ms` focus lock `0%` CPU, dan edge case parser aritmetika `LocalAssistantEngine`.

- [x] **0.3 UniFFI Surface & Android Bindings Alignment (`crates/ollo-ffi` + `apps/android`):**
  - Perluas `crates/ollo-ffi/src/lib.rs` untuk `FfiPetIntensity`, `FfiMascotTintMode`, `FfiAssistantReply`, field baru pada `FfiMascotIntent` dan `FfiSnapshot`, serta varian `FfiAction` baru.
  - Sinkronkan `OlloCoreBridge.kt`, `NativeOlloCoreBridge.kt`, `FallbackOlloCoreBridge.kt`, dan `OlloCoreBridgeTest.kt`.
  - Regenerate Kotlin bindings (`uniffi-bindgen` dengan `--config apps/android/uniffi.toml`) dan rebuild 3 ABI `libollo_ffi.so` via `cargo ndk`.

- [x] **0.4 Renderer Prosedural `O ll o`, Tab Companion & Full AccessKit Pass (`crates/ollo-renderer`):**
  - Buat modul baru `crates/ollo-renderer/src/mascot.rs` (`< 400` baris):
    - Implementasikan `draw_ollo_mascot(canvas, cx, cy, unit_h, snapshot)` memakai konstanta `mascot_geometry` + `mascot_tint_*` (atau `TEXT_PRIMARY` pada mode `Monochrome`, kecuali `Alert`).
    - Gambar keempat elemen `O`, `l1`, `l2`, `o` untuk seluruh 7 mood dan 6 activity sesuai [docs/mascot-design.md](../docs/mascot-design.md), lalu hapus placeholder `draw_mascot_orb` lama di `canvas.rs`.
  - Perbarui `scene.rs`:
    - `Collapsed` (`126 x 36 dp`): gambar wajah `O ll o` (`unit_h = 16.0`) tepat di tengah pill menggantikan teks `"Ollo"` (fallback ke teks `"Ollo"` hanya jika `config.features.mascot_companion == false`), sambil menjaga titik status privasi/timer di sisi kanan tetap jelas dan berjarak bersih dari `O ll o`.
    - `Compact` (`248 x 38 dp`): maskot mengalah saat media/timer/call aktif.
  - Perbarui `layout.rs`, `expanded.rs`, dan `expanded_tabs.rs`:
    - Bangun ulang tab `Companion` dengan pola **Stage-first** (`148 dp` panggung kiri interaktif + baris status mikro `Mood · Streak N`; kolom kanan menampilkan label mood, balasan `LocalAssistantEngine`, 4 chip aksi cepat `Fokus 25m` / `Rak File` / `Status` / `Tanya...`, dan kotak input on-demand saat `assistant_input_open == true`).
    - Tambah `ShellHitAction::PetMascotStage`, `RunAssistantChip(AssistantChipKind)`, `ToggleAssistantInput`, `SubmitAssistantInput`.
  - Perbarui `settings_ui.rs`: tambah kontrol `Mascot Tint` (`Organic` / `Monochrome`) dan pastikan 1:1 live Island preview menampilkan `O ll o` terbaru.
  - **Full `accesskit` Pass (`crates/ollo-renderer/src/a11y.rs`):**
    - Ekspos node AccessKit dengan `Role`, label terlokalisasi, dan `bounds` akurat untuk: maskot di `Collapsed` (tetap terbaca `"Ollo"` + mood), panggung Companion (dapat diklik/dielus), teks balasan asisten, 4 chip cepat, input on-demand `Role::TextInput` saat terbuka, dan tombol `Mascot Tint` di Settings.
    - Tambah test kelengkapan pohon AccessKit untuk seluruh 5 tab `Expanded`, `Collapsed`, `Compact`, `Peek`, `DragTarget`, dan `Settings`.
  - Perbarui `apps/desktop/src/main.rs` (`--render-preview`) agar menghasilkan PNG untuk `ollo_collapsed.png`, `ollo_companion.png`, serta 4 sampel ekspresi (`ollo_mascot_playful.png`, `ollo_mascot_focused.png`, `ollo_mascot_alert.png`, `ollo_mascot_holding_file.png`) lalu **inspeksi visual seluruh PNG** via `read_file`.

- [x] **0.5 Checkpoint Step 0:**
  - Jalankan `python scripts/gen-tokens.py --check`, `check-guards.ps1`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `--selftest`, `--render-preview`, dan `.\gradlew.bat --no-daemon testDebugUnitTest lintDebug`, lalu commit ke `phase4-coord`.

---

### Step 1: Track A — Windows One-Shot Wake, Direct Petting/Gaze, On-Demand Ask & UIA AccessKit (`phase4-win-a`)

- [x] **1.1 One-Shot Mascot Wake Timer & Disiplin `0.00%` Idle CPU (`crates/ollo-platform-win/src/shell/timers.rs`):**
  - Tambah `MASCOT_WAKE_TIMER_ID` yang dijadwalkan **hanya** berdasarkan `snapshot.mascot.next_wake_ms` (di-`KillTimer` segera begitu `None`, saat `Focused`/`Sleepy`, atau saat `Reduce Motion` Windows aktif via `SPI_GETCLIENTAREAANIMATION`).
  - Pastikan micro-blink (`~210 ms`) dan burst elusan (`~420 ms`) kembali tidur ke `0.00%` CPU otomatis setelah selesai.

- [x] **1.2 Hover, Gaze, Elusan 2 Tingkat & Input On-Demand Anti Curi Fokus (`crates/ollo-platform-win/src/shell/`):**
  - Tangani `WM_MOUSEMOVE` + `TrackMouseEvent(TME_LEAVE)` -> `WM_MOUSELEAVE` di pill `Collapsed` untuk `SetPointerHover` (`Curious` halus tanpa mengaktifkan window) dan di panggung Companion untuk `SetMascotGaze` + deteksi usap lembut (`PetIntensity::Rub`) vs klik cepat (`PetIntensity::Tap`).
  - Hubungkan klik chip cepat (`Fokus 25m`, `Rak File`, `Status`) langsung ke `QueryAssistant` tanpa pernah mencuri fokus.
  - Untuk chip `Tanya...` (`assistant_input_open == true`): lepaskan sementara `WS_EX_NOACTIVATE` / terima input `WM_CHAR` + `Backspace` + `Enter` + `Esc` (dengan batas 128 byte, aman terhadap karakter kontrol), lalu **segera kembalikan `WS_EX_NOACTIVATE`** saat perintah dikirim, dibatalkan, atau fokus berpindah (`WM_KILLFOCUS` / `WM_ACTIVATE(WA_INACTIVE)`).
  - Hubungkan klik kontrol `Mascot Tint` di jendela Settings (`settings_ui.rs`) ke `SetMascotTintMode` + simpan config atomik.

- [x] **1.3 Verifikasi UIA AccessKit & Smoke Test (`crates/ollo-platform-win/src/shell/smoke.rs`):**
  - Verifikasi bahwa pembaruan `accesskit_windows::Adapter` mempublikasikan node Companion, Quick Chips, dan Settings terbaru tanpa panic (`catch_unwind` di semua callback Win32).
  - Perluas unit test `ollo-platform-win` dan `--overlay-spike --smoke` untuk memverifikasi: elusan `Tap`/`Rub` -> auto-decay ke `Calm`, `MASCOT_WAKE_TIMER_ID` mati pada `Focused`/`Sleepy`, `QueryAssistant` (aritmetika & fokus), serta restorasi `WS_EX_NOACTIVATE` setelah menutup input `Tanya...`.

---

### Step 2: Track B — Android Procedural `O ll o` Canvas, Companion Tab, On-Demand Ask & TalkBack A11y (`phase4-android-b`)

- [x] **2.1 Renderer Vektor `OlloMascotCanvas.kt` (`apps/android/app/src/main/java/dev/ollo/app/ui/OlloMascotCanvas.kt`):**
  - Implementasikan gambar vektor prosedural `O ll o` (`Variasi B`) pada Jetpack Compose `Canvas` memakai konstanta `OlloDesignTokens.MascotGeometry` dan `OlloDesignTokens.Colors` (100% paritas visual 7 mood × 6 activity dengan Desktop, termasuk `OrganicMood` vs `Monochrome`).
  - Perbarui `OlloIslandOverlay.kt`:
    - `Collapsed` (`126 x 36 dp`): tampilkan `OlloMascotCanvas` (`unit_h = 16dp`) di tengah pill menggantikan teks `"Ollo"` saat `config.mascotCompanion == true` (pertahankan `contentDescription` / `semantics` `"Ollo"` + status mood untuk TalkBack).
    - `Compact`: maskot mengalah untuk media/timer/call.

- [x] **2.2 Tab Companion Stage-First, Elusan 2 Tingkat & Input On-Demand (`IslandCompanionContent.kt`):**
  - Buat sub-komponen baru `IslandCompanionContent.kt` (`< 300` baris) menggantikan placeholder Companion di `IslandExpandedContent.kt`:
    - Panggung kiri (`~148 dp`) dengan gesture `pointerInput` untuk klik cepat (`Tap`) dan usap lembut (`Rub`) + 1 baris mikro `Mood · Streak N`.
    - Kolom kanan dengan balasan `LocalAssistantEngine` + chip aksi cepat (`Fokus 25m`, `Rak File`, `Status`, `Tanya...`).
    - Saat `Tanya...` aktif: perbarui `WindowManager.LayoutParams` overlay di `OlloAccessibilityService` untuk melepas `FLAG_NOT_FOCUSABLE` **hanya** selama kolom ketik terbuka, lalu langsung pasang kembali `FLAG_NOT_FOCUSABLE` saat submit, back/dismiss, atau collapse.
  - Tambah coroutine *one-shot wake* berbasis `nextWakeMs` (`delay(wakeMs)` lalu dispatch tick sekali; batal otomatis saat `null` atau `Focused`/`Sleepy`).

- [x] **2.3 Settings `Mascot Tint`, TalkBack A11y Pass & Pengujian JVM (`apps/android`):**
  - Tambah pemilih `Mascot Tint` (`Organic` / `Monochrome`) di `OlloSettingsPanel.kt` yang tersimpan di `OlloStorageRepository`.
  - Lakukan audit semantik TalkBack di seluruh komponen Compose overlay & Settings: pastikan seluruh target sentuh `>= 44dp` (`Geometry.MIN_TOUCH_TARGET_DP`), semua tombol/panggung memiliki `Role`, `contentDescription`, dan `stateDescription` terlokalisasi, serta `ollo_accessibility_service.xml` tetap `canRetrieveWindowContent="false"`.
  - Tambah unit test JVM untuk bridge action baru, gesture/state mapping Companion, `MascotTintMode` persistensi, dan one-shot wake scheduling, lalu jalankan `.\gradlew.bat --no-daemon testDebugUnitTest lintDebug`.

---

### Step 3: Cross-OS A11y Sign-Off, Pre-Release CWE Security Audit & v0.1 Release Packaging (Koordinator `Gemini 4 Neon` di `phase4-coord`)

- [x] **3.1 Integrasi Track A & Track B + Verifikasi Lintas-OS:**
  - Review diff `phase4-win-a` dan `phase4-android-b` memakai `ponytail-review`, merge berurutan ke `phase4-coord`, lalu release worker & hapus child worktrees (`orca orchestration worker-release` & `orca worktree rm`).
  - Pastikan crate `ollo-platform-mac`, `ollo-platform-linux`, `apps/macos`, dan `apps/gnome-extension` tetap sinkron penuh dengan kontrak `ollo-core` / `ollo-renderer` / `DesignTokens.swift` dan lulus CI 3 OS (`ubuntu-latest`, `macos-latest`, `windows-latest`).

- [x] **3.2 Pre-Release Security & CWE Audit:**
  - Dikerjakan langsung oleh Koordinator `Gemini 4 Neon` (`xhigh`) atau didelegasikan ke worker `--agent opencode --model openai/gpt-6.3-astra` (`max`, 2-step worktree) bila ingin audit mendalam terpisah.
  - Jalankan `security-audit`, `ponytail-audit`, dan `ponytail-debt` di seluruh workspace.
  - Verifikasi satu per satu seluruh 7 item di [docs/orca-workflow.md](../docs/orca-workflow.md) Section 4:
    - `CWE-22` (File Shelf path canonicalization & anti-symlink escape)
    - `CWE-78` (bebas interpolasi shell di seluruh launcher & `LocalAssistantEngine`)
    - `CWE-248` (nol `.unwrap()`/`.expect()` produksi + `catch_unwind` di FFI/COM/WndProc)
    - `CWE-312` / `CWE-311` (nol secret/token plaintext di `config.json` atau log)
    - `CWE-200` (redaksi notifikasi & clipboard sensitif/OTP, nol kebocoran di log)
    - `CWE-400` (timeout & batas ukuran HTTP LRCLIB, batas ukuran file shelf, batas panjang prompt asisten & buffer gambar)
    - `Permissions Minimization` (`canRetrieveWindowContent="false"`, graceful degradation `RECORD_AUDIO` / `WRITE_SETTINGS`)
  - Perbaiki setiap temuan risiko nyata dan dokumentasikan bukti verifikasi + status sign-off di `docs/security-audit-v0.1.md`.

- [x] **3.3 Paket Rilis `v0.1.0` & Dokumentasi Pengguna:**
  - Buat `.github/workflows/release.yml` (dipicu tag `v*` atau `workflow_dispatch`) yang terlebih dulu menjalankan seluruh gate (`gen-tokens --check`, `check-guards`, `cargo test`), lalu membangun artefak rilis:
    - Windows (`ollo-desktop-vX.Y.Z-windows-x86_64.zip` + binary release stripped)
    - Linux (`ollo-desktop-vX.Y.Z-linux-x86_64.tar.gz`)
    - macOS (`ollo-macos-vX.Y.Z-universal.tar.gz`, bundling binary Rust `ollo-desktop` + executable SwiftPM standalone `OlloMac` di `apps/macos` karena bridging `ollo-ffi` Swift penuh belum di-wire)
    - Android (`ollo-vX.Y.Z-android.apk`, memastikan `apps/android/app/src/main/jniLibs/` berisi `.so` 3-ABI terbaru dari Step 0 atau dibuild ulang via `cargo-ndk` sebelum Gradle assemble, + dukungan optional signing secrets)
    - `SHA256SUMS.txt` dan publikasi otomatis ke GitHub Releases.
  - Perbarui `README.md` (alur fitur `v0.1`, dukungan 4 OS, panduan build & privasi, dipoles dengan skill `humanizer`), buat `CHANGELOG.md` untuk `v0.1.0`, dan perbarui status di `plans/README.md`.

---

## Mandatory Merge Gate

- [x] `python scripts/gen-tokens.py --check`
- [x] `powershell -ExecutionPolicy Bypass -File .\scripts\check-guards.ps1` (Windows) / `./scripts/check-guards.sh` (Unix)
- [x] `cargo fmt --all --check`
- [x] `cargo clippy --workspace --all-targets -- -D warnings`
- [x] `cargo test --workspace`
- [x] `cargo run -p ollo-desktop -- --selftest`
- [x] `cargo run -p ollo-desktop -- --render-preview .preview` + inspeksi visual semua PNG (`read_file`, termasuk `ollo_collapsed.png`, `ollo_companion.png`, `ollo_settings.png`, dan 4 sampel ekspresi maskot)
- [x] `cargo run -p ollo-desktop -- --overlay-spike --smoke` (di host Windows)
- [x] Android: `.\gradlew.bat --no-daemon testDebugUnitTest lintDebug` (di `apps/android/`)
- [x] Laporan `docs/security-audit-v0.1.md` terisi penuh untuk 7 poin CWE dan lolos sign-off
- [x] `.github/workflows/ci.yml` hijau penuh di GitHub (`ubuntu-latest`, `macos-latest`, `windows-latest` + `android-check`, run `49087324942`)
- [x] Jalankan `ponytail-review` pada diff final sebelum merge ke `main` dan pembuatan tag `v0.1.0`
