<p align="center"><a href="README.es.md">Español</a> · <strong>English</strong> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

![Helion Suite · Your office on Linux. Sheets and Slides with a quarterly report](assets/en/cover.png)

# Helion Suite

**[Download · 1.0.0-rc.53](https://github.com/exo273/helion-suite/releases/tag/v1.0.0-rc.53)** · [Changelog](CHANGELOG.md) · [What’s new](docs/WHATS_NEW.md) · [OpenDocument · RC16 → RC58](docs/OPENDOCUMENT.md) · [CLI](docs/CLI.md) · [Issues](https://github.com/exo273/helion-suite/issues) · Linux x86_64 · ARM64 (QEMU) · OpenDocument (ODT, ODS, ODP)

**On main** · Try the GTK ribbon and Helion CLI 1.0 RC1 from source. The RC53 downloads predate these changes. · [Test results](docs/VALIDATION.md)

Write a report, check the numbers and present the results on your Linux desktop. Helion brings together four native apps built with **Rust, GTK 4 and libadwaita**. Install them independently, work offline and save files without creating an account.

**1.0 release candidates · Linux x86_64 · AppImage and Flatpak**

[Experimental ARM64 · QEMU results and limitations](packaging/README.md#arm64-validation-scope)

[Announcement](docs/ANNOUNCEMENT.md#helion-suite-10-rc) · [Apps](#apps) · [Try Helion](#testing) · [Performance](#performance) · [Repositories](#repositories)

## Apps

Select an app to browse its code or open a sample in the last column. On GitHub, use **Download raw file** for the original file.

| App | What you can do | Version | Sample |
| --- | --- | --- | --- |
| <img src="assets/icons/docs.svg" width="22" alt=""> [Helion Docs](https://github.com/exo273/helion-docs) | Lay out pages and export PDF | 1.0.0-rc.53 | [DOCX](examples/en/report.docx) |
| <img src="assets/icons/sheets.svg" width="22" alt=""> [Helion Sheets](https://github.com/exo273/helion-sheets) | Analyze data and forecast trends | 1.0.0-rc.53 | [XLSX](examples/en/sales.xlsx) |
| <img src="assets/icons/slides.svg" width="22" alt=""> [Helion Slides](https://github.com/exo273/helion-slides) | Design slides and rehearse | 1.0.0-rc.53 | [MSLIDE](examples/en/deck.mslide) |
| <img src="assets/icons/notes.svg" width="22" alt=""> [Helion Notes](https://github.com/exo273/helion-notes) | Organize notes and study | 1.0.0-rc.53 | [MD](examples/en/notes.md) |

### Docs · From draft to PDF

Open a DOCX, adjust styles and check page breaks before printing. Switch between A4, Letter and Legal, add tables and charts, then save a PDF copy.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/en/dark/docs.webp">
  <img src="assets/en/light/docs.webp" width="100%" alt="Paginated document in Helion Docs">
</picture>

### Sheets · From orders to forecasts

Open the XLSX sample and filter orders. In-cell bars make it easy to compare amounts. To investigate a trend, group data in a pivot table and use **FORECAST.ETS** on a time series.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/en/dark/sheets.webp">
  <img src="assets/en/light/sheets.webp" width="100%" alt="Sales workbook with data bars in Helion Sheets">
</picture>

### Slides · Present the results

Edit chart values with a live preview. Adjust transparency, depth and lighting in the [material editor](assets/en/light/materials.webp) ([dark mode](assets/en/dark/materials.webp)). Rehearse with speaker notes and keep the MSLIDE original to edit materials later.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/en/dark/slides.webp">
  <img src="assets/en/light/slides.webp" width="100%" alt="Slide with bar and doughnut charts in Helion Slides">
</picture>

### Notes · A space for each project

Organize notebooks into spaces, link nested pages and turn notes into flashcards. Export a PDF with a table of contents and subpages. The Markdown sample contains the text only.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/en/dark/notes.webp">
  <img src="assets/en/light/notes.webp" width="100%" alt="A notebook in Helion Notes">
</picture>

## Shared desktop features

- **Start screen and templates.** Docs, Sheets and Slides share print preferences and offer 16 templates for reports, savings plans, presentations and more.
- **Optional Nextcloud sync.** Work in a synced folder or configure WebDAV. In Notes you can sync entire spaces.
- **Chat and MCP.** Connect a compatible agent in settings. Remote providers may receive the content you share. [Core setup](https://github.com/exo273/helion-docs/tree/main/vendor/helion-core).

## Testing

Release candidate. Work on copies of your files.

**If you received a package**, verify its SHA-256 against the checksums for that build. For AppImage, enable execution in file properties. For Flatpak, open the file in your software manager or use this Docs example.

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.53-x86_64.flatpak
```

Flatpak may require the GNOME 51 runtime and restrict access to local agents or shared folders.

**Microsoft Office compatibility.** Use copies of DOCX, XLSX and PPTX files. Check pagination, macros, external links and effects when exchanging files. Docs does not support binary DOC or encrypted documents.

## Performance

Median of five launches per app on Linux x86_64 with a Xeon E5-2650 v2. We measured time to a visible window in Xvfb with Cairo, a fresh profile and a warm system cache. Memory is the main process RSS one second later.

| App | Startup | RSS | Opening a sample |
| --- | ---: | ---: | ---: |
| Docs | 318 ms | 174 MiB | DOCX · 390 ms |
| Sheets | 287 ms | 169 MiB | XLSX · 308 ms |
| Slides | 327 ms | 192 MiB | MSLIDE · 474 ms |
| Notes | 556 ms | 215 MiB | — |

Tests used unpackaged native binaries. [35 launch and file opening measurements](docs/startup.csv) · [Separate Sheets RC 23.2 calculation benchmark](docs/helion-sheets-rc23.2.csv).

## Repositories

[Helion Docs](https://github.com/exo273/helion-docs) · [Helion Sheets](https://github.com/exo273/helion-sheets) · [Helion Slides](https://github.com/exo273/helion-slides) · [Helion Notes](https://github.com/exo273/helion-notes)

- [Helion Core](https://github.com/exo273/helion-docs/tree/main/vendor/helion-core) — Settings, sync and agents.
- [gethelion.app](https://gethelion.app)

Found a problem? Open an issue in the app repository or here. Include your version, distribution and steps to reproduce. Use fictional data in examples.

## Verify the signature

Download the package and its .sigstore.json file to the same folder. Before opening it, run Cosign 3 with the exact package name. Proceed only if you see `Verified OK`.

```sh
file='Helion-Docs-1.0.0-rc.53-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-suite/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## License

Helion Suite is released under **AGPL-3.0** to keep it open over time, including in the cloud. If you distribute a modified version, retain the license and provide the corresponding source. If you run a modified version as a network service, offer that source free of charge to everyone who interacts with it remotely. Your documents (XLSX, DOCX, PDF, etc.) remain yours. Using the apps does not put them under the AGPL.

*Third-party components retain their original licenses. Helion Sheets uses IronCalc under MIT or Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
