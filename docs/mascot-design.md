# Spesifikasi Desain Maskot Ollo (`v0.1`)

Dokumen ini mengunci desain karakter, geometri vektor prosedural, palet warna, mesin mood, tata letak tab Companion, dan aturan disiplin daya untuk maskot Ollo di Phase 4. Seluruh angka proporsi dan token warna di sini menjadi rujukan tunggal saat memperbarui `tokens/design-tokens.json`, `tokens/mascot-spec.json`, dan renderer lintas platform (`vello` + Jetpack Compose `Canvas`).

## 1. Identitas karakter dan anatomi (`Variasi B: Quirky Companion`)

Maskot Ollo dibentuk dari empat primitif tipografi geometris yang sekaligus terbaca sebagai nama produk: huruf besar `O` di kiri, dua batang vertikal `ll` di tengah, dan huruf kecil `o` di kanan.

Aturan bentuk yang mengikat di semua layar dan platform:
- Tanpa pupil terpisah, tanpa mulut, tanpa badan 3D, dan tanpa ikon clipart melayang di sekitar wajah.
- Keempat elemen (`O`, `l1`, `l2`, `o`) dan asimetri ukuran `O > o` harus tetap terbaca pada seluruh 7 mood dan 6 activity. Batang `ll` tidak pernah disembunyikan saat ekspresi berubah.
- Wajah digambar langsung sebagai vektor 2D bersih di atas latar gelap kapsul obsidian (`#0A0B0E` di pill dan `#13151B` di panggung Companion).
- Sifat karakter bersifat adaptif terhadap konteks kerja: tenang dan diam saat pengguna sedang bekerja (`Focused`, `WorkingFocus`, `Collapsed` santai), lalu ekspresif dan lincah saat diajak berinteraksi, memutar musik, atau membuka tab `Companion`.

### Geometri ternormalisasi (`unit_h = 1.0`)

Semua nilai di bawah dinormalisasi terhadap tinggi referensi `unit_h` (diameter luar kira-kira `1.0 * unit_h`) dan wajib dihasilkan melalui `tokens/mascot-spec.json` + `scripts/gen-tokens.py` agar `crates/ollo-renderer` dan `apps/android` menggambar proporsi identik tanpa angka hardcoded.

| Token geometri | Nilai (`Variasi B`) | Keterangan |
| --- | --- | --- |
| `rx_left`, `ry_left` | `0.455`, `0.455` | Radius lingkaran mata kiri (`O` besar) |
| `rx_right`, `ry_right` | `0.225`, `0.225` | Radius lingkaran mata kanan (`o` kecil, rasio `1 : 0.495`) |
| `stroke_left` | `0.175` | Ketebalan garis `O` besar (`round` cap & join) |
| `stroke_bar` | `0.162` | Ketebalan kedua batang `ll` (`round` cap) |
| `stroke_right` | `0.142` | Ketebalan garis `o` kecil (dikompensasi optis agar rongga dalam tetap tajam di 1x DPI) |
| `bar_h1`, `bar_h2` | `0.780`, `0.620` | Tinggi batang `l1` dan `l2` bertingkat organik |
| `gap_left`, `bar_gap`, `gap_right` | `0.195`, `0.155`, `0.195` | Jarak horizontal antar elemen |
| `small_y_align` | `0.105` | Pergeseran vertikal `o` kecil ke bawah pusat optis |
| `bar_y_align` | `0.040` | Posisi dasar vertikal `l1`; `l2` disejajarkan ke lantai bawah `l1` dengan tambahan `(bar_h1 - bar_h2) * 0.5` |

Pada ukuran terkecil di `Collapsed` (`unit_h = 16.0 dp`), lebar total `O ll o` berada di kisaran `40 dp` di dalam kapsul `126 x 36 dp`, dan diameter rongga dalam `o` kecil sekitar `4.9 dp` sehingga tidak menggumpal pada layar standar maupun HiDPI.

## 2. Skala dan penempatan

