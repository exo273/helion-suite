<div align="center">
  <img src="helion-slides.svg" width="80" alt="">
  <h1>Helion Slides</h1>
  <p><strong>Presentaciones · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Descargar · 1.0.0-rc.58](https://github.com/exo273/helion-slides/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Novedades](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.es.md) · [Issues](https://github.com/exo273/helion-slides/issues) · MSLIDE · PPTX · ODP

<p align="center"><strong>Español</strong> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

**RC58**

Pausa y reanuda el medio seleccionado desde Presentación con Ctrl+Espacio. Insertar permite agregar audio y vídeo. Las plantillas PPTX, ODP y MSLIDE pueden repetir diapositivas completas.

![Helion Slides · Controles de presentación y resultados trimestrales](docs/ribbon/slides.es.png)

Presenta tus resultados con gráficos 3D, transiciones y notas del orador. Ajusta colores, iluminación y materiales en la vista previa. Puedes crear y guardar archivos sin conexión. La sincronización y los servicios externos necesitan acceso a la red.

[Ejemplo editable · MSLIDE](showcase/es/deck.mslide) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.es.md) · [Guía detallada (ES)](MANUAL.md) · [Instalación](#install) · [Compilar y probar](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/es/dark/slides.webp">
  <img src="showcase/es/light/slides.webp" width="100%" alt="Resultados trimestrales con gráficos de columnas y anillo">
</picture>

## Ejemplo editable

Parte de un patrón común, ordena los objetos por capas y ensaya con las notas del orador. Guarda una copia en PPTX u ODP y comprueba el resultado.

### Dale volumen a tus datos

Ajusta el ángulo, el redondeo y la transparencia. Prueba el acabado esmerilado y mira el resultado antes de guardar.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/es/dark/materials.webp">
  <img src="showcase/es/light/materials.webp" width="100%" alt="Editor de gráficos 3D con vista previa">
</picture>

## Compatibilidad · Microsoft PowerPoint

**MSLIDE · PPTX · ODP** · Guarda el original en MSLIDE para conservar los materiales y el patrón.

[Cristal.mslide](assets/Cristal.mslide) · [Datos.mslide](assets/Datos.mslide) · [Ensayo.mslide](assets/Ensayo.mslide) (ES)

## Helion Core

Elige una plantilla o abre un archivo reciente. Docs, Sheets y Slides comparten los ajustes de inicio e impresión.

**Nextcloud** · WebDAV / HTTPS

**MCP** · Elige qué puede leer el agente y revisa sus propuestas antes de aplicarlas. Si usas un agente remoto, el proveedor puede recibir el texto y los archivos que compartas. Revisa los permisos antes de conectar el servicio.

<a name="install"></a>

## Instalación

Versión candidata. Trabaja con copias de tus archivos.

**AppImage** · Activa el permiso de ejecución en las propiedades del archivo y ábrelo con doble clic.

**Flatpak** · Helion Slides · GNOME 51

```sh
flatpak install --user ./Helion-Slides-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 se instala por separado si hace falta. El aislamiento puede limitar los agentes locales y las carpetas compartidas. Si recibiste un TAR, extráelo primero.

<a name="build"></a>

## Compilar y probar

[Helion Core](vendor/helion-core/) · `vendor/helion-core`

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.12 · WebKitGTK 6.0 · GStreamer · libadwaita ≥ 1.5 · Cairo · Pango · Hunspell · libsoup 3

```sh
git clone https://github.com/exo273/helion-slides.git
cd helion-slides
cargo build --release --locked
cargo test --locked
```

[Guía detallada (ES)](MANUAL.md) · [COMPATIBILIDAD.md](COMPATIBILIDAD.md) · [RESPALDO.md](RESPALDO.md) · [ROADMAP.md](ROADMAP.md)

## Repositorios

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.es.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.es.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.es.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.es.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.es.md) · [Helion Core](vendor/helion-core/)

¿Qué tal funciona Helion con tus archivos? Prueba primero los ejemplos. Si encuentras una diferencia, indica la versión, tu distribución y los pasos para repetirla con datos ficticios.

[GitHub Issues](https://github.com/exo273/helion-slides/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-slides.svg) · [Sticker](helion-slides-sticker.svg)

## Verificar la firma

Descarga el paquete y su archivo .sigstore.json en la misma carpeta. Antes de abrirlo, usa Cosign 3 con el nombre exacto del paquete. Continúa solo si aparece `Verified OK`.

```sh
file='Helion-Slides-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-slides/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licencia

Helion Suite se distribuye bajo la **AGPL-3.0** para mantener el proyecto libre y transparente, también en la nube. Al distribuir una versión modificada debes mantener la licencia y facilitar el código fuente correspondiente. Si la modificas para ofrecerla en red, debes ofrecer ese código gratuitamente a quienes interactúen con ella a distancia. Tus documentos (XLSX, DOCX, PDF, etc.) siguen siendo tuyos. El uso de las aplicaciones no los somete a la AGPL.

*Los componentes de terceros conservan sus licencias originales.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
