# Rating Sudoku Classic

Domain Rust memberi rating pada grid parsial yang valid dengan menerapkan
deduksi logika deterministik dalam urutan berikut:

1. Naked single dan hidden single
2. Locked candidate (pointing dan claiming)
3. Naked pair dan hidden pair
4. Naked triple dan hidden triple
5. X-Wing
6. XY-Wing
7. Simple coloring
8. Swordfish
9. Pencarian terbatas, hanya jika teknik logika di atas tidak dapat melanjutkan

Rating ditentukan oleh teknik terberat yang diperlukan solver ini, bukan jumlah
angka awal. Skor adalah jumlah bobot setiap langkah yang diterapkan; skor berguna
untuk membandingkan puzzle dengan versi katalog yang sama, tetapi tidak mengubah
rentang kesulitannya.

| Teknik | Bobot | Tingkat |
| --- | ---: | --- |
| Naked single | 10 | Mudah |
| Hidden single | 12 | Mudah |
| Locked candidate | 30 | Sedang |
| Naked pair | 40 | Sedang |
| Hidden pair | 45 | Sedang |
| Naked triple | 55 | Sulit |
| Hidden triple | 60 | Sulit |
| X-Wing | 80 | Sulit |
| XY-Wing | 100 | Ahli |
| Simple coloring | 110 | Ahli |
| Swordfish | 130 | Master |
| Pencarian terbatas | 200 | Ekstrem |

Pencarian terbatas dibatasi 100.000 node yang dikunjungi dan mengembalikan error
secara eksplisit jika batas terlampaui. Teknik ini menandai puzzle yang
memerlukan pencarian; keunikan solusi tetap diperiksa terpisah oleh solver
penghitung solusi sebelum puzzle hasil generator diterima.

Fixture tes di `src/domain/classic_rating.rs` mencakup keenam tingkat. Setiap
fixture diperiksa agar hanya memiliki satu solusi dan teknik tertingginya sesuai
harapan. Generator berating v4 mencoba kandidat seeded sampai batas yang
diminta, menyesuaikan petunjuk tanpa mengubah solusi, dan hanya mengembalikan
puzzle setelah rating tepat cocok. Jika petunjuk dihapus, keunikan dicek ulang;
jika petunjuk ditambah, nilainya diambil dari solusi yang sama. Seed kandidat
akhir dapat dipakai untuk mereproduksi puzzle secara langsung. Batas percobaan
yang habis dilaporkan sebagai kegagalan, bukan sebagai rating yang lebih mudah.
