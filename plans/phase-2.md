# Plan: Phase 2 Media, Lyrics & Meetings

- **Status:** `Completed (All Host & GitHub Actions CI Passed — Run #48982238530)`
- **Execution Mode:** `orca-workers` (Koordinator mengerjakan Pre-Flight & Step 0 secara berurutan di `phase2-coord`, lalu men-spawn Track A dan Track B secara paralel lewat `ORCA orchestration worker-start`)
- **Base Branch:** `main`
- **Target Branch / Worktree:** `phase2-coord`

### Cara Buka Chat Baru di Orca (Buat Phase 2)
- **Nama Worktree / Tab Chat Koordinator:** `phase2-coord` (buat worktree baru dari `main`)
- **Pilih Model Koordinator di Chat UI:** `Gemini 4 Neon` (`xhigh`) *(eskalasi ke `Gemini 4 Carbon` hanya jika Step 0 / integrasi menemukan bug WASAPI loopback / SMTC / JNI sulit)*
- **Worker Otomatis yang Dipanggil (`--agent opencode`):**
  - Track A (`Windows`): `phase2-win-a` -> `openai/gpt-6.3-astra-fast` (`variant: xhigh` dari `~/.config/opencode/opencode.json`)
  - Track B (`Android`): `phase2-android-b` -> `openai/gpt-6.3-astra-fast` (`variant: xhigh` dari `~/.config/opencode/opencode.json`)
  - *(Eskalasi jika mentok: `openai/gpt-6.3-astra` `variant: max`; Fallback limit mengikuti `.agents/tooling/README.md`: Vikey Claude -> NVIDIA NIM Free `nemotron-3-ultra-550b-a55b` / `minimax-m3.1-flash` / `glm-5.3-flash` -> OpenCode Free -> Finisher `Gemini 4 Neon`)*
- **Prompt Awal di Chat `phase2-coord`:** `Terapkan @plans/phase-2.md`

---

## Ringkasan Tujuan

Menjadikan shell 4 mode Phase 1 hidup untuk **pemutaran media real-time, kontrol transport (`Prev`/`Play-Pause`/`Next`), lirik tersinkronisasi dari LRCLIB, equalizer 6-band berbasis audio nyata, dan mode panggilan/meeting (`CriticalCall`)** di Windows dan Android, sambil tetap menjaga **0% focus stealing**, **0.00% idle CPU saat musik pause/berhenti**, dan CI hijau lintas 4 OS.

> **Spec Rujukan:** [docs/blueprint-v0.1.md](../docs/blueprint-v0.1.md) Section 5 & 7, [docs/os-capabilities-matrix.md](../docs/os-capabilities-matrix.md), [docs/orca-workflow.md](../docs/orca-workflow.md), dan [AGENTS.md](../AGENTS.md).

---

## Worker Assignments (Eksekutor & Model per Track)

> Default rutin (80%): **Koordinator `Gemini 4 Neon` (`xhigh`)** + **Worker `--agent opencode`** (tanpa `--model`/`--effort` saat `worker-start`, agar Orca membuat `--worktree new-child` dalam 1 langkah dan memakai default `~/.config/opencode/opencode.json`: `openai/gpt-6.3-astra-fast` + `variant: "xhigh"`).
> Fallback limit OpenAI (lihat `.agents/tooling/README.md`): `#1` `vikey/anthropic/claude-opus-5.5` (cadangan `vikey/anthropic/claude-sonnet-5.5`, tanpa `vikey/agent-coding`) -> `#2` bila saldo Vikey habis: NVIDIA NIM Free (`nvidia/nvidia/nemotron-3-ultra-550b-a55b` untuk Rust/reasoning -> `nvidia/minimaxai/minimax-m3.1-flash` / `nvidia/z-ai/glm-5.3-flash` untuk Kotlin/Android UI; hindari `kimi-k3.1-pro` kecuali darurat) -> OpenCode Free bila NVIDIA kena ~40 RPM (`opencode/deepseek-v4.1-flash-free` -> `opencode/mimo-v2.6-flash-free` -> `opencode/big-pickle`) -> `#3 / Finisher` ambil alih langsung oleh `Gemini 4 Neon` bila progres sudah `>70%` / masih mentok sampai Merge Gate & merge ke `main`.
> Pakai **eskalasi (20%)** hanya bila perlu: **`Gemini 4 Carbon`** sebagai Koordinator jika muncul bug COM/WinRT SMTC/WASAPI loopback atau Android `MediaSession`/`Visualizer` buntu, dan **`openai/gpt-6.3-astra` dengan `variant: "max"`** via `opencode`.

