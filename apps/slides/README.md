<div align="center">
  <img src="helion-slides.svg" width="80" alt="">
  <h1>Helion Slides</h1>
  <p><strong>Presentations · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Download · 1.0.0-rc.58](https://github.com/exo273/helion-slides/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [What’s new](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-slides/issues) · MSLIDE · PPTX · ODP

<p align="center"><a href="README.es.md">Español</a> · <strong>English</strong> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

**RC58**

Pause and resume selected media from Slide Show with Ctrl+Space. Insert still adds audio and video. Native PPTX, ODP and MSLIDE templates can repeat entire slides.

![Helion Slides · Slide Show controls above quarterly results](docs/ribbon/slides.en.png)

Present results with 3D charts, transitions and speaker notes. Adjust colors, lighting and materials in the preview. You can create and save files offline. Synchronization and external services require network access.

[Editable example · MSLIDE](showcase/en/deck.mslide) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.md) · [Detailed guide (ES)](MANUAL.md) · [Installation](#install) · [Build and test](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/en/dark/slides.webp">
  <img src="showcase/en/light/slides.webp" width="100%" alt="Quarterly results with column and doughnut charts">
</picture>

## Editable example

Start with a slide master, arrange objects in layers and rehearse with speaker notes. Save a PPTX or ODP copy and check the result.

### Give your data depth

Adjust the angle, corner rounding and transparency. Preview frosted glass before you save.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/en/dark/materials.webp">
  <img src="showcase/en/light/materials.webp" width="100%" alt="3D chart editor with a live preview">
</picture>

## Compatibility · Microsoft PowerPoint

**MSLIDE · PPTX · ODP** · Keep the MSLIDE original to preserve materials and the slide master.

[Cristal.mslide](assets/Cristal.mslide) · [Datos.mslide](assets/Datos.mslide) · [Ensayo.mslide](assets/Ensayo.mslide) (ES)

## Helion Core

Choose a template or open a recent file. The applications share startup and print settings.

**Nextcloud** · WebDAV / HTTPS

**MCP** · Choose what the agent can read and review suggestions before applying them. A remote agent provider may receive the text and files you share. Check permissions before connecting.

<a name="install"></a>

## Installation

Release candidate. Work on copies of your files.

**AppImage** · Allow execution in file properties, then double-click the file.

**Flatpak** · Helion Slides · GNOME 51

```sh
flatpak install --user ./Helion-Slides-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 is installed separately if needed. Sandboxing may restrict local agents and shared folders. If you received a TAR archive, extract it first.

<a name="build"></a>

## Build and test

[Helion Core](vendor/helion-core/) · `vendor/helion-core`

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.12 · WebKitGTK 6.0 · GStreamer · libadwaita ≥ 1.5 · Cairo · Pango · Hunspell · libsoup 3

```sh
git clone https://github.com/exo273/helion-slides.git
cd helion-slides
cargo build --release --locked
cargo test --locked
```

[Detailed guide (ES)](MANUAL.md) · [COMPATIBILIDAD.md](COMPATIBILIDAD.md) · [RESPALDO.md](RESPALDO.md) · [ROADMAP.md](ROADMAP.md)

## Repositories

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.md) · [Helion Core](vendor/helion-core/)

How does Helion handle your files? Start with the samples. If something changes, share your version, distribution and steps to reproduce it with fictional data.

[GitHub Issues](https://github.com/exo273/helion-slides/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-slides.svg) · [Sticker](helion-slides-sticker.svg)

## Verify the signature

Download the package and its .sigstore.json file to the same folder. Before opening it, run Cosign 3 with the exact package name. Proceed only if you see `Verified OK`.

```sh
file='Helion-Slides-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-slides/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## License

Helion Suite is released under **AGPL-3.0** to keep it open over time, including in the cloud. If you distribute a modified version, retain the license and provide the corresponding source. If you run a modified version as a network service, offer that source free of charge to everyone who interacts with it remotely. Your documents (XLSX, DOCX, PDF, etc.) remain yours. Using the apps does not put them under the AGPL.

*Third-party components retain their original licenses.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
