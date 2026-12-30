# Shared by native builds, cross builds and release verification.
helion_update_info() {
  printf 'gh-releases-zsync|exo273|helion-suite|latest|Helion-%s-*-%s.AppImage.zsync' "$1" "$2"
}

helion_zsync() (
  cd "$(dirname "$1")"
  local file=${1##*/}
  zsyncmake -u "$file" -o "$file.zsync" "$file"
  test -s "$file.zsync"
)
