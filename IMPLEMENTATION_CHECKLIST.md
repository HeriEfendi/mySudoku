# mySudoku — Checklist Implementasi

Checklist kerja yang diturunkan dari [PRD.md](./PRD.md). PRD adalah sumber kebenaran untuk perilaku dan ruang lingkup; checklist ini membantu membagi pekerjaan dan menjaga konteks antar sesi AI.

**Status:** Tahap 0 aktif — fondasi awal sedang diimplementasikan  
**Versi PRD acuan:** 1.2  
**Terakhir diperbarui:** 2 Desember 2026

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
- [ ] Tetapkan struktur frontend berdasarkan `app shell`, `shared UI`, dan fitur: Classic, Killer, Daily, Timed, Collections, Tournament, Stats, Settings.
- [x] Tetapkan struktur Rust untuk domain core yang tidak bergantung pada Vue, IPC Tauri, atau SQLite.
- [x] Pisahkan Tauri commands sebagai adapter/use case boundary, dan akses SQLite sebagai repository/storage dengan migrasi.
- [x] Tetapkan satu sumber kontrak IPC/DTO TypeScript–Rust atau mekanisme generate binding.
- [ ] Tetapkan pola error bertipe yang konsisten untuk domain, IPC, dan storage; UI harus menampilkan kegagalan secara jelas.
- [ ] Siapkan unit/property tests untuk core Rust, integration tests untuk adapter/storage, dan component tests untuk Vue.
- [ ] Pastikan operasi generasi/solver berat dapat berjalan tanpa membekukan UI dan dapat dibatalkan.

### Prototipe dan gerbang generator

- [x] Implementasikan prototipe grid Classic valid menggunakan randomized backtracking dan seed.
- [x] Implementasikan solver penghitung solusi dengan batas dua; uji bahwa hanya puzzle dengan tepat satu solusi yang diterima.
- [x] Implementasikan penghapusan petunjuk dengan verifikasi keunikan.
- [x] Implementasikan solver logika/rating Classic dan dokumentasikan katalog teknik serta bobotnya.
- [x] Siapkan puzzle contoh untuk setiap tingkat Classic: Mudah, Sedang, Sulit, Ahli, Master, Ekstrem.
- [x] Buat prototipe generator Killer: solusi Classic, partisi kandang tersambung, target jumlah, dan validasi cakupan 81 sel.
- [x] Implementasikan solver penghitung solusi Killer dengan aturan Classic, target jumlah kandang, dan larangan angka berulang; uji kasus solusi tunggal dan ganda.
- [x] Implementasikan generator Killer seeded yang menambah petunjuk sampai unik, expose DTO melalui IPC, dan tampilkan mode uji Killer di laboratorium.
- [ ] Ukur solver Killer dan siapkan puzzle contoh untuk Mudah, Sedang, Sulit, Ahli.
- [ ] Verifikasi seed + versi algoritma menghasilkan puzzle/fingerprint yang sama, termasuk untuk Daily.
- [ ] Uji seed acak dari sumber random perangkat dan penyimpanan seed agar permainan dapat dipulihkan.
- [ ] Ukur waktu generasi dan klasifikasi di perangkat Android serta desktop acuan.
- [ ] Tentukan dan catat batas waktu/jumlah percobaan serta target p50/p95 berdasarkan benchmark, bukan tebakan.
- [ ] Verifikasi kegagalan mencapai rating menghasilkan pesan dan opsi coba lagi; tidak menurunkan kesulitan diam-diam.
- [x] Prototipe penyimpanan/pemulihan SQLite dan skema migrasi; uji data yang tidak didukung atau rusak.
- [ ] Prototipe resize, ukuran minimum 400×520 logical pixels, maximize, fullscreen, pemulihan geometri, dan Selalu di atas pada Linux yang tersedia.
- [ ] Pastikan penolakan Selalu di atas oleh window manager/compositor dilaporkan jujur, tanpa status aktif palsu.

**Gerbang Tahap 0**

- [ ] Catat perangkat acuan, target p50/p95, batas percobaan/waktu, dan hasil benchmark.
- [ ] Semua tingkat yang diuji menghasilkan puzzle valid, unik-solusi, dan sesuai rating.
- [ ] Operasi berat tidak membekukan UI; pembatalan dan kegagalan berperilaku jelas.
- [ ] Catat keputusan/risiko generator yang masih terbuka sebelum melanjutkan.