| Scope / Track | Role | `--agent` | `--model` | `--effort` | Worktree Name (`new-child`) | Tujuan Utama |
| --- | --- | --- | --- | --- | --- | --- |
| **Step 0 & Merge** | Koordinator / Eksekutor Utama | *(chat Orca aktif)* | `Gemini 4 Neon` (`Carbon` jika spike/audit) | `xhigh` | `phase2-coord` | Kontrak Media/Call/Lyrics di `ollo-core` + `ollo-ffi` + `ollo-renderer` + build `.so`/Kotlin bindings + PNG preview + Merge Gate |
| **Track A (Windows)** | Worker A | `opencode` | `config default` (`openai/gpt-6.3-astra-fast`, eskalasi `max` jika mentok) | `config variant: xhigh` *(omit CLI `--effort`)* | `phase2-win-a` | Adapter WinRT SMTC (metadata + kontrol), WASAPI loopback 6-band, client LRCLIB non-blocking, & deteksi meeting/call Windows |
| **Track B (Android)** | Worker B | `opencode` | `config default` (`openai/gpt-6.3-astra-fast`) | `config variant: xhigh` *(omit CLI `--effort`)* | `phase2-android-b` | `OlloNotificationListenerService` (`MediaSessionManager` + call notification), LRCLIB Android, `Visualizer` (fallback pulse), & UI Compose Media/Lyrics/Call |

> Catatan Track C (macOS & Linux): Pengembangan host berjalan di Windows, jadi `crates/ollo-platform-mac`, `apps/macos`, `crates/ollo-platform-linux`, dan `apps/gnome-extension` dijaga kompatibel penuh dengan kontrak Step 0 (`cargo clippy`/`test` lintas crate + GitHub Actions `rust-matrix` & `macos-swift`). Adapter OS native MPRIS D-Bus / AppleScript disiapkan kontraknya di `ollo-core` tanpa menyentuh private `MediaRemote.framework` (diblokir macOS 15.4+).

---

## Tooling Requirements (Dibaca Otomatis Sebelum Mulai)

> Agent wajib mengecek daftar ini terhadap [.agents/tooling/skills-plugins.md](../.agents/tooling/skills-plugins.md) dan [.agents/tooling/mcp-servers.md](../.agents/tooling/mcp-servers.md).

| Kategori | Nama Tool | Wajib / Opsional | Harness | Tujuan di Plan Ini |
| --- | --- | --- | --- | --- |
| **Skills** | `apply-plan`, `orchestration`, `orca-cli`, `verification-before-completion` | Wajib | Antigravity + OpenCode | Pre-flight, koordinasi worktree paralel, dan Merge Gate |
| **Skills** | `ponytail`, `ponytail-review`, `test-driven-development`, `systematic-debugging` | Wajib | Antigravity + OpenCode | TDD parser/LRCLIB/call state, diff ramping, dan debugging WinRT/WASAPI/JNI |
| **Skills** | `android-cli`, `context7-mcp` | Wajib | Antigravity + OpenCode | Uji Gradle Android (`--no-daemon`) & referensi API `windows` SMTC/WinHttp/WASAPI & Android `MediaSession` |
| **Plugins** | `coderabbit` (`code-review`), `android-device-hub` | Opsional | Antigravity Only | Review lokal CodeRabbit & inspeksi visual bila emulator/perangkat tersedia |
| **MCP Servers** | `rust-anything`, `codegraph`, `ast-grep`, `context7` | Wajib | Antigravity + OpenCode | Analisis Rust, call-graph lintas-crate, pencarian AST, referensi API crate |

---

## Kondisi Baseline `main` & Celah Menuju Phase 2

