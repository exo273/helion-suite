<div align="center">
  <img src="helion-slides.svg" width="80" alt="">
  <h1>Helion Slides</h1>
  <p><strong>Presentaties · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Downloaden · 1.0.0-rc.58](https://github.com/exo273/helion-slides/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Wat is er nieuw?](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-slides/issues) · MSLIDE · PPTX · ODP

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <strong>Nederlands</strong> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

Presenteer resultaten met 3D-grafieken, overgangen en sprekersnotities. Pas kleuren en belichting aan in de voorvertoning. U kunt bestanden offline maken en opslaan. Synchronisatie en externe diensten vereisen netwerktoegang.

[Bewerkbaar voorbeeld · MSLIDE](showcase/nl/deck.mslide) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.nl.md) · [Handleiding (ES)](MANUAL.md) · [Installatie](#install) · [Bouwen en testen](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/nl/dark/slides.webp">
  <img src="showcase/nl/light/slides.webp" width="100%" alt="Driemaandelijkse resultaten met kolom- en donutdiagrammen">
</picture>

## Bewerkbaar voorbeeld

Begin met een diamodel, plaats objecten in lagen en oefen met sprekersnotities. Sla een kopie op als PPTX of ODP en controleer het resultaat.

### Geef je gegevens diepte

Pas de hoek, afronding en transparantie aan. Bekijk het matglaseffect voordat je opslaat.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/nl/dark/materials.webp">
  <img src="showcase/nl/light/materials.webp" width="100%" alt="Editor voor 3D grafieken met voorbeeld">
</picture>

## Compatibiliteit · Microsoft PowerPoint

**MSLIDE · PPTX · ODP** · Bewaar het MSLIDE-bestand voor materialen en diamodel.

[Cristal.mslide](assets/Cristal.mslide) · [Datos.mslide](assets/Datos.mslide) · [Ensayo.mslide](assets/Ensayo.mslide) (ES)

## Helion Core

Kies een sjabloon of open een recent bestand. De programma's delen instellingen voor het opstarten en afdrukken.

**Nextcloud** · WebDAV / HTTPS

**MCP** · Bepaal wat de assistent mag lezen en controleer de voorstellen voordat je ze toepast. Externe aanbieders kunnen gedeelde tekst en bestanden ontvangen. Controleer eerst de rechten.

<a name="install"></a>

## Installatie

Testversie. Werk met kopieën van je bestanden.

**AppImage** · Sta uitvoering toe in de bestandseigenschappen en dubbelklik op het bestand.

**Flatpak** · Helion Slides · GNOME 51

```sh
flatpak install --user ./Helion-Slides-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 wordt zo nodig apart geïnstalleerd. De sandbox kan lokale agents en gedeelde mappen beperken. Pak een eventueel TAR-archief eerst uit.

<a name="build"></a>

## Bouwen en testen

[Helion Core](vendor/helion-core/) · `vendor/helion-core`

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.12 · WebKitGTK 6.0 · GStreamer · libadwaita ≥ 1.5 · Cairo · Pango · Hunspell · libsoup 3

```sh
git clone https://github.com/exo273/helion-slides.git
cd helion-slides
cargo build --release --locked
cargo test --locked
```

[Handleiding (ES)](MANUAL.md) · [COMPATIBILIDAD.md](COMPATIBILIDAD.md) · [RESPALDO.md](RESPALDO.md) · [ROADMAP.md](ROADMAP.md)

## Repositories

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.nl.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.nl.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.nl.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.nl.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.nl.md) · [Helion Core](vendor/helion-core/)

Hoe gaat Helion met je bestanden om? Probeer eerst de voorbeelden. Vermeld bij verschillen de versie, je distributie en de stappen om het probleem met fictieve gegevens te reproduceren.

[GitHub Issues](https://github.com/exo273/helion-slides/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-slides.svg) · [Sticker](helion-slides-sticker.svg)

## Handtekening controleren

Download het pakket en het bijbehorende .sigstore.json-bestand naar dezelfde map. Gebruik vóór het openen Cosign 3 met de exacte pakketnaam. Ga alleen verder bij de melding `Verified OK`.

```sh
file='Helion-Slides-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-slides/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licentie

Helion Suite valt onder de **AGPL-3.0** om ook in de cloud vrije software te blijven. Verspreid je een gewijzigde versie, behoud dan de licentie en lever de bijbehorende broncode. Bied je die versie als netwerkdienst aan, bied dan iedereen die er op afstand mee werkt gratis de broncode aan. Je documenten (XLSX, DOCX, PDF enz.) blijven van jou en vallen door het gebruik van de apps niet onder de AGPL.

*Onderdelen van derden behouden hun oorspronkelijke licenties.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