## Tahap 1 — MVP Classic

### Kerangka produk dan UI bersama

- [ ] Buat app shell dan beranda: lanjutkan permainan, pintasan mode, statistik, dan pengaturan.
- [ ] Buat design tokens/komponen dasar untuk warna, spacing, tipografi, fokus, status, dan tema.
- [ ] Buat komponen reusable: papan Sudoku, sel, keypad, pilihan kesulitan, timer, toolbar aksi, dialog konfirmasi, indikator status, dan kontrol tema.
- [ ] Pastikan komponen papan menerima state/metadata melalui props dan mengirim intent/event; komponen tidak memiliki solver atau aturan kemenangan.
- [ ] Pastikan layout beradaptasi untuk Android portrait/landscape dan jendela desktop yang diperkecil.
- [ ] Gunakan desain dan aset orisinal; jangan menyalin layout atau aset produk referensi.

### Permainan Classic dan interaksi

- [ ] Buat permainan Classic 9×9 dengan enam tingkat: Mudah, Sedang, Sulit, Ahli, Master, Ekstrem.
- [ ] Hubungkan pembuatan puzzle on-demand ke generator; simpan seed, versi algoritma, fingerprint, dan rating.
- [ ] Buat satu permainan aktif per mode/jenis tantangan; lanjutkan permainan atau konfirmasi sebelum mengganti progres.
- [ ] Tampilkan angka awal berbeda secara visual dan kunci agar tidak dapat diedit/dihapus.
- [ ] Implementasikan input keypad/touch dan keyboard `1`–`9`; saat tak ada sel yang dapat diedit, angka hanya mengaktifkan sorotan.
- [ ] Implementasikan pemilihan sel dengan mouse/sentuh dan navigasi panah keyboard.
- [ ] Implementasikan sorotan sel terpilih, baris, kolom, kotak 3×3, dan angka kembar sebagai status visual berbeda.
- [ ] Untuk sel kosong tanpa angka keypad aktif, jangan menampilkan sorotan angka kembar.
- [ ] Tampilkan jumlah kemunculan angka 1–9 pada keypad (0–9).
- [ ] Implementasikan hapus dengan `Backspace`/`Delete`; input baru mengganti jawaban yang ada.
- [ ] Implementasikan Catatan: beberapa kandidat per sel kosong, toggle terlihat, kandidat tidak dihitung sebagai jawaban.
- [ ] Pastikan jawaban yang dimasukkan menghapus catatan sel tersebut; mode Catatan tidak mengubah jawaban yang sudah ada.
- [ ] Implementasikan konflik baris/kolom/kotak tanpa menghapus atau menolak angka dan tanpa penanda benar/salah per sel sebelum papan penuh.
- [ ] Implementasikan undo/redo untuk jawaban, catatan, dan petunjuk; perubahan kosong tidak membuat langkah; perubahan baru setelah undo menghapus redo.
- [ ] Pastikan undo/redo tidak dapat mengubah angka awal.
- [ ] Implementasikan Petunjuk dengan konfirmasi; isi satu sel kosong dari solusi, hapus catatan sel, tambah hitungan sekali, dan masukkan ke riwayat undo.
- [ ] Nonaktifkan Petunjuk bila tidak ada sel kosong; jangan pernah mengungkap seluruh solusi melalui satu petunjuk.
- [ ] Periksa papan penuh: hanya solusi persis yang menyelesaikan permainan; jawaban salah ditandai dan permainan berlanjut.
- [ ] Saat selesai, hentikan timer, tampilkan waktu dan jumlah petunjuk, lalu jadikan papan hanya-baca.
- [ ] Implementasikan timer durasi `MM:SS`/`HH:MM:SS`, mulai pada permainan baru, berhenti saat selesai, dan pulih saat aplikasi dibuka.

### Persistensi, tema, dan jendela MVP

