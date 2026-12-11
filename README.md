# mySudoku

Aplikasi Sudoku offline-first untuk Android, Windows, Linux, dan macOS menggunakan **Tauri v2**, **Vue 3**, **TypeScript**, dan **Vite**. Spesifikasi produk ada di [PRD.md](./PRD.md), daftar progres di [IMPLEMENTATION_CHECKLIST.md](./IMPLEMENTATION_CHECKLIST.md), dan pedoman AI/developer di [AGENTS.md](./AGENTS.md).

Metode rating logika: [Classic](./src-tauri/CLASSIC_RATING.md) dan [Killer](./src-tauri/KILLER_RATING.md).

Ikon aplikasi orisinal bersumber dari [app-icon.svg](./src-tauri/icons/app-icon.svg). Format PNG, ICO, ICNS, dan aset mipmap Android dihasilkan dengan `npx tauri icon src-tauri/icons/app-icon.svg --output src-tauri/icons`.

## Status

Implementasi fitur inti **Tahap 0–4** sudah aktif:
- `src/app/`: app shell (`AppShell.vue`) dan komposisi root (`App.vue`, `router/`).
- `src/shared/`: komponen UI bersama (`SudokuBoard`, `SudokuCell`, `NumberPad`, `ActionToolbar`, `ConfirmDialog`, `GameResultDialog`, `StatusBanner`, `DifficultyPicker`, `GameTimer`, `ThemeSelector`), wrapper error IPC (`api/`), tema (`theme/`), timer lintas platform (`timer/`), dan kontrol/geometri jendela desktop (`window/`).
- `src/features/`: modul fitur `home`, `classic`, `killer`, `daily`, `timed`, `collections`, `cityAdventure`, `tournament`, `stats`, dan `settings`.
- `src-tauri/src/`: domain core murni (`domain/`), Tauri commands tipis (`commands/`), dan penyimpanan SQLite lokal dengan migrasi (`storage/`).

## Prasyarat, versi minimum, installer, dan batasan platform

| Platform | Target OS minimum (acuan Tauri v2) | Toolchain & dependensi | Format installer / paket | Batasan fitur |
| --- | --- | --- | --- | --- |
| **Linux** *(terverifikasi)* | Distro Linux modern dengan GTK 3 & WebKitGTK 4.1 | Node.js `^22.18.0` / `>=24.12.0`, Rust `>=1.92`, `webkit2gtk-4.1`, `gtk3`, `librsvg` | Binary ELF (`--no-bundle`), `.deb`, `.rpm`, `.AppImage` | **Selalu di atas** bergantung pada WM/compositor (teruji pada X11/X-Cinnamon; jika ditolak, UI menampilkan error jujur) |
| **Windows** | Windows 10 / 11 (WebView2) | Node.js, Rust `stable`, MSVC Build Tools, WebView2 | `.msi` (WiX) / `.exe` (NSIS) | Belum diverifikasi pada host Windows |
| **macOS** | macOS 10.15+ (WKWebView) | Node.js, Rust `stable`, Xcode Command Line Tools | `.app` / `.dmg` | Belum diverifikasi pada host macOS |
| **Android** | Android 7.0+ (API 24+, standar Tauri v2) | Android Studio/SDK, Android NDK, JDK 17+, target Rust Android (`aarch64`, `armv7`, `i686`, `x86_64`) | `.apk` / `.aab` | Kontrol jendela desktop (`Selalu di atas`, maximize, fullscreen) disembunyikan & izin `core:window` dibatasi hanya ke desktop; timer dijeda saat masuk latar |

> **Catatan izin Tauri:** Izin minimum lintas platform ditempatkan di `src-tauri/capabilities/default.json`, sedangkan izin kontrol jendela (`core:window:allow-*`) dipisah ke `src-tauri/capabilities/desktop-window.json` dengan cakupan platform `["linux", "macOS", "windows"]`.

## Development

```sh
npm install
npm run tauri:dev
```

Untuk pekerjaan UI tanpa backend native Rust:

```sh
npm run dev
```

*(Perintah generator, penyimpanan SQLite, dan kontrol jendela desktop memakai Tauri IPC dan tidak aktif di browser biasa.)*

## Test, lint, sinkronisasi DTO, dan benchmark

```sh
npm run lint
npm run build
npm run test:unit -- --run
```

Pemeriksaan Rust, domain, dan generator:

```sh
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
```

Sinkronisasi binding DTO Rust → TypeScript (`ts-rs`):

```sh
npm run sync:types
```

Benchmark generator release di desktop:

```sh
MY_SUDOKU_BENCH_MODE=all \
MY_SUDOKU_BENCH_SAMPLES=20 \
MY_SUDOKU_CLASSIC_MAX_ATTEMPTS=1000 \
MY_SUDOKU_KILLER_MAX_ATTEMPTS=200 \
cargo run --manifest-path src-tauri/Cargo.toml --release --example generator_benchmark
```

`MY_SUDOKU_BENCH_MODE` menerima `classic`, `killer`, atau `all`.

CLI simulasi pemain Classic (terminal interaktif; indeks baris/kolom 1–9):

```sh
cargo run --manifest-path src-tauri/Cargo.toml --release --example sudoku_cli -- play master 42
```

