#!/usr/bin/env bash
# Native builds or ARM64 cross packaging with a static QEMU executable.
set -euo pipefail
app=${1:?Expected Docs, Slides, Sheets or Notes}
case "$app" in Docs|Slides|Sheets|Notes) ;; *) exit 2;; esac
host=$(uname -m)
arch=${TARGET_ARCH:-$host}
case "$arch" in x86_64|aarch64) ;; *) exit 2;; esac
runner=()
mounts=()
if [[ $arch != "$host" ]]; then
  [[ $arch == aarch64 ]] || { echo "Only ARM64 cross builds are supported" >&2; exit 2; }
  : "${BIN_DIR:?Set BIN_DIR to the ARM64 release directory}"
  qemu=$(realpath "$(command -v "${QEMU_AARCH64:-qemu-aarch64}")")
  mounts=("--bind-mount=/app/qemu-aarch64=$qemu")
  runner=(/app/qemu-aarch64)
fi
src=$(realpath "${HELION_SRC:-$(dirname "$0")/../apps/${app,,}}")
name=helion-${app,,}
id=io.github.exo273.Helion$app
dest=$(realpath -m "${OUTPATH:-$PWD/dist}")
if [[ -z ${BIN_DIR:-} ]]; then
  (cd "$src" && cargo build --release --locked)
  BIN_DIR=$(cd "$src" && cargo metadata --format-version 1 --locked --no-deps | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')/release
fi
binary=$(realpath "$BIN_DIR/$name")

tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export DESKTOP="$tmp/$id.desktop" ICON="$tmp/$id.svg"
cp "$src/$name.svg" "$ICON"
case "$app" in
  Docs|Sheets) cp "$src/$name.desktop" "$DESKTOP";;
  Slides|Notes)
    sed -n '/^\[Desktop Entry\]$/,/^DESKTOP$/p' "$src/instalar.sh" |
      sed -e '/^DESKTOP$/d' -e "s|\"\$bin\"|$name|" -e "s|\$id|$id|g" > "$DESKTOP";;
esac
desktop-file-validate "$DESKTOP"
bin=$name
mkdir -p "$dest"
dir=$tmp/$app
flatpak build-init --arch="$arch" "$dir" "$id" org.gnome.Platform org.gnome.Platform 51
install -Dm755 "$binary" "$dir/files/bin/$bin"
install -Dm644 "$ICON" "$dir/files/share/icons/hicolor/scalable/apps/$id.svg"
install -Dm644 "$DESKTOP" "$dir/files/share/applications/$id.desktop"
mkdir -p "$dir/files/share/$bin"
case "$app" in
  Docs) cp "$src/Bienvenida.docx" "$dir/files/share/$bin/";;
  Slides) cp "$src"/assets/*.mslide "$dir/files/share/$bin/";;
esac
if [[ $app == Slides || $app == Notes ]]; then
  mkdir -p "$dir/files/bin/engines"
  cp -a "$src"/engines/{assets,licenses} "$dir/files/bin/engines/"
fi
share=$dir/files/share/licenses
mkdir -p "$share/$bin"
cp -a "$src"/{LICENSE,third-party,THIRD_PARTY_NOTICES.md} "$share/$bin/"
for notice in assets/LICENSE-python-pptx fixtures/LICENSE-python-docx vendor/ironcalc/LICENSE-MIT vendor/ironcalc/LICENSE-Apache-2.0 vendor/ironcalc_base/THIRD-PARTY-NOTICES.md icons/LICENSE-Lucide; do
  if [[ -f "$src/$notice" ]]; then install -Dm644 "$src/$notice" "$share/$bin/$notice";fi
done
if [[ $arch != "$host" ]]; then
  flatpak build --runtime "${mounts[@]}" "$dir" "${runner[@]}" /usr/lib/aarch64-linux-gnu/ld-linux-aarch64.so.1 --list "/app/bin/$bin" >"$tmp/libs"
else
  flatpak build --runtime "$dir" ldd "/app/bin/$bin" >"$tmp/libs"
fi
if grep 'not found' "$tmp/libs"; then exit 1;fi
reported=$(flatpak build --runtime "${mounts[@]}" "$dir" "${runner[@]}" "/app/bin/$bin" --version)
version=${reported##* }
[[ "$reported" == "Helion $app $version" && $version =~ ^[0-9][0-9a-zA-Z.+-]*$ ]] || exit 1
base=Helion-$app-$version-$arch
flatpak build-finish --command="$bin" --share=ipc --share=network --socket=wayland --socket=fallback-x11 --socket=pulseaudio --device=dri --socket=cups "$dir"
flatpak build-export --arch="$arch" "$tmp/repo" "$dir" beta
flatpak build-bundle --arch="$arch" --runtime-repo=https://flathub.org/repo/flathub.flatpakrepo "$tmp/repo" "$tmp/$base.flatpak" "$id" beta
mv "$tmp/$base.flatpak" "$dest/"
