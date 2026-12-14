# PRD — mySudoku

**Status:** Draft bertahap diperbarui berdasarkan preferensi pengguna dan riset publik  
**Versi:** 1.2  
**Tanggal:** 2 Desember 2026  
**Nama produk:** mySudoku

## 1. Ringkasan produk

mySudoku adalah aplikasi Sudoku offline-first untuk Android, Windows, Linux, dan macOS, dibangun dengan Tauri v2. Aplikasi menyediakan Classic, Killer, Daily Challenge, mode berwaktu, serta koleksi puzzle bertema dan progres cerita. Pengguna dapat memakai catatan kandidat, petunjuk, undo/redo, statistik, dan tema.

Permainan, puzzle, dan aset inti tersedia secara lokal tanpa akun atau koneksi internet. Progres dan statistik disimpan pada perangkat. Antarmuka menggunakan pola interaksi permainan Sudoku yang familier, tetapi desain visual, tata letak, ikon, teks, dan aset dibuat orisinal—bukan salinan persis Sudoku.com.

## 2. Masalah dan tujuan

Pengguna membutuhkan permainan Sudoku yang langsung dapat dimainkan tanpa registrasi atau pengaturan rumit, dengan aturan yang jelas dan progres yang tidak hilang saat aplikasi dimulai ulang.

### Tujuan produk

1. Aplikasi dapat dijalankan sebagai aplikasi Tauri di Android, Windows, Linux, dan macOS.
2. Pengguna dapat bermain Classic, Killer, Daily Challenge, dan mode berwaktu tanpa koneksi internet.
3. Pengguna dapat melanjutkan permainan, melihat arsip harian, koleksi, serta statistik lokal.
4. Catatan kandidat, petunjuk, undo/redo, dan tema tersedia pada permainan yang mendukungnya.
5. Semua fitur inti dapat digunakan dengan sentuhan pada Android dan mouse/keyboard pada desktop.

### Bukan tujuan MVP

- Akun pengguna, sinkronisasi cloud, papan peringkat global, atau permainan daring.
- Monetisasi, iklan, notifikasi, atau analitik pihak ketiga.
- iOS, karena target yang diminta adalah Android dan desktop.
- Unduhan puzzle, iklan, telemetri, sinkronisasi, atau pembaruan konten melalui jaringan saat bermain.
- Editor puzzle untuk pengguna.

## 3. Pengguna sasaran

- Pemain kasual yang ingin memainkan satu puzzle dengan cepat.
- Pemain Sudoku yang menginginkan catatan kandidat dan bantuan ringan.
- Pengguna ponsel yang membutuhkan papan dan kontrol yang nyaman disentuh.

## 4. Ruang lingkup dan keputusan produk

Keputusan berikut mengikat implementasi MVP:

1. Aplikasi menggunakan **Tauri v2** dengan frontend **Vue 3 + TypeScript + Vite**. Gunakan Composition API dan hasilkan SPA statis lokal; Nuxt, SSR, dan server web tidak diperlukan. Target rilis Android, Windows, Linux, dan macOS; iOS tidak termasuk.
2. Semua fungsi permainan berjalan offline. Puzzle Classic dan Killer dibuat oleh generator lokal saat diminta; aset inti dan konten koleksi/cerita dibundel di aplikasi. Fitur permainan tidak boleh memanggil layanan jaringan.
3. Data permainan dan preferensi disimpan lokal per perangkat. Tidak ada akun, cloud sync, iklan, analitik pihak ketiga, atau papan peringkat online.
4. Antarmuka MVP berbahasa Indonesia. Arah visual minimalis, fokus pada papan dan keterbacaan, dengan tema terang, gelap, dan mengikuti sistem.
5. **Tidak menyalin UI Sudoku.com secara persis.** Boleh memakai pola interaksi umum (papan 9×9, sel terpilih, sorotan angka sama, keypad, catatan, petunjuk, navigasi mode), tetapi layout, warna, ikon, ilustrasi, teks, animasi, dan aset harus dirancang sendiri.
6. Mode yang harus tersedia:
   - **Classic:** Sudoku 9×9 dengan tingkat Mudah, Sedang, Sulit, Ahli, Master, dan Ekstrem.
   - **Killer:** Sudoku 9×9 dengan kandang jumlah (*cages*), tingkat Mudah, Sedang, Sulit, dan Ahli.
   - **Daily Challenge:** satu puzzle Classic deterministik per tanggal perangkat, kalender arsip untuk tanggal sejak tanggal rilis pertama hingga hari ini, status selesai, dan rekor rangkaian hari.
   - **Tantangan Waktu:** puzzle Classic dengan pilihan enam tingkat kesulitan dan hitung mundur 5, 10, atau 15 menit; waktu habis mengakhiri percobaan dan menyimpan hasil lokal.
   - **Koleksi Kartu:** koleksi lokal berisi set puzzle bertema dan kartu ilustrasi orisinal yang didapat saat puzzle set diselesaikan.
   - **Petualangan Kota:** 50 story lokal berdasarkan 50 kota terkenal di dunia. Setiap kota memiliki tepat 50 level puzzle Classic; story kota berikutnya terbuka setelah 50 level kota saat ini selesai. Semua story, puzzle, dan ilustrasi tersedia offline sejak awal. Urutan 50 kota dan urutan puzzle di tiap kota diacak sekali per instalasi menggunakan seed lokal yang disimpan, sehingga stabil setelah aplikasi dimulai ulang dan kombinasi dapat berbeda antarinstalasi. Setiap level yang selesai membuka satu dari 50 keping penutup pada ilustrasi kota; menyelesaikan kota membuka achievement lokal untuk kota tersebut.
   - **Turnamen Lokal:** rangkaian tiga puzzle Classic yang dimainkan berurutan; hasil dan medali disimpan lokal, tanpa kompetisi online.
