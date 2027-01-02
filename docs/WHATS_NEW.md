# What’s new in Helion Suite

[Español](WHATS_NEW.es.md) · [Changelog](../CHANGELOG.md) · [Test results](VALIDATION.md)

## RC73 · Text selection and formula editing

### Contributions by Elias Khanzada ([@enzuru](https://github.com/enzuru))

* [#9 · Docs](https://github.com/exo273/helion-suite/pull/9) Selection highlighting follows centered and right-aligned text.
* [#8 · Sheets](https://github.com/exo273/helion-suite/pull/8) Clicking a cell while editing a formula respects the insertion context and avoids unwanted references.
* [#7 · Sheets](https://github.com/exo273/helion-suite/pull/7) Formula errors follow the selected language.

## Desktop changes since RC60

Docs, Sheets and Slides show a compact tab even with one document open. Switch files without losing your place in each editor. Compact toolbars also have smaller accent icons.

Sheets now places a chart where you release the pointer, including across frozen and scrolled columns. Dropping a chart in place keeps your redo history.

## RC73 · Data bars in wider columns

Strict ODS export extends gradient bars in wide columns while retaining the cell links. The audit now tracks changes to equation dimensions when Impress opens a presentation. [Results](RC73.es.md)

## RC72 · Smoother data bars in Sheets

Strict ODS export softens the first gradient band while preserving the rule color. [Validation results](RC72.es.md)

## RC71 · Linked data bars

Sheets improves gradient alignment across rows. The audit checks Impress equations after an unchanged save and verifies chart values after recalculation in Calc. [Results](OPENDOCUMENT.md)

## RC70 · Editable equations and data bars

Slides improves the fit of padded equations in Impress. Sheets adjusts linked gradients in wide columns. Three pages still differ in the strict comparison. [Results](OPENDOCUMENT.md)

## RC69 · OpenDocument text and data bars

Docs matches 59/59 reference pages in strict mode. Sheets aligns gradient bars more closely with Calc rows. Three pages still differ across the suite. [Results](OPENDOCUMENT.md)

## RC68 · Text borders in Writer

Strict ODT exports keep the frame transparent behind shadowed text with open borders. One pixel still differs in the sample. [Comparison and editing tests](OPENDOCUMENT.md)

## RC67 · OpenDocument data bars

Strict ODS saves refine bar alignment and spacing. Editing tests now cover both Calc and Impress on two LibreOffice versions. [Validation](OPENDOCUMENT.md)

## RC66 · OpenDocument editing

Strict saves improve the layering of adjacent borders and the shade of linked bars. We verified real formula edits in two Impress versions. [Validation](OPENDOCUMENT.md)

## RC65 · Equation spacing and data bars

Strict saves retain side spacing around supported equations without adding more space on each save. Sheets adjusts linked data bars. [Validation](OPENDOCUMENT.md)

## RC64 · Keep formulas editable in Impress

Strict ODP saves now give Impress the equation before the preview. Both tested formulas survived a save in Impress, with minor spacing differences. Strict ODT and ODS saves also improve relief borders and data bars. [Validation](OPENDOCUMENT.md)

## RC63 · More accurate strict OpenDocument saves

Both strict saves matched 197 of 199 pages, including every Slides page. Keep the default profile for editing equations in Impress. See the [validation results](OPENDOCUMENT.md).

## RC62 · Choose how to save OpenDocument files

The default profile preserves Writer borders and Calc data bars. For workflows requiring strict XML, enable **Save in strict ODF 1.3** in **Settings → Styles**. This can change borders, data bars and equations. See the [two-profile comparison](OPENDOCUMENT.md).

## RC61 · OpenDocument in Sheets

All 65 spreadsheet pages in the validation set matched after the ordinary save. Sheets samples intermediate colors and preserves native Calc data bars on imported sheets. Choose hybrid export for extension-free XML. It represents bar intensity through cell shading.

[Full audit](OPENDOCUMENT.md) · [Per-file results](rc61-audit.csv)

## RC60 · Sheets and language improvements

Thank you to [Elias Khanzada (@enzuru)](https://github.com/enzuru) for three contributions to Helion Sheets.

* [#4](https://github.com/exo273/helion-suite/pull/4) New sheets use the interface language. Existing sheet names stay unchanged.
* [#5](https://github.com/exo273/helion-suite/pull/5) Select row or column headers, then drag the selection to reorder it. Undo restores the move in one step.
* [#6](https://github.com/exo273/helion-suite/pull/6) Use Ctrl+S to save opened XLSX and ODS files in place. Use Save As to keep the original.

During review we fixed Unicode name collisions and formula error locations, prevented moves that would split dropdown sources, and preserved XLSX worksheet protection attributes. Sheets checks for external changes from the start of import. When a file version is unavailable, save a copy. Keep backups of important workbooks, especially when converting formats.

More dialogs and messages follow the selected language across Docs, Sheets, Slides, Notes and Core. Installer 0.3.1 adds localized controls. CLI stays at 1.0 RC2.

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
