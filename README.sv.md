<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <strong>Svenska</strong> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

![Helion Suite · Ditt kontor på Linux.](assets/sv/cover.png)

# Helion Suite

**[Hämta · 1.0.0-rc.53](https://github.com/exo273/helion-suite/releases/tag/v1.0.0-rc.53)** · [Changelog](CHANGELOG.md) · [Nyheter](docs/WHATS_NEW.md) · [OpenDocument · RC16 → RC58](docs/OPENDOCUMENT.md) · [CLI](docs/CLI.md) · [Issues](https://github.com/exo273/helion-suite/issues) · Linux x86_64 · ARM64 (QEMU) · OpenDocument (ODT, ODS, ODP)

Skriv dokument, analysera data, skapa presentationer och ta anteckningar. Fyra inhemska applikationer som fungerar offline.

**Linux x86_64 · Rust · GTK 4 · libadwaita · AppImage · Flatpak**

[Nyhet](docs/ANNOUNCEMENT.sv.md) · [Installation](#install) · [Prestanda](#bench) · [Kodförråd](#repos)

## Appar

| Helion | Kompatibilitet | RC | Redigerbart exempel |
| --- | --- | --- | --- |
| <img src="assets/icons/docs.svg" width="22" alt=""> [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.sv.md) | DOCX · PDF | 1.0.0-rc.53 | [DOCX](examples/sv/report.docx) |
| <img src="assets/icons/sheets.svg" width="22" alt=""> [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.sv.md) | XLSX · CSV | 1.0.0-rc.53 | [XLSX](examples/sv/sales.xlsx) |
| <img src="assets/icons/slides.svg" width="22" alt=""> [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.sv.md) | MSLIDE · PPTX · ODP | 1.0.0-rc.53 | [MSLIDE](examples/sv/deck.mslide) |
| <img src="assets/icons/notes.svg" width="22" alt=""> [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.sv.md) | Markdown · PDF | 1.0.0-rc.53 | [MD](examples/sv/notes.md) |

### Docs · Dokument

Skriv rapporter med formatmallar, tabeller och sidbrytningar. Redigera DOCX-filer och exportera till PDF. Öppna rapporten och växla mellan A4, Letter och Legal. Kontrollera sidbrytningarna i miniatyrerna innan du sparar som PDF.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/sv/dark/docs.webp">
  <img src="assets/sv/light/docs.webp" width="100%" alt="Årsrapport med regional försäljning och kolumndiagram">
</picture>


### Sheets · Kalkylblad

Jämför belopp med datastaplar i cellerna. Analysera beställningar med filter, formler och pivottabeller. Sheets använder FORECAST.ETS för att beräkna de kommande fyra kvartalen utifrån 16 kvartal med exempeldata.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/sv/dark/sheets.webp">
  <img src="assets/sv/light/sheets.webp" width="100%" alt="Beställningar med stapel-, linje- och ringdiagram per region">
</picture>


### Slides · Presentationer

Presentera resultat med 3D-diagram, övergångar och stödanteckningar. Justera färger och belysning i förhandsvisningen. Utgå från en bildbakgrund, ordna objekt i lager och öva med stödanteckningar. Spara en kopia som PPTX eller ODP och granska resultatet.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/sv/dark/slides.webp">
  <img src="assets/sv/light/slides.webp" width="100%" alt="Kvartalsresultat med stapeldiagram och ringdiagram">
</picture>

[Ge dina data djup](assets/sv/light/materials.webp) · [3D](assets/sv/dark/materials.webp)


### Notes · Anteckningar

Organisera anteckningar, länksidor och skapa flashcards. Identifiera varje anteckningsbok med dess omslag. Välj en mapp när du sparar. Anteckningsböcker lagras lokalt med valfri synkronisering via Nextcloud.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/sv/dark/notes.webp">
  <img src="assets/sv/light/notes.webp" width="100%" alt="Anteckningsböcker med illustrerade covers">
</picture>

## Helion Core

- **Docs · Sheets · Slides** — Välj en mall eller öppna en ny fil. Ansökningarna delar start- och utskriftsinställningar.
- **Nextcloud** — Anslut en synkroniserad mapp eller din WebDAV-server. Du kan också synkrossa hela anteckningsböcker.
- **MCP** — Välj vad assistenten får läsa och granska förslagen innan du använder dem. En extern leverantör kan få delade texter och filer. Kontrollera behörigheter först.

<a name="install"></a>

## Installation

Förhandsversion. Arbeta med kopior av dina filer.

**AppImage** · Tillåt körning i filegenskaperna och dubbelklicka på filen.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.53-x86_64.flatpak
```

GNOME 51 installeras separat vid behov. Sandlådan kan begränsa lokala agenter och delade mappar. Packa först upp TAR-arkivet om du fått ett sådant.

### Kompatibilitet

Du kan öppna DOCX, XLSX och PPTX-filer. Avancerad formatering kan variera. Kontrollera en kopia innan du delar.

- **Docs** — Binär DOC och krypterade dokument stöds inte.
- **Sheets** — Kontrollera makron, externa anslutningar och ETS-prognoser mot originaldata.
- **Slides** — Behåll MSLIDE för material och bildbakgrund.
- **Notes** — Notes-filen innehåller texten i Markdown utan omslag.

<a name="bench"></a>

## Prestanda

Median från 5 starter med ny profil och varm systemcache. Synligt fönster i Xvfb och huvudprocessens minne en sekund senare. Inbyggd binärfil utan paket.

Linux x86_64 · Xeon E5-2650 v2 · GTK Cairo

| Helion | Starttid | RSS | Redigerbart exempel |
| --- | ---: | ---: | ---: |
| Docs | 318 ms | 174 MiB | DOCX · 390 ms |
| Sheets | 287 ms | 169 MiB | XLSX · 308 ms |
| Slides | 327 ms | 192 MiB | MSLIDE · 474 ms |
| Notes | 556 ms | 215 MiB | — |

[Starttid · CSV](docs/startup.csv) · [Sheets RC 23.2 · CSV](docs/helion-sheets-rc23.2.csv)

<a name="repos"></a>

## Kodförråd

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.sv.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.sv.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.sv.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.sv.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.sv.md) · [Helion Core](https://github.com/exo273/helion-docs/tree/main/vendor/helion-core) · [gethelion.app](https://gethelion.app)

Hur fungerar Helion med dina filer? Börja med exemplen. Ange version, distribution och stegen för att återskapa eventuella skillnader med påhittade data.

## Verifiera signaturen

Hämta paketet och dess .sigstore.json-fil till samma mapp. Kör Cosign 3 med paketets exakta namn innan du öppnar det. Fortsätt bara om du ser `Verified OK`.

```sh
file='Helion-Docs-1.0.0-rc.53-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-suite/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licens

Helion Suite ges ut under **AGPL-3.0** för att förbli fri programvara även i molnet. Om du distribuerar en ändrad version ska du behålla licensen och tillhandahålla motsvarande källkod. Om du erbjuder den som nätverkstjänst ska du erbjuda koden kostnadsfritt till alla som använder den på distans. Dina dokument (XLSX, DOCX, PDF med mera) förblir dina och omfattas inte av AGPL genom att du använder apparna.

*Tredjepartskomponenter behåller sina ursprungliga licenser. Helion Sheets använder IronCalc under MIT eller Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