7. Koleksi Kartu dan Petualangan Kota adalah fitur produk orisinal. Untuk Petualangan Kota, buat satu ilustrasi 2D orisinal per kota yang menampilkan suasana kota dan landmark ikoniknya (contoh: Jakarta dengan Monas); satu ilustrasi dibundel offline per story dan ditutup overlay 50 keping yang terungkap satu per level. Jangan menggunakan nama merek, cerita, ilustrasi, atau materi milik Sudoku.com.
8. Tingkat kesulitan Killer yang ditampilkan pada Sudoku.com adalah empat tingkat; tingkat Classic menampilkan enam. Jumlah dan label lokal harus mengikuti daftar pada butir 6.
9. Classic mengikuti aturan satu angka 1–9 tanpa pengulangan pada setiap baris, kolom, dan kotak 3×3. Generator hanya boleh mengeluarkan puzzle dengan tepat satu solusi; solusi tidak ditampilkan kecuali melalui petunjuk satu sel atau setelah permainan selesai.
10. Satu permainan aktif per mode/jenis tantangan disimpan lokal. Memulai ulang atau mengganti puzzle yang belum selesai meminta konfirmasi.
11. Konflik aturan ditandai tetapi tidak otomatis menghapus atau menolak angka. Input angka jawaban yang berbeda dari solusi menambah kesalahan pada semua mode; kesalahan ketiga langsung mengakhiri permainan sebagai gagal. Undo/redo dan penghapusan tidak mengurangi kesalahan yang sudah tercatat.
12. Timer durasi Classic/Killer berjalan selama aplikasi desktop terbuka, meski jendelanya tidak fokus atau dipin di atas aplikasi lain; di Android timer berjalan hanya saat aplikasi di foreground. Timer berhenti ketika aplikasi ditutup/suspended dan dipulihkan saat dibuka lagi. Hitung mundur Tantangan Waktu terus berjalan selama aplikasi desktop terbuka, tetapi dijeda saat aplikasi Android masuk latar atau aplikasi ditutup, lalu dilanjutkan dari sisa waktu. Waktu habis mengakhiri percobaan.
13. Daily Challenge memakai tanggal lokal perangkat. Puzzle harian dibuat deterministik dari tanggal ISO, mode, dan versi algoritma generator; tanggal lampau sejak rilis dapat dibuat kembali tanpa paket puzzle harian tetap.
14. Generator tidak menjanjikan puzzle baru yang tak terbatas secara matematis. Aplikasi membuat puzzle secara on-demand, menyimpan fingerprint minimal 1.000 puzzle terakhir per mode/kesulitan untuk menghindari pengulangan lokal, lalu mencoba seed baru jika menemukan duplikat.
15. Platform tidak boleh dijadikan alasan mengurangi fungsi inti; bila suatu target Tauri memerlukan proses build/penandatanganan khusus, catat pada README dan tetap sediakan instruksi rilisnya.
16. Pada desktop, jendela dapat diubah ukurannya, dimaksimalkan, dijadikan layar penuh, dan diatur **Selalu di atas** agar pengguna dapat bermain sambil memakai aplikasi lain. Pengaturan selalu di atas tersedia sebagai toggle dan default-nya mati.
17. Jendela desktop mengingat ukuran, posisi, dan status terakhir yang valid. Ukuran minimum awal adalah 400×520 logical pixels agar papan serta kontrol permainan tetap bisa digunakan; jika posisi tersimpan berada di luar area layar aktif, pulihkan ke area yang terlihat.
18. Mode jendela ringkas harus mengutamakan papan dan kontrol permainan, bukan menyembunyikan fungsi inti. Android menggunakan tata letak responsif biasa dan tidak meminta izin overlay di atas aplikasi lain.
19. Selalu di atas pada Linux bergantung pada window manager/compositor. Jika permintaan tidak didukung atau gagal, tampilkan status yang jujur dan biarkan aplikasi tetap dapat dipakai; jangan menyatakan toggle aktif bila jendela tidak bisa dipin.
20. Generator Classic dan Killer berjalan sepenuhnya offline. Puzzle acak memakai seed dari sumber random perangkat dan seed disimpan agar sesi dapat dipulihkan; Daily memakai seed deterministik dari tanggal dan versi generator.
21. Tingkat kesulitan ditentukan oleh solver logika dan teknik yang dibutuhkan, bukan hanya jumlah angka awal. Bila generator tidak bisa menghasilkan tingkat yang diminta dalam batas percobaan/waktu yang ditetapkan, tampilkan kegagalan dan pilihan coba lagi; jangan diam-diam menurunkan kesulitan.
22. Koleksi Kartu dan Petualangan Kota membundel level recipe (difficulty dan seed deterministik), bukan harus menyimpan 2.500 grid puzzle penuh. Petualangan Kota membundel tepat 2.500 recipe Classic (50 kota × 50 level) dan algoritma generator lokal; grid dibuat offline saat level pertama dibuka lalu snapshot sesi dipersist. Urutan kota dan recipe diacak dari seed instalasi yang disimpan; mengulangi assignment yang sama tetap memakai puzzle yang sama selama generator version-nya didukung. Kegagalan mencapai difficulty harus dilaporkan dan bisa dicoba ulang, tidak boleh diturunkan diam-diam. Mode Classic, Killer, Daily, Tantangan Waktu, dan Turnamen tidak dibatasi oleh paket level recipe.
23. Karena aplikasi tidak memakai akun, identitas pengacakan dan achievement Petualangan Kota bersifat lokal per instalasi/perangkat. Menghapus data lokal dapat menghasilkan seed dan urutan baru; aplikasi tidak menjanjikan keunikan kombinasi secara matematis.
24. Draf roster 50 kota dalam paket Petualangan Kota dikurasi lintas lima kawasan dan harus ditinjau sebelum ilustrasi final dibuat; roster saat ini tercantum di `src/features/cityAdventure/api/cityStories.ts`.
25. Turnamen Lokal meminta pemain memilih satu tingkat Classic yang digunakan untuk ketiga ronde. Untuk tiap ronde yang diselesaikan: skor = `max(0, 1000 + max(0, 500 - floor(waktuDetik / 30)) - 100 × petunjuk)`; ronde yang tidak selesai bernilai 0. Total maksimum 4.500. Medali: tanpa medali di bawah 1.800, Bronze 1.800–2.999, Silver 3.000–4.199, Gold mulai 4.200. Semua ronde dimainkan/diakhiri sebelum medali diberikan.
26. Dalam satu story kota yang telah terbuka, pengguna bebas memilih keping/level mana saja dari 1–50 untuk dikerjakan terlebih dahulu. Kesulitan meningkat bertahap dalam enam kelompok: 1–8 Mudah, 9–16 Sedang, 17–24 Sulit, 25–32 Ahli, 33–41 Master, 42–50 Ekstrem. Papan pemilihan level digabungkan langsung dengan 50 keping penutup ilustrasi kota; menyelesaikan keping ke-`N` membuka keping gambar ke-`N` tersebut.

## 5. Alur pengguna utama

### 5.1 Memulai permainan

1. Pengguna membuka aplikasi dan memilih mode dari beranda.
2. Jika ada permainan aktif pada mode tersebut, pengguna dapat melanjutkan atau memulai ulang; memulai ulang meminta konfirmasi.
3. Pengguna memilih kesulitan atau tanggal bila mode tersebut memerlukannya.
4. Aplikasi memuat puzzle lokal, memulai timer yang sesuai, dan menyimpan progres.

### 5.2 Memainkan puzzle

1. Pengguna memilih sel kosong.
2. Pengguna memilih angka 1–9 melalui papan angka atau tombol keyboard.
3. Angka dimasukkan sebagai jawaban atau, jika mode catatan aktif, sebagai catatan kandidat.
4. Pengguna dapat menghapus isi sel, membatalkan langkah, mengulang langkah, atau meminta petunjuk.
5. Ketika semua sel terisi, aplikasi memeriksa solusi:
   - Jika benar, permainan ditandai selesai dan timer dihentikan.
   - Jika belum benar, konflik ditandai dan permainan tetap berjalan.

### 5.3 Melanjutkan permainan

1. Pengguna menutup atau membuka kembali aplikasi pada perangkat yang sama.
2. Aplikasi memulihkan permainan aktif, catatan, timer, petunjuk, pilihan tema, statistik, dan riwayat undo/redo yang masih berlaku.
3. Jika data lokal rusak atau versinya tidak didukung, aplikasi tidak crash; pengguna diberi penjelasan dan pilihan untuk memulai ulang atau menghapus data permainan yang rusak.

