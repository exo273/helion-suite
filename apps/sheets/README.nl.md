<div align="center">
  <img src="helion-sheets.svg" width="88" alt="">
  <h1>Helion Sheets</h1>
  <p><strong>Een spreadsheetprogramma voor Linux</strong><br>1.0 RC58 · Linux · Rust · GTK 4 · libadwaita</p>
  <p><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <strong>Nederlands</strong> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>
  <p><a href="#start">Installatie</a> · <a href="#excel">Compatibiliteit met Excel</a> · <a href="#bench">Prestaties</a> · <a href="MANUAL.md">Handleiding (ES)</a></p>
</div>

**[Downloaden · 1.0.0-rc.58](https://github.com/exo273/helion-sheets/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Wat is er nieuw?](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-sheets/issues) · XLSX · ODS · CSV

Testversie. Werk met kopieën van je bestanden.

Open Excel-werkmappen onder Linux en maak rapporten met [IronCalc](https://github.com/ironcalc/IronCalc) en het compacte lint van Helion.

![Helion Sheets — Functies](editor.png)

## Functies

- Bewerk cellen met F2, vul bereiken, pas opmaak toe en controleer fouten en koppelingen. Alt+↓ opent filters en keuzelijsten.
- Groepeer datums en tijden, voeg berekende velden toe en koppel draaitabellen via slicers en tijdlijnen. Bronbereiken kunnen automatisch meegroeien.
- Open XLSX, XLSM, CSV en TSV. Bewaar een XLSX-kopie of exporteer naar CSV of PDF. Alt+F8 toont VBA en VBScript zonder de code uit te voeren. XLSX-kopieën bevatten geen macro’s.
- Helion Core synchroniseert bestanden met Nextcloud en verbindt agents via chat of MCP. Ook weggefilterde rijen kunnen worden gedeeld.

**Voorbeelden** · [Ventas.xlsx](Ventas.xlsx) · [Pedidos.xlsx](Pedidos.xlsx) · [Resumen.xlsx](Resumen.xlsx) · [Presupuesto.xlsx](Presupuesto.xlsx)

Wijzig D3 in **Ventas.xlsx** van 6 in 10. F3 verandert van 450 in 750 en beide grafieken worden bijgewerkt. Ctrl+Z maakt dit ongedaan.

**Spaanse handleiding** · [Sneltoetsen](MANUAL.md#teclado) · [Automatisch herstel](MANUAL.md#apertura-y-recuperación) · [Afdrukken en PDF](MANUAL.md#impresión-y-pdf) · [Agenten en Nextcloud](MANUAL.md#helion-core)

<details>
<summary>Draaitabellen, grafieken, afdrukken en macro’s</summary>

![Groepeer datums en tijden, voeg berekende velden toe en koppel draaitabellen via slicers en tijdlijnen](dinamica.png)
![Voorbeelden — Ventas](grafico.png)
![PDF](impresion.png)
![VBA](macros.png)

</details>

<a name="excel"></a>

## Compatibiliteit met Excel

| Test | Resultaat |
| --- | ---: |
| Lokaal geteste functies | 509 / 524 (97,14 %) |
| Overeenkomende formules · automatische detectie, 15 bestanden | 25 319 / 25 319 |
| Vaste decimale komma · 14 openbare bestanden | 8 659 / 8 670 |
| 33 ETS-prognoses · gemiddelde absolute procentuele afwijking / maximum | 0,6925 % / 3,3458 % |

Vergelijking met opgeslagen waarden bij openen en opnieuw openen. De catalogusdekking zegt niets over volledige gelijkwaardigheid. Vijftien functies vereisen extra diensten. ETS geeft benaderingen. Excel voor het web behield de zeven subtotalen en het totaal van 4.520.

[Excel · ETS · VBA (ES)](COMPATIBILITY.md) · [524 (EN / ES)](COMPATIBILITY.md#índice-de-funciones-del-motor)

<a name="bench"></a>

## Prestaties

100.004 cellen met 25.000 vermenigvuldigingen. Tien metingen na een opwarmronde, zonder interface of schijftoegang. Excel is niet getimed. F9 meet de herberekening.

| Bewerking | Mediaan (ms) | Min – Max (ms) |
| --- | ---: | ---: |
| CSV importeren en berekenen | **346,71** | 339,30 – 359,61 |
| Opnieuw berekenen zonder wijzigingen | **10,90** | 10,85 – 11,34 |
| Momentopname in geheugen | **12,94** | 12,29 – 14,67 |
| XLSX opnieuw openen in geheugen | **884,25** | 867,35 – 901,81 |

[RC23.2 · CSV · 10 metingen](benchmarks/rc23.2.csv) · [files::tests::large_import](src/files.rs) · [Rust 1.101.0 · x86_64 · Xeon E5-2650 v2](BENCHMARKS.md)

<a name="start"></a>

## Installatie

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Pango · Cairo · libsoup 3 · [Helion Core](vendor/helion-core/)

```sh
git clone https://github.com/exo273/helion-sheets.git
cd helion-sheets
export CARGO_NET_GIT_FETCH_WITH_CLI=true
cargo test --locked
cargo build --release --locked
./target/release/helion-sheets --install
```

Kies uit 14 talen onder **Beeld → Taal** en start Sheets opnieuw. Engels is de standaardtaal. Sommige vensters en formules blijven Spaans.

[Helion Core](vendor/helion-core/) · [Docs](https://github.com/exo273/helion-docs) · [Slides](https://github.com/exo273/helion-slides) · [Notes](https://github.com/exo273/helion-notes)

[Handleiding (ES)](MANUAL.md) · [Roadmap](ROADMAP.md) · [Git](CONTRIBUTING.md) · [SVG](helion-sheets.svg) · [Sticker](helion-sheets-sticker.svg)

## Handtekening controleren

Download het pakket en het bijbehorende .sigstore.json-bestand naar dezelfde map. Gebruik vóór het openen Cosign 3 met de exacte pakketnaam. Ga alleen verder bij de melding `Verified OK`.

```sh
file='Helion-Sheets-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-sheets/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licentie

Helion Suite valt onder de **AGPL-3.0** om ook in de cloud vrije software te blijven. Verspreid je een gewijzigde versie, behoud dan de licentie en lever de bijbehorende broncode. Bied je die versie als netwerkdienst aan, bied dan iedereen die er op afstand mee werkt gratis de broncode aan. Je documenten (XLSX, DOCX, PDF enz.) blijven van jou en vallen door het gebruik van de apps niet onder de AGPL.

*Onderdelen van derden behouden hun oorspronkelijke licenties. Helion Sheets gebruikt IronCalc onder MIT of Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