| Permukaan | Dimensi target | `unit_h` acuan | Perilaku maskot |
| --- | --- | --- | --- |
| `Collapsed` (`AmbientIdle`) | `126 x 36 dp` | `16.0 dp` | Wajah `O ll o` duduk di tengah pill, menggantikan teks `"Ollo"`. Label `"Ollo"` tetap diekspos ke screen reader melalui `accesskit` dan Compose `semantics`. |
| `Compact` (Musik, Timer, Call) | `248 x 38 dp` | Tidak tampil | Maskot mengalah agar ruang bersih untuk album art, visualizer 6-band, timer fokus, atau kontrol panggilan. |
| `Expanded` header | `412 x 196 dp` (baris atas) | Tidak wajib / ikon kecil opsional | Fokus visual diarahkan ke konten tab aktif; maskot tampil penuh saat tab `Companion` dibuka. |
| Tab `Companion` (`Maskot`) | Panggung kiri `~148 x 136 dp` di dalam `412 x 196 dp` | `42.0 dp` | Wajah `O ll o` ukuran lega, menerima klik/usap elusan langsung dan lirikan kursor (`gaze`), dilengkapi satu baris status mikro (`Mood · Streak N`). |
| Desktop Settings live preview | Pratinjau 1:1 di bagian atas `460 x 460 dp` | Mengikuti mode preview (`16.0 dp` / `42.0 dp`) | Memperlihatkan perubahan langsung toggle fitur maskot dan mode tint (`Organic Mood` / `Monochrome`). |

## 3. Palet organik dan isolasi terhadap wallpaper

Wajah `O ll o` tidak memakai gradien ungu atau efek neon. Seluruh warna wajah diturunkan dari campuran putih gading `text_primary` (`#F4F6F9`) dan token aksen alami di `tokens/design-tokens.json`, dengan rasio kontras di atas `11:1` (WCAG AAA) terhadap kapsul obsidian `#0A0B0E`.

| Mood | Hex warna wajah (`mascot_tint_*`) | Sumber token | Haze internal panggung Companion |
| --- | --- | --- | --- |
| `Calm` | `#C5EDE6` | `text_primary` + `mascot_aura` | `#2DD4BF` pada alpha 7% |
| `Curious` | `#BCE4FA` | `text_primary` + `accent_sky` | `#38BDF8` pada alpha 8% |
| `Focused` | `#C3EEDB` | `text_primary` + `accent_emerald` | `#34D399` pada alpha 5% |
| `Sleepy` | `#8E97A6` | `text_secondary` redup | `#A1AAB8` pada alpha 3% |
| `Playful` | `#AEF0D4` | `text_primary` + `accent_emerald` cerah | `#34D399` pada alpha 9% |
| `Alert` | `#FAD57A` | `text_primary` + `accent_amber` | `#FBBF24` pada alpha 9% |
| `Proud` | `#D6F0B8` | `text_primary` + `accent_emerald` + `accent_amber` | `#34D399` pada alpha 8% |

Aturan agar warna maskot tidak pernah berbenturan dengan wallpaper terang, gelap, atau jendela aplikasi berwarna:
1. Nol outer glow berwarna di luar batas kapsul. Pendaran warna hanya diizinkan sangat tipis di dalam panggung Companion (`<= 9%` alpha).
2. Tepi luar pill selalu memakai batas netral dua lapis: garis dalam putih tipis `border_subtle` (`#FFFFFF1F`) agar terpisah tegas dari background gelap, dan bayangan luar hitam netral lembut agar tajam di atas background putih atau terang.
3. Opsi `MascotTintMode` di `OlloConfig` dan Settings menyediakan dua pilihan: `OrganicMood` (default) dan `Monochrome` (wajah tetap `#F4F6F9` pada semua mood kecuali `Alert` yang tetap `#FAD57A` demi sinyal privasi mic/kamera).

## 4. Bahasa ekspresi: 7 mood dan 6 activity

### 7 Mood (`MascotMood`)

| Mood | Bentuk `O` dan `o` | Bentuk batang `ll` | Gerak khas |
| --- | --- | --- | --- |
| `Calm` | Lingkaran penuh `O` besar dan `o` kecil | Tegak bertingkat (`bar_h1`, `bar_h2`) | Napas sangat halus di Companion; kedip singkat berjeda saat santai. |
| `Curious` | `O` sedikit membesar (`1.07x`), `o` terangkat ringan (`-0.09 * unit_h`) | Miring halus mengikuti `gaze_x` (`<= 8°`) | Lirik ke arah kursor atau pemicu baru. |
| `Focused` | Bagian atas `O` dan `o` diratakan halus (~22%) membentuk alis tenang sambil menjaga rongga dalam | Sedikit memendek (`0.86x`) sejajar garis atas mata, spasi lebih rapat (`0.86x`) | Tanpa pantulan di `Collapsed`; statis penuh (`0.00%` CPU). |
| `Sleepy` | Lengkung bawah tebal lembut mempertahankan rasio lebar `O > o` | Memendek (`0.46x`) dan turun rendah ke garis bawah | Diam tenang di `Collapsed`; napas sangat lambat di Companion. |
| `Playful` | Dua lengkung senyum ke atas asimetris (`O` lebar, `o` kecil) | Memantul bergantian (`±14%`) mengikuti squash-and-stretch | Muncul saat diklik/dielus; pantulan lebih hangat saat diusap. |
| `Alert` | Lingkaran sedikit membesar (`1.05x`) dengan cincin konsentris tipis berdenyut di luar `O` | Tegak penuh (`1.02x`), rapat (`0.86x`), tanpa kemiringan | Sinyal hardware mic atau kamera aktif tanpa ikon tanda seru clipart. |
| `Proud` | Lengkung bangga lebih tinggi dan tegap (`O` besar, `o` kecil) plus kilau berlian 4 titik kecil di dekat `o` pada `unit_h >= 24dp` | Sedikit meninggi (`1.08x`) dan terangkat ringan | Muncul saat sesi Pomodoro selesai. |