## 6. Kebutuhan fungsional

### FR-01 — Papan Sudoku

- Tampilkan papan 9×9 dengan pemisah visual yang jelas untuk setiap kotak 3×3.
- Pada mode Killer, tampilkan garis putus-putus dan target jumlah di tiap kandang; papan tetap menunjukkan batas kotak 3×3.
- Angka awal dari puzzle harus terlihat berbeda dari angka yang dimasukkan pengguna.
- Saat sel dipilih, tandai sel tersebut, sel lain pada baris/kolom/kotak 3×3 yang sama, serta semua sel pada papan yang berisi angka sama dengan isi sel terpilih. Jika sel kosong dan tidak ada angka keypad yang aktif, sorotan angka sama tidak ditampilkan.
- Saat angka dari keypad dipilih tanpa sel aktif, tandai semua sel pada papan yang berisi angka tersebut dan tandai tombol angka sebagai angka aktif.
- Bedakan secara visual sel terpilih, sel satu baris/kolom/kotak, angka kembar, angka awal, angka pengguna, dan konflik; status tidak boleh bergantung pada warna saja.
- Sel angka awal tidak dapat diubah atau dihapus.
- Sel kosong dapat dipilih melalui klik, sentuhan, atau fokus keyboard yang sesuai platform.

### FR-02 — Input angka

- Sediakan tombol angka 1–9.
- Jika sel yang dapat diedit sedang dipilih, memilih angka keypad atau menekan `1` sampai `9` mengisi/mengganti nilai sel tersebut dan mengaktifkan sorotan angka itu di papan.
- Jika tidak ada sel yang dapat diedit sedang dipilih, memilih angka keypad atau menekan `1` sampai `9` hanya mengaktifkan sorotan semua angka sejenis; nilai papan tidak berubah.
- Memilih sel lain membarui sorotan baris/kolom/kotak dan angka kembar sesuai isi sel tersebut. Angka awal tidak pernah bisa ditimpa.
- Tombol `Backspace` atau `Delete` menghapus isi sel terpilih yang dapat diubah.
- Input angka pada sel kosong mengganti nilai sebelumnya di sel itu.
- Memilih angka pada mode catatan menambah atau menghapus angka tersebut dari catatan kandidat sel. Catatan tidak dihitung sebagai jawaban.
- Tombol angka pada antarmuka menunjukkan jumlah kemunculan angka tersebut yang sudah terisi pada papan; hitungan berada dalam rentang 0–9.

### FR-03 — Pemilihan dan konflik

- Pengguna dapat memilih sel dengan klik/sentuhan atau menavigasi sel memakai tombol panah.
- Semua kemunculan angka yang sama pada papan disorot ketika fokus berada pada sel berisi angka atau angka aktif keypad.
- Sorotan angka kembar tetap terlihat bersamaan dengan sorotan sel terpilih dan baris/kolom/kotak terkait, tetapi setiap jenis sorotan mempunyai tampilan berbeda.
- Jika nilai yang dimasukkan menyebabkan duplikasi pada baris, kolom, atau kotak 3×3, sel yang berkonflik ditandai.
- Penanda konflik diperbarui ketika papan berubah dan tidak menghapus nilai pengguna.
- Tampilkan jumlah kesalahan saat ini dari maksimum tiga.
- Setiap input angka jawaban yang berbeda dari solusi dihitung satu kali; catatan kandidat tidak dihitung. Kesalahan tersimpan pada snapshot dan tidak berkurang oleh undo/redo maupun hapus.
- Kesalahan ketiga langsung mengakhiri semua mode permainan sebagai gagal, menghentikan timer, menyimpan hasil tidak menang, serta menampilkan hasil permainan.
- Penanda benar/salah per sel mengikuti status konflik; jawaban salah terhadap solusi tetap dihitung meskipun tidak membuat duplikasi Sudoku.

### FR-04 — Catatan kandidat

- Sediakan toggle **Catatan** dengan keadaan aktif/nonaktif yang terlihat jelas.
- Catatan kandidat ditampilkan lebih kecil daripada angka jawaban dan dapat memuat beberapa angka 1–9.
- Mengaktifkan mode catatan tidak mengubah angka jawaban yang sudah ada.
- Catatan hanya dapat ditambahkan atau dihapus pada sel kosong atau sel berisi catatan, bukan pada sel angka awal atau sel jawaban.
- Mengisi jawaban menghapus semua catatan pada sel tersebut.

### FR-05 — Undo dan redo

- Setiap perubahan jawaban atau catatan dapat dibatalkan dan diulang.
- Undo/redo bekerja berurutan dari perubahan terbaru.
- Langkah yang tidak mengubah papan tidak menambah riwayat.
- Setelah pengguna membuat perubahan baru setelah undo, langkah redo yang lebih lama dihapus.
- Undo/redo tidak dapat mengubah sel angka awal.

### FR-06 — Petunjuk

- Tombol **Petunjuk** meminta konfirmasi sebelum digunakan.
- Setelah dikonfirmasi, satu sel kosong dipilih dan diisi dengan angka dari solusi.
- Petunjuk menghapus catatan sel tersebut, menambah penghitung petunjuk satu kali, dan tercatat dalam undo.
- Jika tidak ada sel kosong, tombol petunjuk dinonaktifkan.
- Petunjuk tidak mengungkap solusi keseluruhan.

### FR-07 — Tingkat kesulitan dan permainan baru

- Classic menyediakan Mudah, Sedang, Sulit, Ahli, Master, dan Ekstrem.
- Killer menyediakan Mudah, Sedang, Sulit, dan Ahli.
- Buat puzzle baru on-demand untuk mode dan tingkat kesulitan yang dipilih; jangan bergantung pada katalog statis sebagai sumber utama puzzle.
- Setiap hasil generasi menyimpan seed, versi algoritma, fingerprint puzzle, dan rating kesulitan agar sesi dapat dipulihkan serta duplikat lokal dapat dihindari.
- Tingkat kesulitan yang dipilih ditampilkan selama permainan.
- Permainan baru mengatur ulang papan, timer, penghitung petunjuk, dan riwayat undo/redo.
- Jika permainan aktif belum selesai, minta konfirmasi sebelum progres diganti. Batalkan konfirmasi berarti keadaan permainan tidak berubah.

### FR-08 — Pemeriksaan dan penyelesaian

- Penyelesaian diperiksa setelah setiap perubahan jawaban yang menghasilkan papan penuh.
- Permainan hanya selesai jika seluruh isi papan sama dengan solusi puzzle.
- Jika papan penuh tetapi belum benar, tandai sel yang salah, berikan pesan singkat agar pengguna memeriksa kembali, dan lanjutkan timer.
- Jika jawaban benar, tampilkan keadaan selesai, hentikan timer, dan tampilkan waktu serta jumlah petunjuk.
- Sesudah selesai, pengguna dapat memulai permainan baru. Papan yang selesai tidak dapat diedit.

### FR-09 — Timer

