# mySudoku — Checklist Implementasi

Checklist kerja yang diturunkan dari [PRD.md](./PRD.md). PRD adalah sumber kebenaran untuk perilaku dan ruang lingkup; checklist ini membantu membagi pekerjaan dan menjaga konteks antar sesi AI.

**Status:** Tahap 4 — Koleksi Kartu, Petualangan Kota, dan Turnamen telah diimplementasikan; uji otomatis lulus. Tinjauan roster kota dan smoke test manual masih menunggu.
**Versi PRD acuan:** 1.2  
**Terakhir diperbarui:** 7 Desember 2026

## Cara menggunakan checklist

- Centang `[x]` hanya setelah pekerjaan benar-benar selesai dan diverifikasi. Jangan menandai selesai hanya karena kode sudah ditulis.
- Kerjakan tahap sesuai urutan. Jangan mulai tahap berikutnya sebelum gerbang tahap sebelumnya terpenuhi, kecuali ada alasan yang dicatat.
- Jika satu item perlu dibagi lagi, tambahkan sub-item di bawahnya tanpa mengubah maksud PRD.
- Bila persyaratan atau implementasi bertentangan dengan PRD, hentikan asumsi diam-diam: catat masalah, pilihan, dan dampaknya di bagian **Catatan keputusan dan hambatan**.
- Setelah tiap sesi AI, perbarui bagian **Serah-terima konteks**: fokus, hasil, verifikasi, langkah berikutnya, dan hambatan.
- Sebelum mengerjakan, baca PRD dan periksa keadaan repository saat ini. Jangan menganggap status checklist ini membuktikan keadaan kode.

## Aturan proyek yang tidak boleh hilang

- [ ] Aplikasi offline-first untuk Android, Windows, Linux, dan macOS; Tauri v2 + Vue 3 + TypeScript + Vite; antarmuka berbahasa Indonesia.
- [ ] Backend lokal Rust diperbolehkan dan digunakan untuk domain/generator; tidak ada server jarak jauh, akun, sinkronisasi cloud, iklan, atau analitik pihak ketiga.
- [ ] Data permainan tersimpan lokal di SQLite; operasi gagal harus dilaporkan jelas, bukan dibuat seolah berhasil.
- [ ] Desain, layout, teks, warna, ikon, ilustrasi, cerita, dan aset harus orisinal. Sudoku.com hanya referensi fitur/interaksi umum, bukan untuk disalin.
- [ ] Jaga batas modul: UI tidak memiliki aturan domain/solver; Tauri commands adalah adapter tipis; storage/repository tidak menjadi tempat aturan permainan.
- [ ] Jangan mengurangi ruang lingkup atau mengubah aturan PRD secara diam-diam. Jika ada hambatan, catat alternatif dan dampaknya.

---

## Tahap 0 — Fondasi dan pembuktian risiko

### Fondasi aplikasi dan arsitektur

- [x] Periksa repository dan toolchain yang tersedia; dokumentasikan prasyarat OS/build yang sudah diketahui.
- [x] Siapkan workspace Tauri v2 dengan Vue 3, TypeScript, Vite, dan Composition API; pastikan SPA berjalan tanpa SSR/Nuxt.
- [x] Tetapkan struktur frontend berdasarkan `app shell`, `shared UI`, dan fitur: Classic, Killer, Daily, Timed, Collections, Tournament, Stats, Settings.
- [x] Tetapkan struktur Rust untuk domain core yang tidak bergantung pada Vue, IPC Tauri, atau SQLite.
- [x] Pisahkan Tauri commands sebagai adapter/use case boundary, dan akses SQLite sebagai repository/storage dengan migrasi.
- [x] Tetapkan satu sumber kontrak IPC/DTO TypeScript–Rust atau mekanisme generate binding.
- [x] Tetapkan pola error bertipe yang konsisten untuk domain, IPC, dan storage; UI harus menampilkan kegagalan secara jelas.
- [x] Siapkan unit/property tests untuk core Rust, integration tests untuk adapter/storage, dan component tests untuk Vue.
- [x] Pastikan operasi generasi/solver berat berjalan di worker tanpa membekukan UI dan generasi berating dapat dibatalkan.

### Prototipe dan gerbang generator

- [x] Implementasikan prototipe grid Classic valid menggunakan randomized backtracking dan seed.
- [x] Implementasikan solver penghitung solusi dengan batas dua; uji bahwa hanya puzzle dengan tepat satu solusi yang diterima.
- [x] Implementasikan penghapusan petunjuk dengan verifikasi keunikan.
- [x] Implementasikan solver logika/rating Classic dan dokumentasikan katalog teknik serta bobotnya.
- [x] Siapkan puzzle contoh untuk setiap tingkat Classic: Mudah, Sedang, Sulit, Ahli, Master, Ekstrem.
- [x] Buat prototipe generator Killer: solusi Classic, partisi kandang tersambung, target jumlah, dan validasi cakupan 81 sel.
- [x] Implementasikan solver penghitung solusi Killer dengan aturan Classic, target jumlah kandang, dan larangan angka berulang; uji kasus solusi tunggal dan ganda.
- [x] Implementasikan generator Killer seeded yang menambah petunjuk sampai unik, expose DTO melalui IPC, dan tampilkan mode uji Killer di laboratorium.
- [x] Ukur solver Killer dan siapkan puzzle contoh ber-rating untuk Mudah, Sedang, Sulit, Ahli.
- [x] Verifikasi seed + versi algoritma menghasilkan puzzle/fingerprint yang sama, termasuk seed Daily.
- [x] Uji seed acak dari sumber random perangkat dan penyimpanan seed Classic agar permainan dapat dipulihkan.
- [x] Ukur waktu generasi dan klasifikasi pada desktop acuan Linux.
- [x] Tetapkan batas percobaan awal dan catat p50/p95 desktop berdasarkan benchmark; validasi lintas perangkat masih terbuka.
- [x] Verifikasi kegagalan mencapai rating menghasilkan pesan dan alur coba lagi; kesulitan tidak diturunkan diam-diam.
- [ ] Ukur waktu generasi dan klasifikasi di Android; toolchain/perangkat belum tersedia.
- [x] Prototipe penyimpanan/pemulihan SQLite dan skema migrasi; uji data yang tidak didukung atau rusak.
- [x] Prototipe resize, ukuran minimum 400×520 logical pixels, maximize, fullscreen, pemulihan geometri, dan Selalu di atas pada Linux yang tersedia.
- [x] Pastikan penolakan Selalu di atas dilaporkan jujur, tanpa status aktif palsu; uji komponen mencakup penolakan.

**Gerbang Tahap 0**

- [ ] Catat perangkat acuan, target p50/p95, batas percobaan/waktu, dan hasil benchmark desktop dan Android.
- [x] Semua tingkat Classic dan Killer memiliki fixture generator valid, unik-solusi, dan sesuai rating.
- [x] Operasi berat tidak membekukan UI; pembatalan dan kegagalan berperilaku jelas.
- [x] Catat keputusan/risiko generator yang masih terbuka sebelum melanjutkan.

## Tahap 1 — MVP Classic

### Kerangka produk dan UI bersama

- [x] Buat app shell dan beranda: lanjutkan permainan, pintasan mode, statistik, dan pengaturan.
- [x] Buat design tokens/komponen dasar untuk warna, spacing, tipografi, fokus, status, dan tema.
- [x] Buat komponen reusable: papan Sudoku, sel, keypad, pilihan kesulitan, timer, toolbar aksi, dialog konfirmasi, indikator status, dan kontrol tema.
- [x] Pastikan komponen papan menerima state/metadata melalui props dan mengirim intent/event; komponen tidak memiliki solver atau aturan kemenangan.
- [x] Pastikan layout beradaptasi untuk Android portrait/landscape dan jendela desktop yang diperkecil.
- [x] Gunakan desain dan aset orisinal; jangan menyalin layout atau aset produk referensi.

### Permainan Classic dan interaksi

- [x] Buat permainan Classic 9×9 dengan enam tingkat: Mudah, Sedang, Sulit, Ahli, Master, Ekstrem.
- [x] Hubungkan pembuatan puzzle on-demand ke generator; simpan seed, versi algoritma, fingerprint, dan rating.
- [x] Buat satu permainan aktif per mode/jenis tantangan; lanjutkan permainan atau konfirmasi sebelum mengganti progres.
- [x] Tampilkan angka awal berbeda secara visual dan kunci agar tidak dapat diedit/dihapus.
- [x] Implementasikan input keypad/touch dan keyboard `1`–`9`; saat tak ada sel yang dapat diedit, angka hanya mengaktifkan sorotan.
- [x] Implementasikan pemilihan sel dengan mouse/sentuh dan navigasi panah keyboard.
- [x] Implementasikan sorotan sel terpilih, baris, kolom, kotak 3×3, dan angka kembar sebagai status visual berbeda.
- [x] Untuk sel kosong tanpa angka keypad aktif, jangan menampilkan sorotan angka kembar.
- [x] Tampilkan jumlah kemunculan angka 1–9 pada keypad (0–9).
- [x] Implementasikan hapus dengan `Backspace`/`Delete`; input baru mengganti jawaban yang ada.
- [x] Implementasikan Catatan: beberapa kandidat per sel kosong, toggle terlihat, kandidat tidak dihitung sebagai jawaban.
- [x] Pastikan jawaban yang dimasukkan menghapus catatan sel tersebut; mode Catatan tidak mengubah jawaban yang sudah ada.
- [x] Implementasikan konflik baris/kolom/kotak tanpa menghapus atau menolak angka dan tanpa penanda benar/salah per sel sebelum papan penuh.
- [x] Implementasikan undo/redo untuk jawaban, catatan, dan petunjuk; perubahan kosong tidak membuat langkah; perubahan baru setelah undo menghapus redo.
- [x] Pastikan undo/redo tidak dapat mengubah angka awal.
- [x] Implementasikan Petunjuk dengan konfirmasi; isi satu sel kosong dari solusi, hapus catatan sel, tambah hitungan sekali, dan masukkan ke riwayat undo.
- [x] Nonaktifkan Petunjuk bila tidak ada sel kosong; jangan pernah mengungkap seluruh solusi melalui satu petunjuk.
- [x] Periksa papan penuh: hanya solusi persis yang menyelesaikan permainan; jawaban salah ditandai dan permainan berlanjut.
- [x] Saat selesai, hentikan timer, tampilkan waktu dan jumlah petunjuk, lalu jadikan papan hanya-baca.
- [x] Implementasikan timer durasi `MM:SS`/`HH:MM:SS`, mulai pada permainan baru, berhenti saat selesai, dan pulih saat aplikasi dibuka.