### 6 Activity (`MascotActivity`)

Activity berjalan paralel sebagai modifikator di atas mood aktif:
- `Idle`: memakai pose dasar mood dan aturan kedip berjeda.
- `ListeningMusic`: `l1` dan `l2` berubah menjadi mini-equalizer 2 batang asinkron yang mengikuti `audio_energy`, sementara `O` dan `o` berdenyut halus dengan skala maksimum `1.0 + max_scale_pulse` (`1.12`).
- `WorkingFocus`: meredam pantulan dan mengunci mode diam `0.00%` CPU di `Collapsed`.
- `Greeting`: gelombang naik beruntun singkat `O -> l1 -> l2 -> o` selama `~1.5` detik saat app dibuka atau bangun dari `Sleepy`.
- `HoldingFile`: `l1` dan `l2` melebar (`bar_gap * 3.15`) untuk mengapit garis kartu dokumen geometris minimalis di tengahnya (pada `unit_h < 20dp` diganti titik kecil tunggal agar tetap tajam), sementara mata melirik sedikit ke bawah-tengah.
- `Thinking`: `l1` dan `l2` naik-turun bergantian secara ritmis saat `LocalAssistantEngine` memproses input, dengan mata melirik ke kanan atas.

## 5. Cara kerja mesin mood, interaksi elusan, dan disiplin daya

Seluruh transisi mood dan batas waktu hidup di `crates/ollo-core/src/state/` dalam Rust murni agar perilaku Desktop dan Android seragam.

### Prioritas dan auto-decay (berbasis timestamp `now_ms`)

1. **Prioritas tertinggi (`Alert`):** menempel selama hardware mic atau kamera aktif. Elusan atau notifikasi biasa tidak menimpa `Alert`.
2. **Prioritas sesi fokus (`Focused`):** menempel selama Pomodoro berjalan (`WorkingFocus`). Jika pengguna mengelus Ollo saat sedang fokus, Ollo menampilkan `Playful` singkat selama `2000 ms` lalu langsung kembali ke `Focused`.
3. **Mood reaktif dengan TTL (auto-decay ke baseline):**
   - `Proud` (selesai Pomodoro): bertahan `12000 ms`, lalu kembali ke `Calm`.
   - `Playful` (dielus saat santai): bertahan `4000 ms`, lalu kembali ke mood baseline.
   - `Curious` (notifikasi baru, hover pill, drag file, atau balasan asisten lokal): bertahan `4000 ms` (atau selama hover/drag masih aktif), lalu kembali ke mood baseline.
   - `Greeting` (startup atau bangun dari `Sleepy`): activity `Greeting` berlangsung `1500 ms`, lalu kembali ke `Idle`.
   - `Thinking` (memproses perintah asisten lokal): berlangsung singkat (`400 ms`) sebelum menampilkan jawaban dan berganti ke `Curious` atau `Calm`.
4. **Baseline harian (`Calm` <-> `Sleepy`):** default adalah `Calm`. Jika tidak ada interaksi, media aktif, atau timer fokus selama `15 menit` (`900_000 ms`) atau `energy <= 20`, baseline turun santai ke `Sleepy`. Interaksi pertama membangunkan Ollo lewat `Greeting` menuju `Calm`. Nilai `energy` dan `affection` tidak pernah menghukum pengguna: Ollo tidak bisa mati, marah, atau menuntut perawatan.

### Interaksi elusan dua tingkat dan lirikan

