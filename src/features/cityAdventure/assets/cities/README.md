# Ilustrasi Petualangan Kota

Letakkan 50 ilustrasi final dalam format **WebP** di folder ini. Nama file harus sama persis dengan ID kota pada `src/features/cityAdventure/api/cityStories.ts`, misalnya `jakarta.webp`, `tokyo.webp`, dan `new-york.webp`.

## Spesifikasi gambar

- Satu gambar unik per kota; landmark kota harus langsung dikenali. Jangan hanya memakai satu gambar generik dengan warna berbeda.
- Ukuran kanvas **640×400 px**, aspect ratio **8:5 (1.6:1)**, orientasi landscape. Jangan menyertakan UI editor, garis seleksi, margin workspace, atau background di luar kanvas.
- Gaya ilustrasi raster 2D editorial yang orisinal, hangat, bersih, mudah dikenali, detail sedang, dengan suasana kota/skyline sebagai konteks dan landmark sebagai fokus.
- Sisakan area aman sekitar 5% di tepi; jangan memotong landmark utama.
- Tanpa tulisan, label, huruf, angka, watermark, logo, frame, grid, atau tile puzzle. Overlay 10×5 dibuat oleh aplikasi; gambar harus utuh tanpa kepingan.
- Simpan sebagai WebP lossy kualitas 88–92 atau lossless bila ukurannya tetap wajar; target maksimal 200 KB per file. Tidak ada dependensi jaringan.

## Prompt untuk AI pembuat gambar

Jalankan prompt **satu kota per satu permintaan**, lalu ekspor/download sebagai WebP. Berikan nama file yang tercantum di roster.

```text
Buat ilustrasi raster 2D orisinal untuk mode Sudoku offline mySudoku. Kota: {NAMA KOTA}, negara: {NEGARA}. Tampilkan landmark ikonik ini secara jelas dan mudah dikenali: {LANDMARK}. Buat satu adegan kota yang khas (skyline/arsitektur/alam sekitar sebagai konteks), dengan landmark dominan dan komposisi seimbang. Gaya editorial 2D hangat, bersih, ramah, bentuk rapi dan warna khas kota; setiap kota harus memiliki komposisi serta karakter visualnya sendiri, bukan template sama yang hanya diganti warna. Kanvas landscape tepat 640×400 px (aspect ratio 8:5 atau 1.6:1), landmark berada dalam safe area 5% dari tepi. Jangan tampilkan tulisan, label, huruf, angka, watermark, logo, bingkai, garis seleksi editor, grid, atau keping puzzle. Gambar harus penuh sampai tepi kanvas, tanpa workspace di luar gambar. Hasil akhir untuk diekspor sebagai WebP, nama file {ID-KOTA}.webp. Buat interpretasi orisinal; jangan menyalin ilustrasi/karya berhak cipta.
```

Contoh Jakarta: `{NAMA KOTA}=Jakarta`, `{NEGARA}=Indonesia`, `{LANDMARK}=Monumen Nasional (Monas)`, `{ID-KOTA}=jakarta`.

### Periksa hasil sebelum menyimpan

1. Crop/export hanya area gambar; pastikan rasio 8:5 (640×400), bukan area workspace editor.
2. Pastikan landmark tidak terpotong dan tidak ada grid/teks.
3. Konversi/export ke WebP dan simpan langsung ke folder ini dengan nama tepat.
4. Buka file hasil dan periksa ukuran serta kualitasnya sebelum dimasukkan ke paket.

## Roster dan nama file

