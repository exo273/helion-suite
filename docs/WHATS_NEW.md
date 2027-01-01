# What’s new in Helion Suite

[Español](WHATS_NEW.es.md) · [Changelog](../CHANGELOG.md) · [Test results](VALIDATION.md)

## RC59 · Per-app updates

Check for a new version in Settings → General and choose which apps update daily. Run Installer 0.2 once to upgrade an existing 0.1 installation. The signed channel is hosted on gethelion.app. Flatpak manages its own updates.

**RC58** packages all four applications with headless commands. Build the separate CLI 1.0 RC1 launcher and its MCP server [from source](CLI.md).

## A ribbon for the desktop

In **Settings → Styles**, choose the ribbon or keep the compact toolbar. The ribbon pairs action names with GTK icons and original drawings for charts, shapes and tables. Each app keeps its own accent color. Narrow windows expose more commands through arrows or an overflow menu.

### [Helion Slides](https://github.com/exo273/helion-slides)

Pause and resume selected media from Slide Show with Ctrl+Space. Insert still adds audio and video. Native PPTX, ODP and MSLIDE templates can repeat entire slides.

![Slide Show controls above quarterly results](ribbon/slides.en.png)

### [Helion Sheets](https://github.com/exo273/helion-sheets)

Use the Insert tab for PivotTables and charts. From the CLI, validate formulas, recalculate a workbook and read named columns from CSV or XLSX for mail merge.

![Orders with conditional formatting and three charts](ribbon/sheets.en.png)

### [Helion Docs](https://github.com/exo273/helion-docs)

Insert a table or chart from the ribbon. Use native DOCX and ODT templates to repeat formatted paragraphs, select text with conditions and merge spreadsheet records.

![Insert tools above a report with a regional sales table](ribbon/docs.en.png)

### [Helion Notes](https://github.com/exo273/helion-notes)

The editor keeps Insert, Format, Style and Info in the side panel. Choose the ribbon for labeled icons. Use the CLI to inspect a library and export individual notes.

![Formatting and color controls beside the welcome note](ribbon/notes.en.png)

## One spreadsheet, two outputs

Build the [launcher and applications](CLI.md) and run these commands from the suite directory. The [two sample contacts](recipients.csv) produce one document and a presentation with three slides. Edit the [Word template](members.docx) or [presentation template](members.pptx) to change the output.

```sh
helion sheets records docs/recipients.csv
helion docs merge docs/members.docx docs/recipients.csv --combined list.docx
helion slides merge docs/members.pptx docs/recipients.csv --combined list.pptx
helion convert list.docx list.pdf
```

Use `--dry-run` on merge to check destinations first. Merge refuses existing files. For separate files, use a per-record template with `--outdir`.

The [unified MCP server](CLI.md#unified-mcp-server) offers five tools over stdio. It runs with your file permissions. Connect trusted clients only. Physical printing requires explicit opt-in.

## OpenDocument

The [RC58 comparison](OPENDOCUMENT.md) matched **183 of 199 pages** directly and **190** with time, path and review controls. Nine pages still differ. See [validation details](VALIDATION.md) for the schema checks and limitations.
