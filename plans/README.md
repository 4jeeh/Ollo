# Ollo Execution Plans (`plans/`)

Folder ini berisi rencana eksekusi per fase atau fitur untuk dijalankan di **Orca** (`Antigravity Chat` / `Codex`) maupun **Antigravity**.

## Cara Pakai (1 Kalimat)

Saat membuka chat baru di Orca atau Antigravity, cukup tulis:

- *"Terapkan `@plans/phase-0.md`"*
- Atau untuk worker spesifik: *"Terapkan Track A dari `@plans/phase-0.md`"*

Agent akan otomatis memuat skill [apply-plan](../.agents/skills/apply-plan/SKILL.md), membaca tabel **Worker Assignments** (siapa Koordinator dan `--agent` / `--model` / `--effort` tiap worker) serta **Tooling Requirements** di header plan, mengecek kesiapannya di [.agents/tooling/](../.agents/tooling/README.md), lalu mengeksekusi sesuai batas `AGENTS.md`.

## Daftar Plan

| Plan | Status | Fokus |
| --- | --- | --- |
| [TEMPLATE.md](TEMPLATE.md) | Template | Cetakan standar untuk membuat plan baru (`phase-1.md`, fitur, refactor) |
| [phase-0.md](phase-0.md) | Selesai (CI Hijau) | Pembuktian overlay transparan non-focus-stealing Win32 DComp + Android UniFFI & macOS/Linux CI |
| [phase-1.md](phase-1.md) | Selesai (CI Hijau) | Core shell 4 mode (`Collapsed`–`Expanded`), renderer HUD/tab, & system watchers Windows/Android |
| [phase-2.md](phase-2.md) | Selesai (CI Hijau) | Media controls (SMTC / MediaSession), LRCLIB live lyrics, 6-band loopback visualizer, & Call/Meeting mode |
| [phase-3.md](phase-3.md) | Selesai (CI Hijau) | File Shelf (OLE drag-in/out & Android Share Sheet), Pomodoro 1s + Notes + Clipboard, & Settings interaktif (Destroy-on-Close) |
| [phase-4.md](phase-4.md) | Selesai (CI Hijau) | Maskot prosedural `O ll o` (Variasi B), tab Companion & `LocalAssistantEngine`, full AccessKit/TalkBack pass, audit CWE, & rilis `v0.1.0` |
| [phase-5.md](phase-5.md) | Selesai ([CI](https://github.com/4jeeh/Ollo/actions/runs/49094034118) dan [dry run](https://github.com/4jeeh/Ollo/actions/runs/49094274212) hijau) | Rust dan Kotlin berbagi token ekspresi maskot. Tes JVM memakai `ollo_ffi` asli. `cargo-ndk` membangun `.so` untuk tiga ABI saat rilis. |