### Persistensi, tema, dan jendela MVP

- [x] Simpan otomatis setiap perubahan permainan; simpan state minimum sesuai FR-10, termasuk jawaban, catatan, seed, solusi snapshot, timer, hints, dan undo/redo.
- [x] Simpan ke SQLite pada direktori data privat Tauri dengan migrasi versi skema dan penulisan konsisten.
- [x] Simpan preferensi tema lokal: Terang, Gelap, Ikuti Sistem.
- [x] Tangani kegagalan penyimpanan dengan pesan jelas; jangan crash jika data rusak atau versi skema tidak dikenal.
- [x] Buat alur pemulihan data rusak: jelaskan masalah dan tawarkan mulai ulang atau menghapus data permainan yang rusak.
- [x] Implementasikan resize, maximize/restore, fullscreen, Selalu di atas (default mati), dan status toggle yang akurat pada desktop.
- [x] Simpan/pulihkan posisi, ukuran, status jendela; pulihkan posisi di area monitor terlihat jika monitor berubah.
- [x] Pada jendela kecil, pertahankan papan dan kontrol inti; jangan hilangkan fungsi penting.
- [x] Di Android, gunakan tata letak responsif biasa dan jangan meminta izin overlay.

### Gerbang MVP Classic

- [ ] Seluruh kriteria penerimaan produk yang berlaku untuk Classic, persistensi, interaksi, aksesibilitas, tema, dan jendela lulus (unit/integrasi/build Linux lulus; verifikasi interaktif Android & smoke test GUI desktop belum dijalankan).
- [ ] Seluruh skenario uji MVP yang berlaku pada PRD §11 lulus (uji otomatis lulus; smoke test manual GUI/Android masih terbuka).
- [x] Ada bukti test/build yang dijalankan; catat perintah dan hasilnya di Serah-terima konteks.

## Tahap 2 — Daily Challenge dan Tantangan Waktu

- [x] Buat satu Daily Challenge Classic per tanggal lokal perangkat dengan seed deterministik dari tanggal ISO, mode, dan `generatorVersion`. *(Seed mencakup ketiga input; tes Rust reproduksi tanggal/versi lulus.)*
- [x] Buat kalender arsip sejak tanggal rilis pertama hingga hari ini; nonaktifkan tanggal mendatang. *(UI kalender dibangun dari tanggal rilis dan tanggal lokal hari ini; belum smoke test.)*
- [x] Bedakan tanggal selesai/belum dimainkan dengan teks atau ikon, bukan warna saja. *(Status ditampilkan sebagai teks.)*
- [x] Simpan snapshot puzzle harian yang telah dibuka; arsip yang belum dibuka dapat diregenerasi dengan generator versi yang sesuai. *(Snapshot harian di SQLite; migrasi dan round-trip lulus tes Rust.)*
- [x] Pastikan algoritma lama atau snapshot menjaga puzzle arsip tidak berubah saat generator diperbarui. *(Tanggal yang sudah dibuka memakai snapshot tersimpan; tes seed versi deterministik lulus. Saat versi generator diubah, versi lama wajib tetap didukung.)*
- [x] Simpan tanggal selesai dan hitung streak lokal; satu tanggal hanya menambah satu penyelesaian. *(Upsert per tanggal dan kalkulasi streak diuji; replay tidak menghitung tanggal dua kali.)*
- [x] Buat Tantangan Waktu dengan pilihan hitung mundur 5, 10, atau 15 menit. *(Pilihan UI dan pembuatan snapshot timed terimplementasi; belum smoke test.)*
- [x] Saat waktu habis, akhiri percobaan, simpan hasil/progres, dan jadikan papan hanya-baca. *(Countdown mencapai nol, snapshot timed ditandai timeout dan state selesai; langkah countdown punya unit test.)*
- [x] Terapkan timer sesuai platform: desktop terus berjalan saat fokus berpindah selama app terbuka; Android dijeda saat masuk latar. *(Timer bersama dan tes lifecycle platform lulus.)*
- [x] Saat aplikasi ditutup, simpan sisa waktu Tantangan Waktu dan lanjutkan dari sisa tersebut saat dibuka lagi. *(Sisa waktu tersimpan di snapshot setiap tick; round-trip timed snapshot lulus tes repository.)*
- [x] Tambahkan statistik lokal: permainan selesai per mode/kesulitan, waktu terbaik, total waktu, hints, tanggal/streak Daily. *(SQLite stats per mode/kesulitan dan ringkasan Daily; tes Rust lulus.)*
- [x] Uji tanggal dan versi yang sama menghasilkan puzzle sama; uji arsip, streak, timer, restart, dan pemulihan. *(58 tes Rust dan 34 tes frontend lulus, termasuk reproduksi seed, streak, archive, snapshot timed, dan lifecycle timer.)*

## Tahap 3 — Killer Sudoku

- [x] Tambahkan mode Killer dengan tingkat Mudah, Sedang, Sulit, Ahli.
- [x] Generator membuat grid solusi Classic lalu mempartisi seluruh 81 sel menjadi kandang tersambung ortogonal.
- [x] Validasi setiap kandang: sel tidak tumpang tindih, jumlah target benar, tidak ada angka berulang, seluruh sel tercakup tepat sekali, total target 405.
- [x] Validasi puzzle Killer memenuhi aturan Classic dan memiliki tepat satu solusi melalui solver Killer.
- [x] Rating Killer mempertimbangkan teknik Classic dan deduksi kandang, bukan jumlah sel/kandang saja.
- [x] Tampilkan garis putus-putus dan target jumlah kandang bersama batas kotak 3×3.
- [x] Tandai konflik Killer serta konflik baris/kolom/kotak tanpa menghapus input.
- [x] Simpan metadata kandang, seed, versi algoritma, fingerprint, rating, dan state permainan.
- [x] Pastikan fingerprint Killer mencakup grid awal dan susunan kandang; deduplikasi berjalan per mode/kesulitan.
- [ ] Uji empat level, keunikan solusi, validasi kandang, konflik, deduplikasi, pemulihan, dan responsivitas UI.
  - Tes otomatis generator empat level, solver/keunikan, validasi snapshot kandang, fingerprint retry, konflik dan renderer telah lulus. Smoke test manual pemulihan dan layout di lebar 320 px masih terbuka.

## Tahap 4 — Konten lokal

### Koleksi Kartu

- [x] Bundel sedikitnya satu paket Koleksi Kartu dengan minimal 10 puzzle. *(10 seed recipe/difficulty offline; generator membuat puzzle saat dipilih.)*
- [x] Buat ilustrasi dan teks orisinal; hadiahkan kartu saat seluruh set selesai. *(Hadiah ilustrasi vektor “Penjaga Pola”.)*
- [x] Simpan progres unlock secara lokal dan tampilkan progres pada layar koleksi. *(SQLite content progress; level selesai idempoten.)*

### Petualangan Kota

- [x] Tetapkan dan dokumentasikan daftar 50 kota terkenal yang akan menjadi story; pastikan cakupan geografis beragam dan nama/urutan dikurasi secara lokal. *(Draf sebaran lima kawasan tercantum di `src/features/cityAdventure/api/cityStories.ts`.)*
- [x] Sediakan offline 50 story × 50 level Classic (2.500 level recipe); seed lokal mengacak urutan kota dan puzzle sekali per instalasi, lalu assignment tersimpan stabil setelah restart. *(Tes 2.500 seed unik; grid puzzle dibuat deterministik saat level dibuka.)*
- [ ] Buat satu file WebP ilustrasi orisinal per kota yang menampilkan landmark ikonik; bundel offline dan tampilkan dengan overlay 50 keping tertutup. *(Folder/README prompt siap; 6 file WebP tersedia: `beijing.webp`, `jakarta.webp`, `kyoto.webp`, `seoul.webp`, `shanghai.webp`, `tokyo.webp`. 44 gambar lain menunggu hasil AI pengguna.)*
- [x] Buka satu keping gambar untuk setiap level yang selesai; level ke-50 yang selesai (total 50 level) menyelesaikan kota, membuka achievement kota, dan membuka kota berikutnya sesuai urutan acak yang tersimpan. *(Keping ilustrasi 10×5 digabungkan langsung dengan tombol level 1–50; pengguna bebas memilih keping mana saja untuk dikerjakan duluan dan keping yang selesai langsung membuka potongan gambar tersebut.)*
- [x] Simpan seed/manifest pengacakan, progres level, keping gambar, achievement, dan kota aktif di perangkat. *(SQLite content progress; assignment dibuat saat startup dan tervalidasi saat dipulihkan.)*
- [ ] Tinjau roster draf kota/landmark sebelum artwork kota dianggap final.
- [x] Buat seluruh ilustrasi, nama/teks story, dan achievement secara orisinal; jangan menyalin materi Sudoku.com.

