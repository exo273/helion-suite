<div align="center">
  <img src="helion-docs.svg" width="80" alt="">
  <h1>Helion Docs</h1>
  <p><strong>Documents · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Download · 1.0.0-rc.58](https://github.com/exo273/helion-docs/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [What’s new](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-docs/issues) · DOCX · ODT · PDF

<p align="center"><a href="README.es.md">Español</a> · <strong>English</strong> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

**RC58**

Insert a table or chart from the ribbon. Use native DOCX and ODT templates to repeat formatted paragraphs, select text with conditions and merge spreadsheet records.

![Helion Docs · Insert tools above a report with a regional sales table](docs/ribbon/docs.en.png)

Write reports with styles, tables and page breaks. Edit DOCX files and export to PDF. You can create and save files offline. Synchronization and external services require network access.

[Editable example · DOCX](showcase/en/report.docx) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.md) · [Detailed guide (ES)](MANUAL.md) · [Installation](#install) · [Build and test](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/en/dark/docs.webp">
  <img src="showcase/en/light/docs.webp" width="100%" alt="Annual report with regional sales and a column chart">
</picture>

## Editable example

Open the report and switch between A4, Letter and Legal. Check page breaks in the thumbnails before saving a PDF.

## Compatibility · Microsoft Word

**DOCX · ODT · PDF** · Binary DOC and encrypted documents are unsupported.

ODT supports basic text formatting, nested lists, continued numbering, images, tables, page margins, headers, footers and page numbers. Check complex layouts, merged cells and documents with multiple page styles after conversion.

[DOCX](Tablas.docx) · [PDF](Tablas.pdf) · [Revision.docx](Revision.docx) · [Revision.pdf](Revision.pdf) (ES)

## Helion Core

Choose a template or open a recent file. The applications share startup and print settings.

**Nextcloud** · WebDAV / HTTPS

**MCP** · Choose what the agent can read and review suggestions before applying them. A remote agent provider may receive the text and files you share. Check permissions before connecting.

<a name="install"></a>

## Installation

Release candidate. Work on copies of your files.

**AppImage** · Allow execution in file properties, then double-click the file.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 is installed separately if needed. Sandboxing may restrict local agents and shared folders. If you received a TAR archive, extract it first.

<a name="build"></a>

## Build and test

[Helion Core](vendor/helion-core/) · `vendor/helion-core`

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Cairo · Pango · Hunspell · libsoup 3

```sh
git clone https://github.com/exo273/helion-docs.git
cd helion-docs
cargo build --release --locked
cargo test --locked
```

[Detailed guide (ES)](MANUAL.md) · [ATAJOS.md](ATAJOS.md) · [VALIDACION.md](VALIDACION.md) · [RENDIMIENTO.md](RENDIMIENTO.md) · [ROADMAP.md](ROADMAP.md)

## Repositories

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.md) · [Helion Core](vendor/helion-core/)

How does Helion handle your files? Start with the samples. If something changes, share your version, distribution and steps to reproduce it with fictional data.

[GitHub Issues](https://github.com/exo273/helion-docs/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-docs.svg) · [Sticker](helion-docs-sticker.svg)

## Verify the signature

Download the package and its .sigstore.json file to the same folder. Before opening it, run Cosign 3 with the exact package name. Proceed only if you see `Verified OK`.

```sh
file='Helion-Docs-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-docs/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## License

Helion Suite is released under **AGPL-3.0** to keep it open over time, including in the cloud. If you distribute a modified version, retain the license and provide the corresponding source. If you run a modified version as a network service, offer that source free of charge to everyone who interacts with it remotely. Your documents (XLSX, DOCX, PDF, etc.) remain yours. Using the apps does not put them under the AGPL.

*Third-party components retain their original licenses.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