- [ ] Simpan otomatis setiap perubahan permainan; simpan state minimum sesuai FR-10, termasuk jawaban, catatan, seed, solusi snapshot, timer, hints, dan undo/redo.
- [ ] Simpan ke SQLite pada direktori data privat Tauri dengan migrasi versi skema dan penulisan konsisten.
- [ ] Simpan preferensi tema lokal: Terang, Gelap, Ikuti Sistem.
- [ ] Tangani kegagalan penyimpanan dengan pesan jelas; jangan crash jika data rusak atau versi skema tidak dikenal.
- [ ] Buat alur pemulihan data rusak: jelaskan masalah dan tawarkan mulai ulang atau menghapus data permainan yang rusak.
- [ ] Implementasikan resize, maximize/restore, fullscreen, Selalu di atas (default mati), dan status toggle yang akurat pada desktop.
- [ ] Simpan/pulihkan posisi, ukuran, status jendela; pulihkan posisi di area monitor terlihat jika monitor berubah.
- [ ] Pada jendela kecil, pertahankan papan dan kontrol inti; jangan hilangkan fungsi penting.
- [ ] Di Android, gunakan tata letak responsif biasa dan jangan meminta izin overlay.

### Gerbang MVP Classic

- [ ] Seluruh kriteria penerimaan produk yang berlaku untuk Classic, persistensi, interaksi, aksesibilitas, tema, dan jendela lulus.
- [ ] Seluruh skenario uji MVP yang berlaku pada PRD §11 lulus.
- [ ] Ada bukti test/build yang dijalankan; catat perintah dan hasilnya di Serah-terima konteks.

## Tahap 2 — Daily Challenge dan Tantangan Waktu

- [ ] Buat satu Daily Challenge Classic per tanggal lokal perangkat dengan seed deterministik dari tanggal ISO, mode, dan `generatorVersion`.
- [ ] Buat kalender arsip sejak tanggal rilis pertama hingga hari ini; nonaktifkan tanggal mendatang.
- [ ] Bedakan tanggal selesai/belum dimainkan dengan teks atau ikon, bukan warna saja.
- [ ] Simpan snapshot puzzle harian yang telah dibuka; arsip yang belum dibuka dapat diregenerasi dengan generator versi yang sesuai.
- [ ] Pastikan algoritma lama atau snapshot menjaga puzzle arsip tidak berubah saat generator diperbarui.
- [ ] Simpan tanggal selesai dan hitung streak lokal; satu tanggal hanya menambah satu penyelesaian.
- [ ] Buat Tantangan Waktu dengan pilihan hitung mundur 5, 10, atau 15 menit.
- [ ] Saat waktu habis, akhiri percobaan, simpan hasil/progres, dan jadikan papan hanya-baca.
- [ ] Terapkan timer sesuai platform: desktop terus berjalan saat fokus berpindah selama app terbuka; Android dijeda saat masuk latar.
- [ ] Saat aplikasi ditutup, simpan sisa waktu Tantangan Waktu dan lanjutkan dari sisa tersebut saat dibuka lagi.
- [ ] Tambahkan statistik lokal: permainan selesai per mode/kesulitan, waktu terbaik, total waktu, hints, tanggal/streak Daily.
- [ ] Uji tanggal dan versi yang sama menghasilkan puzzle sama; uji arsip, streak, timer, restart, dan pemulihan.

## Tahap 3 — Killer Sudoku

- [ ] Tambahkan mode Killer dengan tingkat Mudah, Sedang, Sulit, Ahli.
- [ ] Generator membuat grid solusi Classic lalu mempartisi seluruh 81 sel menjadi kandang tersambung ortogonal.
- [ ] Validasi setiap kandang: sel tidak tumpang tindih, jumlah target benar, tidak ada angka berulang, seluruh sel tercakup tepat sekali, total target 405.
- [ ] Validasi puzzle Killer memenuhi aturan Classic dan memiliki tepat satu solusi melalui solver Killer.
- [ ] Rating Killer mempertimbangkan teknik Classic dan deduksi kandang, bukan jumlah sel/kandang saja.
- [ ] Tampilkan garis putus-putus dan target jumlah kandang bersama batas kotak 3×3.
- [ ] Tandai konflik Killer serta konflik baris/kolom/kotak tanpa menghapus input.
- [ ] Simpan metadata kandang, seed, versi algoritma, fingerprint, rating, dan state permainan.
- [ ] Pastikan fingerprint Killer mencakup grid awal dan susunan kandang; deduplikasi berjalan per mode/kesulitan.
- [ ] Uji empat level, keunikan solusi, validasi kandang, konflik, deduplikasi, pemulihan, dan responsivitas UI.