### Turnamen Lokal

- [x] Tetapkan dan dokumentasikan rumus skor serta ambang medali sebelum implementasi turnamen. *(PRD §4 butir 25; pemain memilih satu tingkat untuk ketiga ronde.)*
- [x] Uji rumus skor/medali; jangan mengarang nilai diam-diam. *(Tes batas skor dan threshold medali ditambahkan.)*
- [x] Buat rangkaian tiga puzzle Classic dengan seed turnamen tersimpan agar dapat dipulihkan. *(Manifest run menyimpan seed per ronde; Lanjutkan membuka ronde berikutnya atau sesi aktif.)*
- [x] Hitung hasil lokal dari penyelesaian, waktu, dan petunjuk; simpan hasil dan medali. *(Hasil tersimpan offline; medali dihitung dari skor total.)*

### Paket konten

- [x] Periksa versi dan integritas paket sebelum menampilkan konten. *(Collection manifest shape, 50-city roster, tournament progress version/shape tervalidasi.)*
- [x] Tampilkan pesan dan pilihan pemulihan jika paket rusak. *(Error lokal ditampilkan sebagai banner pada layar konten.)*
- [x] Pastikan konten kurasi tidak membatasi generator on-demand untuk mode lain dan turnamen. *(Fitur konten memakai boundary generator Classic; tidak membatasi command generator.)*

## Tahap 5 — Rilis lintas platform

- [ ] Build dan smoke test Android. *(Di luar host development Linux ini; menunggu build dan smoke test manual oleh pengguna pada perangkat Android.)*
- [ ] Build dan smoke test Windows. *(Di luar host development Linux ini; menunggu build dan smoke test manual oleh pengguna pada Windows.)*
- [ ] Otomatiskan build paket Linux `.deb`, `.rpm`, dan Arch/pacman `.pkg.tar.zst` melalui GitHub Actions; AppImage tidak termasuk target rilis.
- [x] Build dan smoke test Linux. *(Build release `--no-bundle` lulus; binary ELF dijalankan pada X11/`DISPLAY=:0` X-Cinnamon, resize minimum 400×520 logical / 800×1040 physical, maximize, fullscreen, `_NET_WM_STATE_ABOVE`, dan SQLite lokal terverifikasi. Paket installer belum diuji melalui workflow rilis.)*
- [ ] Build dan smoke test macOS. *(Di luar host development Linux ini; menunggu build dan smoke test manual oleh pengguna pada macOS.)*
- [ ] Verifikasi instalasi, migrasi data, penyimpanan, input, mode offline, dan pemulihan pada tiap target. *(Linux diuji pada host yang tersedia; Android/Windows/macOS menunggu pengujian manual pengguna. Jangan tandai platform tersebut selesai sebelum hasilnya dicatat.)*
- [x] Verifikasi izin Tauri minimum; batasi kontrol jendela desktop ke platform desktop. *(`default.json` dibatasi ke `core:app/event/webview:default`; izin `core:window:allow-*` dipisah ke `desktop-window.json` dengan `"platforms": ["linux", "macOS", "windows"]`; `capabilities.json` terverifikasi.)*
- [x] Uji Selalu di atas pada window manager Linux yang tersedia dan tampilkan kegagalan dukungan secara jujur. *(`_NET_WM_STATE_ABOVE` terverifikasi pada X11/X-Cinnamon; penolakan WM dilaporkan jujur di `DesktopWindowControls.vue` dan diuji di `DesktopWindowControls.spec.ts`.)*
- [x] Catat versi OS minimum, toolchain, format installer, dan batasan fitur per platform. *(Tercatat pada tabel platform di [README.md](./README.md).)*
- [x] Dokumentasikan di README perintah development, test, build Android/Windows/Linux/macOS, lokasi data, serta prosedur reset. *(Didokumentasikan lengkap di [README.md](./README.md).)*

## Tahap 6 — Variasi Sudoku Tambahan (Backlog)

- [ ] **Sudoku X (Diagonal Sudoku):** tambahkan aturan 2 diagonal utama di domain/solver/generator Rust, sorotan diagonal pada `SudokuBoard.vue`, serta pintu mode & statistik lokal.
- [ ] **Hyper Sudoku (Windoku):** tambahkan aturan 4 sub-grid 3×3 tambahan di domain/solver/generator Rust, arsiran 4 region pada `SudokuBoard.vue`, serta pintu mode & statistik lokal.
- [ ] **Kandidat lanjutan (opsional):** evaluasi penambahan Thermo Sudoku, Kropki Sudoku, Sandwich Sudoku, Anti-Knight, Odd-Even, Little Killer, atau Jigsaw Sudoku setelah Sudoku X dan Hyper Sudoku selesai.

## Verifikasi lintas fitur sebelum menyatakan produk selesai

- [ ] **Mode dan generator:** Classic enam level dan Killer empat level; generasi on-demand, valid, solusi unik, rating sesuai solver, seed dapat direproduksi, dan tidak ada penurunan level diam-diam.
- [ ] **Daily dan timer:** tanggal/versi sama menghasilkan puzzle sama; arsip stabil; countdown berakhir dan tersimpan; perilaku timer sesuai platform.
- [ ] **Konten lokal:** Koleksi, Petualangan Kota (50 × 50 level), dan Turnamen tersedia offline; pengacakan lokal stabil; progres/keping/achievement tersimpan; materi orisinal; aturan medali terdokumentasi.
- [ ] **Interaksi:** angka awal terkunci; sorotan sel/angka benar; catatan, konflik, undo/redo, hints, dan validasi penyelesaian mengikuti PRD.
- [ ] **Persistensi:** restart memulihkan permainan, timer, statistik, konten, dan tema; kerusakan data/schema serta kegagalan simpan ditangani jelas.
- [ ] **Aksesibilitas/responsif:** Android lebar 320 px tanpa scroll horizontal pada alur inti; input sentuh dan keyboard/mouse; fokus terlihat; status tidak hanya dibedakan oleh warna.
- [ ] **Jendela:** desktop resize, maximize, fullscreen, pin, minimum 400×520, pemulihan geometri, dan fallback Linux diuji; Android tidak meminta overlay.
- [x] **Privasi/offline:** permainan dan aset inti tidak memerlukan jaringan; tidak ada data permainan yang dikirim keluar perangkat. *(Audit kode `src/` & `src-tauri/src/` mengonfirmasi nol panggilan jaringan runtime.)*
- [ ] **Orisinalitas:** tidak ada layout, teks, merek, warna, ikon, ilustrasi, cerita, atau aset yang disalin persis dari Sudoku.com.
- [x] **Arsitektur modular:** aturan domain berada di Rust core; UI reusable tidak menggandakan aturan; IPC bertipe konsisten; SQLite diakses melalui repository.
- [ ] Semua 27 kriteria penerimaan produk pada PRD §10 telah diverifikasi dengan test atau smoke test yang sesuai.
- [ ] Semua skenario minimum PRD §11 telah dijalankan dan hasilnya dicatat.

## Catatan keputusan dan hambatan

Catat keputusan yang belum ditetapkan PRD, hambatan teknis, dan dampak alternatif di sini. Jangan menghapus catatan yang belum terselesaikan tanpa bukti/keputusan baru.

- [x] Baseline desktop Linux (CachyOS x86_64, AMD Ryzen 5 PRO 4650U, release build; 20 seed per tingkat). p50/p95 sukses: Classic Easy 0,39/0,58 ms; Medium 13,96/145,24 ms; Hard 593,98/2.078,24 ms; Expert 17,77/157,87 ms; Master 1.877,78/4.792,28 ms (17/20 sukses); Extreme 33,64/123,18 ms. Killer Easy 181,32/297,17 ms; Medium 24,95/38,38 ms; Hard 3.711,09/8.244,49 ms (12/20 sukses); Expert 2.093,44/5.780,69 ms (18/20 sukses). Percentile dihitung hanya dari generasi sukses; jumlah gagal dicatat terpisah. Batas awal UI: Classic 1.000 percobaan; Killer 200 default, dapat dinaikkan hingga 1.000. Batas desktop ini bukan target Android.
- [ ] Benchmark Android, target p50/p95 lintas perangkat, dan batas produksi final: **terblokir sampai Android NDK dan perangkat tersedia**.
- [x] Rumus skor dan batas medali Turnamen: **ditetapkan sebelum implementasi Tahap 4** (lihat PRD §4 butir 25).
- [ ] Versi OS minimum, toolchain, format installer tiap platform: **format target ditetapkan; workflow perlu dijalankan pada tag release untuk verifikasi artefak dan installer**.
- [x] Keputusan produk `2026-12-03`: Petualangan Kota berisi 50 kota × 50 level; semua konten offline dibundel, urutan kota dan puzzle diacak sekali per instalasi lalu disimpan lokal, satu level membuka satu dari 50 keping ilustrasi landmark, dan penyelesaian kota memberi achievement serta membuka kota berikutnya.
- [x] Keputusan produk `2026-12-03`: Turnamen memilih satu kesulitan untuk tiga ronde; tiap kemenangan memberi 1.000 poin + bonus waktu maks. 500 (turun 1/30 detik) − 100 per petunjuk; ronde gagal 0; medali Bronze ≥1.800, Silver ≥3.000, Gold ≥4.200 dari maksimum 4.500.
- [x] Keputusan produk `2026-12-14` (pembaruan): Pada Petualangan Kota, grid 50 keping penutup ilustrasi dan grid 50 level digabungkan menjadi satu grid 10×5 interaktif; pengguna bebas memilih keping/level 1–50 mana saja untuk dikerjakan duluan pada kota aktif, dan setiap level yang selesai langsung membuka keping gambar pada posisi tersebut.
- [x] Keputusan produk `2026-12-15` (konsolidasi mode): Mode Koleksi Kartu yang berdiri sendiri dihapus dan fitur galeri kartu ilustrasinya dipindahkan ke Petualangan Kota (`Galeri Kartu` untuk kota yang mencapai 50/50 bintang); mode Tantangan Waktu dan Turnamen Lokal digabung menjadi **Turnamen Berwaktu** (3 ronde dengan pilihan batas waktu 5/10/15 menit per ronde) agar setiap mode di beranda memiliki identitas unik.
- [ ] Keputusan/risiko tambahan: `2026-12-03` — Tahap 1 (MVP Classic) dan Tahap 4 dimulai atas persetujuan pengguna sebelum seluruh smoke test manual/platform sebelumnya tertutup. Dampak: smoke test Linux untuk Classic, Killer, dan konten tetap menjadi cakupan development saat ini; uji Android/Windows/macOS dilakukan manual oleh pengguna pada platform masing-masing sebelum rilis.