Perintah di prompt: `set <baris> <kolom> <angka>`, `erase <baris> <kolom>`, `hint`, `check`, `undo`, `redo`, `show`, `quit`.

## Build platform

Jalankan pada host/toolchain masing-masing platform:

- **Linux:**
  ```sh
  npm run tauri:build              # menghasilkan paket installer (.deb/.rpm/.AppImage jika bundler tersedia)
  npm run tauri:build -- --no-bundle  # menghasilkan binary release di src-tauri/target/release/my-sudoku
  ```
- **Windows (pada Windows):**
  ```sh
  npm run tauri:build
  ```
- **macOS (pada macOS):**
  ```sh
  npm run tauri:build
  ```
- **Android (setelah Android SDK, NDK, JDK, dan target Rust Android terpasang):**
  ```sh
  rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
  npm run tauri:android:init   # inisialisasi proyek native Android satu kali
  npm run tauri:android:build
  ```

### GitHub Actions release

Workflow `.github/workflows/release.yml` membangun dan melampirkan installer untuk seluruh target ketika tag versi `v*` didorong, misalnya `v0.1.0`. Workflow juga dapat dijalankan manual melalui `workflow_dispatch` dengan tag yang sudah ada. Output mencakup Linux `.deb`, `.rpm`, dan Arch Linux `.pkg.tar.zst` (tidak membuat AppImage), Windows `.msi`/`.exe` (NSIS), macOS `.dmg`, serta APK Android per ABI: `my-sudoku-<versi>-android-arm64-v8a.apk`, `...-armeabi-v7a.apk`, `...-x86_64.apk`, dan `...-x86.apk`. APK Android dibangun dalam mode release (`--apk --split-per-abi`) dengan profil Rust yang di-strip agar ukurannya ringkas, lalu di-`zipalign` dan ditandatangani menggunakan secret `ANDROID_KEYSTORE_BASE64` (`ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD`) jika tersedia, atau keystore sementara CI untuk sideload/pengujian jika secret belum diatur (upgrade antar-versi memerlukan signing key privat yang konsisten).

Linux `.deb`/`.rpm` dan desktop Windows/macOS dibuat melalui `tauri-action`; hasil bundlenya diunggah sebagai workflow artifacts lalu digabung dengan APK Android dan paket pacman untuk GitHub Release. APK Android dibangun dengan `--apk --split-per-abi`, jadi setiap file hanya membawa native library untuk satu arsitektur dan langsung di-`zipalign` serta ditandatangani sebelum verifikasi `apksigner verify` dan `aapt2`. Paket pacman dibangun dari binary Linux hasil CI di lingkungan Arch Linux. GitHub Release diterbitkan setelah seluruh job build sukses. Build otomatis bukan pengganti smoke test manual pada setiap OS.

Release notes dibuat dari commit satu per satu sejak tag sebelumnya, dengan tautan langsung ke setiap commit dan tautan perbandingan lengkap; jadi ringkasan tetap terisi walaupun perubahan tidak dibuat melalui pull request.

Untuk membuat release dari branch `main`, jalankan `npm run release 0.7.2` (ganti versinya). Script memastikan working tree bersih dan tag belum ada, menyelaraskan versi package/npm, Tauri, dan Cargo, membuat commit versi, lalu push `main` dan tag `v0.7.2`. Push tag memicu workflow di atas. Pastikan perubahan fitur sudah dicommit/push ke `main` terlebih dahulu; script sengaja berhenti jika branch bukan `main` atau working tree masih berisi perubahan.

## Lokasi data lokal dan prosedur reset

Semua progres, snapshot permainan aktif, arsip Daily, statistik lokal, progres Koleksi/Petualangan Kota/Turnamen, serta preferensi tema disimpan secara lokal di perangkat (tanpa akun atau server).

- **Basis data SQLite** (`my_sudoku.sqlite`, di direktori `app_data_dir` Tauri berdasarkan identifier `com.mysudoku.desktop`):
  - **Linux:** `~/.local/share/com.mysudoku.desktop/my_sudoku.sqlite`
  - **Windows:** `%APPDATA%\com.mysudoku.desktop\my_sudoku.sqlite`
  - **macOS:** `~/Library/Application Support/com.mysudoku.desktop/my_sudoku.sqlite`
  - **Android:** direktori data privat aplikasi pada penyimpanan internal perangkat.
- **Preferensi tampilan webview (`localStorage`):**
  - Geometri jendela desktop (`my-sudoku.window-geometry.v1`) dan cache tema (`my-sudoku.theme-mode.v1`).

### Prosedur reset data

1. **Reset progres permainan Classic aktif dari aplikasi:** buka **Pengaturan** → pilih **Hapus progres Classic aktif**.
2. **Pemulihan data rusak/skema tidak didukung:** jika snapshot atau data konten bermasalah, aplikasi menampilkan banner pemulihan dengan tombol **Hapus data rusak** / **Reset progres lokal**.
3. **Reset penuh seluruh data aplikasi:**
   - **Desktop:** tutup aplikasi, lalu hapus berkas `my_sudoku.sqlite` (beserta `-wal`/`-shm` jika ada) pada lokasi data di atas.
   - **Android:** buka *Pengaturan sistem → Aplikasi → mySudoku → Penyimpanan → Hapus data / Hapus penyimpanan*.