## Tahap 4 — Konten lokal

### Koleksi Kartu

- [ ] Bundel sedikitnya satu paket Koleksi Kartu dengan minimal 10 puzzle.
- [ ] Buat ilustrasi dan teks orisinal; hadiahkan kartu saat seluruh set selesai.
- [ ] Simpan progres unlock secara lokal dan tampilkan progres pada layar koleksi.

### Petualangan Cerita

- [ ] Bundel sedikitnya satu cerita dengan minimal 3 bab dan minimal 3 puzzle per bab.
- [ ] Buka bab secara berurutan setelah bab sebelumnya selesai.
- [ ] Buat seluruh cerita, judul, ilustrasi, dan teks secara orisinal; simpan progres lokal.

### Turnamen Lokal

- [ ] Tetapkan dan dokumentasikan rumus skor serta ambang medali sebelum implementasi turnamen.
- [ ] Uji rumus skor/medali; jangan mengarang nilai diam-diam.
- [ ] Buat rangkaian tiga puzzle Classic dengan seed turnamen tersimpan agar dapat dipulihkan.
- [ ] Hitung hasil lokal dari penyelesaian, waktu, dan petunjuk; simpan hasil dan medali.

### Paket konten

- [ ] Periksa versi dan integritas paket sebelum menampilkan konten.
- [ ] Tampilkan pesan dan pilihan pemulihan jika paket rusak.
- [ ] Pastikan konten kurasi tidak membatasi generator on-demand untuk mode lain dan turnamen.

## Tahap 5 — Rilis lintas platform

- [ ] Build dan smoke test Android.
- [ ] Build dan smoke test Windows.
- [ ] Build dan smoke test Linux.
- [ ] Build dan smoke test macOS.
- [ ] Verifikasi instalasi, migrasi data, penyimpanan, input, mode offline, dan pemulihan pada tiap target.
- [ ] Verifikasi izin Tauri minimum; batasi kontrol jendela desktop ke platform desktop.
- [ ] Uji Selalu di atas pada window manager Linux yang tersedia dan tampilkan kegagalan dukungan secara jujur.
- [ ] Catat versi OS minimum, toolchain, format installer, dan batasan fitur per platform.
- [ ] Dokumentasikan di README perintah development, test, build Android/Windows/Linux/macOS, lokasi data, serta prosedur reset.

## Verifikasi lintas fitur sebelum menyatakan produk selesai

- [ ] **Mode dan generator:** Classic enam level dan Killer empat level; generasi on-demand, valid, solusi unik, rating sesuai solver, seed dapat direproduksi, dan tidak ada penurunan level diam-diam.
- [ ] **Daily dan timer:** tanggal/versi sama menghasilkan puzzle sama; arsip stabil; countdown berakhir dan tersimpan; perilaku timer sesuai platform.
- [ ] **Konten lokal:** Koleksi, Cerita, dan Turnamen tersedia offline; progres tersimpan; materi orisinal; aturan medali terdokumentasi.
- [ ] **Interaksi:** angka awal terkunci; sorotan sel/angka benar; catatan, konflik, undo/redo, hints, dan validasi penyelesaian mengikuti PRD.
- [ ] **Persistensi:** restart memulihkan permainan, timer, statistik, konten, dan tema; kerusakan data/schema serta kegagalan simpan ditangani jelas.
- [ ] **Aksesibilitas/responsif:** Android lebar 320 px tanpa scroll horizontal pada alur inti; input sentuh dan keyboard/mouse; fokus terlihat; status tidak hanya dibedakan oleh warna.
- [ ] **Jendela:** desktop resize, maximize, fullscreen, pin, minimum 400×520, pemulihan geometri, dan fallback Linux diuji; Android tidak meminta overlay.
- [ ] **Privasi/offline:** permainan dan aset inti tidak memerlukan jaringan; tidak ada data permainan yang dikirim keluar perangkat.
- [ ] **Orisinalitas:** tidak ada layout, teks, merek, warna, ikon, ilustrasi, cerita, atau aset yang disalin persis dari Sudoku.com.
- [ ] **Arsitektur modular:** aturan domain berada di Rust core; UI reusable tidak menggandakan aturan; IPC bertipe konsisten; SQLite diakses melalui repository.
- [ ] Semua 27 kriteria penerimaan produk pada PRD §10 telah diverifikasi dengan test atau smoke test yang sesuai.
- [ ] Semua skenario minimum PRD §11 telah dijalankan dan hasilnya dicatat.

