# Rating Killer Sudoku

Rating memvalidasi struktur kandang dan memastikan puzzle memiliki tepat satu
solusi sebelum menerapkan deduksi. Solver mengulang dua kelompok teknik:

1. Enumerasi kombinasi angka yang didukung oleh kandidat Classic, jumlah kandang,
   larangan angka berulang di kandang, dan peer Sudoku.
2. Teknik logika Classic sesuai katalog di [CLASSIC_RATING.md](./CLASSIC_RATING.md).
3. Pencarian terbatas sebagai penanda ketika deduksi di atas tidak dapat lanjut.

Tingkat mengikuti teknik tertinggi yang diperlukan; jumlah kandang atau petunjuk
tidak dipakai sebagai pengganti rating.

| Teknik | Bobot | Tingkat |
| --- | ---: | --- |
| Single | 12 | Mudah |
| Kombinasi kandang | 35 | Sedang |
| Locked candidate | 40 | Sedang |
| Pair | 50 | Sedang |
| Triple | 65 | Sulit |
| X-Wing | 85 | Sulit |
| XY-Wing atau simple coloring | 110 | Sulit |
| Swordfish | 140 | Ahli |
| Pencarian terbatas | 200 | Ahli |

Generator berating v3 mempertahankan solusi dan kandang, serta menambah atau
menghapus petunjuk dengan pemeriksaan keunikan sampai rating yang diminta
tercapai. Batas percobaan yang habis menghasilkan error eksplisit. Seed kandidat
akhir dan fingerprint dapat dipakai untuk mereproduksi serta mengidentifikasi
puzzle.