- Timer menampilkan durasi dalam format `MM:SS`; untuk durasi lebih dari 59 menit gunakan `HH:MM:SS`.
- Timer durasi dimulai saat permainan baru dan dipulihkan saat aplikasi dibuka kembali.
- Timer berhenti ketika permainan selesai.
- Di desktop, timer durasi terus berjalan ketika jendela hanya kehilangan fokus atau dipin di atas aplikasi lain; di Android timer durasi berjalan hanya di foreground. Timer dijeda saat aplikasi ditutup atau prosesnya suspended.
- Tantangan Waktu menyediakan hitung mundur 5, 10, atau 15 menit. Di desktop hitung mundur terus berjalan selama aplikasi terbuka, termasuk saat fokus berpindah; di Android hitung mundur dijeda saat aplikasi masuk latar. Jika aplikasi ditutup, simpan sisa waktu dan lanjutkan dari sana ketika dibuka kembali.
- Ketika mencapai nol, percobaan ditandai berakhir, progres dan hasil dicatat, dan papan menjadi hanya-baca.

### FR-10 — Penyimpanan lokal

- Simpan keadaan permainan aktif secara otomatis setelah setiap perubahan permainan.
- Simpan minimal: versi skema, mode, ID puzzle, seed, versi algoritma generator, tanggal harian jika ada, tingkat kesulitan/rating, puzzle dan solusi snapshot, kandang Killer, jawaban, catatan, timer, jumlah petunjuk, status selesai, serta riwayat undo/redo yang diperlukan.
- Simpan statistik, tanggal penyelesaian harian, koleksi yang dibuka, seed dan urutan Petualangan Kota, level/keping gambar yang terbuka per kota, achievement kota, dan preferensi tema secara lokal di perangkat.
- Simpan fingerprint 1.000 puzzle terakhir per mode/kesulitan untuk deduplikasi lokal; hapus entri tertua setelah batas tercapai.
- Gunakan basis data SQLite lokal pada direktori data privat aplikasi; perubahan progres dan statistik harus ditulis secara konsisten serta memiliki versi migrasi skema.
- Data tidak dikirim ke server dan tetap tersedia setelah aplikasi ditutup atau perangkat dimulai ulang.
- Kegagalan penyimpanan harus ditangani dengan pesan yang jelas; permainan tetap dapat dimainkan selama aplikasi terbuka.
- Data lama dengan versi skema yang tidak didukung tidak boleh menyebabkan aplikasi gagal dimuat.

### FR-11 — Daily Challenge dan arsip

- Tampilkan satu puzzle Classic harian berdasarkan tanggal lokal perangkat.
- Sediakan kalender arsip untuk memilih tanggal sejak tanggal rilis pertama aplikasi hingga hari ini; tanggal mendatang dinonaktifkan.
- Buat seed harian deterministik dari tanggal ISO, mode, dan `generatorVersion`, sehingga tanggal yang sama menghasilkan puzzle sama pada versi generator yang sama.
- Simpan snapshot puzzle harian yang telah dibuka bersama tanggal dan versi algoritma agar progres bisa dilanjutkan; arsip yang belum dibuka dapat diregenerasi dengan versi algoritma yang sesuai.
- Pertahankan generator versi lama atau data hasilnya agar puzzle arsip tidak berubah setelah pembaruan algoritma.
- Tanggal selesai dan belum dimainkan dibedakan dengan teks/ikon, bukan warna saja. Catat rangkaian harian secara lokal.

### FR-12 — Killer Sudoku

- Buat puzzle Killer secara on-demand dari solusi Sudoku lengkap, lalu bentuk kandang-kandang tersambung ortogonal dan hitung target jumlahnya dari solusi.
- Setiap kandang memiliki jumlah target dan pemetaan sel yang divalidasi setelah puzzle dibuat.
- Angka dalam setiap kandang tidak boleh berulang dan jumlahnya harus sama dengan target.
- Kandang menutupi seluruh 81 sel tepat satu kali dan setiap puzzle juga memenuhi aturan Classic.
- Konflik kandang ditampilkan bersama konflik baris, kolom, dan kotak 3×3.
- Pemenuhan aturan Killer dan solusi tetap diperiksa meskipun angka pengguna sebelumnya keliru.

### FR-13 — Algoritma generator dan klasifikasi kesulitan

- Jalankan generator di backend Rust Tauri atau worker non-UI agar pencarian tidak membekukan tampilan; dukung pembatalan generasi.
- Untuk Classic:
  1. Buat grid solusi valid dengan randomized backtracking dan urutan kandidat yang diacak memakai seed; legalitas grid wajib diverifikasi terhadap aturan baris, kolom, dan kotak 3×3.
  2. Acak urutan sel, lalu hapus petunjuk satu per satu. Untuk setiap penghapusan, jalankan solver yang menghitung solusi hingga batas dua; pertahankan penghapusan hanya jika tepat satu solusi tersisa.
  3. Nilai puzzle memakai solver logika. Ulangi kandidat sampai rating masuk rentang kesulitan yang diminta.
- Untuk Killer:
  1. Buat grid solusi Classic dengan proses yang sama.
  2. Partisi 81 sel menjadi kandang tersambung ortogonal, tanpa angka berulang dalam satu kandang; hitung target tiap kandang dari solusi.
  3. Validasi solusi unik dengan solver Killer yang menerapkan aturan Classic dan jumlah kandang; rating memakai solver yang sama dengan tambahan deduksi kandang.
- Klasifikasi Classic: **Mudah** hanya perlu single; **Sedang** dapat memerlukan locked candidates dan pasangan; **Sulit** dapat memerlukan triplet dan X-Wing; **Ahli** dapat memerlukan XY-Wing atau coloring; **Master** dapat memerlukan Swordfish atau rantai; **Ekstrem** dapat memerlukan rantai lanjutan atau pencarian terbatas. Katalog teknik dan bobot rating harus terdokumentasi serta diuji dengan puzzle contoh.
- Klasifikasi Killer memakai empat tingkat Mudah–Ahli dengan kompleksitas solver yang meningkat; rating mempertimbangkan teknik Classic dan deduksi kandang, bukan jumlah sel/kandang saja.
- Batasi waktu dan jumlah percobaan generator. Jika target rating tidak ditemukan, hentikan dengan pesan dan opsi coba lagi—jangan menurunkan kesulitan diam-diam.
- Simpan fingerprint puzzle dan cek terhadap setidaknya 1.000 hasil terbaru untuk mode/kesulitan itu. Jika duplikat, generate dengan seed berbeda. Untuk Killer, fingerprint mencakup grid awal dan susunan kandang.
- Perubahan algoritma menaikkan `generatorVersion`; seed dan versi lama harus tetap bisa mereproduksi Daily Challenge dan sesi tersimpan, atau simpan snapshot lengkap puzzle tersebut.
- Angka jumlah petunjuk awal bukan satu-satunya penentu kesulitan. Generator wajib memverifikasi solusi unik dan klasifikasi sebelum puzzle dimainkan.

### FR-14 — Koleksi Kartu, Petualangan Kota, dan Turnamen Lokal