## Catatan keputusan dan hambatan

Catat keputusan yang belum ditetapkan PRD, hambatan teknis, dan dampak alternatif di sini. Jangan menghapus catatan yang belum terselesaikan tanpa bukti/keputusan baru.

- [ ] Target p50/p95 generator, perangkat acuan, dan batas percobaan: **ditetapkan pada Gerbang Tahap 0**.
- [ ] Rumus skor dan batas medali Turnamen: **harus ditetapkan sebelum Tahap 4**.
- [ ] Versi OS minimum, toolchain, format installer tiap platform: **ditetapkan sebelum rilis Tahap 5**.
- [ ] Keputusan/risiko tambahan: _(tambahkan tanggal, konteks, opsi, keputusan, dan dampak)_

## Serah-terima konteks antar sesi AI

Perbarui bagian ini di akhir sesi kerja. Jika banyak item berubah, tulis ringkasan singkat dan rujuk ke item checklist yang relevan.

- **Tahap aktif:** Tahap 0 — Fondasi dan pembuktian risiko
- **Fokus saat ini:** Klasifikasi tingkat Classic/Killer dengan solver logika, puzzle contoh per tingkat, pembatalan/batas generasi, benchmark perangkat, serta kontrol dan pemulihan jendela.
- **Terakhir selesai dan bukti verifikasi:** Struktur aplikasi dipindahkan dari `frontend/` ke root, termasuk cache; folder lama tidak ada. Scaffold Vue 3/Tauri v2; core Classic seed-deterministik, solver solusi hingga batas dua, solver logika/rating Classic dengan katalog teknik dan bobot, serta enam fixture unik-solusi yang diuji untuk Mudah–Ekstrem; pembentukan/validasi kandang Killer, penghitung solusi dan generator Killer seeded yang menambahkan petunjuk sampai unik; command IPC dan DTO TypeScript Classic/Killer; laboratorium UI punya pemilih mode, papan responsif, dan daftar target kandang; repository SQLite bermigrasi untuk snapshot Classic.
- **Perintah test/build terakhir dan hasil:** `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`, `cargo test --manifest-path src-tauri/Cargo.toml` (lulus, 24 tes), `cargo check --manifest-path src-tauri/Cargo.toml`, dan `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings -A clippy::useless_conversion` (lulus). Clippy default masih gagal pada warning `useless_conversion` yang sudah ada di `src-tauri/src/domain/killer.rs:386`; tidak diubah karena tidak terkait rating Classic. Dari root, riwayat validasi sebelumnya: `npm run lint`, `npm run build`, `npm run test:unit -- --run` (lulus, 7 tests); `npm audit --omit=dev` (0 vulnerability); `npx tauri info` (konfigurasi lolos); `npm run tauri:build -- --no-bundle` (lulus, Linux release setelah relokasi).
- **Langkah berikutnya:** Jalankan verifikasi penuh Rust; integrasikan rating target ke generator dan DTO tanpa penurunan kesulitan diam-diam; lalu lanjutkan pembatalan/batas waktu dan benchmark, persistensi Killer, serta verifikasi kontrol jendela native. Siapkan toolchain Android.
- **Hambatan/keputusan yang menunggu:** Android NDK dan Rust Android target belum terpasang, sehingga benchmark/build Android belum dapat dilakukan. Port 5173 dipakai proses lain; Vite/Tauri mySudoku dikunci ke port 1420.
- **File yang berubah pada sesi terakhir:** `src-tauri/src/domain/classic_rating.rs`, `src-tauri/src/domain/mod.rs`, `src-tauri/CLASSIC_RATING.md`, `IMPLEMENTATION_CHECKLIST.md`.

**Instruksi untuk AI berikutnya:** Baca [PRD.md](./PRD.md) dan checklist ini, periksa repository serta perubahan yang sudah ada, lanjutkan dari item belum selesai yang paling awal pada tahap aktif, jalankan verifikasi yang sesuai, lalu perbarui checklist dan serah-terima konteks. Jangan mengubah persyaratan PRD secara diam-diam.
