#!/usr/bin/env bash
# Check a preview on its target CPU or extract and test sharun under QEMU.
set -euo pipefail
base=$(realpath "${1:?Expected directory with AppImages}")
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export HOME="$tmp/home" XDG_CONFIG_HOME="$tmp/config" XDG_DATA_HOME="$tmp/data" XDG_CACHE_HOME="$tmp/cache"
mkdir -p "$HOME"
cd "$base"
shopt -s nullglob
for arch in x86_64 aarch64; do
  for app in Docs Sheets Slides Notes; do
    files=(Helion-"$app"-*-"$arch".AppImage)
    [[ ${#files[@]} == 1 ]] || { echo "Expected one $app for $arch" >&2; exit 1; }
    file=${files[0]}
    version=${file#Helion-$app-}
    version=${version%-$arch.AppImage}
    if [[ $arch == "$(uname -m)" ]]; then
      got=$("./$file" --appimage-extract-and-run --version)
    else
      qemu=$(command -v "qemu-$arch")
      dir="$tmp/$app-$arch"
      mkdir "$dir"
      got=$(
        cd "$dir"
        "$qemu" "$base/$file" --appimage-extract >extract.log
        cd squashfs-root
        test -x AppRun
        name=helion-${app,,}
        "$qemu" lib/ld-linux-*.so.* --library-path lib "shared/bin/$name" --version | grep -Fx "Helion $app $version" >/dev/null
        "$qemu" "bin/$name" --version
      )
    fi
    [[ "$got" == "Helion $app $version" ]] || { echo "Unexpected version for $file ($got)" >&2; exit 1; }
    echo "$file OK"
    sha256sum "$file" >>"$tmp/checksums"
  done
done
sha256sum --quiet -c "$tmp/checksums"
mv "$tmp/checksums" SHA256SUMS