Yang sudah tersedia dari Phase 0–1 di `main` (`b646372`):
- `crates/ollo-core`:
  - `MediaSnapshot` (`title`, `artist`, `album`, `source_app`, `position_ms`, `duration_ms`, `is_playing`, `lyric_line`, `spectrum_bands: [f32; 6]`) di `state/queue.rs`.
  - `SlotKind::CriticalCall` (prioritas `100`) & `SlotPayload::Call { caller, elapsed_secs, muted }` di `state/queue.rs`.
  - `LrcTrack::parse_lrc` + `active_line_at(position_ms, latency_comp_ms)` di `features/lyrics.rs`.
  - **Belum ada:** aksi kontrol playback keluar (`Prev`/`PlayPause`/`Next`), aksi `UpdateCall` / `ToggleCallMute`, helper query/parsing JSON respons LRCLIB + cache in-memory di `ollo-core`, maupun key Fluent `.ftl` untuk kontrol media, lirik kosong, dan pill panggilan.
- `crates/ollo-ffi`:
  - `FfiMediaInput` masih mengunci `spectrum_bands: [0.0; 6]` dan `FfiSnapshot` belum mengekspos `media` aktif (`position_ms`, `duration_ms`, `lyric_line`, `spectrum_bands`) maupun `call` aktif (`caller`, `elapsed_secs`, `muted`).
- `crates/ollo-renderer`:
  - `expanded.rs` baru merender judul, artis, dan equalizer statis di tab `Media`; belum ada tombol `Prev`/`PlayPause`/`Next`, progress bar durasi lagu, baris lirik aktif, maupun tampilan `CriticalCall` + tombol mute di `layout.rs` / `scene.rs` / `a11y.rs`.
- `crates/ollo-platform-win` & `apps/desktop`:
  - Watchers baru mencakup WASAPI volume (`audio.rs`), ConsentStore privacy, power/AC, dan fullscreen (`fullscreen.rs`). **Belum ada** WinRT SMTC media adapter, WASAPI loopback 6-band analyzer, LRCLIB background fetcher, maupun bridge `CriticalCall` / mute mikrofon.
- `apps/android`:
  - `OlloNotificationListenerService.kt` baru berupa kerangka 30 baris yang memanggil `getActiveSessions` tanpa listener/kontrol/callback media. `AndroidManifest.xml` belum mendeklarasikan `INTERNET` untuk fetch LRCLIB maupun izin opsional `RECORD_AUDIO` (jika user mengaktifkan Visualizer).

---

## Review Focus (Edge Cases & Failure Modes Wajib Dites)

1. **0.00% Idle CPU Saat Pause / Tanpa Media:** Ketika lagu dijeda (`is_playing == false`) atau tidak ada sesi media aktif, capture loopback audio (WASAPI / Android `Visualizer`), timer ekstrapolasi progres lagu, dan animasi spring wajib berhenti total (`0` polling saat diam).
2. **Keamanan & Batas Client LRCLIB (CWE-400):** Client HTTP LRCLIB wajib berjalan di background worker (nol blocking UI/render thread), memakai timeout koneksi/baca ketat (mis. <= 5 detik), membatasi ukuran respons maksimal (mis. <= 256 KB), men-escape query parameter URL dengan aman, dan memakai cache per lagu agar tidak menembak jaringan berulang saat progress bar bergerak.
3. **Degradasi Izin & Hardware Tanpa Crash:**
   - Android tanpa izin `NotificationListenerService`: tampilkan status terlokalisasi yang jujur (mengarahkan buka pengaturan akses notifikasi), jangan pernah crash `SecurityException`.
   - Android tanpa izin `RECORD_AUDIO`: `Visualizer` tidak boleh crash; fallback otomatis ke pulse 6-band halus berbasis `is_playing` + audio energy estimator.
   - Windows headless / tanpa audio endpoint / lagu tanpa lirik di LRCLIB: fallback aman ke `[0.0; 6]` / `lyric_line: None` tanpa `.unwrap()` atau panic COM/WinRT.
