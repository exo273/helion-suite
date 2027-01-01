#!/usr/bin/env bash
# Empaqueta el binario local de x86_64 con la plataforma GNOME ya instalada.
set -euo pipefail
cd "$(dirname "$0")/.."
id=io.github.exo273.HelionSlides
version=$(sed -n 's/^version="\(.*\)"/\1/p' Cargo.toml)
dest="${1:-../Helion-Slides-$version-Linux-x86_64.flatpak}"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
test -x helion-slides
test "$(uname -m)" = x86_64
flatpak build-init "$tmp/app" "$id" org.gnome.Platform org.gnome.Platform 51
base="$tmp/app/files"
install -Dm755 helion-slides "$base/bin/helion-slides"
install -Dm644 helion-slides.svg "$base/share/icons/hicolor/scalable/apps/$id.svg"
install -Dm644 assets/LICENSE-python-pptx "$base/share/licenses/$id/python-pptx"
mkdir -p "$base/bin/engines" "$base/share/helion-slides" "$base/share/applications" "$base/share/mime/packages"
cp -R engines/assets engines/licenses "$base/bin/engines/"
cp assets/{Bienvenida,Patron,Ensayo,Datos,Materiales}.mslide "$base/share/helion-slides/"
sed -n '/^\[Desktop Entry\]/,/^DESKTOP$/p' instalar.sh |sed -e '/^DESKTOP$/d' -e 's/^Exec=.*/Exec=helion-slides %F/' -e "s/^Icon=.*/Icon=$id/" >"$base/share/applications/$id.desktop"
sed -n '/^<?xml/,/<\/mime-info>/p' instalar.sh >"$base/share/mime/packages/$id.xml"
desktop-file-validate "$base/share/applications/$id.desktop"
flatpak build --runtime "$tmp/app" ldd /app/bin/helion-slides >"$tmp/linked"
if grep 'not found' "$tmp/linked"; then exit 1; fi
flatpak build-finish --command=helion-slides --share=ipc --socket=wayland --socket=fallback-x11 --socket=pulseaudio --device=dri "$tmp/app"
flatpak build-export "$tmp/repo" "$tmp/app" stable
flatpak build-bundle "$tmp/repo" "$dest" "$id" stable
