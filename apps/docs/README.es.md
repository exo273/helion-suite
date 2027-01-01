<div align="center">
  <img src="helion-docs.svg" width="80" alt="">
  <h1>Helion Docs</h1>
  <p><strong>Documentos · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Descargar · 1.0.0-rc.58](https://github.com/exo273/helion-docs/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Novedades](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.es.md) · [Issues](https://github.com/exo273/helion-docs/issues) · DOCX · ODT · PDF

<p align="center"><strong>Español</strong> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

**RC58**

Inserta tablas y gráficos desde la cinta. Usa plantillas DOCX y ODT para repetir párrafos con formato, elegir texto según una condición y combinar registros de una hoja de cálculo.

![Helion Docs · Herramientas de inserción y tabla de ventas por región](docs/ribbon/docs.es.png)

Escribe informes con estilos, tablas y saltos de página. Edita archivos DOCX y exporta el resultado a PDF. Puedes crear y guardar archivos sin conexión. La sincronización y los servicios externos necesitan acceso a la red.

[Ejemplo editable · DOCX](showcase/es/report.docx) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.es.md) · [Guía detallada (ES)](MANUAL.md) · [Instalación](#install) · [Compilar y probar](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/es/dark/docs.webp">
  <img src="showcase/es/light/docs.webp" width="100%" alt="Informe anual con una tabla de ventas regionales y un gráfico de columnas">
</picture>

## Ejemplo editable

Abre el informe y cambia el tamaño del papel entre A4, Carta y Legal. Comprueba los saltos de página en las miniaturas antes de guardar el PDF.

## Compatibilidad · Microsoft Word

**DOCX · ODT · PDF** · Sin DOC binario ni documentos cifrados.

ODT admite formato básico, listas anidadas, numeración continuada, imágenes, tablas, márgenes, encabezados, pies y números de página. Revisa los diseños complejos, las celdas combinadas y los documentos con varios estilos de página después de convertirlos.

[DOCX](Tablas.docx) · [PDF](Tablas.pdf) · [Revision.docx](Revision.docx) · [Revision.pdf](Revision.pdf) (ES)

## Helion Core

Elige una plantilla o abre un archivo reciente. Docs, Sheets y Slides comparten los ajustes de inicio e impresión.

**Nextcloud** · WebDAV / HTTPS

**MCP** · Elige qué puede leer el agente y revisa sus propuestas antes de aplicarlas. Si usas un agente remoto, el proveedor puede recibir el texto y los archivos que compartas. Revisa los permisos antes de conectar el servicio.

<a name="install"></a>

## Instalación

Versión candidata. Trabaja con copias de tus archivos.

**AppImage** · Activa el permiso de ejecución en las propiedades del archivo y ábrelo con doble clic.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 se instala por separado si hace falta. El aislamiento puede limitar los agentes locales y las carpetas compartidas. Si recibiste un TAR, extráelo primero.

<a name="build"></a>

## Compilar y probar

[Helion Core](vendor/helion-core/) · `vendor/helion-core`

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Cairo · Pango · Hunspell · libsoup 3

```sh
git clone https://github.com/exo273/helion-docs.git
cd helion-docs
cargo build --release --locked
cargo test --locked
```

[Guía detallada (ES)](MANUAL.md) · [ATAJOS.md](ATAJOS.md) · [VALIDACION.md](VALIDACION.md) · [RENDIMIENTO.md](RENDIMIENTO.md) · [ROADMAP.md](ROADMAP.md)

## Repositorios

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.es.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.es.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.es.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.es.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.es.md) · [Helion Core](vendor/helion-core/)

¿Qué tal funciona Helion con tus archivos? Prueba primero los ejemplos. Si encuentras una diferencia, indica la versión, tu distribución y los pasos para repetirla con datos ficticios.

[GitHub Issues](https://github.com/exo273/helion-docs/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-docs.svg) · [Sticker](helion-docs-sticker.svg)

## Verificar la firma

Descarga el paquete y su archivo .sigstore.json en la misma carpeta. Antes de abrirlo, usa Cosign 3 con el nombre exacto del paquete. Continúa solo si aparece `Verified OK`.

```sh
file='Helion-Docs-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-docs/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licencia

Helion Suite se distribuye bajo la **AGPL-3.0** para mantener el proyecto libre y transparente, también en la nube. Al distribuir una versión modificada debes mantener la licencia y facilitar el código fuente correspondiente. Si la modificas para ofrecerla en red, debes ofrecer ese código gratuitamente a quienes interactúen con ella a distancia. Tus documentos (XLSX, DOCX, PDF, etc.) siguen siendo tuyos. El uso de las aplicaciones no los somete a la AGPL.

*Los componentes de terceros conservan sus licencias originales.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