4. **Prioritas `CriticalCall` & Fullscreen Suppression:** `SlotKind::CriticalCall` (100) wajib mengalahkan `TransientHud` dan `MediaLive`, tetap menembus tampil saat mode fullscreen suppression aktif (`Compact`/`Peek` call pill dengan timer berjalan + quick mute), dan memulihkan slot media/idle dengan rapi ketika panggilan berakhir.
5. **Zero Focus Stealing Saat Kontrol Media / Mute:** Mengklik `Prev`, `Play/Pause`, `Next`, atau tombol `Mute` pada Windows (`MA_NOACTIVATE`) maupun Android (`FLAG_NOT_FOCUSABLE`) tidak boleh mencuri fokus dari player atau aplikasi panggilan yang sedang aktif.

---

## File Ownership Boundaries

- **Shared Contracts (Sequential: dikerjakan Koordinator dulu di `phase2-coord` sebelum paralel):**
  - `Cargo.toml`, `Cargo.lock` *(hanya bila menambah fitur WinRT/HTTP pada workspace; Track A dan Track B dilarang menyentuh workspace `Cargo.toml`)*
  - `crates/ollo-core/**`
  - `crates/ollo-ffi/**`
  - `crates/ollo-renderer/**`
  - `crates/ollo-platform-win/Cargo.toml` *(aktifkan feature `windows` WinRT `Media_Control`, `Win32_Networking_WinHttp`, dll. di Step 0 agar Track A bebas konflik)*
  - `apps/android/app/src/main/generated/**` & `apps/android/app/src/main/jniLibs/**` *(regenerasi Kotlin bindings + rebuild 3 ABI `.so` via `cargo ndk` di Step 0)*
- **Track A (`phase2-win-a`) Allowed Paths:**
  - `crates/ollo-platform-win/src/**`
  - `apps/desktop/**`
- **Track B (`phase2-android-b`) Allowed Paths:**
  - `apps/android/app/src/main/java/**`
  - `apps/android/app/src/main/res/**`
  - `apps/android/app/src/main/AndroidManifest.xml`
  - `apps/android/app/src/test/**`
  - `apps/android/app/build.gradle.kts` *(hanya bila perlu dependensi test/SDK minor, tanpa mengubah NDK/bindings)*
- **Forbidden Paths (Untuk Kedua Worker):**
  - `tokens/*`, `AGENTS.md`, `Cargo.toml`, `Cargo.lock`, `crates/ollo-core/**`, `crates/ollo-ffi/**`, `crates/ollo-renderer/**`, `crates/ollo-platform-mac/**`, `crates/ollo-platform-linux/**`, `apps/macos/**`, `apps/gnome-extension/**`, `apps/android/app/src/main/generated/**`, `apps/android/app/src/main/jniLibs/**`, serta folder track lawan.

---

## Pre-Flight Checklist

- [x] Working tree `main` bersih dan `check-guards.ps1` + `cargo test --workspace` hijau di `phase2-coord`.
- [x] `~/.config/opencode/opencode.json` mengunci `"model": { "providerID": "openai", "model": "gpt-6.3-astra-fast", "variant": "xhigh" }` (verifikasi lewat `opencode.cmd debug config`).
- [x] MCP wajib (`rust-anything`, `codegraph`, `ast-grep`, `context7`) terverifikasi aktif di harness aktif (`opencode.cmd mcp list` / Antigravity).
- [x] Skill `apply-plan`, `ponytail`, `test-driven-development`, `verification-before-completion`, dan `docs/os-capabilities-matrix.md` sudah dibaca.

---

## Langkah Eksekusi

### Step 0: Shared Core, UniFFI, Renderer & Workspace Deps (Koordinator di `phase2-coord`)