## Serah-terima konteks antar sesi AI

Perbarui bagian ini di akhir sesi kerja. Jika banyak item berubah, tulis ringkasan singkat dan rujuk ke item checklist yang relevan.

- **Tahap aktif:** Tahap 4 — Konten lokal.
- **Fokus saat ini:** Koleksi Kartu, Petualangan Kota 50×50, dan Turnamen Lokal telah diimplementasikan secara offline dengan progres SQLite. Tinjauan akhir roster 50 kota/landmark serta smoke test manual GUI Linux masih terbuka. Development dilakukan di Linux; Android, Windows, dan macOS diserahkan untuk build/smoke test manual pengguna pada platform masing-masing.
- **Penyegaran UI beranda:** hierarki hero, CTA Classic, kartu mode, dan navigasi responsif telah diperbarui pada [HomeView.vue](./src/features/home/views/HomeView.vue) dan [AppShell.vue](./src/app/AppShell.vue). `npm run build` berhasil; smoke test visual pada viewport mobile dan desktop masih perlu dilakukan.
- **Mode fokus gameplay:** header navigasi global dan footer shell disembunyikan pada route permainan Classic/Killer; tombol kembali dipadatkan sebaris dengan metadata permainan supaya tidak jatuh ke baris sendiri; panel Permainan Baru disembunyikan saat Classic aktif, dan pintasan keyboard tersembunyi pada orientasi portrait. Verifikasi build dilakukan pada sesi ini; smoke test visual/route mobile-desktop masih perlu dilakukan.
- **Perapian layar game mobile:** metadata mode/timer/petunjuk di Classic dan Killer diringkas tanpa kotak besar; tombol kembali kecil menyatu dengan baris mode; jarak/panel sekitar papan dikurangi pada portrait supaya papan lebih dominan. Terinspirasi pola umum dari referensi UI game Sudoku mobile (papan dominan, status ringkas, kontrol dekat papan), bukan menyalin aset atau layout. Perlu smoke test viewport nyata.
- **Notifikasi pemulihan sesi:** banner persisten “Permainan Classic sebelumnya dipulihkan” diganti toast aksesibel yang dapat ditutup dan hilang otomatis dalam 3,2 detik. Error serta peringatan storage tetap persisten.
- **Aturan tiga kesalahan:** PRD diperbarui agar semua mode mengakhiri permainan pada kesalahan ketiga. Snapshot menyimpan penghitung kesalahan; UI Classic/Killer menampilkan kesalahan terpakai dan sisa kesempatan. Undo/redo/hapus tidak mengurangi kesalahan. Ketika gagal, snapshot ditandai selesai/abandoned dan hasil non-menang dicatat untuk mode statistik.
- **Kontrol jendela desktop:** kontrol Sematkan/Maksimalkan/Layar penuh dipindahkan dari header global ke bagian Pengaturan Desktop agar beranda tidak ramai; tidak ditampilkan di Android atau saat gameplay.
- **Ikon aplikasi:** ikon cincin lama diganti ikon grid Sudoku orisinal; sumber SVG dan output PNG/ICO/ICNS serta mipmap Android dihasilkan oleh `npx tauri icon src-tauri/icons/app-icon.svg --output src-tauri/icons`. README mencatat prosedur regenerasi.
- **Release notes per commit:** GitHub Actions checkout mengambil full history, `.github/scripts/generate-release-notes.sh` mengumpulkan commit non-merge sejak tag sebelumnya satu per satu dengan tautan commit, lalu menerbitkan/memperbarui catatan release. Skrip diuji lokal untuk `v0.0.5`; workflow Actions belum dijalankan ulang.
- **APK Android per ABI:** build memakai mode release (`--apk --split-per-abi`) dengan `[profile.release]` (`strip = true`, `lto = "thin"`, `panic = "abort"`, `codegen-units = 1`) agar ukuran APK ringkas, lalu di-`zipalign -P 16` dan ditandatangani dengan `apksigner` menggunakan secret `ANDROID_KEYSTORE_*` bila tersedia atau keystore sementara CI untuk sideload/pengujian; workflow memverifikasi `zipalign`, `apksigner verify`, dan `aapt2 dump badging` pada tiap hasil sebelum upload. `.github/scripts/name-android-apks.sh` menamai dan memvalidasi empat ABI (arm64-v8a, armeabi-v7a, x86_64, x86), termasuk alias output singkat Tauri `arm64`/`arm`.
- **Koreksi publish HTTP 422:** job publish sebelumnya mengumpulkan seluruh isi folder bundle, termasuk file staging `.desktop`; nama basename dapat bentrok dengan asset yang sudah ada. Sekarang hanya file installer `.deb/.rpm/.pkg.tar.zst/.msi/.exe/.dmg/.apk` yang diunggah dan basename duplikat dihentikan dengan pesan yang jelas. Perlu run ulang release untuk memverifikasi.
- **Ketahanan download Gradle Android:** log run release gagal karena Maven Central (`repo.maven.apache.org`) merespons HTTP 429 saat `:buildSrc` mengambil dependency Kotlin. Workflow kini memasang `actions/cache@v5` untuk `~/.gradle/caches` & `~/.gradle/wrapper`, membatasi worker Gradle (`org.gradle.workers.max=2`), menulis `~/.gradle/init.d/maven-mirror.gradle` untuk mengalihkan repository Maven Central ke mirror resmi Google (`https://maven-central.storage-download.googleapis.com/maven2`) termasuk pada `pluginManagement` `:buildSrc`, serta mempertahankan retry 3 kali. Teruji lokal terhadap Gradle 9.9.3 + `:buildSrc` (`kotlin-dsl`) + `FAIL_ON_PROJECT_REPOS`; build CI release berikutnya akan memverifikasi end-to-end.
- **Petualangan Kota:** ilustrasi, nama landmark/kota, dan progres keping digabung ke satu kartu dengan progress bar; level dibuat lebih mudah dipindai dan disentuh di viewport kecil tanpa mengubah unlock berurutan.
- **Poles topbar game:** tombol kembali dipindah ke ujung kiri sebelum label mode; indikator kesalahan dipadatkan menjadi “Sisa n/3” (kesempatan yang masih ada) pada Classic dan Killer.
- **Toolbar gameplay:** semua aksi Urungkan, Ulangi, Hapus, Catatan, Petunjuk, dan Menyerah memakai ikon dalam satu baris; tooltip/native title dan accessible label menjelaskan fungsi, indikator titik menandai Catatan aktif.
- **Susunan kontrol mobile:** keypad angka dipindahkan tepat setelah papan; toolbar ikon dipasang fixed di tepi bawah dengan safe-area inset, lebar maksimum sama dengan papan, dan margin kiri/kanan simetris. Kolom papan dipaksa memenuhi kontainer agar papan/keypad tetap terpusat; konten diberi padding bawah agar toolbar tidak menutup kontrol.
- **Perbaikan layout Killer portrait:** panel “Puzzle Killer Baru” tidak lagi mengambil lebar saat sesi aktif; kolom papan dipaksa penuh dan lebar papan/keypad dibatasi sama. Label toolbar tetap tersedia untuk aksesibilitas dan tes, tetapi hanya ikon yang terlihat.
- **Verifikasi perubahan UI & kesalahan:** `cargo fmt --manifest-path src-tauri/Cargo.toml`; `cargo check --manifest-path src-tauri/Cargo.toml`; `cargo test --manifest-path src-tauri/Cargo.toml` (63 lulus); `npm run build`; `npm run test:unit -- --run` (23 file, 65 tes lulus); `git diff --check` lulus.
- **Permintaan fitur berikutnya yang dicatat:** leaderboard lokal (termasuk waktu tercepat per mode) dan mode Endless dengan poin per penempatan benar, puzzle berantai, serta high score saat menyerah/kehabisan kesempatan. Belum diimplementasikan; perlu aturan leaderboard/scope semua mode dipastikan sebelum mengubah model data.
- **Otomasi release:** Ditambahkan `npm run release <versi>` melalui `scripts/release.mjs`; perintah mensyaratkan branch `main` bersih, menyelaraskan versi npm/Tauri/Cargo, lalu commit, push `main`, dan push tag `v*`. Tag memicu `.github/workflows/release.yml`, yang menargetkan Linux `.deb`/`.rpm`/pacman `.pkg.tar.zst` (tanpa AppImage), Windows `.msi`/`.exe` NSIS, macOS `.dmg`, dan Android APK ke satu GitHub Release. Workflow maupun command release belum dijalankan; validasi artefak dan kompatibilitas paket masih terbuka.
- **Perbaikan CI Android:** log release gagal karena `android-actions/setup-android@v3` mencoba memasang package SDK `tools` yang sudah dihapus dari repository Android. Workflow dinaikkan ke `@v4`, yang menghentikan pemasangan package usang; job tetap memasang platform/build-tools/NDK secara eksplisit. Perlu jalankan ulang release untuk memverifikasi.
- **Nama artefak APK (catatan lama, digantikan):** sebelumnya satu APK universal; sekarang rilis menyediakan empat APK per ABI sebagaimana dicatat pada bagian APK Android per ABI.
- **Koreksi workflow dari anotasi run release:** `tauri-action` tidak menerima input `uploadWorkflowArtifacts`; installer desktop sekarang diunggah eksplisit dari `src-tauri/target/release/bundle/**/*` lewat `upload-artifact`. Action checkout/setup-node/artifact/download diperbarui ke major Node 24; setup-java diperbarui ke v6. Perlu jalankan workflow lagi untuk memastikan aset semua OS terlampir.
- **Perbaikan build pacman CI:** `makepkg --syncdeps` memanggil `sudo pacman` untuk memasang dependency dan gagal karena runner Docker tidak interaktif. Package sekarang dibuild dengan `makepkg --nodeps` di direktori container, dependency runtime tetap dideklarasikan dalam PKGBUILD agar dipenuhi pacman saat instalasi; file temporary tidak lagi diubah kepemilikannya oleh container. Perlu jalankan ulang workflow untuk memverifikasi.
- **Perbaikan pacman CI lanjutan:** log `v0.0.3` gagal karena `PKGBUILD` membaca payload dari `$srcdir/pkgroot`, sementara skrip menaruh payload di `$startdir/pkgroot`. Path instalasi PKGBUILD diselaraskan ke `$startdir/pkgroot`. Tag `v0.0.3` tetap menunjuk ke workflow lama; perubahan ini perlu dikomit lalu dirilis dengan versi/tag baru agar masuk ke runner.
- **Terakhir selesai dan bukti verifikasi:**
  - Domain Rust (`src-tauri/src/domain/classic_game.rs` & `classic_rating.rs`): evaluasi konflik baris/kolom/kotak, validasi penyelesaian penuh, pemilihan petunjuk satu sel, dan deduplikasi hingga 1.000 fingerprint terbaru per mode/kesulitan.
  - Storage SQLite (`002_classic_mvp.sql` & `src-tauri/src/storage/mod.rs`): migrasi v1→v2, snapshot v2 dengan riwayat `undoStack`/`redoStack` tervalidasi, tabel `recent_fingerprints`, `preferences` tema, dan `game_stats` Classic.
  - Frontend & Shared UI: design tokens + tema Terang/Gelap/Ikuti Sistem (`src/shared/theme/themePreference.ts`), `SudokuBoard`/`SudokuCell`/`NumberPad` dengan catatan kandidat dan penanda non-warna, `GameTimer` + `usePlayTimer` (desktop lanjut saat blur/unfocus, Android jeda saat latar), `ActionToolbar`, `DifficultyPicker`, `ConfirmDialog` (`<dialog>` native), `StatusBanner`, `ThemeSelector`, `HomeView`, `ClassicGameView`, dan `SettingsView`.