- Sediakan minimal satu paket Koleksi Kartu dan 50 story Petualangan Kota yang sepenuhnya tersedia offline sejak instalasi (termasuk metadata/seed recipe dan generator lokal).
- Koleksi Kartu memiliki sedikitnya 10 puzzle dan memberi satu ilustrasi orisinal saat seluruh set selesai.
- Petualangan Kota memiliki 50 kota terkenal; setiap kota memiliki tepat 50 puzzle Classic. Urutan kota dan urutan puzzle per kota diacak sekali per instalasi dari seed lokal dan disimpan agar tetap sama setelah restart.
- Setiap kota memiliki satu ilustrasi 2D orisinal yang menampilkan landmark ikonik. Gambar ditutup 50 keping interaktif (10×5) yang juga berfungsi sebagai tombol level 1–50; pengguna bebas memilih keping mana pun untuk diselesaikan, setiap keping yang selesai membuka potongan gambarnya sendiri, dan seluruh 50 keping yang selesai membuka seluruh gambar serta achievement kota. Story berikutnya terbuka sesuai urutan kota tersimpan.
- Seluruh 2.500 recipe puzzle Classic, ilustrasi, manifest, dan metadata achievement dibundel; grid puzzle direproduksi/dibuat offline dari seed dan snapshot disimpan ketika level dibuka. Tidak diperlukan jaringan untuk membuka atau memainkan konten.
- Turnamen Lokal memiliki tiga puzzle Classic per turnamen, menghitung hasil dari penyelesaian, waktu, dan petunjuk; medali ditentukan secara lokal dengan batas skor yang tetap dan terdokumentasi.
- Sebelum membuat turnamen, pemain memilih satu tingkat kesulitan; ketiga ronde memakai tingkat itu. Rumus dan batas medali mengikuti keputusan produk §4 butir 25.
- Setiap turnamen membuat tiga puzzle Classic dengan seed turnamen yang tersimpan sehingga rangkaian tersebut dapat dipulihkan.
- Semua ilustrasi, judul, teks, achievement, dan aturan skor dibuat orisinal; jangan menyalin materi Sudoku.com.

### FR-15 — Statistik dan tema

- Statistik lokal minimal mencakup jumlah permainan selesai per mode/kesulitan, waktu terbaik, total waktu bermain, jumlah petunjuk, tanggal dan rangkaian Daily Challenge, serta level dan achievement Petualangan Kota.
- Statistik tidak mencakup data pengguna lain atau papan peringkat.
- Pengguna dapat memilih tema Terang, Gelap, atau Ikuti Sistem; pilihan tersimpan lokal.
- Perubahan tema tidak mengubah keadaan permainan atau kontras/aksesibilitas kontrol.

### FR-16 — Jendela desktop yang fleksibel

- Pada Windows, Linux, dan macOS, pengguna dapat mengubah ukuran jendela, memaksimalkan/memulihkan, masuk/keluar layar penuh, serta mengaktifkan/menonaktifkan **Selalu di atas**.
- Sediakan kontrol Selalu di atas yang terlihat dengan keadaan aktif/nonaktif yang akurat; default nonaktif.
- Tata letak permainan menyesuaikan ukuran jendela. Pada ukuran kecil, papan tetap dapat digunakan dan kontrol penting tetap terlihat atau mudah dijangkau.
- Simpan ukuran, posisi, status maximized/fullscreen, dan status Selalu di atas ketika aplikasi ditutup. Saat dibuka kembali, pulihkan hanya keadaan yang masuk akal untuk monitor aktif.
- Jika sistem operasi/window manager menolak perubahan Selalu di atas atau ukuran jendela, tampilkan status/error yang jelas dan pertahankan keadaan aplikasi yang valid.
- Fitur ini adalah jendela aplikasi biasa yang dapat dipin, bukan overlay transparan yang menangkap input di aplikasi lain.
- Di Android, tampilkan permainan responsif dalam jendela aplikasi biasa; Selalu di atas tidak tersedia dan aplikasi tidak meminta izin tampil di atas aplikasi lain.

## 7. Kebutuhan antarmuka dan aksesibilitas

- Gunakan bahasa Indonesia untuk seluruh teks antarmuka MVP, termasuk pesan error, dialog, kalender, dan statistik.
- Buat tampilan asli dengan gaya minimalis; gunakan susunan papan dan kontrol yang beradaptasi pada Android portrait/landscape serta jendela desktop. Jangan meniru screenshot atau layout Sudoku.com.
- Beranda menampilkan tombol lanjutkan permainan, pintasan mode Classic/Killer/Daily/Tantangan Waktu, akses Koleksi Kartu/Petualangan Kota/Turnamen, serta pintasan statistik dan pengaturan.
- Layar permainan menampilkan mode/kesulitan, timer atau hitung mundur yang relevan, papan, status konflik, dan kontrol Catatan, Undo, Redo, Hapus, Petunjuk, serta keypad angka. Susun kontrol agar papan tetap nyaman digunakan di layar ponsel.
- Pada desktop, tampilkan kontrol jendela native/terlihat untuk layar penuh dan Selalu di atas. Tata letak harus tetap berguna saat diperkecil ke ukuran minimum dan tidak meniru chrome atau susunan visual produk referensi.
- Layar Daily menyediakan kalender arsip dan rentang tanggal yang tersedia. Layar Petualangan Kota menampilkan daftar 50 kota dalam urutan acak tersimpan, progres 0–50 level, keping ilustrasi yang sudah terbuka, dan achievement kota; layar Koleksi Kartu juga menunjukkan progres unlock. Jangan memakai tata letak, ilustrasi, atau teks milik produk referensi.
- Pada Android, papan tetap menjadi fokus utama, kontrol sentuh memiliki area memadai, dan tidak ada gulir horizontal pada lebar 320 px ke atas.
- Pada Windows, Linux, dan macOS, semua kontrol inti dapat dioperasikan dengan mouse dan keyboard serta memiliki indikator fokus terlihat.
- Sel papan harus mempunyai nama aksesibel yang menjelaskan baris, kolom, isi atau keadaan kosong, dan apakah sel terkunci.
- Status konflik, penyelesaian, dan pesan kesalahan tidak boleh disampaikan hanya melalui warna.
- Pastikan kontras teks dan kontrol cukup terbaca; hover bukan satu-satunya cara memahami kontrol.
- Hindari animasi yang menghalangi input; hormati preferensi pengurangan gerakan sistem operasi bila animasi digunakan.

## 8. Kebutuhan nonfungsional

- Aplikasi harus dapat dimainkan tanpa akun dan tanpa mengirim data permainan ke layanan eksternal.
- Semua puzzle, font, ikon, dan aset fitur yang dibutuhkan untuk bermain dibundel; tidak boleh ada permintaan jaringan yang menjadi syarat untuk membuka permainan atau Daily Challenge.
- Input, undo/redo, validasi puzzle, kalender arsip, dan penyimpanan harus berjalan lokal dengan respons langsung pada perangkat yang didukung.
- Setiap puzzle hasil generasi harus lolos pemeriksaan aturan dan keunikan solusi sebelum ditampilkan; paket kurasi divalidasi sebelum rilis.
- Proses generasi dan solver tidak boleh membekukan UI; operasi dapat dibatalkan dan kegagalan dilaporkan, bukan menghasilkan puzzle yang tidak valid.
- Target rilis adalah Android, Windows, Linux, dan macOS melalui Tauri v2. Dukungan versi OS minimum dicatat di README setelah toolchain build dipilih.
- Tidak menyimpan data pribadi; data yang disimpan hanya keadaan permainan.
- Pengujian build perlu mencakup tiap target platform; build Linux dibuat pada lingkungan Linux yang kompatibel, dan build Android menggunakan toolchain Android yang diperlukan Tauri.