| No. | File | Kota | Negara | Landmark utama |
|---:|---|---|---|---|
| 01 | `jakarta.webp` | Jakarta | Indonesia | Monumen Nasional (Monas) |
| 02 | `tokyo.webp` | Tokyo | Jepang | Tokyo Tower |
| 03 | `kyoto.webp` | Kyoto | Jepang | Kiyomizu-dera |
| 04 | `seoul.webp` | Seoul | Korea Selatan | N Seoul Tower |
| 05 | `beijing.webp` | Beijing | Tiongkok | Kota Terlarang |
| 06 | `shanghai.webp` | Shanghai | Tiongkok | Oriental Pearl Tower |
| 07 | `hong-kong.webp` | Hong Kong | Tiongkok | Victoria Harbour |
| 08 | `singapore.webp` | Singapura | Singapura | Marina Bay Sands |
| 09 | `bangkok.webp` | Bangkok | Thailand | Wat Arun |
| 10 | `hanoi.webp` | Hanoi | Vietnam | Pagoda Satu Pilar |
| 11 | `ho-chi-minh-city.webp` | Ho Chi Minh City | Vietnam | Pasar Bến Thành |
| 12 | `manila.webp` | Manila | Filipina | Intramuros |
| 13 | `kuala-lumpur.webp` | Kuala Lumpur | Malaysia | Menara Kembar Petronas |
| 14 | `delhi.webp` | New Delhi | India | India Gate |
| 15 | `jaipur.webp` | Jaipur | India | Hawa Mahal |
| 16 | `dubai.webp` | Dubai | Uni Emirat Arab | Burj Khalifa |
| 17 | `istanbul.webp` | Istanbul | Turki | Hagia Sophia |
| 18 | `cairo.webp` | Kairo | Mesir | Piramida Giza |
| 19 | `marrakech.webp` | Marrakesh | Maroko | Masjid Koutoubia |
| 20 | `nairobi.webp` | Nairobi | Kenya | KICC |
| 21 | `cape-town.webp` | Cape Town | Afrika Selatan | Table Mountain |
| 22 | `london.webp` | London | Britania Raya | Big Ben |
| 23 | `paris.webp` | Paris | Prancis | Menara Eiffel |
| 24 | `rome.webp` | Roma | Italia | Colosseum |
| 25 | `venice.webp` | Venesia | Italia | Jembatan Rialto |
| 26 | `barcelona.webp` | Barcelona | Spanyol | Sagrada Família |
| 27 | `madrid.webp` | Madrid | Spanyol | Istana Kerajaan Madrid |
| 28 | `amsterdam.webp` | Amsterdam | Belanda | Rumah Kanal |
| 29 | `berlin.webp` | Berlin | Jerman | Gerbang Brandenburg |
| 30 | `prague.webp` | Praha | Ceko | Jembatan Charles |
| 31 | `vienna.webp` | Wina | Austria | Katedral Santo Stefanus |
| 32 | `athens.webp` | Athena | Yunani | Parthenon |
| 33 | `lisbon.webp` | Lisbon | Portugal | Menara Belém |
| 34 | `moscow.webp` | Moskow | Rusia | Katedral Santo Basil |
| 35 | `st-petersburg.webp` | Saint Petersburg | Rusia | Museum Hermitage |
| 36 | `copenhagen.webp` | Kopenhagen | Denmark | Nyhavn |
| 37 | `oslo.webp` | Oslo | Norwegia | Gedung Opera Oslo |
| 38 | `new-york.webp` | New York | Amerika Serikat | Patung Liberty |
| 39 | `washington-dc.webp` | Washington, D.C. | Amerika Serikat | Gedung Capitol |
| 40 | `san-francisco.webp` | San Francisco | Amerika Serikat | Golden Gate Bridge |
| 41 | `los-angeles.webp` | Los Angeles | Amerika Serikat | Hollywood Sign |
| 42 | `mexico-city.webp` | Mexico City | Meksiko | Angel of Independence |
| 43 | `havana.webp` | Havana | Kuba | El Capitolio |
| 44 | `rio-de-janeiro.webp` | Rio de Janeiro | Brasil | Christ the Redeemer |
| 45 | `buenos-aires.webp` | Buenos Aires | Argentina | Obelisk Buenos Aires |
| 46 | `lima.webp` | Lima | Peru | Basilika Katedral Lima |
| 47 | `cusco.webp` | Cusco | Peru | Machu Picchu |
| 48 | `sydney.webp` | Sydney | Australia | Sydney Opera House |
| 49 | `melbourne.webp` | Melbourne | Australia | Flinders Street Station |
| 50 | `auckland.webp` | Auckland | Selandia Baru | Sky Tower |