- [x] **0.1 Core Media/Lyrics/Call Contracts (`crates/ollo-core`):**
  - Tambah Fluent strings di `crates/ollo-core/locales/en-US/main.ftl` dan `id-ID/main.ftl` untuk kontrol media (`ollo-media-play`, `ollo-media-pause`, `ollo-media-next`, `ollo-media-prev`, `ollo-lyrics-empty`), serta call/meeting (`ollo-call-active`, `ollo-call-muted`, `ollo-call-mute`, `ollo-call-unmute`).
  - Tambah tipe & action di `crates/ollo-core/src/state/app.rs` dan `queue.rs`:
    - `MediaCommand` (`PlayPause`, `Next`, `Previous`) + outbound command queue atau return signal di `OlloCore` agar klik UI `Expanded` / `Compact` menghasilkan intent kontrol balik yang dieksekusi oleh OS host (Windows SMTC / Android `MediaController`).
    - `AppAction::RequestMediaCommand(MediaCommand)` + `AppAction::UpdateCall { now_ms: u64, call: Option<CallSnapshot> }` + `AppAction::ToggleCallMute` (tetap lolos saat `fullscreen_suppressed = true` karena `SlotKind::CriticalCall`).
    - Tambah helper murni `features/lyrics.rs` (URL builder ter-encode untuk `https://lrclib.net/api/get`, parser JSON respons `syncedLyrics`/`plainLyrics`, plus bounded LRU/ring `LrcCache` in-memory agar nol network I/O di `ollo-core`).
  - Tambah unit test (TDD): command `PlayPause`/`Next`/`Previous` queue, `CriticalCall` preemption atas `TransientHud` & `MediaLive` + tetap tampil saat fullscreen, serta parsing respons JSON LRCLIB & cache lookup.

- [x] **0.2 UniFFI Surface & Android Native Bindings (`crates/ollo-ffi` + `apps/android`):**
  - Perluas `FfiMediaInput` (`spectrum_bands: Vec<f32>` dengan padding/clamp ke `[f32; 6]`) serta tambah `FfiMediaState`, `FfiCallState`, `FfiMediaCommand`, dan metode/action `UpdateCall`, `ToggleCallMute`, `RequestMediaCommand` + getter/take pending commands di `OlloCoreHandle`.
  - Pastikan `FfiSnapshot` mengekspor `media: Option<FfiMediaState>` (judul, artis, album, `source_app`, `position_ms`, `duration_ms`, `is_playing`, `lyric_line`, `spectrum_bands`) dan `call: Option<FfiCallState>` (`caller`, `elapsed_secs`, `muted`).
  - Regenerate Kotlin bindings (`apps/android/app/src/main/generated/uniffi/ollo_ffi/ollo_ffi.kt` dengan `--config apps/android/uniffi.toml`) dan rebuild 3 ABI `libollo_ffi.so` via `cargo ndk`, lalu verifikasi unit test `ollo-ffi`.

- [x] **0.3 Renderer Media Controls, Lyrics & Call Mode (`crates/ollo-renderer`):**
  - Perluas `icons.rs` dengan ikon vektor bersih (`play`, `pause`, `skip_previous`, `skip_next`, `phone_call`, `mic_off`).
  - Perluas `layout.rs` (`ShellHitAction::MediaPrev`, `MediaPlayPause`, `MediaNext`, `ToggleCallMute`, serta rect klik tombol di `Expanded` `Media` & `CriticalCall`), `scene.rs`, `expanded.rs`, dan `a11y.rs`:
    - `Compact`: saat `MediaLive` menampilkan judul ringkas / baris lirik aktif jika tersedia + 6-band live `spectrum_bands`; saat `CriticalCall` menampilkan ikon panggilan, nama pemanggil/rapat, timer `mm:ss`, dan status mute.
    - `Expanded` (`ActiveTab::Media`): tampilkan track/artist, lirik aktif (atau `ollo-lyrics-empty`), progress bar `position_ms / duration_ms`, serta 3 tombol kontrol (`Prev`, `Play/Pause`, `Next`). Saat `call` aktif, tampilkan status/tombol quick-mute yang terakses jelas.
  - Tambah `--render-preview` skenario media dengan lirik & panggilan (`ollo_compact_call.png`, `ollo_expanded.png` dengan `MediaSnapshot` lengkap), lalu **inspeksi visual seluruh PNG hasil render** dengan `read_file`.

