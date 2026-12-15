# AGENTS.md — Pedoman AI Agent mySudoku

Dokumen ini wajib dibaca sebelum AI agent memulai atau mengubah implementasi di proyek ini. Ikuti [PRD.md](./PRD.md) untuk persyaratan produk dan [IMPLEMENTATION_CHECKLIST.md](./IMPLEMENTATION_CHECKLIST.md) untuk urutan kerja serta status progres.

## 1. Sumber kebenaran dan cara bekerja

1. Baca PRD dan checklist, lalu periksa struktur proyek, perubahan yang belum selesai, dan perintah test/build yang tersedia sebelum mengedit.
2. Ikuti tahap implementasi secara berurutan. Jangan mulai tahap berikutnya sebelum gerbang tahap aktif lulus, kecuali alasan dan dampaknya dicatat.
3. Buat perubahan sekecil mungkin yang menyelesaikan kebutuhan. Jangan mengubah ruang lingkup, perilaku, atau keputusan produk secara diam-diam.
4. Jika ada konflik teknis atau ambiguitas yang mengubah perilaku produk, catat masalah, pilihan, dan dampaknya; jangan membuat asumsi yang mengikat tanpa konfirmasi.
5. Jangan menimpa atau membuang perubahan pengguna yang sudah ada. Periksa konteks file sebelum mengedit.
6. Setelah perubahan, jalankan verifikasi paling relevan yang tersedia. Jangan mengklaim test/build lulus jika belum dijalankan.
7. Pada akhir sesi implementasi, perbarui checklist dan bagian serah-terima konteksnya: fokus, hasil, verifikasi, langkah berikutnya, hambatan, dan file yang berubah.

## 2. Batasan produk yang wajib dipatuhi

- Target aplikasi: Android, Windows, Linux, dan macOS menggunakan Tauri v2, Vue 3, TypeScript, dan Vite.
- Aplikasi harus dapat dimainkan offline. Jangan menambahkan akun, backend/server jarak jauh, cloud sync, iklan, telemetri pihak ketiga, atau ketergantungan jaringan untuk fitur inti.
- Penyimpanan permainan dan preferensi bersifat lokal menggunakan SQLite melalui lapisan storage/repository.
- Backend Rust lokal diperbolehkan dan menjadi tempat domain core, aturan, solver, generator, rating, dan aturan Killer.
- Jangan menyalin layout, teks, warna, ikon, ilustrasi, cerita, merek, atau aset Sudoku.com. Referensi hanya untuk pola fitur/interaksi umum.
- Gunakan bahasa Indonesia untuk antarmuka sesuai cakupan PRD.
- Jangan mengurangi atau mengubah kriteria produk tanpa keputusan yang dicatat.

## 3. Arsitektur dan modularitas

Jaga batas tanggung jawab berikut; sesuaikan nama/path dengan struktur aktual proyek dan jangan membuat kerangka kosong yang tidak dibutuhkan tahap aktif.

- **Vue app shell dan feature modules:** halaman, navigasi, state antarmuka, dan komposisi layar. Pisahkan fitur Classic, Killer, Daily, Timed, Collections, Tournament, Stats, dan Settings saat fitur tersebut dikerjakan.
- **Shared UI:** komponen visual reusable seperti papan/sel, keypad, timer, toolbar, dialog, indikator status, dan kontrol tema.
- **Rust domain core:** aturan Sudoku, validasi, solver, generator, rating kesulitan, dan aturan Killer; tidak bergantung pada Vue, Tauri IPC, maupun SQLite.
- **Application/use cases dan Tauri commands:** koordinasikan permintaan dari UI, validasi input, panggil domain core, dan kembalikan DTO bertipe. Commands tetap tipis.
- **Typed IPC boundary:** gunakan satu sumber kontrak atau binding yang dihasilkan untuk menjaga tipe frontend dan Rust tetap selaras.
- **Storage/repositories:** semua query, transaksi, migrasi, dan persistensi SQLite melalui lapisan khusus; jangan letakkan aturan permainan di SQL atau halaman Vue.

### Aturan komponen reusable

1. Sebelum membuat komponen, periksa shared UI di `src/shared/ui/` yang sudah ada dan gunakan kembali jika sesuai.
2. Buat shared component bila pola UI dipakai ulang lintas fitur (misalnya `FeatureShell` untuk layout dua kolom hero + panel konten, papan, keypad, picker, dialog, atau indikator progres). Gunakan props dan named slots agar fleksibel dan mudah dipelihara.
3. Komponen presentasional menerima data/status melalui props dan mengirim intent/event; jangan menaruh solver, aturan kemenangan, atau akses SQLite di dalamnya.
4. Hindari duplikasi papan, keypad, hero shell, kartu progres, interaksi dasar, penyimpanan, dan pola visual antar mode. Mode boleh menambahkan metadata/aturan khusus, seperti kandang Killer.
5. Pecah file/komponen saat tanggung jawabnya mulai bercampur atau sulit diuji; ukuran file adalah sinyal untuk ditinjau, bukan alasan memecah elemen trivial tanpa manfaat.

