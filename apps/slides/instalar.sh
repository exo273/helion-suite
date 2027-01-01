#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
base="${XDG_DATA_HOME:-$HOME/.local/share}"
bin="$HOME/.local/bin/helion-slides"
id=io.github.exo273.HelionSlides
if [[ -d "$base/meridian-slides" && ! -e "$base/helion-slides" ]]; then
  ln -sT "$base/meridian-slides" "$base/helion-slides"
fi
mkdir -p "$base/helion-slides/engines" "$base/applications" "$base/mime/packages" "$HOME/.local/bin"
cp -R engines/assets engines/licenses "$base/helion-slides/engines/"
if [[ ! -e "$base/helion-slides/templates/Bienvenida.mslide" ]]; then
  install -Dm644 assets/Bienvenida.mslide "$base/helion-slides/templates/Bienvenida.mslide"
fi
if [[ ! -e "$base/helion-slides/templates/Patron.mslide" ]]; then
  install -Dm644 assets/Patron.mslide "$base/helion-slides/templates/Patron.mslide"
fi
if [[ ! -e "$base/helion-slides/templates/Ensayo.mslide" ]]; then
  install -Dm644 assets/Ensayo.mslide "$base/helion-slides/templates/Ensayo.mslide"
fi
if [[ ! -e "$base/helion-slides/templates/Datos.mslide" ]]; then
  install -Dm644 assets/Datos.mslide "$base/helion-slides/templates/Datos.mslide"
fi
if [[ ! -e "$base/helion-slides/templates/Materiales.mslide" ]]; then
  install -Dm644 assets/Materiales.mslide "$base/helion-slides/templates/Materiales.mslide"
fi
install -Dm644 assets/LICENSE-python-pptx "$base/helion-slides/licenses/python-pptx"
install -Dm644 helion-slides.svg "$base/icons/hicolor/scalable/apps/$id.svg"
if [[ -d "$base/icons/TahoeFino/scalable/apps" ]]; then
  install -Dm644 helion-slides-sticker.svg "$base/icons/TahoeFino/scalable/apps/$id.svg"
  gtk-update-icon-cache -f "$base/icons/TahoeFino"
fi
tmp=$(mktemp "$bin.XXXXXX")
install -m755 helion-slides "$tmp"
mv -f "$tmp" "$bin"
cat >"$base/mime/packages/$id.xml" <<'MIME'
<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
<mime-type type="application/x-helion-slides">
<comment>Helion Slides</comment>
<glob pattern="*.mslide"/><icon name="io.github.exo273.HelionSlides"/>
</mime-type></mime-info>
MIME
cat >"$base/applications/$id.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Helion Slides
GenericName=Presentation Editor
GenericName[es]=Editor de presentaciones
Exec="$bin" %F
Icon=$id
Terminal=false
StartupNotify=true
Categories=Office;Presentation;
Keywords=PowerPoint;Impress;presentaciones;slides;diapositivas;
MimeType=application/x-helion-slides;application/vnd.openxmlformats-officedocument.presentationml.presentation;application/vnd.oasis.opendocument.presentation;application/vnd.oasis.opendocument.presentation-template;
DESKTOP
update-mime-database "$base/mime"
update-desktop-database "$base/applications"
gtk-update-icon-cache -ft "$base/icons/hicolor"