- [x] **0.4 Pre-Add Crate Features & Checkpoint Step 0:**
  - Tambah feature Win32/WinRT yang dibutuhkan Track A ke `Cargo.toml` / `crates/ollo-platform-win/Cargo.toml` (mis. `Media_Control`, `Foundation`, `Foundation_Collections`, `Win32_Media_Audio`, `Win32_Networking_WinHttp` agar Track A tidak perlu menyentuh `Cargo.toml`).
  - Jalankan `python scripts/gen-tokens.py --check`, `check-guards.ps1`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `--selftest`, dan `gradlew --no-daemon testDebugUnitTest lintDebug`, lalu commit ke `phase2-coord`.

---

### Step 1: Track A — Windows SMTC, Loopback Visualizer, LRCLIB & Call Mode (`phase2-win-a`)

- [x] **1.1 WinRT SMTC Media Adapter (`crates/ollo-platform-win/src/shell/watchers/media.rs`):**
  - Implementasikan listener `GlobalSystemMediaTransportControlsSessionManager` pada background worker / MTA-safe handler dengan `std::panic::catch_unwind` dan deregistrasi bersih di `Drop`.
  - Baca sesi aktif (`title`, `artist`, `album`, `source_app`, playback state `is_playing`, timeline `position_ms` / `duration_ms`), kirim `AppAction::UpdateMedia`, serta jalankan `MediaCommand` (`TryTogglePlayPauseAsync`, `TrySkipNextAsync`, `TrySkipPreviousAsync`) dari antrean command `OlloCore`.
  - Fallback aman jika OS belum punya media session aktif (`media: None`).

- [x] **1.2 WASAPI Loopback 6-Band Visualizer (`crates/ollo-platform-win/src/shell/watchers/loopback.rs`):**
  - Implementasikan capture loopback `IAudioClient` (`AUDCLNT_STREAMFLAGS_LOOPBACK`) yang menghitung 6 pita frekuensi ke `[f32; 6]` ternormalisasi `[0.0, 1.0]`.
  - Wajib **event-driven**: stream loopback hanya menangkap/menghitung saat media sedang `is_playing == true` (berhenti/stop capture dan reset pita ke `[0.0; 6]` begitu media pause atau hilang agar idle CPU `0.00%`), serta tangani error audio device disconnect/no-device tanpa `.unwrap()`.

- [x] **1.3 LRCLIB Non-Blocking Fetcher (`crates/ollo-platform-win/src/shell/watchers/lyrics.rs`):**
  - Saat metadata lagu (`artist` + `title` + `duration_ms`) berubah dan belum ada di `LrcCache`, kirim request HTTPS `GET` ke `https://lrclib.net/api/get` lewat worker background (pakai `WinHttp` dengan timeout ketat <= 5 detik, batas payload <= 256 KB, pembatalan request lama saat lagu berganti) lalu parsing lewat `ollo-core` dan update `lyric_line` mengikuti `position_ms` saat lagu diputar.

- [x] **1.4 Call/Meeting Detection, Quick Mute & Smoke Coverage (`crates/ollo-platform-win` + `apps/desktop`):**
  - Deteksi panggilan/rapat aktif (gabungan stream capture mikrofon + daftar proses komunikasi/meeting dikenal seperti Teams/Zoom/Meet/Discord atau stream komunikasi WASAPI `IAudioSessionManager2`) -> `AppAction::UpdateCall`, dan hubungkan `ToggleCallMute` ke `IAudioEndpointVolume::SetMute` + core state.
  - Sambungkan klik area hit `MediaPrev`, `MediaPlayPause`, `MediaNext`, dan `ToggleCallMute` (`ShellLayoutRegions`) di `shell/window.rs` tanpa focus stealing (`MA_NOACTIVATE`).
  - Perluas unit test (`cargo test -p ollo-platform-win`) dan `--overlay-spike --smoke` (di `crates/ollo-platform-win/src/shell/smoke.rs` & `apps/desktop`) untuk menguji alur `UpdateMedia` + lirik + `RequestMediaCommand` + `CriticalCall` + idle shutdown saat media pause.

---

### Step 2: Track B — Android MediaSession, LRCLIB, Visualizer & Call UI (`phase2-android-b`)

