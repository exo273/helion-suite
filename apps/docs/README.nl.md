<div align="center">
  <img src="helion-docs.svg" width="80" alt="">
  <h1>Helion Docs</h1>
  <p><strong>Documenten · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Downloaden · 1.0.0-rc.58](https://github.com/exo273/helion-docs/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Wat is er nieuw?](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-docs/issues) · DOCX · ODT · PDF

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <strong>Nederlands</strong> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

Schrijf rapporten met stijlen, tabellen en pagina-einden. Bewerk DOCX-bestanden en sla ze op als PDF. U kunt bestanden offline maken en opslaan. Synchronisatie en externe diensten vereisen netwerktoegang.

[Bewerkbaar voorbeeld · DOCX](showcase/nl/report.docx) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.nl.md) · [Handleiding (ES)](MANUAL.md) · [Installatie](#install) · [Bouwen en testen](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/nl/dark/docs.webp">
  <img src="showcase/nl/light/docs.webp" width="100%" alt="Jaarverslag met regionale omzet en kolomgrafiek">
</picture>

## Bewerkbaar voorbeeld

Open het rapport en wissel tussen A4, Letter en Legal. Controleer de pagina-einden in de miniaturen voordat je de pdf opslaat.

## Compatibiliteit · Microsoft Word

**DOCX · ODT · PDF** · Geen binaire DOC of versleutelde bestanden.

[DOCX](Tablas.docx) · [PDF](Tablas.pdf) · [Revision.docx](Revision.docx) · [Revision.pdf](Revision.pdf) (ES)

## Helion Core

Kies een sjabloon of open een recent bestand. De programma's delen instellingen voor het opstarten en afdrukken.

**Nextcloud** · WebDAV / HTTPS

**MCP** · Bepaal wat de assistent mag lezen en controleer de voorstellen voordat je ze toepast. Externe aanbieders kunnen gedeelde tekst en bestanden ontvangen. Controleer eerst de rechten.

<a name="install"></a>

## Installatie

Testversie. Werk met kopieën van je bestanden.

**AppImage** · Sta uitvoering toe in de bestandseigenschappen en dubbelklik op het bestand.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 wordt zo nodig apart geïnstalleerd. De sandbox kan lokale agents en gedeelde mappen beperken. Pak een eventueel TAR-archief eerst uit.

<a name="build"></a>

## Bouwen en testen

[Helion Core](vendor/helion-core/) · `vendor/helion-core`

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Cairo · Pango · Hunspell · libsoup 3

```sh
git clone https://github.com/exo273/helion-docs.git
cd helion-docs
cargo build --release --locked
cargo test --locked
```

[Handleiding (ES)](MANUAL.md) · [ATAJOS.md](ATAJOS.md) · [VALIDACION.md](VALIDACION.md) · [RENDIMIENTO.md](RENDIMIENTO.md) · [ROADMAP.md](ROADMAP.md)

## Repositories

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.nl.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.nl.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.nl.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.nl.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.nl.md) · [Helion Core](vendor/helion-core/)

Hoe gaat Helion met je bestanden om? Probeer eerst de voorbeelden. Vermeld bij verschillen de versie, je distributie en de stappen om het probleem met fictieve gegevens te reproduceren.

[GitHub Issues](https://github.com/exo273/helion-docs/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-docs.svg) · [Sticker](helion-docs-sticker.svg)

## Handtekening controleren

Download het pakket en het bijbehorende .sigstore.json-bestand naar dezelfde map. Gebruik vóór het openen Cosign 3 met de exacte pakketnaam. Ga alleen verder bij de melding `Verified OK`.

```sh
file='Helion-Docs-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-docs/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licentie

Helion Suite valt onder de **AGPL-3.0** om ook in de cloud vrije software te blijven. Verspreid je een gewijzigde versie, behoud dan de licentie en lever de bijbehorende broncode. Bied je die versie als netwerkdienst aan, bied dan iedereen die er op afstand mee werkt gratis de broncode aan. Je documenten (XLSX, DOCX, PDF enz.) blijven van jou en vallen door het gebruik van de apps niet onder de AGPL.

*Onderdelen van derden behouden hun oorspronkelijke licenties.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