## 4. Aturan UI, CSS, dan aksesibilitas

- **Pemusatan CSS (Single Source of Truth):** Seluruh styling bersama, layout shell, kartu, tombol, progress bar, dan pola tampilan lintas halaman **wajib ditempatkan terpusat di `src/assets/main.css`** (dengan design tokens di `src/assets/base.css`), bukan diduplikasi di `<style scoped>` tiap tampilan.
- Utamakan menggunakan class reusable dari `src/assets/main.css` saat membangun atau mengubah tampilan; `<style scoped>` di komponen fitur hanya digunakan untuk aturan yang benar-benar unik dan tidak dipakai fitur lain (seperti grid kalender 7 kolom atau grid keping ilustrasi).
- Ikuti design tokens dan komponen dasar proyek agar warna, spacing, tipografi, fokus, dan status konsisten di mode terang maupun gelap.
- Jangan menambahkan inline style untuk layout atau dekorasi umum. Gunakan class terpusat dan komponen reusable.
- CSS khusus tetap diperbolehkan untuk kebutuhan visual Sudoku yang tidak cocok dengan utility umum, misalnya grid 9×9, batas kotak, sorotan sel, garis kandang, dan layout responsif.
- Jangan menambahkan Bootstrap atau Ionic hanya karena digunakan proyek lain; gunakan dependensi yang memang dipilih dan tercatat untuk mySudoku.
- Status sel terpilih, baris/kolom/kotak, angka kembar, konflik, dan keadaan selesai harus dapat dibedakan tanpa mengandalkan warna saja.
- Pastikan semua kontrol dapat digunakan melalui sentuhan pada Android dan mouse/keyboard pada desktop, memiliki fokus terlihat, serta nama aksesibel yang sesuai.
- Pertahankan papan dan kontrol inti pada jendela kecil; Android tidak meminta izin overlay.

## 5. Integritas permainan dan data

- Pisahkan angka awal yang terkunci dari jawaban pengguna; input, undo/redo, maupun penyimpanan tidak boleh mengubah angka awal.
- Validasi setiap puzzle sebelum ditampilkan: bentuk data, aturan Sudoku, solusi unik, rating yang diminta, dan aturan kandang bila mode Killer.
- Jangan menurunkan kesulitan diam-diam. Jika generator gagal dalam batas waktu/percobaan, laporkan kegagalan dan sediakan opsi coba lagi.
- Simpan seed dan `generatorVersion`; Daily harus deterministik untuk tanggal, mode, dan versi yang sama. Pertahankan arsip lama melalui generator versi lama atau snapshot puzzle.
- Terapkan deduplikasi lokal sesuai PRD. Jangan menjanjikan keunikan tak terbatas secara matematis.
- Simpan progres secara konsisten dan tangani migrasi, data rusak/tidak didukung, serta kegagalan simpan dengan pesan dan pemulihan yang jelas.
- Jangan menampilkan status berhasil ketika operasi domain atau storage gagal.
- Timer harus mengikuti perilaku platform di PRD, termasuk fokus desktop, aplikasi Android di latar, penutupan, dan pemulihan.

## 6. Pengujian dan verifikasi

Sebelum menyatakan item selesai:

1. Periksa scripts dan toolchain dari manifest proyek; jangan mengasumsikan perintah build/test jika belum tersedia.
2. Jalankan test paling terarah untuk perubahan, lalu type-check/lint/build yang relevan dan tersedia.
3. Untuk Rust domain, uji aturan Classic/Killer, solver, keunikan, generator, rating, seed, dan batas kegagalan.
4. Untuk IPC/storage, uji kontrak, migrasi, persistensi/pemulihan, data rusak, serta error.
5. Untuk Vue, uji komponen dan interaksi yang berubah, termasuk keyboard/touch, sorotan, catatan, undo/redo, dan state error.
6. Untuk perubahan platform/window, jalankan smoke test pada platform yang tersedia dan catat platform yang belum diverifikasi.
7. Periksa diff dan file yang berubah; jangan tinggalkan scratch/debug code atau mengubah file di luar cakupan.
8. Perbarui checklist hanya dengan item yang selesai dan terverifikasi; tulis perintah serta hasil verifikasi di serah-terima konteks.

## 7. Dokumentasi dan laporan

- Perbarui README atau dokumentasi terkait jika perintah, toolchain, build lintas platform, lokasi data, atau prosedur reset berubah.
- Perbarui checklist jika ada progres, hambatan, atau keputusan yang berdampak pada tahap berikutnya.
- Laporan akhir singkat dan faktual: ringkas perubahan, file yang berubah, test/build yang dijalankan beserta hasilnya, serta hambatan yang masih ada.
