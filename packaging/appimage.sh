#!/usr/bin/env bash
# Native build: run on each target CPU, from the suite checkout.
set -euo pipefail
app=${1:?Expected Docs, Slides, Sheets or Notes}
case "$app" in Docs|Slides|Sheets|Notes) ;; *) exit 2;; esac
arch=$(uname -m)
case "$arch" in x86_64|aarch64) ;; *) exit 2;; esac
src=$(realpath "${HELION_SRC:-$(dirname "$0")/../apps/${app,,}}")
name=helion-${app,,}
id=io.github.exo273.Helion$app
dest=$(realpath -m "${OUTPATH:-$PWD/dist}")
if [[ -z ${BIN_DIR:-} ]]; then
  (cd "$src" && cargo build --release --locked)
  BIN_DIR=$(cd "$src" && cargo metadata --format-version 1 --locked --no-deps | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')/release
fi
binary=$(realpath "$BIN_DIR/$name")
version=$("$binary" --version | awk '{print $3}')
test -n "$version"
export OUTNAME=Helion-$app-$version-$arch.AppImage
source "$(dirname "$0")/zsync.sh"
command -v zsyncmake >/dev/null
UPINFO=$(helion_update_info "$app" "$arch")
export UPINFO
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
cd "$tmp"
export OUTPATH="$tmp/dist"
mkdir -p "$OUTPATH" "$dest"
export TMPDIR="$tmp" APPDIR="$tmp/AppDir"
# Isolate downloads from pre-existing tools and pin the upstream dependency hashes.
curl -fLsS --retry 3 https://raw.githubusercontent.com/pkgforge-dev/Anylinux-AppImages/c9a0fbdfb101c89e5625fb3bb312d245fe75fbcd/useful-tools/quick-sharun.sh -o quick-sharun
echo '42a8f55991c144a30b627ffe7036c177f45268c04b2d143923d2751b05bc2ecd  quick-sharun' | sha256sum -c -
export DESKTOP="$tmp/$id.desktop" ICON="$tmp/$id.svg"
cp "$src/$name.svg" "$ICON"
case "$app" in
  Docs|Sheets) cp "$src/$name.desktop" "$DESKTOP";;
  Slides|Notes)
    sed -n '/^\[Desktop Entry\]$/,/^DESKTOP$/p' "$src/instalar.sh" |
      sed -e '/^DESKTOP$/d' -e "s|\"\$bin\"|$name|" -e "s|\$id|$id|g" > "$DESKTOP";;
esac
desktop-file-validate "$DESKTOP"
export USE_HOST_DRIVERS=1 STRACE_MODE=0 DEPLOY_GTK=1
sh quick-sharun "$binary" /usr/lib/gio/modules/libgiognutls.so
install -Dm644 "$src/LICENSE" "$APPDIR/share/licenses/$name/LICENSE"
install -Dm644 "$src/THIRD_PARTY_NOTICES.md" "$APPDIR/share/licenses/$name/THIRD_PARTY_NOTICES.md"
if [[ $app == Slides || $app == Notes ]]; then
  mkdir -p "$APPDIR/shared/bin/engines"
  cp -a "$src"/engines/{assets,licenses} "$APPDIR/shared/bin/engines/"
  test -f "$APPDIR/lib/webkitgtk-6.0/WebKitWebProcess"
  echo 'WEBKIT_EXEC_PATH=${SHARUN_DIR}/lib/webkitgtk-6.0' >> "$APPDIR/.env"
  echo 'WEBKIT_INJECTED_BUNDLE_PATH=${SHARUN_DIR}/lib/webkitgtk-6.0/injected-bundle' >> "$APPDIR/.env"
fi
if [[ $app == Slides || $app == Docs ]]; then
  mkdir -p "$APPDIR/share/$name"
  if [[ $app == Docs ]]; then cp "$src/Bienvenida.docx" "$APPDIR/share/$name/"
  else cp "$src"/assets/*.mslide "$APPDIR/share/$name/"; fi
  cat > "$APPDIR/bin/templates.hook" <<'HOOK'
if [ "${1:-}" != --version ]; then
  dest="${XDG_DATA_HOME:-$HOME/.local/share}/$MAIN_BIN"
  if [ "$MAIN_BIN" = helion-slides ]; then dest=$dest/templates; fi
  mkdir -p "$dest" && for file in "$APPDIR/share/$MAIN_BIN/"*; do
    [ -e "$dest/${file##*/}" ] || cp -n "$file" "$dest/" || :
  done
fi
HOOK
fi
"$APPDIR/AppRun" --version
sh quick-sharun --make-appimage
test -s "$OUTPATH/$OUTNAME"
[[ $("$OUTPATH/$OUTNAME" --appimage-updateinformation) == "$UPINFO" ]]
helion_zsync "$OUTPATH/$OUTNAME"
mv "$OUTPATH/$OUTNAME"{,.zsync} "$dest/"
