#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
base="${XDG_DATA_HOME:-$HOME/.local/share}"
bin="$HOME/.local/bin/helion-notes"
id=io.github.exo273.HelionNotes
if [[ -d "$base/meridian-notes" && ! -e "$base/helion-notes" ]]; then
  ln -sT "$base/meridian-notes" "$base/helion-notes"
fi
mkdir -p "$base/helion-notes/engines"
cp -R engines/assets engines/licenses "$base/helion-notes/engines/"
install -Dm644 icons/LICENSE-Lucide "$base/helion-notes/licenses/Lucide"
install -Dm755 ejemplos.sh "$HOME/.local/bin/helion-ejemplos"
tmp=$(mktemp "$bin.XXXXXX")
install -m755 helion-notes "$tmp"
mv -f "$tmp" "$bin"
install -Dm644 helion-notes.svg "$base/icons/hicolor/scalable/apps/$id.svg"
if [[ -d "$base/icons/TahoeFino/scalable/apps" ]]; then
  install -Dm644 helion-notes-sticker.svg "$base/icons/TahoeFino/scalable/apps/$id.svg"
  gtk-update-icon-cache -f "$base/icons/TahoeFino"
fi
mkdir -p "$base/applications"
cat > "$base/applications/$id.desktop" <<DESKTOP
[Desktop Entry]
Name=Helion Notes
GenericName=Editor de notas
Comment=Escribe y organiza tus documentos
Type=Application
Exec="$bin"
Icon=$id
Terminal=false
Categories=Office;
Keywords=Helion;notas;documentos;escritura;notes;
StartupNotify=true
StartupWMClass=$id
DESKTOP
if command -v update-desktop-database >/dev/null; then update-desktop-database "$base/applications"; fi
if test -f "$base/icons/hicolor/icon-theme.cache"; then gtk-update-icon-cache -ft "$base/icons/hicolor"; fi
echo "Helion Notes instalado en $bin"
