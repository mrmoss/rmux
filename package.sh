#!/bin/sh
# Builds rmux for release and packages it into dist/:
#   Linux:  dist/rmux-<version>-linux-<cpu>.tar.gz and dist/rmux_<version>_<arch>.deb
#   macOS:  dist/rmux-<version>-macos-universal.tar.gz (Apple Silicon + Intel in one binary,
#           when rustup is available; otherwise just this Mac's CPU)
#
#   ./package.sh          everything for this OS
#   ./package.sh tar      only the .tar.gz
#   ./package.sh deb      only the .deb (Linux, needs dpkg-dev)
#
# Used by .github/workflows/build.yml and release.yml; works the same locally.
set -eu
cd "$(dirname "$0")"

what=${1:-all}
version=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
description=$(grep -m1 '^description' Cargo.toml | cut -d'"' -f2)
homepage=${HOMEPAGE:-https://github.com/mrmoss/rmux}
mkdir -p dist

case "$(uname -s)" in
  Darwin)
    if command -v rustup >/dev/null; then
      rustup target add aarch64-apple-darwin x86_64-apple-darwin
      cargo build --release --locked --target aarch64-apple-darwin
      cargo build --release --locked --target x86_64-apple-darwin
      bin=target/rmux-macos-universal
      lipo -create -output "$bin" \
        target/aarch64-apple-darwin/release/rmux target/x86_64-apple-darwin/release/rmux
      name="rmux-$version-macos-universal"
    else
      cargo build --release --locked
      bin=target/release/rmux
      name="rmux-$version-macos-$(uname -m)"
    fi
    [ "$what" = deb ] && { echo ".deb packages are only made on Linux"; exit 1; }
    what=tar
    ;;
  Linux)
    cargo build --release --locked
    bin=target/release/rmux
    name="rmux-$version-linux-$(uname -m)"
    ;;
  *) echo "unsupported OS: $(uname -s)"; exit 1 ;;
esac

if [ "$what" = all ] || [ "$what" = tar ]; then
  stage="dist/$name"
  rm -rf "$stage"
  mkdir -p "$stage"
  cp "$bin" "$stage/rmux"
  cp README.md "$stage/"
  tar -czf "dist/$name.tar.gz" -C dist "$name"
  rm -rf "$stage"
  echo "made dist/$name.tar.gz"
fi

if [ "$what" = all ] || [ "$what" = deb ]; then
  command -v dpkg-deb >/dev/null || { echo "dpkg-deb is missing (sudo apt install dpkg-dev)"; exit 1; }
  arch=$(dpkg --print-architecture)
  pkg="dist/deb-root"
  rm -rf "$pkg"
  install -Dm755 "$bin" "$pkg/usr/bin/rmux"
  install -Dm644 README.md "$pkg/usr/share/doc/rmux/README.md"
  # Let dpkg work out the libraries rmux needs (it needs a stub source package to run);
  # fall back to just the C library, which is all rmux links against.
  deps="libc6"
  if command -v dpkg-shlibdeps >/dev/null; then
    stub=$(mktemp -d)
    mkdir "$stub/debian"
    printf 'Source: rmux\n\nPackage: rmux\nArchitecture: any\n' > "$stub/debian/control"
    here=$PWD
    if found=$(cd "$stub" && dpkg-shlibdeps -O --ignore-missing-info -e"$here/$pkg/usr/bin/rmux" 2>/dev/null \
                 | sed -n 's/^shlibs:Depends=//p') && [ -n "$found" ]; then
      deps="$found"
    fi
    rm -rf "$stub"
  fi
  size=$(du -sk "$pkg" | cut -f1)
  mkdir -p "$pkg/DEBIAN"
  cat > "$pkg/DEBIAN/control" <<CONTROL
Package: rmux
Version: $version
Section: utils
Priority: optional
Architecture: $arch
Maintainer: mrmoss <mrmoss@users.noreply.github.com>
Installed-Size: $size
Depends: $deps
Homepage: $homepage
Description: $description
 rmux splits one terminal into panes, each running its own shell, with
 mouse scrolling, selection, resizing and pane rearranging.
CONTROL
  out="dist/rmux_${version}_${arch}.deb"
  dpkg-deb --root-owner-group --build "$pkg" "$out" >/dev/null
  rm -rf "$pkg"
  echo "made $out"
fi
