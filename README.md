# mySudoku

Aplikasi Sudoku offline-first untuk Android dan desktop. Spesifikasi produk ada di [PRD.md](./PRD.md), daftar progres di [IMPLEMENTATION_CHECKLIST.md](./IMPLEMENTATION_CHECKLIST.md), dan pedoman AI/developer di [AGENTS.md](./AGENTS.md).

Metode rating: [Classic](./src-tauri/CLASSIC_RATING.md) dan [Killer](./src-tauri/KILLER_RATING.md).

## Status

Implementasi sedang berjalan pada Tahap 0. Kode aplikasi berada langsung di root (`src/` dan `src-tauri/`), tanpa folder `frontend/`.

Struktur frontend ditetapkan ke tiga lapisan:
- `src/app/`: app shell (`AppShell.vue`) dan komposisi root (`App.vue`, `router/`).
- `src/shared/`: komponen dan utilitas bersama lintas fitur (`api/` untuk kontrak `IpcErrorDto` & wrapper error IPC, `ui/` untuk `SudokuBoard`, `SudokuCell`, `NumberPad`, dan `window/` untuk kontrol/geometri jendela desktop).
- `src/features/`: modul fitur (`classic/` dan `killer/` aktif pada Tahap 0; fitur `daily/`, `timed/`, `collections/`, `tournament/`, `stats/`, dan `settings/` ditambahkan saat tahap masing-masing dikerjakan).

Generator Classic dan Killer seeded memiliki rating yang menargetkan tingkat dan pemeriksaan solusi unik; seed kandidat dapat dipakai untuk reproduksi. Laboratorium internal menyediakan pilihan tingkat, seed acak perangkat, pembatalan generasi, dan kontrol jendela desktop. Penyimpanan progres SQLite saat ini hanya mendukung Classic; layar laboratorium bukan UI produk final.

## Prasyarat

- Node.js `^22.18.0` atau `>=24.12.0` dan npm.
- Rust stable.
- Linux desktop: WebKitGTK 4.1, GTK 3, dan librsvg.
- Android: Android Studio/SDK, Android NDK, JDK, serta target Rust Android yang diperlukan Tauri. Versi OS/toolchain minimum untuk rilis belum ditetapkan.

## Development

```sh
npm install
npm run tauri:dev
```

Jalankan frontend di browser untuk pekerjaan UI saja:

```sh
npm run dev
```

Perintah generator memakai Tauri IPC; browser biasa tidak memiliki backend native tersebut.

## Test dan pemeriksaan

```sh
npm run test:unit -- --run
npm run lint
npm run build
```

Tes Rust domain:

```sh
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml
cargo check --manifest-path src-tauri/Cargo.toml
```

Benchmark generator release di desktop:

```sh
MY_SUDOKU_BENCH_MODE=all \
MY_SUDOKU_BENCH_SAMPLES=20 \
MY_SUDOKU_CLASSIC_MAX_ATTEMPTS=1000 \
MY_SUDOKU_KILLER_MAX_ATTEMPTS=200 \
cargo run --manifest-path src-tauri/Cargo.toml --release --example generator_benchmark
```

`MY_SUDOKU_BENCH_MODE` menerima `classic`, `killer`, atau `all`. Benchmark mencetak jumlah sukses/gagal, p50/p95, seed hasil, dan jumlah percobaan; gunakan perangkat target saat menetapkan batas produksi.

## Build platform

Jalankan build pada host/toolchain yang sesuai untuk setiap platform dan verifikasi output sebelum rilis.

```sh
npm run tauri:build          # Linux, Windows, atau macOS pada host yang sesuai
npm run tauri:android:init   # inisialisasi proyek native Android satu kali
npm run tauri:android:build
```

Build Android/Windows/macOS dan smoke test lintas platform belum diverifikasi. Lengkapi prasyarat platform dan catat hasilnya di checklist sebelum menyatakan rilis siap.
