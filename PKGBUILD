# Maintainer: kuri
pkgname=search-browser-git
pkgver=r1.0
pkgrel=1
pkgdesc="A small, fast WebKitGTK browser (Arch port of Office Commun Search)"
arch=('x86_64')
url="https://github.com/kingslashrelo/Search_my_ver"
license=('GPL-3.0-or-later')
depends=('webkit2gtk-4.1' 'gtk3')
makedepends=('cargo' 'rust')
source=()
sha256sums=()

pkgver() {
  printf "r%s.%s" "$(git rev-list --count HEAD 2>/dev/null || echo 1)" "$(git rev-parse --short HEAD 2>/dev/null || echo local)"
}

build() {
  cd "$startdir"
  cargo build --release --locked 2>/dev/null || cargo build --release
}

package() {
  cd "$startdir"
  install -Dm755 target/release/search-browser "$pkgdir/usr/bin/search-browser"
  install -Dm644 README.md "$pkgdir/usr/share/doc/$pkgname/README.md"
}