## 9. Model data produk

### Puzzle hasil generator atau kurasi

- `id`: ID stabil dan unik.
- `source`: `generated` atau `curated`.
- `mode`: `classic` atau `killer`.
- `difficulty`: `easy`, `medium`, `hard`, `expert`, `master`, atau `extreme` sesuai mode.
- `seed` dan `generatorVersion`: wajib untuk puzzle hasil generator; memungkinkan reproduksi dan arsip harian stabil.
- `difficultyRating`: rating/teknik tertinggi yang dipakai solver untuk menentukan label tingkat.
- `fingerprint`: hash puzzle dan metadata kandang untuk pemeriksaan duplikat lokal.
- `puzzle`: 81 digit dalam urutan baris, dengan `0` berarti sel kosong.
- `solution`: 81 digit dalam urutan baris.
- `cages` (Killer): daftar target jumlah dan koordinat sel dalam kandang.
- `packId` dan metadata tanggal/collection bila puzzle berasal dari paket khusus.

Validasi setiap puzzle yang dihasilkan maupun dikurasi:

1. Puzzle dan solusi masing-masing tepat 81 digit, hanya berisi `0`–`9`.
2. Solusi tidak mengandung `0` dan memenuhi aturan Sudoku.
3. Setiap angka nonnol pada puzzle sama dengan angka di posisi yang sama pada solusi.
4. Puzzle memiliki tepat satu solusi.
5. Sel awal tidak dapat diedit melalui interaksi pengguna.
6. Untuk Killer, setiap kandang berisi sel yang valid, tidak tumpang tindih, jumlah target konsisten, dan tidak memiliki angka berulang pada solusi.
7. Untuk Killer, seluruh 81 sel tercakup tepat satu kali oleh kandang dan jumlah target kandang sama dengan 405.
8. Puzzle harian memiliki tanggal, seed, dan versi generator yang konsisten; generasi ulang untuk kombinasi tersebut menghasilkan puzzle/fingerprint yang sama.

### Permainan aktif

- Referensi puzzle, mode, tingkat kesulitan, tanggal atau paket bila relevan.
- Nilai jawaban pengguna dan catatan kandidat per sel.
- Waktu aktif atau sisa hitung mundur dan status permainan.
- Jumlah petunjuk yang digunakan.
- Riwayat langkah untuk undo/redo.
- Versi skema penyimpanan.

### Paket konten lokal

- Paket menyimpan ID/versi, konten Koleksi Kartu, 50 story Petualangan Kota dan 2.500 seed recipe/difficulty, manifest pengacakan, ilustrasi kota orisinal, metadata keping/achievement, dan aturan skor turnamen.
- Aplikasi harus memeriksa versi dan integritas paket sebelum menampilkan konten; paket rusak menghasilkan pesan pemulihan yang jelas.
- Paket konten tidak menjadi batas jumlah puzzle untuk Classic, Killer, Daily Challenge, Tantangan Waktu, atau Turnamen.

## 10. Kriteria penerimaan produk

1. Aplikasi dapat dijalankan sebagai build Tauri pada Android, Windows, Linux, dan macOS, dengan fitur inti yang sama.
2. Classic menyediakan enam tingkat kesulitan dan Killer empat; generator dapat membuat puzzle baru secara on-demand untuk tiap tingkat tanpa daftar puzzle statis sebagai sumber utama.
3. Mode Killer menampilkan target kandang dan menandai kesalahan jumlah/duplikasi kandang.
4. Daily Challenge menghasilkan puzzle deterministik untuk tanggal hari ini; kalender dapat meregenerasi tanggal lampau sejak tanggal rilis tanpa paket harian statis.
5. Mengulangi generasi untuk tanggal dan versi algoritma yang sama menghasilkan puzzle yang sama; pembaruan algoritma tidak mengubah puzzle arsip yang telah ditetapkan.
6. Tantangan Waktu menerima 5, 10, atau 15 menit; ketika hitung mundur habis, permainan berhenti dan hasil lokal tersimpan.
7. Koleksi Kartu, Petualangan Kota, dan Turnamen Lokal tersedia dari beranda, berjalan offline, dan menyimpan progresnya. Petualangan Kota memiliki 50 kota × 50 level; urutan kota dan puzzle acak tersimpan per instalasi; tiap level mengungkap satu keping ilustrasi dan menyelesaikan kota memberi achievement.
8. Sel angka awal tidak dapat diubah; sel kosong menerima angka 1–9 melalui sentuhan pada Android atau mouse/keyboard pada desktop.
9. Memilih sel berisi angka menandai semua angka kembar di papan serta sel-sel pada baris, kolom, dan kotak terkait; memilih angka di keypad tanpa sel aktif menandai semua kemunculan angka itu tanpa mengubah isi papan.
10. Catatan kandidat bisa ditambah/dihapus, tidak dihitung sebagai jawaban, dan dibersihkan ketika jawaban dimasukkan.
11. Undo/redo memulihkan jawaban dan catatan dengan urutan benar; petunjuk mengisi jawaban solusi dan menaikkan jumlah petunjuk tepat satu.
12. Konflik baris, kolom, kotak, dan kandang ditandai tanpa hanya mengandalkan warna atau menghapus angka.
13. Papan penuh yang salah tidak dinyatakan selesai; papan yang cocok dengan solusi menyelesaikan puzzle dan menghentikan timer.
14. Menutup dan membuka ulang aplikasi memulihkan permainan, timer, statistik, koleksi, progres harian, dan tema lokal.
15. Data rusak, versi skema tidak dikenal, dan kegagalan simpan ditangani dengan pesan dan pilihan pemulihan; aplikasi tidak crash.
16. Tema Terang, Gelap, dan Ikuti Sistem tersedia, dan pilihan tetap tersimpan setelah aplikasi dibuka kembali.
17. Android pada viewport 320 px tidak memiliki gulir horizontal untuk alur permainan inti; kontrol desktop dapat digunakan dengan keyboard dan mouse.
18. Semua aktivitas berjalan offline setelah instalasi; pengujian jaringan mengonfirmasi tidak ada permintaan jaringan untuk puzzle, statistik, atau aset inti.
19. Tidak ada layout, ikon, ilustrasi, teks, warna, atau aset yang disalin persis dari Sudoku.com.
20. Generator Classic dan Killer menghasilkan puzzle valid dengan solusi unik untuk seluruh tingkat kesulitan; hasil yang tidak mencapai rating target tidak ditampilkan sebagai tingkat lain.
21. Puzzle acak menyimpan seed dan versi algoritma agar sesi dapat dipulihkan; Daily Challenge menghasilkan fingerprint identik untuk tanggal dan versi yang sama.
22. Fingerprint mencegah pengulangan puzzle terbaru sesuai kebijakan deduplikasi; jika generator kehabisan percobaan, aplikasi memberi pesan dan pilihan coba lagi tanpa membeku.
23. Puzzle hasil generator yang diuji memenuhi tingkat kesulitan berdasarkan solver logika, bukan hanya jumlah angka awal.
24. Pada Windows/Linux/macOS, pengguna dapat resize, maximize/restore, fullscreen, dan toggle Selalu di atas; ukuran minimum awal 400×520 logical pixels tetap mempertahankan papan dan kontrol inti.
25. Jendela yang diperkecil menata ulang antarmuka tanpa menghilangkan kontrol penting; ukuran/posisi/status dipulihkan setelah aplikasi dimulai ulang dan dibawa kembali ke area layar yang terlihat bila monitor berubah.
26. Jika Linux compositor/window manager menolak Selalu di atas, UI menunjukkan bahwa pin tidak tersedia dan tidak menampilkan status aktif palsu.
27. Android tetap responsif tanpa meminta izin overlay atau mencoba memaksa jendela di atas aplikasi lain.