- **Verifikasi sesi Tahap 3:**
  - `cargo fmt --manifest-path src-tauri/Cargo.toml`: lulus.
  - `cargo test --manifest-path src-tauri/Cargo.toml`: 61 lulus, 0 gagal; termasuk empat rating Killer, keunikan solver, retry deduplikasi dan validasi/round-trip snapshot Killer.
  - `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`: lulus.
  - `npm run build`: lulus (`vue-tsc --build` + Vite).
  - `npm run lint`: lulus.
  - `npm run test:unit -- --run`: 13 file, 38 tes lulus; termasuk deteksi konflik Killer dan renderer cage.
  - `git diff --check`: lulus. Smoke test GUI/Android belum dijalankan.
- **Pekerjaan sesi ini:** memperbaiki referensi stats lama dan menambahkan nilai metadata snapshot baru di Classic/lab/spec; pembaruan status dan handoff ini.
- **Pekerjaan Tahap 2 sesi ini:** menyelesaikan kalender Daily, status dan streak, penyimpanan serta pemulihan snapshot, alur timed 5/10/15 menit, countdown timeout/read-only, statistik lintas mode, dan navigasi. Tes countdown ditambahkan. Toolchain stable dipasang dan verifikasi Rust/frontend lengkap lulus; seluruh butir Tahap 2 dicentang. Catatan kompatibilitas: saat `generatorVersion` berubah, versi lama harus tetap dipertahankan untuk regenerasi tanggal lama yang belum pernah dibuka.
- **Pekerjaan UX hasil Classic sesi ini:** hasil menang kini membuka dialog modal “Selamat” dengan ilustrasi piala SVG orisinal dan aksi puzzle baru; permainan memiliki tombol Menyerah dengan dialog konfirmasi berikon bendera, dan hasil menyerah tersimpan sebagai selesai tanpa dicatat sebagai menang atau timeout. Restart mempertahankan mode Daily/Timed dengan kembali ke alur mode tersebut. Tes spesifik menang, aksi puzzle baru, membatalkan/konfirmasi menyerah, penyimpanan selesai, dan tanpa statistik menang/timeout ditambahkan.
- **Pekerjaan Tahap 3 sesi ini:** menambahkan playable Killer di `/killer`, 4 tingkat kesulitan, UI kandang putus-putus/target, konflik Sudoku dan kandang, penyimpanan snapshot dengan cage metadata dan validasi solver Killer unik, statistik Killer, serta deduplikasi fingerprint per mode/kesulitan dengan retry seed terbatas. DTO snapshot typed diperbarui dan kompatibel baca dengan snapshot lama melalui serde default.
- **Perbaikan visual Killer sesi ini:** batas kandang kini digambar sebagai garis putus-putus overlay yang inset dari tepi sel, sehingga tidak bertumpuk dengan garis kotak 3×3 yang tebal. Tes SudokuBoard menegaskan edge kandang dan edge kotak tetap terpisah.
- **Penyempurnaan sambungan garis:** setelah umpan balik visual, mengganti garis per-sel menjadi satu SVG overlay papan dengan segmen batas kandang collinear yang digabung. Segmen pada garis kotak 3×3 tidak digambar ganda; garis kandang berakhir tepat di garis kotak, tanpa celah antar-sel atau garis yang menebal. Tes memeriksa penggabungan segmen dan pemisahan dari garis kotak.
- **Keputusan Tahap 4 sesi ini:** PRD/checklist diperbarui dari cerita 3 bab menjadi Petualangan Kota 50 × 50 level. Seed/urutan per instalasi, progres keping/achievement, kesulitan berurutan, dan rumus Turnamen telah diputuskan. Roster kota dan artwork disediakan sebagai draf untuk tinjauan akhir pengguna.
- **Pekerjaan Tahap 4 sesi ini:** migrasi SQLite v4 dan IPC progres konten; Koleksi Kartu “Geometri Kecil” dengan 10 seed recipe yang diuji unik/rating, reward SVG dan progres lokal; Petualangan Kota dengan draf roster 50 kota, seed/order lokal, generator Classic deterministik per level, unlock berurutan, 50-piece reveal, achievement, dan folder SVG siap diisi pengguna; Turnamen tiga ronde dengan pilihan difficulty, seed per ronde, rumus skor/medali yang disetujui, serta pemulihan run lokal. Puzzle kota direproduksi offline dari seed saat level dibuka dan disimpan sebagai snapshot sesi.
- **Verifikasi Tahap 4:** `cargo fmt --manifest-path src-tauri/Cargo.toml --check` lulus; `cargo test --manifest-path src-tauri/Cargo.toml` 63 lulus; `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` lulus; `npm run build`, `npm run lint`, `npm run test:unit -- --run` lulus (19 file, 59 tes); `git diff --check` lulus.
- **Verifikasi sesi audit & perbaikan celah bug (`2026-12-07`):**
  - **Perbaikan kontrak IPC & penyimpanan:** menyamakan `SNAPSHOT_SCHEMA_VERSION` menjadi `3` pada [gameStorage.ts](./src/features/classic/api/gameStorage.ts), [useClassicGame.ts](./src/features/classic/composables/useClassicGame.ts), [GeneratorLabView.vue](./src/features/classic/views/GeneratorLabView.vue), dan [TimedChallengeView.vue](./src/features/timed/views/TimedChallengeView.vue) agar `save_active_game` tidak ditolak SQLite; mengganti pemanggilan `record_classic_completion` yang tidak ada di Rust menjadi `record_game_result` untuk mode `classic`.
  - **Perbaikan alur hasil, konten, Killer, Beranda, dan Statistik:** memperbaiki `GameResultDialog` agar dapat ditutup dengan tombol Tutup / `Esc` (`@dismiss` + `resultDismissed`), mencegah `ClassicGameView` me-reuse seed lama saat memulai puzzle Classic baru, memastikan ronde Turnamen yang menyerah tetap tercatat bernilai `0` poin dan kegagalan pencatatan `Timed` dilaporkan ke `storageWarning`, melengkapi `KillerGameView` (`wrongIndices`, `storageWarning`, pemulihan data rusak tanpa menimpa snapshot, pembatalan generasi, petunjuk dengan konfirmasi, serta guard `restore`), menambahkan layar [StatsView.vue](./src/features/stats/views/StatsView.vue) (`/stats`) untuk statistik lintas mode & ringkasan konten, memperbarui `HomeView` dari label "Mode Mendatang" menjadi "Mode Permainan", memperbaiki placeholder WebP di `CityIllustration.vue`, serta responsivitas `CityAdventureView` / `TimedChallengeView` pada viewport sempit.
