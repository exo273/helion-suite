<div align="center">
  <img src="helion-slides.svg" width="80" alt="">
  <h1>Helion Slides</h1>
  <p><strong>Presentationer · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Hämta · 1.0.0-rc.58](https://github.com/exo273/helion-slides/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Nyheter](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-slides/issues) · MSLIDE · PPTX · ODP

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <strong>Svenska</strong> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

Presentera resultat med 3D-diagram, övergångar och stödanteckningar. Justera färger och belysning i förhandsvisningen. Du kan skapa och spara filer offline. Synkronisering och externa tjänster kräver nätverksåtkomst.

[Redigerbart exempel · MSLIDE](showcase/sv/deck.mslide) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.sv.md) · [Handbok (ES)](MANUAL.md) · [Installation](#install) · [Bygg och testa](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/sv/dark/slides.webp">
  <img src="showcase/sv/light/slides.webp" width="100%" alt="Kvartalsresultat med stapeldiagram och ringdiagram">
</picture>

## Redigerbart exempel

Utgå från en bildbakgrund, ordna objekt i lager och öva med stödanteckningar. Spara en kopia som PPTX eller ODP och granska resultatet.

### Ge dina data djup

Justera vinkel, avrundning och genomskinlighet. Förhandsgranska frostat glas innan du sparar.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/sv/dark/materials.webp">
  <img src="showcase/sv/light/materials.webp" width="100%" alt="Diagramredigerare i 3D med förhandsvisning">
</picture>

## Kompatibilitet · Microsoft PowerPoint

**MSLIDE · PPTX · ODP** · Behåll MSLIDE för material och bildbakgrund.

[Cristal.mslide](assets/Cristal.mslide) · [Datos.mslide](assets/Datos.mslide) · [Ensayo.mslide](assets/Ensayo.mslide) (ES)

## Helion Core

Välj en mall eller öppna en ny fil. Ansökningarna delar start- och utskriftsinställningar.

**Nextcloud** · WebDAV / HTTPS

**MCP** · Välj vad assistenten får läsa och granska förslagen innan du använder dem. En extern leverantör kan få delade texter och filer. Kontrollera behörigheter först.

<a name="install"></a>

## Installation

Förhandsversion. Arbeta med kopior av dina filer.

**AppImage** · Tillåt körning i filegenskaperna och dubbelklicka på filen.

**Flatpak** · Helion Slides · GNOME 51

```sh
flatpak install --user ./Helion-Slides-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 installeras separat vid behov. Sandlådan kan begränsa lokala agenter och delade mappar. Packa först upp TAR-arkivet om du fått ett sådant.

<a name="build"></a>

## Bygg och testa

[Helion Core](vendor/helion-core/) · `vendor/helion-core`

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.12 · WebKitGTK 6.0 · GStreamer · libadwaita ≥ 1.5 · Cairo · Pango · Hunspell · libsoup 3

```sh
git clone https://github.com/exo273/helion-slides.git
cd helion-slides
cargo build --release --locked
cargo test --locked
```

[Handbok (ES)](MANUAL.md) · [COMPATIBILIDAD.md](COMPATIBILIDAD.md) · [RESPALDO.md](RESPALDO.md) · [ROADMAP.md](ROADMAP.md)

## Kodförråd

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.sv.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.sv.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.sv.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.sv.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.sv.md) · [Helion Core](vendor/helion-core/)

Hur fungerar Helion med dina filer? Börja med exemplen. Ange version, distribution och stegen för att återskapa eventuella skillnader med påhittade data.

[GitHub Issues](https://github.com/exo273/helion-slides/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-slides.svg) · [Sticker](helion-slides-sticker.svg)

## Verifiera signaturen

Hämta paketet och dess .sigstore.json-fil till samma mapp. Kör Cosign 3 med paketets exakta namn innan du öppnar det. Fortsätt bara om du ser `Verified OK`.

```sh
file='Helion-Slides-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-slides/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licens

Helion Suite ges ut under **AGPL-3.0** för att förbli fri programvara även i molnet. Om du distribuerar en ändrad version ska du behålla licensen och tillhandahålla motsvarande källkod. Om du erbjuder den som nätverkstjänst ska du erbjuda koden kostnadsfritt till alla som använder den på distans. Dina dokument (XLSX, DOCX, PDF med mera) förblir dina och omfattas inte av AGPL genom att du använder apparna.

*Tredjepartskomponenter behåller sina ursprungliga licenser.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