## 11. Skenario uji minimum

- Memulai Classic di keenam kesulitan dan Killer di keempat kesulitan.
- Menghasilkan beberapa puzzle baru per mode/kesulitan dengan seed berbeda; pastikan solusi unik, label rating sesuai teknik solver, dan puzzle teranyar tidak berulang.
- Mengulang generasi dengan seed dan versi algoritma sama untuk memastikan hasil identik; menguji seed Daily untuk tanggal sama pada dua sesi.
- Menguji pembatalan/batas percobaan generator dan memastikan UI tetap responsif tanpa menurunkan kesulitan diam-diam.
- Memastikan angka awal terkunci dan angka pengguna dapat diisi, diganti, serta dihapus pada Android dan desktop.
- Membuat konflik baris, kolom, kotak 3×3, dan kandang Killer, lalu menghilangkannya.
- Memilih sel berisi angka dan memastikan angka kembar, sel terpilih, serta baris/kolom/kotak mendapat sorotan yang berbeda; memilih angka keypad tanpa sel aktif dan memastikan hanya sorotan angka yang berubah.
- Pada desktop, mengubah ukuran jendela hingga minimum, memakai maximize/fullscreen dan Selalu di atas sambil beralih ke aplikasi lain, mematikan pin, lalu memulai ulang untuk menguji pemulihan posisi/ukuran.
- Pada Linux, menguji Selalu di atas pada window manager yang tersedia dan memastikan kegagalan dukungan ditampilkan dengan jelas tanpa mengganggu permainan.
- Pada Android, memastikan tidak ada permintaan izin overlay dan papan menyesuaikan ukuran layar.
- Menambahkan beberapa catatan, menghapus satu catatan, lalu mengisi jawaban.
- Menjalankan beberapa undo/redo termasuk membuat perubahan baru setelah undo.
- Menggunakan petunjuk, membatalkannya, lalu menggunakannya kembali.
- Menyelesaikan puzzle dengan jawaban benar dan mengisi papan penuh dengan jawaban salah.
- Memulai Daily Challenge, membuka tanggal lama sejak tanggal rilis, memastikan tanggal masa depan dinonaktifkan, lalu memeriksa status serta rangkaian harian.
- Mengakhiri Tantangan Waktu melalui penyelesaian dan melalui hitung mundur nol.
- Menguji timer saat fokus desktop berpindah, jendela dipin, aplikasi Android masuk latar, dan aplikasi dibuka kembali; pastikan perilakunya sesuai platform dan sisa waktu pulih.
- Menyelesaikan set Koleksi Kartu, membuka level/kota Petualangan Kota berikutnya, mengungkap keping gambar dan menerima achievement, serta menyelesaikan Turnamen Lokal.
- Menutup lalu membuka ulang aplikasi dan memastikan permainan, tema, timer, serta statistik lokal pulih.
- Menguji data penyimpanan rusak/tidak didukung, kegagalan simpan, dan fungsi inti tanpa jaringan.
- Menguji navigasi keyboard pada desktop, kontrol sentuh pada Android, serta layout Android lebar 320 px.
- Membuat build dan menjalankan smoke test pada masing-masing target platform.

## 12. Batasan dan arahan implementasi untuk AI

- Implementasikan hanya ruang lingkup MVP dan perilaku yang ditetapkan pada dokumen ini, menggunakan Tauri v2.
- Gunakan Vue 3, TypeScript, dan Vite untuk frontend; jangan mengganti framework tanpa persetujuan pengguna.
- Jangan menambahkan akun, server/backend jarak jauh, iklan, telemetri, jaringan wajib, atau dependensi layanan pihak ketiga. Backend lokal Rust untuk Tauri diperbolehkan dan memang menjadi tempat logic domain/generator.
- Jangan menyalin UI atau aset Sudoku.com; gunakan risetnya hanya sebagai referensi fitur dan alur umum, lalu buat visual dan teks produk sendiri.
- Jangan mengubah mode/aturan produk diam-diam. Jika ada konflik teknis, catat hambatan dengan alternatif sebelum mengurangi ruang lingkup.
- Validasi setiap puzzle yang dihasilkan sebelum ditampilkan, dan sediakan pengujian untuk aturan Classic/Killer, keunikan solusi, rating kesulitan, seed/arsip harian, deduplikasi, koleksi, penyimpanan, dan alur penyelesaian.
- Pisahkan puzzle awal yang terkunci dari jawaban pengguna agar nilai awal tidak dapat tertimpa oleh penyimpanan atau undo.
- Selalu tangani input tidak valid dan data lokal yang rusak secara eksplisit; jangan menampilkan status berhasil ketika operasi gagal.
- Gunakan SQLite lokal pada direktori data privat Tauri, sediakan migrasi skema, dokumentasikan lokasi data dan prosedur reset, serta jangan mengirimnya keluar perangkat.
- Dokumentasikan perintah development, test, build Android, build Windows, build Linux, dan build macOS di README.
- Konfigurasikan izin Tauri minimum yang diperlukan untuk kontrol jendela; batasi fitur desktop ke platform desktop dan tangani kegagalan native window API secara eksplisit.

### 12.1 Modularitas dan pemakaian ulang

- Susun frontend berdasarkan fitur dan komponen bersama: `app shell`, `shared UI`, dan modul `Classic`, `Killer`, `Daily`, `Timed`, `Collections`, `Tournament`, `Stats`, serta `Settings`.
- Bangun komponen UI yang dapat dipakai ulang lintas layar, minimal papan Sudoku, sel, keypad angka, pilihan kesulitan, timer, dialog konfirmasi, toolbar aksi, indikator status, dan kontrol tema.
- Papan/sel bersama menerima data papan, jenis mode, status sel, dan metadata kandang melalui props; komponen mengirim event/intent pengguna dan tidak memiliki aturan kemenangan atau solver sendiri.
- Gunakan design tokens dan komponen dasar bersama untuk warna, spacing, tipografi, fokus, dan status agar tampilan konsisten pada seluruh mode dan ukuran jendela.
- Pisahkan logic domain dari tampilan. Buat core Rust yang tidak bergantung pada Vue, Tauri IPC, atau SQLite untuk aturan Sudoku, validasi, solver, generator, rating kesulitan, serta aturan Killer.
- Letakkan Tauri commands sebagai adapter tipis yang memvalidasi input, memanggil use case/domain core, dan mengembalikan DTO bertipe. Jangan menyalin aturan Sudoku/generator ke komponen Vue atau menyebarkan pemanggilan Tauri langsung ke banyak komponen.
- Pisahkan akses SQLite ke lapisan repository/storage dengan migrasi; simpan aturan domain di core, bukan di query SQL atau halaman.
- Semua mode menggunakan satu kontrak data dan layanan domain bersama; mode menambahkan konfigurasi/aturan khusus (mis. kandang Killer), bukan menggandakan papan, keypad, penyimpanan, dan interaksi dasar.
- Definisikan satu sumber tipe/kontrak IPC untuk TypeScript dan Rust atau mekanisme generate binding agar perubahan DTO tidak membuat frontend/backend berbeda.
- Modularitas berarti batas tanggung jawab jelas dan komponen yang benar-benar bisa digunakan ulang; jangan memecah elemen trivial satu-pakai menjadi banyak abstraksi kecil tanpa manfaat.
- Uji core Rust dengan unit/property tests, adapter Tauri dan storage dengan integration tests, serta komponen/interaksi Vue dengan component tests.