- **Pekerjaan Tahap 5 sesi ini (`2026-12-07`):**
  - Memisahkan izin Tauri minimum di [default.json](./src-tauri/capabilities/default.json) (`core:app/event/webview:default`) dan membatasi izin `core:window:allow-*` hanya untuk `["linux", "macOS", "windows"]` di [desktop-window.json](./src-tauri/capabilities/desktop-window.json); memverifikasi hasil generasi `src-tauri/gen/schemas/capabilities.json`.
  - Melengkapi [README.md](./README.md) dengan status terbaru, tabel versi OS minimum/toolchain/format installer/batasan platform, perintah dev/test/sync/benchmark/build seluruh platform, lokasi data SQLite/`localStorage`, serta prosedur reset.
  - Menjalankan verifikasi jendela Linux X11/X-Cinnamon pada `/home/lenovo/www/mySudoku/src-tauri/target/release/my-sudoku`: batas minimum `800×1040` physical (`400×520` logical pada skala 2×), maximize, fullscreen, dan `_NET_WM_STATE_ABOVE` terverifikasi aktif.
  - Audit offline mengonfirmasi nol panggilan jaringan pada `src/` dan `src-tauri/src/`.
- **Verifikasi setelah edit akhir:** `cargo fmt --manifest-path src-tauri/Cargo.toml --check` lulus; `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` lulus; `cargo test --manifest-path src-tauri/Cargo.toml` 63 lulus, 0 gagal; `npm run lint` (`oxlint` 89 file + `eslint`) lulus; `npm run build` (`vue-tsc --build` + `vite build`) lulus; `npm run test:unit -- --run` 23 file, 65 tes lulus (termasuk tes kontrak `gameStorage.spec.ts`, `KillerGameView.spec.ts`, dan `StatsView.spec.ts`); `npm run tauri:build -- --no-bundle` lulus (`/home/lenovo/www/mySudoku/src-tauri/target/release/my-sudoku`); smoke test launch binary di X11 (`DISPLAY=:0`) hidup, membuka jendela `mySudoku`, dan mendeteksi SQLite lokal (`~/.local/share/com.mysudoku.desktop/my_sudoku.sqlite`); `git diff --check` lulus. Smoke test klik interaktif GUI desktop, layout 320 px di browser (`chrome_devtools` terblokir `DevToolsActivePort` tidak ada), & Android masih terbuka.
- **Tinjauan yang tersisa:** roster/landmark dalam `src/features/cityAdventure/api/cityStories.ts` masih draf untuk persetujuan akhir; 6 WebP kota sudah tersedia dan 44 WebP kota lain menunggu AI pengguna. Smoke test GUI Linux untuk restart/pemulihan, reveal gambar, dan lebar 320 px belum dilakukan. Build dan smoke test Android/Windows/macOS dilakukan manual oleh pengguna; statusnya tetap belum terverifikasi sampai hasil dicatat.
- **Perbaikan visibilitas overlay:** path SVG ternyata tidak terlihat karena `vector-effect: non-scaling-stroke` dipasangkan dengan lebar `0.025px`; diganti menjadi stroke 1.5px dan dash 5px/4px agar skalanya tetap jelas pada papan.
- **Penyetelan jarak dari tepi sel:** garis utama SVG diberi offset sekitar 7% ukuran sel; hanya dibuat connector pendek ketika run mencapai garis kotak 3×3. Run dipecah pada garis kotak agar garis kandang tidak mengikuti tepi sel sepanjang jalur.
- **Tekukan ujung kandang:** endpoint segmen yang tidak bertemu garis kotak kini diberi cap berbentuk L pendek 90°; endpoint di garis kotak tetap memakai connector ke tepi. Unit test memeriksa geometri path L.
- **Butir Tahap 3:** sembilan implementasi/verifikasi otomatis dicentang; item terakhir tetap terbuka karena mencakup smoke test manual pemulihan dan responsivitas 320 px. Bukti tes otomatis tercantum pada verifikasi sesi ini.
- **Verifikasi sesi UX:** `npm run build`, `npm run lint`, dan `npm run test:unit -- --run` lulus; 12 file dan 35 tes. `git diff --check` lulus. Smoke test visual/manual belum dilakukan.
- **Verifikasi perbaikan visual Killer:** `npm run build`, `npm run lint`, `npm run test:unit -- --run` lulus; 13 file dan 38 tes. `git diff --check` lulus; belum dilakukan smoke test visual langsung pada aplikasi.
- **File UX yang berubah:** `src/features/classic/views/ClassicGameView.vue`, `src/features/classic/views/ClassicGameView.spec.ts`, `src/shared/ui/ConfirmDialog.vue`, `src/shared/ui/GameResultDialog.vue`.
- **File Tahap 3 yang berubah:** `src/features/killer/views/KillerGameView.vue`, `src/features/killer/domain/killerConflicts.ts`, `src/features/killer/domain/killerConflicts.spec.ts`, `src/shared/ui/SudokuBoard.vue`, `src/shared/ui/SudokuCell.vue`, `src/shared/ui/SudokuBoard.spec.ts`, `src-tauri/src/storage/mod.rs`, `src-tauri/src/commands/killer.rs`, serta route/shell/home dan binding `ActiveGameSnapshot`/`KillerCageSnapshot`.
- **Perintah test/build terakhir dan hasil sesi Tahap 1 sebelumnya:**
  - `cargo fmt --manifest-path src-tauri/Cargo.toml --check`: lulus.
  - `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`: lulus (0 warning/error).
  - `cargo test --manifest-path src-tauri/Cargo.toml`: 53 lulus, 0 gagal.
  - `npm run test:unit -- --run`: 11 file tes, 33 tes lulus.
  - `npm run lint`: `oxlint` (0 warning/error) & `eslint` lulus.
  - `npm run build` (`vue-tsc --build` + `vite build`): lulus.
  - `npm run tauri:build -- --no-bundle`: lulus, menghasilkan `/home/lenovo/www/mySudoku/src-tauri/target/release/my-sudoku`.
- **Langkah berikutnya:** Jalankan workflow pada tag release uji untuk memeriksa artefak Linux `.deb`/`.rpm`/pacman, Windows, macOS, dan Android. Tinjau/finalisasi roster 50 kota/landmark dan jalankan smoke test GUI Linux untuk Koleksi Kartu, Petualangan Kota, serta Turnamen (restart/progres, reveal, lebar 320 px). Pengguna tetap perlu smoke test manual tiap OS; build otomatis bukan bukti smoke test di perangkat/OS.
- **Hambatan/keputusan yang menunggu:** Android NDK/target Rust/perangkat tidak tersedia pada host Linux (`ANDROID_NDK_HOME` kosong, `adb devices` kosong); karena itu build, benchmark, dan smoke test Android diserahkan ke uji manual pengguna. Windows dan macOS juga belum diverifikasi pada host masing-masing.
- **Pengecilan ukuran APK & signing release (`2026-12-10`):** APK `--debug` pada `v0.0.12` mencapai 120–135 MB karena profil dev tidak teroptimasi/ter-strip. Pipeline dikembalikan ke mode release (`--apk --split-per-abi`) dengan `[profile.release]` di `src-tauri/Cargo.toml` (`panic = "abort"`, `codegen-units = 1`, `lto = "thin"`, `strip = true`) serta langkah `zipalign -P 16` + `apksigner sign` (mendukung secret `ANDROID_KEYSTORE_*` atau keystore sementara CI) dan verifikasi `apksigner` + `aapt2`.
- **File yang berubah pada sesi terakhir:** `.github/workflows/release.yml`, `src-tauri/Cargo.toml`, `README.md`, `IMPLEMENTATION_CHECKLIST.md`.

**Instruksi untuk AI berikutnya:** Baca [PRD.md](./PRD.md) dan checklist ini, periksa repository serta perubahan yang sudah ada, lanjutkan dari item belum selesai yang paling awal pada tahap aktif, jalankan verifikasi yang sesuai, lalu perbarui checklist dan serah-terima konteks. Jangan mengubah persyaratan PRD secara diam-diam.

### Serah-terima sesi UI header (2026-12-11)
- **Fokus:** penyederhanaan header aplikasi sesuai arahan pengguna.
- **Hasil:** navigasi global mode dihapus karena seluruh mode sudah tersedia di Beranda; label status “Lokal” dihapus; tautan Pengaturan dipindah ke kanan sejajar dengan identitas/judul aplikasi. Navigasi dalam halaman Beranda tidak diubah.
- **Verifikasi:** belum dijalankan pada saat catatan dibuat.
- **Langkah berikutnya:** jalankan build frontend dan lakukan smoke test visual desktop/mobile.
- **Hambatan:** tidak ada.
- **File berubah:** `src/app/AppShell.vue`, `IMPLEMENTATION_CHECKLIST.md`.

