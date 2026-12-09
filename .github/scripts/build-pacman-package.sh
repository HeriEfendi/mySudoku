#!/usr/bin/env bash
set -euo pipefail

version="${1:?Usage: build-pacman-package.sh VERSION}"
binary="src-tauri/target/release/my-sudoku"
[[ -x "$binary" ]] || { echo "Release binary not found: $binary" >&2; exit 1; }

workdir="$(mktemp -d)"
trap 'rm -rf "$workdir"' EXIT
mkdir -p "$workdir/pkgroot/usr/bin" "$workdir/pkgroot/usr/share/applications" "$workdir/pkgroot/usr/share/icons/hicolor/128x128/apps"
install -m755 "$binary" "$workdir/pkgroot/usr/bin/my-sudoku"
install -m644 src-tauri/icons/128x128.png "$workdir/pkgroot/usr/share/icons/hicolor/128x128/apps/my-sudoku.png"
cat > "$workdir/pkgroot/usr/share/applications/my-sudoku.desktop" <<'EOF'
[Desktop Entry]
Name=mySudoku
Comment=Offline Sudoku game
Exec=my-sudoku
Icon=my-sudoku
Terminal=false
Type=Application
Categories=Game;LogicGame;
EOF

cat > "$workdir/PKGBUILD" <<EOF
pkgname=my-sudoku-bin
pkgver=$version
pkgrel=1
pkgdesc='Offline Sudoku game'
arch=('x86_64')
url='https://github.com/'
license=('MIT')
depends=('gtk3' 'webkit2gtk-4.1' 'libayatana-appindicator' 'librsvg')
package() {
  install -Dm755 "\$startdir/pkgroot/usr/bin/my-sudoku" "\$pkgdir/usr/bin/my-sudoku"
  install -Dm644 "\$startdir/pkgroot/usr/share/applications/my-sudoku.desktop" "\$pkgdir/usr/share/applications/my-sudoku.desktop"
  install -Dm644 "\$startdir/pkgroot/usr/share/icons/hicolor/128x128/apps/my-sudoku.png" "\$pkgdir/usr/share/icons/hicolor/128x128/apps/my-sudoku.png"
}
EOF

docker run --rm -v "$workdir:/out" archlinux:base-devel /bin/bash -lc '
  pacman -Syu --noconfirm
  useradd --create-home builder
  mkdir -p /tmp/my-sudoku-package
  cp -a /out/PKGBUILD /out/pkgroot /tmp/my-sudoku-package/
  chown -R builder:builder /tmp/my-sudoku-package
  cd /tmp/my-sudoku-package
  runuser -u builder -- makepkg --noconfirm --nodeps
  cp ./*.pkg.tar.zst /out/
'
mv "$workdir"/*.pkg.tar.zst .