### 12.2 Tahapan implementasi dan gerbang rilis

Semua fitur dalam PRD tetap menjadi cakupan produk. Tahapan di bawah membatasi risiko dan menentukan kapan tahap berikutnya boleh dimulai.

#### Tahap 0 — Fondasi dan pembuktian risiko

- Siapkan Tauri v2, Vue 3, TypeScript, Vite, SQLite, batas modul frontend/Rust, dan kontrak IPC.
- Buktikan input papan, penyimpanan/pemulihan, ukuran jendela, fullscreen, serta Selalu di atas pada Linux yang tersedia.
- Buat prototipe generator Classic dan Killer untuk semua tingkat kesulitan; verifikasi solusi unik, klasifikasi rating, reproduksi seed, dan waktu generasi pada perangkat Android serta desktop acuan.
- Gerbang lulus: hasil uji generator, perangkat acuan, target p50/p95 waktu generasi, dan batas percobaan terdokumentasi; tidak ada puzzle yang salah level/solusi ganda; operasi berat tidak membekukan UI. Target waktu ditetapkan berdasarkan benchmark Tahap 0, bukan tebakan. Jika tidak tercapai, revisi model rating/algoritma dan jelaskan dampak sebelum lanjut.

#### Tahap 1 — MVP Classic

- Beranda dan permainan Classic 9×9 dengan enam tingkat, generator on-demand, sorotan angka, konflik, catatan, undo/redo, petunjuk, penyelesaian, timer normal, SQLite, tema, serta jendela desktop fleksibel.
- Gerbang lulus: seluruh kriteria Classic, persistensi, interaksi, aksesibilitas, dan jendela terkait pada bagian 10 lulus.

#### Tahap 2 — Daily Challenge dan Tantangan Waktu

- Seed harian deterministik, kalender arsip lokal, streak, hitung mundur, pemulihan permainan, dan statistik lokal.
- Gerbang lulus: tanggal/versi yang sama mereproduksi puzzle sama; timer berjalan sesuai aturan platform pada FR-09; arsip dan progres bertahan setelah aplikasi dimulai ulang.

#### Tahap 3 — Killer Sudoku

- Generator, solver, validasi kandang, empat tingkat kesulitan, tampilan kandang, dan deduplikasi khusus Killer.
- Gerbang lulus: setiap puzzle valid, unik-solusi, dapat diselesaikan sesuai rating, dan tidak menghambat UI pada Android/desktop acuan.

#### Tahap 4 — Konten lokal

- Koleksi Kartu, Petualangan Kota (50 kota × 50 level dengan urutan acak lokal, ilustrasi landmark 2D dan achievement), dan Turnamen Lokal beserta unlock dan statistik/medali.
- Sebelum implementasi tahap ini, rumus skor turnamen dan batas medali harus ditulis eksplisit serta diuji; jangan mengarang nilai diam-diam.

#### Tahap 5 — Rilis lintas platform

- Build, instalasi, migrasi data, kontrol jendela, input, penyimpanan, dan mode offline diverifikasi pada Android, Windows, Linux, dan macOS.
- Dokumentasikan versi OS minimum, persyaratan toolchain, format installer, dan fitur yang memiliki batasan platform.

### 12.3 Asumsi data dan perilaku yang perlu terlihat

- Data disimpan lokal tanpa cloud backup. Pengguna diberi tahu bahwa menghapus aplikasi/data aplikasi dapat menghapus progres; ekspor/impor save bukan bagian dari MVP.
- Daily Challenge memakai tanggal lokal perangkat; satu tanggal hanya dapat menambah satu penyelesaian streak. Tidak ada anti-cheat karena tidak ada kompetisi online.
- Di desktop, permainan yang terbuka tetap menghitung waktu meski fokus berpindah; di Android, timer permainan dijeda saat aplikasi masuk latar sesuai FR-09.
- Jika generator gagal memenuhi level setelah batas waktu/percobaan, tampilkan pesan dan tombol coba lagi; jangan mengganti level atau menampilkan puzzle tak tervalidasi.

## 13. Definisi selesai

Tahap 1 dianggap sebagai MVP selesai ketika kriteria Classic, persistensi, interaksi, aksesibilitas, dan jendela yang relevan lulus. Produk lengkap dianggap selesai setelah seluruh tahap dan kriteria penerimaan produk terpenuhi, semua mode inti lolos pengujian, target Android/Windows/Linux/macOS diverifikasi melalui build/smoke test, permainan berfungsi tanpa jaringan, dan README menjelaskan penggunaan serta proses build.

## 14. Riset referensi dan batas penggunaan

Riset dilakukan pada 2 Desember 2026 melalui halaman publik:

- [Sudoku.com](https://sudoku.com/) — menu yang terlihat mencantumkan Classic, Killer, Daily Challenges, Postcards, Storybook; tingkat Classic Easy sampai Extreme dan Killer Easy sampai Expert.
- [Daily Sudoku](https://sudoku.com/challenges/daily-sudoku) — menjelaskan pemilihan tanggal melalui kalender dan arsip puzzle harian yang tetap tersedia.
- [Killer Sudoku](https://sudoku.com/killer/) — menjelaskan aturan kandang: jumlah angka sesuai target dan tidak ada angka berulang di dalam kandang.
- Dokumentasi resmi [Tauri v2](https://v2.tauri.app/) melalui Context7 — menyatakan target desktop macOS/Linux/Windows dan mobile Android/iOS.
- [Window Customization Tauri v2](https://v2.tauri.app/learn/window-customization/) — kontrol jendela dan kebutuhan izin capability untuk API window.
- [Dokumentasi Vue 3](https://vuejs.org/guide/quick-start.html) — mendukung pembuatan aplikasi Vue dengan build produksi berbasis toolchain.

Halaman publik yang dapat dibaca tidak menjelaskan seluruh aturan internal Postcards, Storybook, atau Turnamen, dan rendering dinamis situs tidak tersedia penuh saat riset. Karena itu PRD menetapkan perilaku orisinal untuk koleksi dan turnamen lokal, bukan mengklaim menyalin detail internal. Referensi hanya untuk cakupan fitur dan pola penggunaan umum; jangan memakai kode, merek, teks, layout, ikon, atau aset Sudoku.com.
