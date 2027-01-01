<div align="center">
  <img src="helion-sheets.svg" width="88" alt="">
  <h1>Helion Sheets</h1>
  <p><strong>Ett kalkylprogram för Linux</strong><br>1.0 RC58 · Linux · Rust · GTK 4 · libadwaita</p>
  <p><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <strong>Svenska</strong> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>
  <p><a href="#start">Installation</a> · <a href="#excel">Excel-kompatibilitet</a> · <a href="#bench">Prestanda</a> · <a href="MANUAL.md">Handbok (ES)</a></p>
</div>

**[Hämta · 1.0.0-rc.58](https://github.com/exo273/helion-sheets/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Nyheter](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-sheets/issues) · XLSX · ODS · CSV

Förhandsversion. Arbeta med kopior av dina filer.

Öppna Excel-arbetsböcker i Linux och skapa rapporter med [IronCalc](https://github.com/ironcalc/IronCalc) och Helions kompakta menyfliksområde.

![Helion Sheets — Funktioner](editor.png)

## Funktioner

- Redigera celler med F2, fyll områden, ändra format och granska fel och länkar. Alt+↓ öppnar filter och listrutor.
- Gruppera datum och tider, skapa beräknade fält och koppla ihop pivottabeller med utsnitt och tidslinjer. Källområden kan växa automatiskt.
- Öppna XLSX, XLSM, CSV och TSV. Spara en XLSX-kopia eller exportera till CSV eller PDF. Alt+F8 visar VBA och VBScript utan att köra kod. XLSX-kopior saknar makron.
- Helion Core synkroniserar filer med Nextcloud och ansluter agenter via chatt eller MCP. Bortfiltrerade rader kan ingå i delade data.

**Exempel** · [Ventas.xlsx](Ventas.xlsx) · [Pedidos.xlsx](Pedidos.xlsx) · [Resumen.xlsx](Resumen.xlsx) · [Presupuesto.xlsx](Presupuesto.xlsx)

Ändra D3 från 6 till 10 i **Ventas.xlsx**. F3 ändras från 450 till 750 och båda diagrammen uppdateras. Ctrl+Z ångrar ändringen.

**Handbok på spanska** · [Kortkommandon](MANUAL.md#teclado) · [Automatisk återställning](MANUAL.md#apertura-y-recuperación) · [Utskrift och PDF](MANUAL.md#impresión-y-pdf) · [Agenter och Nextcloud](MANUAL.md#helion-core)

<details>
<summary>Pivottabeller, diagram, utskrift och makron</summary>

![Gruppera datum och tider, skapa beräknade fält och koppla ihop pivottabeller med utsnitt och tidslinjer](dinamica.png)
![Exempel — Ventas](grafico.png)
![PDF](impresion.png)
![VBA](macros.png)

</details>

<a name="excel"></a>

## Excel-kompatibilitet

| Test | Resultat |
| --- | ---: |
| Lokalt testade funktioner | 509 / 524 (97,14 %) |
| Matchande formler · automatisk identifiering, 15 filer | 25 319 / 25 319 |
| Tvingat decimalkomma · 14 offentliga filer | 8 659 / 8 670 |
| 33 ETS-prognoser · genomsnittlig absolut procentuell avvikelse / maximum | 0,6925 % / 3,3458 % |

Jämförelse med sparade värden när filerna öppnades och efter att de sparats och öppnats igen. Testtäckningen visar inte fullständig likvärdighet. 15 funktioner kräver ytterligare tjänster. ETS är ungefärligt. Excel för webben behöll sju delsummor och totalsumman 4 520.

[Excel · ETS · VBA (ES)](COMPATIBILITY.md) · [524 (EN / ES)](COMPATIBILITY.md#índice-de-funciones-del-motor)

<a name="bench"></a>

## Prestanda

100 004 celler och 25 000 multiplikationer. Tio körningar efter uppvärmning, utan gränssnitt eller diskåtkomst. Excel tidtogs inte. F9 mäter omberäkningen.

| Moment | Median (ms) | Min – Max (ms) |
| --- | ---: | ---: |
| Importera CSV och beräkna | **346,71** | 339,30 – 359,61 |
| Beräkna igen utan ändringar | **10,90** | 10,85 – 11,34 |
| Ögonblicksbild i minnet | **12,94** | 12,29 – 14,67 |
| Öppna XLSX igen i minnet | **884,25** | 867,35 – 901,81 |

[RC23.2 · CSV · 10 mätningar](benchmarks/rc23.2.csv) · [files::tests::large_import](src/files.rs) · [Rust 1.101.0 · x86_64 · Xeon E5-2650 v2](BENCHMARKS.md)

<a name="start"></a>

## Installation

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Pango · Cairo · libsoup 3 · [Helion Core](vendor/helion-core/)

```sh
git clone https://github.com/exo273/helion-sheets.git
cd helion-sheets
export CARGO_NET_GIT_FETCH_WITH_CLI=true
cargo test --locked
cargo build --release --locked
./target/release/helion-sheets --install
```

Välj bland 14 språk under **Visa → Språk** och starta om Sheets. Engelska är standardspråket.

[Helion Core](vendor/helion-core/) · [Docs](https://github.com/exo273/helion-docs) · [Slides](https://github.com/exo273/helion-slides) · [Notes](https://github.com/exo273/helion-notes)

[Handbok (ES)](MANUAL.md) · [Roadmap](ROADMAP.md) · [Git](CONTRIBUTING.md) · [SVG](helion-sheets.svg) · [Sticker](helion-sheets-sticker.svg)

## Verifiera signaturen

Hämta paketet och dess .sigstore.json-fil till samma mapp. Kör Cosign 3 med paketets exakta namn innan du öppnar det. Fortsätt bara om du ser `Verified OK`.

```sh
file='Helion-Sheets-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-sheets/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licens

Helion Suite ges ut under **AGPL-3.0** för att förbli fri programvara även i molnet. Om du distribuerar en ändrad version ska du behålla licensen och tillhandahålla motsvarande källkod. Om du erbjuder den som nätverkstjänst ska du erbjuda koden kostnadsfritt till alla som använder den på distans. Dina dokument (XLSX, DOCX, PDF med mera) förblir dina och omfattas inte av AGPL genom att du använder apparna.

*Tredjepartskomponenter behåller sina ursprungliga licenser. Helion Sheets använder IronCalc under MIT eller Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
