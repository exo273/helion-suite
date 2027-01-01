#!/bin/bash
set -euo pipefail
# Cross-package a release binary with a Debian ARM64 sysroot.
app=${1:?Expected Docs, Slides, Sheets or Notes}
case "$app" in Docs|Slides|Sheets|Notes) ;; *) exit 2;; esac
source "$(dirname "$0")/zsync.sh"
command -v zsyncmake >/dev/null
info=$(helion_update_info "$app" aarch64)
name=helion-${app,,}
src=$(realpath "${HELION_SRC:-$(dirname "$0")/../apps/${app,,}}")
binary=$(realpath "${BIN_DIR:?Set BIN_DIR}/$name")
out=$(realpath -m "${OUTPATH:-$PWD/dist}")
mkdir -p "$out"
id=io.github.exo273.Helion$app
sysroot=$(realpath "${SYSROOT:?Set SYSROOT}")
sharun=$(realpath "${SHARUN_ARM64:?Set SHARUN_ARM64}")
runtime=$(realpath "${RUNTIME_ARM64:?Set RUNTIME_ARM64}")
qemu=$(realpath "$(command -v qemu-aarch64)")
tool=$(realpath "$(command -v appimagetool)")
base=$(mktemp -d)
trap 'rm -rf -- "$base"' EXIT
cd "$base"
ln -s "$sysroot" root
version=$("$qemu" -L "$base/root" "$binary" --version | awk '{print $3}')
test -n "$version"
dir=$base/$app.AppDir
mkdir -p "$dir"/{shared/bin,lib,bin,share/licenses}
lib=$base/root/usr/lib/aarch64-linux-gnu
cp "$binary" "$dir/shared/bin/"
cp "$sharun" "$dir/sharun"
ln -f "$dir/sharun" "$dir/bin/$name"
cp "$src/$name.svg" "$dir/$id.svg"
ln -sfn "$id.svg" "$dir/.DirIcon"
case "$app" in
  Docs|Sheets) cp "$src/$name.desktop" "$dir/$id.desktop";;
  Slides|Notes)
    sed -n '/^\[Desktop Entry\]$/,/^DESKTOP$/p' "$src/instalar.sh" |
      sed -e '/^DESKTOP$/d' -e "s|\"\$bin\"|$name|" -e "s|\$id|$id|g" > "$dir/$id.desktop";;
esac
desktop-file-validate "$dir/$id.desktop"
cp "$src"/{LICENSE,THIRD_PARTY_NOTICES.md} "$dir/share/licenses/"
cp -a root/usr/share/{glib-2.0,icons,mime,doc} "$dir/share/"
if [[ $app = Notes ]]; then cp -a root/usr/share/gtksourceview-5 "$dir/share/"; fi
glib-compile-schemas "$dir/share/glib-2.0/schemas"
update-mime-database "$dir/share/mime" >/dev/null
cp -a "$lib"/{gio,gdk-pixbuf-2.0} "$dir/lib/"
if [[ $app = Slides || $app = Notes ]];then
  cp -a "$lib"/{webkitgtk-6.0,gstreamer-1.0,gstreamer1.0} "$dir/lib/"
  mkdir -p "$dir/shared/bin/engines"
  cp -a "$src"/engines/{assets,licenses} "$dir/shared/bin/engines/"
fi
if [[ $app = Slides || $app = Docs ]];then
  mkdir -p "$dir/share/$name"
  if [[ $app = Slides ]];then cp "$src"/assets/*.mslide "$dir/share/$name/"
  else cp "$src/Bienvenida.docx" "$dir/share/$name/";fi
fi
cp -L "$lib/ld-linux-aarch64.so.1" "$dir/lib/"
# Copy the recursive DT_NEEDED closure of the executable and dynamic modules.
find "$dir/lib" -type f > "$dir/queue"
echo "$dir/shared/bin/$name" >> "$dir/queue"
while read -r f; do
  while read -r dep;do
    [[ -e "$dir/lib/$dep" ]] && continue
    path=$(find "$lib" -name "$dep" -print -quit)
    if [[ -z $path ]];then echo "Missing $dep from $f";exit 1;fi
    cp -L "$path" "$dir/lib/$dep"
    echo "$dir/lib/$dep" >> "$dir/queue"
  done < <(LC_ALL=C readelf -d "$f" 2>/dev/null |sed -n 's/^.*Shared library: \[\(.*\)\]/\1/p')
done < "$dir/queue"
unlink "$dir/queue"
"$qemu" "$dir/lib/ld-linux-aarch64.so.1" --library-path "$dir/lib" "$dir/lib/gdk-pixbuf-2.0/gdk-pixbuf-query-loaders" "$dir/lib/gdk-pixbuf-2.0/2.10.0/loaders/"*.so | sed "s|$dir/|@ROOT@/|g" >"$dir/loaders.in"
grep -q libpixbufloader_svg "$dir/loaders.in"
cat > "$dir/AppRun" <<'END'
#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)
name=APPNAME
export GSETTINGS_SCHEMA_DIR="$root/share/glib-2.0/schemas"
export GIO_EXTRA_MODULES="$root/lib/gio/modules"
export XDG_DATA_DIRS="$root/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
if [ -d "$root/lib/webkitgtk-6.0" ];then
 export WEBKIT_EXEC_PATH="$root/lib/webkitgtk-6.0"
 export WEBKIT_INJECTED_BUNDLE_PATH="$WEBKIT_EXEC_PATH/injected-bundle"
fi
if [ -d "$root/share/$name" ] && [ "${1:-}" != --version ];then
 dest="${XDG_DATA_HOME:-$HOME/.local/share}/$name"
 if [ "$name" = helion-slides ];then dest="$dest/templates";fi
 mkdir -p "$dest" && for f in "$root/share/$name/"*; do
   [ -e "$dest/${f##*/}" ] || cp -n "$f" "$dest/" || :
 done
fi
cache=$(mktemp "${XDG_RUNTIME_DIR:-/tmp}/helion-loaders.XXXXXXXX")
trap 'unlink "$cache"' EXIT
awk -v root="$root" '{if (substr($0,1,7)=="\"@ROOT@") print "\"" root substr($0,8); else print}' "$root/loaders.in" >"$cache"
export GDK_PIXBUF_MODULE_FILE="$cache"
"$root/bin/$name" "$@"
END
sed -i "s/APPNAME/$name/g" "$dir/AppRun"
chmod +x "$dir/AppRun"
"$qemu" "$dir/sharun" -g
"$qemu" "$dir/lib/ld-linux-aarch64.so.1" --library-path "$dir/lib" "$dir/shared/bin/$name" --version
dest="$out/Helion-$app-$version-aarch64.AppImage"
ARCH=aarch64 "$tool" -u "$info" --runtime-file "$runtime" --comp zstd --mksquashfs-opt=-processors --mksquashfs-opt=4 "$dir" "$dest"
[[ $("$qemu" "$dest" --appimage-updateinformation) == "$info" ]]
helion_zsync "$dest"
file "$dest"
