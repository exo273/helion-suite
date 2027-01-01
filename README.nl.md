<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <strong>Nederlands</strong> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

![Helion Suite · Je kantoor op Linux.](assets/nl/cover.png)

# Helion Suite

**[Downloaden · 1.0.0-rc.53](https://github.com/exo273/helion-suite/releases/tag/v1.0.0-rc.53)** · [Changelog](CHANGELOG.md) · [Wat is er nieuw?](docs/WHATS_NEW.md) · [OpenDocument · RC16 → RC58](docs/OPENDOCUMENT.md) · [CLI](docs/CLI.md) · [Issues](https://github.com/exo273/helion-suite/issues) · Linux x86_64 · ARM64 (QEMU) · OpenDocument (ODT, ODS, ODP)

Schrijf documenten, analyseer gegevens, maak presentaties en houd je notities bij. Vier inheemse toepassingen die offline werken.

**Linux x86_64 · Rust · GTK 4 · libadwaita · AppImage · Flatpak**

[Aankondiging](docs/ANNOUNCEMENT.nl.md) · [Installatie](#install) · [Prestaties](#bench) · [Repositories](#repos)

## Apps

| Helion | Compatibiliteit | RC | Bewerkbaar voorbeeld |
| --- | --- | --- | --- |
| <img src="assets/icons/docs.svg" width="22" alt=""> [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.nl.md) | DOCX · PDF | 1.0.0-rc.53 | [DOCX](examples/nl/report.docx) |
| <img src="assets/icons/sheets.svg" width="22" alt=""> [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.nl.md) | XLSX · CSV | 1.0.0-rc.53 | [XLSX](examples/nl/sales.xlsx) |
| <img src="assets/icons/slides.svg" width="22" alt=""> [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.nl.md) | MSLIDE · PPTX · ODP | 1.0.0-rc.53 | [MSLIDE](examples/nl/deck.mslide) |
| <img src="assets/icons/notes.svg" width="22" alt=""> [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.nl.md) | Markdown · PDF | 1.0.0-rc.53 | [MD](examples/nl/notes.md) |

### Docs · Documenten

Schrijf rapporten met stijlen, tabellen en pagina-einden. Bewerk DOCX-bestanden en sla ze op als PDF. Open het rapport en wissel tussen A4, Letter en Legal. Controleer de pagina-einden in de miniaturen voordat je de pdf opslaat.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/nl/dark/docs.webp">
  <img src="assets/nl/light/docs.webp" width="100%" alt="Jaarverslag met regionale omzet en kolomgrafiek">
</picture>


### Sheets · Spreadsheets

Vergelijk bedragen met gegevensbalken in cellen. Analyseer bestellingen met filters, formules en draaitabellen. Sheets gebruikt FORECAST.ETS om met 16 kwartalen aan voorbeeldgegevens de volgende vier te voorspellen.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/nl/dark/sheets.webp">
  <img src="assets/nl/light/sheets.webp" width="100%" alt="Bestellingen met kolomgrafiek, lijngrafiek en ringdiagram per regio">
</picture>


### Slides · Presentaties

Presenteer resultaten met 3D-grafieken, overgangen en sprekersnotities. Pas kleuren en belichting aan in de voorvertoning. Begin met een diamodel, plaats objecten in lagen en oefen met sprekersnotities. Sla een kopie op als PPTX of ODP en controleer het resultaat.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/nl/dark/slides.webp">
  <img src="assets/nl/light/slides.webp" width="100%" alt="Driemaandelijkse resultaten met kolom- en donutdiagrammen">
</picture>

[Geef je gegevens diepte](assets/nl/light/materials.webp) · [3D](assets/nl/dark/materials.webp)


### Notes · Notities

Organiseer notities, link pagina's en maak flashcards. Identificeer elk notebook door zijn cover. Kies een map bij het opslaan. Notitieboeken worden lokaal opgeslagen met optionele synchronisatie via Nextcloud.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/nl/dark/notes.webp">
  <img src="assets/nl/light/notes.webp" width="100%" alt="Notitieboeken met geïllustreerde omslag">
</picture>

## Helion Core

- **Docs · Sheets · Slides** — Kies een sjabloon of open een recent bestand. De programma's delen instellingen voor het opstarten en afdrukken.
- **Nextcloud** — Sluit een gesynchroniseerde map of uw WebDAV-server aan. U kunt ook hele notebooks synchroniseren.
- **MCP** — Bepaal wat de assistent mag lezen en controleer de voorstellen voordat je ze toepast. Externe aanbieders kunnen gedeelde tekst en bestanden ontvangen. Controleer eerst de rechten.

<a name="install"></a>

## Installatie

Testversie. Werk met kopieën van je bestanden.

**AppImage** · Sta uitvoering toe in de bestandseigenschappen en dubbelklik op het bestand.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.53-x86_64.flatpak
```

GNOME 51 wordt zo nodig apart geïnstalleerd. De sandbox kan lokale agents en gedeelde mappen beperken. Pak een eventueel TAR-archief eerst uit.

### Compatibiliteit

U kunt DOCX, XLSX en PPTX bestanden openen. Geavanceerde formattering kan variëren. Controleer een kopie voordat u deelt.

- **Docs** — Geen binaire DOC of versleutelde bestanden.
- **Sheets** — Controleer macro’s, externe verbindingen en ETS-prognoses met de oorspronkelijke gegevens.
- **Slides** — Bewaar het MSLIDE-bestand voor materialen en diamodel.
- **Notes** — Het Notes-bestand bevat de tekst in Markdown zonder omslagen.

<a name="bench"></a>

## Prestaties

Mediaan van 5 starts met nieuw profiel en warme systeemcache. Zichtbaar venster in Xvfb en geheugen van het hoofdproces een seconde later. Los uitvoerbaar bestand.

Linux x86_64 · Xeon E5-2650 v2 · GTK Cairo

| Helion | Opstarttijd | RSS | Bewerkbaar voorbeeld |
| --- | ---: | ---: | ---: |
| Docs | 318 ms | 174 MiB | DOCX · 390 ms |
| Sheets | 287 ms | 169 MiB | XLSX · 308 ms |
| Slides | 327 ms | 192 MiB | MSLIDE · 474 ms |
| Notes | 556 ms | 215 MiB | — |

[Opstarttijd · CSV](docs/startup.csv) · [Sheets RC 23.2 · CSV](docs/helion-sheets-rc23.2.csv)

<a name="repos"></a>

## Repositories

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.nl.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.nl.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.nl.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.nl.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.nl.md) · [Helion Core](https://github.com/exo273/helion-docs/tree/main/vendor/helion-core) · [gethelion.app](https://gethelion.app)

Hoe gaat Helion met je bestanden om? Probeer eerst de voorbeelden. Vermeld bij verschillen de versie, je distributie en de stappen om het probleem met fictieve gegevens te reproduceren.

## Handtekening controleren

Download het pakket en het bijbehorende .sigstore.json-bestand naar dezelfde map. Gebruik vóór het openen Cosign 3 met de exacte pakketnaam. Ga alleen verder bij de melding `Verified OK`.

```sh
file='Helion-Docs-1.0.0-rc.53-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-suite/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licentie

Helion Suite valt onder de **AGPL-3.0** om ook in de cloud vrije software te blijven. Verspreid je een gewijzigde versie, behoud dan de licentie en lever de bijbehorende broncode. Bied je die versie als netwerkdienst aan, bied dan iedereen die er op afstand mee werkt gratis de broncode aan. Je documenten (XLSX, DOCX, PDF enz.) blijven van jou en vallen door het gebruik van de apps niet onder de AGPL.

*Onderdelen van derden behouden hun oorspronkelijke licenties. Helion Sheets gebruikt IronCalc onder MIT of Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