- [x] **2.1 Upgrade Bridge Android & Kontrak Baru (`apps/android/.../bridge/`):**
  - Perbarui `OlloIslandUiState`, `OlloCoreBridge`, `NativeOlloCoreBridge`, dan `FallbackOlloCoreBridge` memakai kontrak `FfiSnapshot.media`, `FfiSnapshot.call`, `updateMedia`, `updateCall`, `toggleCallMute`, `requestMediaCommand`, dan sinkronisasi transport `MediaController`.

- [x] **2.2 `OlloNotificationListenerService` + `MediaSessionManager` & Call Detection (`apps/android/.../media/`):**
  - Lengkapi `OlloNotificationListenerService.kt` untuk memantau sesi aktif lewat `MediaSessionManager.addOnActiveSessionsChangedListener` + `MediaController.Callback`, mengekstrak `title`, `artist`, `album`, `sourceApp`, `positionMs`, `durationMs`, `isPlaying`, serta mengeksekusi `Play/Pause`, `Next`, `Previous` melalui `controller.transportControls`.
  - Tangani `SecurityException` secara bersih saat izin Notification Listener belum aktif (laporkan status permission tanpa crash).
  - Deteksi notifikasi panggilan/rapat aktif (`Notification.CATEGORY_CALL` atau notifikasi ongoing call di `onNotificationPosted` / `onNotificationRemoved`) -> `bridge.updateCall(...)` dan aksi quick mute / dismiss.

- [x] **2.3 Android LRCLIB Client & Optional `Visualizer` Watcher (`apps/android/.../media/` & `watchers/`):**
  - Buat `LrclibClient.kt` non-blocking dengan `HttpURLConnection` (timeout <= 5s, batas respons <= 256 KB, cache memori per lagu) + `<uses-permission android:name="android.permission.INTERNET" />` di `AndroidManifest.xml`, lalu update `lyricLine` mengikuti progres lagu.
  - Buat `AudioVisualizerWatcher.kt` memakai `android.media.audiofx.Visualizer` + deklarasi opsional `<uses-permission android:name="android.permission.RECORD_AUDIO" />` yang hanya aktif jika izin sudah diberikan user dan media `isPlaying == true`; wajib fallback bersih ke animasi pulse berbasis `isPlaying` bila izin ditolak, dan wajib `release()` pada pause/`onDestroy`.

- [x] **2.4 Compose UI Media, Lyrics & Call (`apps/android/.../ui/`):**
  - Pecah sub-komponen Compose baru (mis. `IslandMediaContent.kt`, `IslandCallContent.kt`) agar semua file tetap ringkas (`< 300` baris/file) mengikuti `OlloDesignTokens`:
    - `Compact` pill menampilkan metadata singkat / lirik baris aktif + equalizer 6-band nyata, atau status `CriticalCall` + timer.
    - `Expanded` tab `Media` menampilkan progres lagu, lirik aktif, dan tombol kontrol `Prev / Play-Pause / Next` (plus prompt izin akses notifikasi jika belum aktif).
  - Tambah unit test JVM untuk bridge mapping media/call/command, parser/cache LRC Android, fallback permission `Visualizer`/`NotificationListener`, lalu jalankan `.\gradlew.bat --no-daemon testDebugUnitTest lintDebug` (tutup emulator/daemon sebelum selesai).

---

### Step 3: Integrasi, Visual Review & Push (`phase2-coord`)

- [x] Review diff kedua worker (`phase2-win-a` dan `phase2-android-b`) memakai `ponytail-review` + `docs/os-capabilities-matrix.md`.
- [x] Merge berurutan ke `phase2-coord`, selesaikan konflik kecil (jika ada), lalu rilis worker & hapus child worktrees (`ORCA orchestration worker-release` & `ORCA worktree rm`).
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
- [x] Android: `.\gradlew.bat --no-daemon testDebugUnitTest lintDebug` (di `apps/android/`)
- [x] `.github/workflows/ci.yml` hijau penuh di GitHub (`ubuntu-latest`, `macos-latest`, `windows-latest`) — Run `#48982238530`
- [x] Jalankan `ponytail-review` pada diff final sebelum merge ke `main`