### Serah-terima optimasi generator Classic (2026-12-11)
- **Fokus:** mengurangi waktu tunggu pembentukan puzzle, khususnya level Master/tinggi.
- **Hasil:** kandidat sel solver kini dihitung dari row/column/box occupancy masks yang dibangun sekali per node pencarian, bukan menelusuri peer iterator untuk setiap sel kosong. Profil dev mengoptimalkan crate `my-sudoku` pada [Cargo.toml](./src-tauri/Cargo.toml), karena generator tetap berjalan di Rust dalam `tauri dev`.
- **Verifikasi:** `cargo test --manifest-path src-tauri/Cargo.toml domain::classic_rating` tidak dapat dijalankan: rustup melaporkan tidak ada toolchain default. `git diff --check` perlu diverifikasi ulang setelah toolchain tersedia.
- **Langkah berikutnya:** jalankan test domain Sudoku/rating, lalu ukur waktu generasi tiap level pada build dev dan release sebelum memastikan dampaknya.
- **Hambatan:** Rust toolchain default tidak dikonfigurasi pada lingkungan ini; belum ada pengukuran benchmark sebelum/sesudah.
- **File berubah:** `src-tauri/src/domain/sudoku.rs`, `src-tauri/Cargo.toml`, `IMPLEMENTATION_CHECKLIST.md`.

### Serah-terima optimasi rating & CLI pemain (2026-12-11)
- **Fokus:** kurangi kerja berulang generator yang aman, serta sediakan cara terminal untuk mensimulasikan permainan.
- **Hasil:** generator kini memakai rating jalur “sudah unik” setelah puzzle dibuktikan unik saat pembuatan/penghapusan clue. Jika teknik logika mentok, rating langsung menetapkan kategori Bounded Search tanpa mengulang pencarian solusi yang sama; rating puzzle umum tetap memakai solver penuh. Ditambahkan `examples/sudoku_cli.rs` untuk generate dan memainkan Classic dari terminal (`set`, `erase`, `hint`, `check`, `undo`, `redo`, `show`, `quit`), dokumentasi di README, dan benchmark yang sudah ada tetap tersedia untuk pengukuran performa.
- **Verifikasi:** `git diff --check` lulus. Tes/format/build Rust belum berjalan karena `rustup show active-toolchain` melaporkan tidak ada toolchain aktif.
- **Langkah berikutnya:** pasang/pilih toolchain Rust lalu jalankan `cargo fmt --manifest-path src-tauri/Cargo.toml --check`, `cargo test --manifest-path src-tauri/Cargo.toml`, uji CLI, dan benchmark Classic per level sebelum menyatakan peningkatan waktu.
- **Hambatan:** toolchain Rust tidak tersedia saat ini; perubahan Rust belum tervalidasi kompilasi dan dampak benchmark belum diukur.
- **File berubah:** `src-tauri/src/domain/classic_rating.rs`, `src-tauri/examples/sudoku_cli.rs`, `README.md`, `IMPLEMENTATION_CHECKLIST.md`.

- **Simulasi & audit fitur (`2026-12-11`):** `npm run build` lulus; `npm run lint` lulus; `npm run test:unit -- --run` lulus (23 file, 65 tes); `git diff --check` lulus. Simulasi Rust/CLI belum dapat dijalankan: host tidak mempunyai toolchain terpasang (`rustup toolchain list` kosong), dan pengunduhan toolchain gagal karena DNS jaringan tidak tersedia. Tidak ditemukan kegagalan pada suite frontend. Tes Rust, CLI, dan benchmark generator menjadi tindak lanjut wajib sebelum perubahan Rust dianggap terverifikasi.

### Serah-terima perbaikan UI portrait & kuota keypad (2026-12-14)
- **Fokus:** menyamakan margin kiri-kanan papan di tampilan mobile/portrait, merapatkan jarak keypad angka ke papan, menonaktifkan tombol angka di keypad ketika kuotanya sudah 9 di papan sambil tetap mengizinkan penghapusan sel, serta memulihkan alur pemilihan level Killer Sudoku sebelum membuat papan baru.
- **Hasil:**
  - `.play-layout` pada `ClassicGameView.vue` dan `.killer-layout` pada `KillerGameView.vue` dalam mode `@media (orientation: portrait)` diubah ke `flex-direction: column` serta `.side-panel.is-hidden-portrait` disembunyikan agar tidak memicu `gap` kanan `1.25rem` pada papan; urutan `@media (orientation: portrait)` dipindahkan setelah breakpoint lebar kecil agar padding horizontal `.board-column` tetap `0`.
  - `.board-column` portrait diubah dari `justify-content: space-evenly` + `min-height` paksa menjadi `justify-content: flex-start` dengan `gap: 0.65rem` sehingga `NumberPad` menempel dekat di posisi tetap di bawah papan.
  - `NumberPad.vue` menonaktifkan tombol angka saat `(counts[digit] ?? 0) >= 9` (`is-exhausted`, border putus-putus, label aksesibel `kuota penuh`); penghapusan sel (`Hapus` / `Backspace` / `Delete`) tetap aktif dan otomatis mengaktifkan kembali tombol angka saat hitungan turun di bawah 9.
  - `KillerGameView.vue` tidak lagi otomatis memanggil `createGame()` atau langsung membuka papan saat memasuki `/killer`: jika ada sesi Killer aktif yang belum selesai, ditampilkan kartu **Lanjutkan permainan** bersama pemilih level (`Mudah`, `Sedang`, `Sulit`, `Ahli`) dan konfirmasi ganti progres; jika belum ada sesi aktif, hanya pilihan level yang ditampilkan. Pada portrait `.killer-layout` diberi `align-items: stretch` agar kartu **Permainan aktif** dan **Puzzle Killer Baru** selebar penuh yang sama.
  - `SudokuBoard.vue` & `SudokuCell.vue`: target jumlah kandang selalu ditempatkan di sel kiri-atas terkecil (`Math.min(...cage.cells)`) dan digeser ke dalam batas garis putus-putus (`top: max(4px, 11%); left: max(5px, 12%)`) agar angka target tidak terpotong garis kandang.
  - `src-tauri/src/domain/killer.rs` (generator v4): `generate_cages` kini membentuk kandang 2–4 sel dengan penggabungan orphan 1-sel dan pengurutan sel kanonis, `generate_killer_at_difficulty_inner` menjaga minimal clue awal yang nyaman pada tingkat Sedang tanpa menurunkan rating logika (`Sedang`), serta `count_killer_solutions` memakai stack mask + pengecekan tepat `remaining_sum_is_possible` untuk 1–2 sel sisa dan fast-path `Grid::empty()`.
  - **Pra-pemuatan cache lokal (zero-wait start lintas mode):** ditambahkan migrasi SQLite v5 (`005_puzzle_cache.sql` -> tabel `pregenerated_puzzles`) dan `PuzzleWarmCoordinator` (`src-tauri/src/commands/warmer.rs`) yang memanaskan puzzle di latar belakang saat aplikasi dibuka serta mengisi ulang otomatis setelah puzzle dikonsumsi (dengan pembatalan instan bila ada permintaan interaktif pengguna). Mencakup Classic (`start_classic_game` + Tantangan Waktu), Killer (`start_killer_game`), Daily hari ini (`open_daily_challenge` tanpa menandai "Sedang berlangsung" sebelum dibuka), serta pre-warm level berikutnya pada `CardCollectionView.vue`, `CityAdventureView.vue`, dan `TournamentView.vue` (`generate_classic_rated_puzzle`).
  - **Petualangan Kota terpadu & pilih bebas (`CityIllustration.vue`, `CityAdventureView.vue`, `cityCampaign.ts`):** 50 keping penutup ilustrasi dan 50 tombol level digabung menjadi satu grid interaktif 10×5 langsung di atas ilustrasi kota; pengguna bebas memilih keping/level 1–50 mana saja pada kota aktif dan menyelesaikan keping ke-`N` langsung membuka keping gambar ke-`N`.
  - **Beranda ringkas & setup Classic (`HomeView.vue`, `ClassicGameView.vue`):** blok pemilih 6 tingkat kesulitan Classic di Beranda diganti tombol **Mulai bermain Classic** menuju `/classic?setup=1`, sedangkan pemilihan level (beserta kartu **Lanjutkan permainan** bila sesi aktif ada) dan penyembunyian papan kosong dilakukan di `ClassicGameView.vue`.
- **Verifikasi:** `rustfmt --edition 2024 --check` pada file Rust yang diubah, `cargo test --manifest-path src-tauri/Cargo.toml --lib` (67 lulus), `npm run lint`, `npm run build`, `npm run test:unit -- --run` (24 file, 70 tes lulus termasuk pembaruan `cityCampaign.spec.ts` & `CityAdventureView.spec.ts`), dan `git diff --check`. Benchmark release Killer (10 sampel × 4 tingkat): seluruh tingkat 10/10 sukses (`p50`: Easy 620 ms, Medium 643 ms, Hard 628 ms, Expert 524 ms). *Catatan:* target example `examples/sudoku_cli.rs` dari sesi sebelumnya memiliki compile error bawaan pada `cargo test` penuh (`--all-targets`).
- **Langkah berikutnya:** uji visual pada jendela mobile/portrait (320 px ke atas) dan lanjutkan verifikasi toolchain Rust yang masih terbuka dari sesi sebelumnya.
- **Hambatan:** belum ada smoke test visual interaktif pada runtime Tauri/Android pada sesi ini.
- **File berubah:** `src/shared/ui/NumberPad.vue`, `src/shared/ui/NumberPad.spec.ts`, `src/features/classic/views/ClassicGameView.vue`, `src/features/classic/views/ClassicGameView.spec.ts`, `src/features/killer/views/KillerGameView.vue`, `src/features/killer/views/KillerGameView.spec.ts`, `IMPLEMENTATION_CHECKLIST.md`.

