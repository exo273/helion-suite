<div align="center">
  <img src="helion-sheets.svg" width="88" alt="">
  <h1>Helion Sheets</h1>
  <p><strong>A native spreadsheet for Linux</strong><br>1.0 RC58 · Linux · Rust · GTK 4 · libadwaita</p>
  <p><a href="README.es.md">Español</a> · <strong>English</strong> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>
  <p><a href="#start">Installation</a> · <a href="#excel">Excel compatibility</a> · <a href="#bench">Performance</a> · <a href="MANUAL.md">User guide (ES)</a></p>
</div>

**[Download · 1.0.0-rc.58](https://github.com/exo273/helion-sheets/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [What’s new](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-sheets/issues) · XLSX · ODS · CSV

**RC58**

Use the Insert tab for PivotTables and charts. From the CLI, validate formulas, recalculate a workbook and read named columns from CSV or XLSX for mail merge.

![Helion Sheets · Orders with conditional formatting and three charts](docs/ribbon/sheets.en.png)

Release candidate. Work on copies of your files.

Open Excel workbooks on Linux, trace calculations and turn data into charts and reports. Helion Sheets uses [IronCalc](https://github.com/ironcalc/IronCalc) and shares a compact ribbon with Docs and Slides.

![Helion Sheets — Features](editor.png)

## Features

- **Edit.** Press F2 to edit a cell. Fill ranges, format and merge cells, inspect errors and links, and search for functions in English or Spanish. Set separators per workbook. Alt+↓ opens a filter or a validation list.
- **Analyze.** Group dates and times, add calculated fields and connect PivotTables with shared slicers and floating timelines. Link charts to reports and expand source ranges as you append rows.
- **Files.** Open XLSX, XLSM, CSV and TSV in the background. Save an XLSX copy, export CSV values or preview a print area as PDF. Alt+F8 inspects VBA and VBScript without running them. XLSX copies omit macros.
- **Helion Core.** Sync saved workbooks with Nextcloud and use agents through chat or MCP. Review the data before granting access. Shared text can include filtered rows.

**Sample workbooks** · [Ventas.xlsx](Ventas.xlsx) · [Pedidos.xlsx](Pedidos.xlsx) · [Resumen.xlsx](Resumen.xlsx) · [Presupuesto.xlsx](Presupuesto.xlsx)

In **Ventas.xlsx**, change D3 from 6 to 10. F3 goes from 450 to 750 and both charts update. Press Ctrl+Z to undo.

**Explore the Spanish guide** · [Keyboard shortcuts](MANUAL.md#teclado) · [Automatic recovery](MANUAL.md#apertura-y-recuperación) · [Printing and PDF](MANUAL.md#impresión-y-pdf) · [Agents and Nextcloud](MANUAL.md#helion-core)

<details>
<summary>View PivotTables, charts, printing and macros</summary>

![**Analyze](dinamica.png)
![Sample workbooks — Ventas](grafico.png)
![PDF](impresion.png)
![VBA](macros.png)

</details>

<a name="excel"></a>

## Excel compatibility

| Test | Result |
| --- | ---: |
| Functions with local test cases | 509 / 524 (97.14 %) |
| Matching formulas · automatic locale, 15 workbooks | 25 319 / 25 319 |
| Forced decimal comma · 14 public workbooks | 8 659 / 8 670 |
| 33 ETS forecasts · mean absolute percentage difference / maximum | 0.6925 % / 3.3458 % |

Results were compared with cached values on opening and after saving and reopening. Catalog coverage does not measure overall parity. Fifteen functions require additional providers. ETS is approximate. Excel for the web retained all seven subtotals and the 4,520 total after reopening the mixed-date sample.

[Excel · ETS · VBA (ES)](COMPATIBILITY.md) · [524 (EN / ES)](COMPATIBILITY.md#índice-de-funciones-del-motor)

<a name="bench"></a>

## Performance

100,004 cells with 25,000 multiplications. Ten local runs after one warm-up, excluding UI and disk I/O. Excel was not timed. Press F9 to time your own workbook.

| Operation | Median (ms) | Min – Max (ms) |
| --- | ---: | ---: |
| Import CSV and calculate | **346.71** | 339.30 – 359.61 |
| Recalculate unchanged data | **10.90** | 10.85 – 11.34 |
| Take an in-memory snapshot | **12.94** | 12.29 – 14.67 |
| Reopen XLSX in memory | **884.25** | 867.35 – 901.81 |

[RC23.2 · CSV · 10 runs](benchmarks/rc23.2.csv) · [files::tests::large_import](src/files.rs) · [Rust 1.101.0 · x86_64 · Xeon E5-2650 v2](BENCHMARKS.md)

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

Choose one of 14 languages under **View → Language**, close all windows and reopen Sheets. English is the default language. Some dialogs and formula names remain in Spanish.

[Helion Core](vendor/helion-core/) · [Docs](https://github.com/exo273/helion-docs) · [Slides](https://github.com/exo273/helion-slides) · [Notes](https://github.com/exo273/helion-notes)

[User guide (ES)](MANUAL.md) · [Roadmap](ROADMAP.md) · [Git](CONTRIBUTING.md) · [SVG](helion-sheets.svg) · [Sticker](helion-sheets-sticker.svg)

## Verify the signature

Download the package and its .sigstore.json file to the same folder. Before opening it, run Cosign 3 with the exact package name. Proceed only if you see `Verified OK`.

```sh
file='Helion-Sheets-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-sheets/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## License

Helion Suite is released under **AGPL-3.0** to keep it open over time, including in the cloud. If you distribute a modified version, retain the license and provide the corresponding source. If you run a modified version as a network service, offer that source free of charge to everyone who interacts with it remotely. Your documents (XLSX, DOCX, PDF, etc.) remain yours. Using the apps does not put them under the AGPL.

*Third-party components retain their original licenses. Helion Sheets uses IronCalc under MIT or Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