- **Tap cepat (`PetIntensity::Tap`):** menaikkan `affection` (`+3`), memicu `Playful` ringan dengan pantulan singkat.
- **Usap lembut atau combo 3 tap dalam `1500 ms` (`PetIntensity::Rub`):** menaikkan `affection` (`+6`), memicu squash-and-stretch lebih empuk, dan menampilkan variasi ucapan akrab bila `affection >= 70`.
- **Hover dan cursor gaze (Desktop):** melewati pill `Collapsed` memicu lirikan `Curious` ringan tanpa mengaktifkan window (`WS_EX_NOACTIVATE` / non-activating `NSPanel` / Wayland `NONE`). Di tab `Companion`, posisi kursor menggerakkan `gaze_x_norm` dan `gaze_y_norm` dalam batas `[-1.0, 1.0]`.

### Disiplin `0.00%` Idle CPU

- Saat `Collapsed` berada pada `Focused`, `WorkingFocus`, atau `Sleepy`, tidak ada animasi berjalan dan host tidak menjadwalkan timer frame (`0.00%` CPU).
- Saat `Collapsed` berada pada `Calm` santai, host hanya memasang satu *one-shot timer* sesuai `blink_interval_ms` (`4200 ms`) atau *next deadline* mood TTL. Ketika timer berbunyi, Ollo bangun `~210 ms` untuk satu kedipan lembut lalu kembali tidur ke `0.00%` CPU. Jika preferensi sistem *Reduce Motion* aktif, kedipan berkala di `Collapsed` ikut dimatikan.
- Loop animasi mulus hanya berjalan ketika spring shell bergerak, tab `Companion` sedang terbuka dan aktif, musik memutar visualizer/equalizer, atau sedang ada burst elusan/sapaan, lalu berhenti otomatis begitu selesai.

## 6. Tata letak tab Companion dan peran `LocalAssistantEngine`

Tab `Companion` (`412 x 196 dp`) memakai pola **stage-first + quick chips + input on-demand** agar tidak pernah mencuri fokus keyboard saat dibuka:

- **Kolom kiri (`~148 dp`):** panggung obsidian `#13151B` dengan haze mood tipis di dalam bingkai, menampilkan wajah `O ll o` ukuran `42 dp` yang langsung bisa diklik atau diusap (menggantikan tombol terpisah `Elus Maskot`). Di bagian bawah panggung hanya ada satu baris status mikro (`Tenang · Streak 3`, atau nama mood saja bila streak masih 0).
- **Kolom kanan (`~228 dp`):** baris label mood/activity tipis, balasan singkat terlokalisasi dari `LocalAssistantEngine` (maksimal `96` karakter), dan deretan chip aksi cepat satu klik (`Fokus 25m`, `Rak File`, `Status`, `Tanya...`).
- **Input on-demand (`Tanya...`):** kolom ketik hanya muncul ketika pengguna mengklik chip `Tanya...`. Baru pada momen itu platform meminta fokus keyboard sementara (`FLAG_NOT_FOCUSABLE` dilepas di Android atau input diaktifkan di Desktop) dan langsung mengembalikan mode non-focus-stealing setelah perintah dikirim atau ditutup.
- **Cakupan `LocalAssistantEngine` (`v0.1`, 100% offline):** memulai/menjeda Pomodoro, membuka tab Rak File / menghitung item rak, ringkasan status (streak, mood, timer, jumlah file), dan evaluasi aritmetika sederhana yang aman tanpa eksekusi shell atau jaringan eksternal.

## 7. Arah teknis rendering lintas platform

Phase 4 menggunakan **vektor prosedural murni** untuk kedua target utama:
- **Desktop (`crates/ollo-renderer/src/mascot.rs`):** menggambar `O ll o` melalui `DrawCanvas` (`vello` GPU + `vello_cpu` headless preview) memakai `kurbo::BezPath`, `Circle`/`Ellipse`, dan `Stroke` berujung bulat.
- **Android (`apps/android/.../ui/OlloMascotCanvas.kt`):** menggambar geometri identik memakai Jetpack Compose `Canvas` dengan konstanta dari `OlloDesignTokens` hasil `scripts/gen-tokens.py`.
- **Ekstensibilitas:** trait `MascotAdapter` di `crates/ollo-core/src/state/mascot.rs` tetap dipertahankan dalam bentuk format-agnostic agar skin tambahan atau paket eksternal (seperti `.riv`) tetap mungkin dipasang di versi pasca-`v0.1` tanpa mengubah mesin state.
