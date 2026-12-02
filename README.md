# mySudoku

Aplikasi Sudoku offline-first untuk Android dan desktop. Spesifikasi produk ada di [PRD.md](./PRD.md), daftar progres di [IMPLEMENTATION_CHECKLIST.md](./IMPLEMENTATION_CHECKLIST.md), dan pedoman AI/developer di [AGENTS.md](./AGENTS.md).

## Status

Implementasi sedang berjalan pada Tahap 0. Kode aplikasi berada langsung di root (`src/` dan `src-tauri/`), tanpa folder `frontend/`. Saat ini tersedia fondasi Tauri v2 + Vue 3 + TypeScript, generator Classic berbasis seed, generator Killer seeded dengan pemeriksaan solusi unik, validasi kandang, DTO IPC, dan layar laboratorium internal untuk kedua mode. Tingkat kesulitan belum diklasifikasikan; penyimpanan progres baru terhubung untuk Classic; layar laboratorium bukan UI produk final.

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
cd src-tauri
cargo fmt -- --check
cargo test
cargo check
```

## Build platform

Jalankan build pada host/toolchain yang sesuai untuk setiap platform dan verifikasi output sebelum rilis.

```sh
npm run tauri:build          # Linux, Windows, atau macOS pada host yang sesuai
npm run tauri:android:init   # inisialisasi proyek native Android satu kali
npm run tauri:android:build
```

Build Android/Windows/macOS dan smoke test lintas platform belum diverifikasi. Lengkapi prasyarat platform dan catat hasilnya di checklist sebelum menyatakan rilis siap.