### Rencana Tahap Berikutnya — Variasi Sudoku Baru (2026-12-15)
- **Prioritas awal (siap dikerjakan berikutnya):**
  1. **Sudoku X (Diagonal Sudoku):** Aturan Classic + kedua diagonal utama (kiri-atas ke kanan-bawah & kanan-atas ke kiri-bawah) wajib berisi angka 1–9 tanpa berulang; tambahkan sorotan/penanda diagonal di `SudokuBoard.vue` dan constraint diagonal pada solver/generator Rust.
  2. **Hyper Sudoku (Windoku):** Aturan Classic + 4 kotak tambahan 3×3 di bagian dalam grid (arsiran berbeda) yang masing-masing wajib berisi angka 1–9 tanpa berulang; tambahkan region visual di `SudokuBoard.vue` dan constraint 4 sub-grid pada solver/generator Rust.
- **Kandidat lanjutan (opsional setelah Sudoku X & Hyper Sudoku):** Thermo Sudoku, Kropki Sudoku, Sandwich Sudoku, Anti-Knight, Odd-Even, Little Killer, dan Jigsaw Sudoku.

### Serah-terima implementasi variasi Sudoku (2026-12-18)
- **Fokus:** memulai Sudoku X lalu Hyper Sudoku; keputusan produk dikonfirmasi: masing-masing memiliki enam tingkat kesulitan Classic dan statistik terpisah.
- **Hasil:** domain Rust menyediakan validasi aturan tambahan, solver solusi unik berbatas, generator seeded, dan generator yang mencari rating enam level memakai rating logika Classic saat ini. Tauri IPC menyediakan pembuatan puzzle serta pemeriksaan konflik; SQLite menerima snapshot dan statistik mode terpisah serta memvalidasi solusi/keunikan dengan aturan variannya. UI memakai ulang permainan Classic, menyediakan tombol mode, highlight/arsiran unit tambahan, petunjuk aturan, penyimpanan/pemulihan, dan halaman statistik terpisah.
- **Verifikasi:** `npm run build` lulus; `npm run lint` lulus; `npm run test:unit -- --run src/shared/ui/SudokuBoard.spec.ts src/features/home/views/HomeView.spec.ts src/features/classic/views/ClassicGameView.spec.ts src/features/stats/views/StatsView.spec.ts` lulus (4 file, 21 tes); `git diff --check` lulus. Test/format/build Rust belum dapat dijalankan: toolchain tidak terpasang dan pengunduhan Rust stable gagal karena DNS.
- **Langkah berikutnya:** jalankan `cargo fmt --manifest-path src-tauri/Cargo.toml --check` dan `cargo test --manifest-path src-tauri/Cargo.toml` setelah Rust stable tersedia; verifikasi generator berating keenam tingkat pada dua variasi, pastikan teknik rating juga memperhitungkan deduksi diagonal/region (saat ini memakai rating logika Classic), lalu smoke test interaktif Tauri desktop/Android sebelum mencentang item utama. Perlu cek khusus bahwa target rating varian tidak sering habis percobaan.
- **Hambatan:** perubahan backend Rust belum dikompilasi/dijalankan di host ini. Karena itu integrasi belum boleh dianggap terverifikasi penuh meskipun build/test frontend lulus; checklist utama Sudoku X/Hyper tetap belum dicentang.
- **File berubah:** `src-tauri/src/domain/sudoku.rs`, `src-tauri/src/domain/classic_rating.rs`, `src-tauri/src/domain/classic_game.rs`, `src-tauri/src/commands/classic.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/storage/mod.rs`, `src/features/classic/api/classicGenerator.ts`, `src/features/classic/composables/useClassicGame.ts`, `src/features/classic/views/ClassicGameView.vue`, `src/features/home/views/HomeView.vue`, `src/features/stats/views/StatsView.vue`, `src/shared/ui/SudokuBoard.vue`, `src/shared/ui/SudokuBoard.spec.ts`, `src/shared/ui/SudokuCell.vue`, `src/router/index.ts`, `IMPLEMENTATION_CHECKLIST.md`.

### Serah-terima audit & perbaikan Sudoku X & Hyper Sudoku (2026-12-21)
- **Fokus:** memeriksa implementasi Sudoku X dan Hyper Sudoku pada backend Rust maupun UI Vue, lalu memperbaiki bug fungsional, performa, rating, dan aksesibilitas yang ditemukan.
- **Temuan & perbaikan backend:**
  - `src-tauri/src/domain/sudoku.rs`: menyatukan definisi `extra_units` & `hyper_region_index`, menambahkan `Grid::is_complete_solution_variant`, mengganti pencarian kandidat varian dari alokasi `Vec` per sel ke bitmask okupansi per node, menambahkan early-return saat `candidates == 0`, memperbaiki clippy lint, dan memperbaiki tes Hyper dari `(13, 23)` (berbagi kotak Classic 1) menjadi `(10, 30)` (murni region Hyper 0).
  - `src-tauri/src/domain/classic_rating.rs`: membuat `SolverState`, `find_hidden_single`, `apply_locked_candidates` (pointing/claiming antar diagonal/region Hyper dengan baris/kolom/kotak), naked/hidden subsets, XY-Wing, Simple Coloring, `sees_variant`, dan `find_solution` sadar varian; menambahkan `generate_variant_at_difficulty_with_exclusions` dengan penyesuaian clue naik/turun dan deduplikasi fingerprint bertag, serta menghapus cek keunikan ganda.
  - `src-tauri/src/domain/classic_game.rs`: menambahkan `select_variant_hint`, memakai ulang `extra_units`, memperbaiki pasangan indeks Hyper pada tes konflik `(10, 30)` (sekaligus memastikan evaluasi Classic tidak menandainya), dan menambahkan tes validasi hint varian.
  - `src-tauri/src/commands/classic.rs` & `src-tauri/src/lib.rs`: menambahkan `request_variant_hint`, mengaktifkan `warmer.begin_foreground()` dan deduplikasi `recent_fingerprints` (selain seed eksplisit) pada `start_variant_game`, memperbaiki kode error `parse_variant` menjadi `InvalidInput`, serta menambahkan tes perintah varian.
  - `src-tauri/src/storage/mod.rs`: menambahkan tes round-trip snapshot dan statistik terpisah untuk `sudoku-x` dan `hyper`.
- **Temuan & perbaikan frontend/UI:**
  - `src/features/classic/views/ClassicGameView.vue`: menampilkan `DifficultyPicker` untuk `sudoku-x` & `hyper` (sebelumnya hanya `classic`), memperbaiki label kartu resume/dialog konfirmasi/`aria-label` agar memakai `modeLabel` (bukan hardcoded `Classic` atau string mentah `sudoku-x`/`hyper`), memperbaiki `resetCorruptGame(currentMode)` agar menghapus mode yang tepat, mempertahankan query `mode` saat `autoStart`, menambahkan `watch` pergantian mode setup, serta menampilkan & menata `.variant-rule-note`.
  - `src/features/classic/api/classicGenerator.ts` & `src/features/classic/composables/useClassicGame.ts`: meneruskan parameter `variant` ke `request_variant_hint` dan menyesuaikan pesan konflik/selesai/pemulihan/error per mode.
  - `src/shared/ui/SudokuBoard.vue` & `src/shared/ui/SudokuCell.vue`: menambahkan overlay SVG panduan diagonal (Sudoku X) dan batas 4 region 3×3 tambahan (Hyper Sudoku), label aksesibel sel (`diagonal utama` / `region tambahan`), serta memakai `background-color` agar arsiran tetap terlihat di bawah sorotan sel terkait.
  - `src/shared/ui/SudokuBoard.spec.ts` & `src/features/classic/views/ClassicGameView.spec.ts`: menambah tes overlay, sorotan sel terkait varian, `DifficultyPicker`/resume/dialog varian, recovery storage per mode, dan parameter hint varian.
- **Verifikasi:** `cargo clippy --manifest-path src-tauri/Cargo.toml --lib --tests -- -D warnings` lulus; `cargo test --manifest-path src-tauri/Cargo.toml --lib` lulus (74 lulus, 0 gagal; termasuk generasi keenam tingkat kesulitan × 2 variasi beserta deduplikasi dalam 20,89 detik); `npm run lint` (`oxlint` + `eslint`) lulus; `npm run build` (`vue-tsc --build` + `vite build`) lulus; `npm run test:unit -- --run src/shared/ui/SudokuBoard.spec.ts` (7/7 lulus) dan `ClassicGameView.spec.ts` (13/13 lulus); `git diff --check` lulus. Catatan di luar cakupan: `src/features/cityAdventure/api/cityArtwork.spec.ts` gagal pada run penuh Vitest karena seluruh 50 WebP kota kini tersedia sementara tes lama mengharapkan `false`.
- **Langkah berikutnya:** jalankan smoke test visual/interaktif GUI Tauri desktop & Android untuk Sudoku X dan Hyper Sudoku (termasuk tema terang/gelap dan viewport sempit), serta tinjau tes lama `cityArtwork.spec.ts` secara terpisah.
- **Hambatan:** belum ada smoke test GUI runtime pada sesi ini.
- **File berubah:** `src-tauri/src/domain/sudoku.rs`, `src-tauri/src/domain/classic_rating.rs`, `src-tauri/src/domain/classic_game.rs`, `src-tauri/src/commands/classic.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/storage/mod.rs`, `src/features/classic/api/classicGenerator.ts`, `src/features/classic/composables/useClassicGame.ts`, `src/features/classic/views/ClassicGameView.vue`, `src/features/classic/views/ClassicGameView.spec.ts`, `src/shared/ui/SudokuBoard.vue`, `src/shared/ui/SudokuBoard.spec.ts`, `src/shared/ui/SudokuCell.vue`, `IMPLEMENTATION_CHECKLIST.md`.
