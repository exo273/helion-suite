# Changelog

## 1.0.0-rc.75 · Flatpak file creation (unreleased)

* [Issue #10](https://github.com/exo273/helion-suite/issues/10), reported by [@quentez](https://github.com/quentez). Docs can save new documents and Slides can export ODP copies through the Flatpak document portal when it rejects hard links.
* Core now shares the same publication code with the headless CLI and mail merge. Linux uses an atomic move with `RENAME_NOREPLACE` when hard links are unavailable. Existing files and dangling symlinks remain protected. Publication fails if neither operation is supported.
* Tested on x86_64 with GNOME Platform 51 and the document portal. Tests covered DOCX creation, all four protected ODP exports, CLI output, two CSV merge records and refusal to overwrite existing files.

## 1.0.0-rc.74 · OpenDocument validation

* [RC74 audit](docs/RC74.es.md) improved the alignment of editable equations and wide gradient bars. Both saves retained strict validation for 118 of 118 documents and pixel equality for 196 of 199 pages.

## 1.0.0-rc.73 · Desktop release since RC60

### Contributions by Elias Khanzada ([@enzuru](https://github.com/enzuru))

* [#9 · Docs](https://github.com/exo273/helion-suite/pull/9) Selection highlighting follows centered and right-aligned text.
* [#8 · Sheets](https://github.com/exo273/helion-suite/pull/8) Clicking a cell while editing a formula respects the insertion context and avoids unwanted references.
* [#7 · Sheets](https://github.com/exo273/helion-suite/pull/7) Formula errors follow the selected language.

### Desktop changes since RC60

- Docs, Sheets and Slides now show compact document tabs from the first file. Each document has its own editing state. The compact toolbar uses small accent icons.
- Sheets uses the final pointer position when dropping a chart. Dropping it in place preserves redo history. Regression tests cover frozen and scrolled columns.

### Linked bar length and formula frame diagnostics

Strict ODF 1.3 checks passed for all 118 files in both cycles. Exact visual matches remain at 196/199 pages. The Sheets bar page has 4.67% less absolute RGB error at 640 px. Both formulas remained editable in Impress 24.2 and 26.8 alpha. The new geometry check detected narrower frames on import in 24.2. [Audit](docs/RC73.es.md)

## 1.0.0-rc.72 · ODS gradients and visual checks at three resolutions

Strict ODF 1.3 XML and manifest checks passed for 118/118 files in both cycles. Exact matches remain at 196/199 pages. At 640 px the Sheets data bar page went from 2,252 to 2,058 differing pixels. Two equation pages still differ by 53 and 70 pixels. Both equations remained editable in Impress 24.2 and 26.8 alpha. [Audit](docs/RC72.es.md)

## 1.0.0-rc.71 · Linked data bars and Impress save checks

- Sheets adjusts the gradient frame without changing the cell grid. Differing pixels on the affected page fell from 2,346 to 2,252.
- The audit now saves and reopens both Impress formulas before editing them. It also checks the linked Calc series and all eight cached values after recalculation.
- Strict XML and manifest validation passed twice for 118/118 files. Exact page matches remain at 196/199. [Results](docs/OPENDOCUMENT.md)

## 1.0.0-rc.70 · Editable equations and linked gradients

- Slides adjusts padded inline MathML within the original frame. Both equations survived saving and editing in Impress 24.2.7.2 and 26.8 alpha.
- Sheets refines gradient lengths and endpoint colors. The affected page went from 2,834 to 2,346 differing pixels.
- Strict XML and manifest checks passed for 118/118 files twice. Exact page matches remain at 196/199. [Results](docs/OPENDOCUMENT.md)

## 1.0.0-rc.69 · Writer borders and Calc data bars

- Docs now matches all 59 reference pages. A new Writer check covers editing the final character of framed text.
- Sheets improves linked gradient bars. Absolute RGB error on the affected page fell by 11.5%.
- Both strict saves passed 118/118 XML and manifest checks, with 196/199 exact pages. All four Impress equation edits survived reopening. [Results](docs/OPENDOCUMENT.md)

## 1.0.0-rc.68 · Transparent text borders in strict ODT

- Docs preserves editable text and paints open borders with shadows inside transparent frames. The Writer sample dropped from 23 differing pixels to one.
- The new Rust comparison example reports pixel counts, RGB differences and bounds. Strict validation passed for 118/118 files twice, with 195/199 identical pages and four successful Impress equation edits. [Results](docs/OPENDOCUMENT.md)

## 1.0.0-rc.67 · Linked bars and LibreOffice editing checks

- Sheets adjusts the horizontal offset and gap of linked data bars in strict ODS files.
- A repeatable UNO check now edits, saves and reopens formulas in Impress and Calc. Both applications passed on 24.2.7 and 26.8 alpha.
- Both strict cycles passed XML checks for 118/118 files. Exact matches remain at 195/199 pages. [Audit](docs/RC67.es.md)

## 1.0.0-rc.66 · Strict OpenDocument round trips

- Docs isolates adjacent paragraph and character borders. Sheets adjusts the gradient on linked bars. Slides reads edited MathML expressions with multiple tokens inside symmetric spacing.
- Both strict cycles passed XML checks for 118/118 files. Exact matches remain at 195/199 pages. Both equations were edited, saved and reopened in Impress 24.2.7 and 26.8 alpha. [Audit](docs/RC66.es.md)

## 1.0.0-rc.65 · Strict OpenDocument rendering

- Slides restores spacing for imported linear equations. Both equations survived an Impress save and a subsequent strict Helion save.
- Sheets adjusts the width, opacity and spacing of linked data bars.
- Both strict cycles passed XML checks for 118/118 files. Exact visual matches remain at 195/199 pages. [Audit](docs/RC65.es.md)

## 1.0.0-rc.64 · Editable equations in strict OpenDocument saves

- Slides puts inline MathML before the fallback image. Both test equations survived an Impress save.
- Docs adjusts relief border spacing. Sheets links eligible data bars to recalculated values.
- Both strict cycles passed XML checks for 118/118 files. Exact page matches fell from 197 to 195 of 199 as Impress typeset two equations. [Audit](docs/RC64.es.md)

## 1.0.0-rc.63 · OpenDocument strict saves

- Slides preserves current equation previews alongside inline MathML. Keep the default profile for editing in Impress.
- Docs measures short bordered runs in editable frames and keeps bullet and empty-row fonts.
- Sheets adapts dynamic shading to the source background and restores header and footer fonts.
- [Strict audit](docs/OPENDOCUMENT.md) matched 197/199 pages and validated 118/118 files in both save cycles.

## 1.0.0-rc.62 · OpenDocument save profiles

- Docs preserves vertical text alignment, rounded table frames and native Writer character borders.
- Slides aligns tiled table fills with Impress.
- Docs, Sheets and Slides share an optional strict ODF 1.3 preference and a headless override.
- [Controlled comparison](docs/OPENDOCUMENT.md) improved from 194 to 199 matching pages in fidelity mode. Strict mode matched 195 pages and passed XML validation for all 118 files.

## 1.0.0-rc.61 · OpenDocument in Sheets

All 65 spreadsheet pages in the validation set matched after the ordinary save. Sheets samples intermediate colors and preserves native Calc data bars on imported sheets. Choose hybrid export for extension-free XML. It represents bar intensity through cell shading.

[Full audit](docs/OPENDOCUMENT.md) · [Per-file results](docs/rc61-audit.csv)

## 1.0.0-rc.60 · Sheets and language improvements

Thank you to [Elias Khanzada (@enzuru)](https://github.com/enzuru) for three contributions to Helion Sheets.

* [#4](https://github.com/exo273/helion-suite/pull/4) New sheets use the interface language. Existing sheet names stay unchanged.
* [#5](https://github.com/exo273/helion-suite/pull/5) Select row or column headers, then drag the selection to reorder it. Undo restores the move in one step.
* [#6](https://github.com/exo273/helion-suite/pull/6) Use Ctrl+S to save opened XLSX and ODS files in place. Use Save As to keep the original.

During review we fixed Unicode name collisions and formula error locations, prevented moves that would split dropdown sources, and preserved XLSX worksheet protection attributes. Sheets checks for external changes from the start of import. When a file version is unavailable, save a copy. Keep backups of important workbooks, especially when converting formats.

More dialogs and messages follow the selected language across Docs, Sheets, Slides, Notes and Core. Installer 0.3.1 adds localized controls. CLI stays at 1.0 RC2.

[Contribution guide](CONTRIBUTING.md) · [Novedades en español](docs/WHATS_NEW.es.md)

## Helion CLI 1.0 RC2 · Installer 0.3.0

* [Signed Linux binaries](https://gethelion.app/en/downloads/) for x86_64 and ARM64. Use [CLI and MCP](docs/CLI.md) with managed RC59 AppImages without compiling Rust.
* Install and update the launcher separately or alongside the apps. Existing shell commands are preserved. The four desktop builds remain RC59.

## 1.0.0-rc.59 · Per-app updates and Installer 0.2.0

* Docs, Sheets, Slides and Notes now expose manual update checks and per-app automatic update preferences in Settings → General. Installer 0.2 schedules only opted-in applications.

* [Helion Suite Installer 0.2](installer/README.md) adds per-user AppImage installation, signed updates from gethelion.app and an optional daily timer.
* Build the launcher, Core and all four apps from [one Cargo workspace](docs/WORKSPACE.md). Each app still produces its own Linux executable, AppImage and Flatpak.
* Original commits retain their IDs. App tags have their own namespaces. The signed RC58 downloads and the suite release tags are unchanged.
* [Docs](apps/docs/CHANGELOG.md) · [Sheets](apps/sheets/CHANGELOG.md) · [Slides](apps/slides/CHANGELOG.md) · [Notes](apps/notes/CHANGELOG.md) · [Core](core/CHANGELOG.md)

## 1.0.0-rc.58 · Desktop and automation

[What’s new and screenshots](docs/WHATS_NEW.md) · [Novedades y capturas](docs/WHATS_NEW.es.md) · [Validation](docs/VALIDATION.md)

* Choose compact controls or a GTK ribbon in Settings → Styles. Slides groups media playback with presentation commands.
* Resolve Spanish dictionary variants and provide a fallback for spell checking.
* Use the [CLI and MCP server](docs/CLI.md) to create, edit, merge and convert files across the suite.
* Review the [OpenDocument changes through RC58](docs/OPENDOCUMENT.md).

## Helion CLI 1.0.0-rc.1 · source preview

* Repeat paragraphs and slides or select content with nested native template directives in DOCX, ODT, PPTX, ODP and MSLIDE.
* Merge a CSV or workbook into one native template with `--combined`. See the [example](docs/CLI.md#native-templates-in-docs-and-slides).
* Discover native syntax through the unified MCP tools. See [Codex setup](docs/CLI.md#unified-mcp-server).

## Helion CLI 0.9.0 · local builds

* Generate individual documents and presentations from CSV and XLSX, or combine records in one file. Preview destinations with `--dry-run`.
* Expand nested conditions and loops in JSON plans. Inspect source rows with `helion sheets records`.
* Connect agents to all four applications through [one MCP server](docs/CLI.md#unified-mcp-server). Physical printing is opt-in.
* Build the launcher with Cargo and install matching Docs, Slides and Sheets binaries. See the [mail merge examples](docs/CLI.md#mail-merge-and-bulk-generation).

## Helion CLI 0.8.0 · local builds

* Inspect existing Docs and Slides files, locate text and replace matches. Edit paragraph ranges, table cells, slide order, speaker notes and objects.
* Fill placeholders from JSON in plans or existing files. Export draft 2020-12 schemas directly from Rust types. See the [agent examples](docs/CLI.md#variables-and-schemas-for-agents).

## Helion CLI 0.7.0 · local builds

* Create or extend Docs and Slides files with JSON plans from a file or stdin. Preview exports in memory and receive structured summaries.
* Build paginated reports with styled text, lists, tables, charts, images and headers.
* Compose slides with notes, shapes, editable chart data, tables and material effects. See the [CLI guide](docs/CLI.md) for runnable examples.

## Helion CLI 0.6.0 · local builds

* Create XLSX and ODS workbooks, list worksheets, add, rename, duplicate and delete sheets.
* Format ranges and apply typed rectangular data, fills, formulas and clears in ordered JSON plans.
* Read recalculated cells during a plan, preview changes and publish a single validated copy.

## Helion CLI 0.5.0 · local builds

* Read cells, list formulas and validate workbooks or selected ranges with optional JSON output.
* Edit multiple cells, clear ranges and refresh cached results in new XLSX or ODS copies. Preview changes with `--dry-run` and reject validation warnings with `--strict`.

## Helion CLI 0.4.0 · local builds

* List CUPS printers, submit PDFs directly and inspect print settings with `--dry-run`. Select copies, media, color and duplex per job.
* Import and export CSV and TSV with configurable character encoding, delimiters, quoting and line endings. Preserve text IDs and skip leading records.
* Support the first four StarCalc CSV filter fields. See the [CLI guide](docs/CLI.md) for limitations.

## Helion CLI 0.3.0 · local builds

* Export selected pages as PDF, PNG, JPEG or SVG and generate thumbnails. Set PDF title, watermark and version.
* Print Sheets workbooks without a display. Keep internal PDF destinations in Docs and select slides in any order. Render Notes as paginated text.
* Test mixed batches, invalid ranges and existing destinations with `bash tools/test-cli.sh`.

## Helion CLI 0.2.0 · local builds

* Detect document types automatically. Convert batches using `--headless --convert-to` and `--outdir`. Keep the original single-file commands.
* See the [CLI guide](docs/CLI.md) for examples and limitations.

### OpenDocument

[RC58 validation](docs/RC58.es.md) · The ordinary print comparison matched 183/199 pages directly and 190/199 with controls for time, path and review profile. Standalone equations require separate MathML validation. Hybrid XML passed the ODF checks on all 118 files.

## 1.0.0-rc.57

[RC57 validation](docs/RC57.es.md) · Slides keeps equations editable in print copies. The ordinary and hybrid XML checks passed on 118 files over two saves. A fresh ordinary export comparison matched 181 of 199 pages pixel for pixel.

## 1.0.0-rc.56

[RC56 validation](docs/RC56.es.md) · Both ordinary and hybrid profiles passed the ODF XML checks twice on 118 files. Added a print copy for Impress 24.2. Keep the editable source.

## 1.0.0-rc.55

[RC55 report](docs/RC55.es.md) · Ordinary ODF XML checks improved from 109 to 113 of 118. Both hybrid passes reached 118 of 118. All six sample equations remained editable after Impress saves. Use LibreOffice ODP when printing matrices with Impress 24.2.

## 1.0.0-rc.54

[RC54 validation report](docs/RC54.es.md) · Portable hybrid XML passed the ODF 1.3 schema checks for 118 of 118 files across two export cycles. Slides adds inline MathML with SVG previews. Sheets reduces Calc-specific formatting on independent ranges. Ordinary export remains at 109 of 118 on the same XML check.

## Helion Suite 1.0.0-rc.53 · Linux x86_64 and ARM64

**[Helion Docs](https://github.com/exo273/helion-docs/releases/tag/v1.0.0-rc.53)** · Edit ODT tables inside frames and recalculate supported numeric expressions during edits, undo and redo. Writer compatibility now covers nested conditions and mixed or absolute local references, including six previously failing examples. Vertical text, rotated runs and nested frames retain more structure. Check complex number formats, unsupported formulas and simplified character borders before replacing an original.

**[Helion Sheets](https://github.com/exo273/helion-sheets/releases/tag/v1.0.0-rc.53)** · Choose **LibreOffice · ODS** in print preview for continuous Calc data bars on independent ranges. Other columns can keep portable style maps. The portable hybrid option uses eight lengths per sign and supports dynamic color scales. Overlapping rules can fall back to static formatting. The Calc copy adjusts light text on dark backgrounds for legibility.

**[Helion Slides](https://github.com/exo273/helion-slides/releases/tag/v1.0.0-rc.53)** · Choose **LibreOffice · ODP** to attach stretched gradients and tiled fills directly to editable table cells in Impress. Supported merged matrices retain MathML spans and gain a StarMath print layout. Impress automation may also need to update the outer frame when resizing a row. Portable hybrid ODP keeps grouped backgrounds.

**[Helion Notes](https://github.com/exo273/helion-notes/releases/tag/v1.0.0-rc.53)** · Notes is rebuilt with the RC53 suite version. There are no functional changes since RC38. Notes is outside the OpenDocument test set.

[Validation and examples](docs/OPENDOCUMENT.md) · [Per-file results](docs/rc53-audit.csv)

Slides improves merged matrix printing. New LibreOffice export profiles provide native Calc data bars and cell-bound Impress backgrounds. All 118 portable hybrid files and 80 LibreOffice copies reopened in Helion. [Validation report](docs/RC53.es.md)

## Helion Suite 1.0.0-rc.52 · Development

Sheets exports dynamic data bars. Slides preserves MathML cell spans and resizes table backgrounds after individual track edits. All 118 hybrid files reopened. [Validation report](docs/RC52.es.md)

## Helion Suite 1.0.0-rc.51 · Development

Slides supports matrices, operator limits and grouped table backgrounds. Sheets exports dynamic color bands. All 118 hybrid files reopened. The XML check passed 116 with ODF schemas alone and 118 when embedded equations were validated as MathML. [Validation report](docs/RC51.es.md)

## Helion Suite 1.0.0-rc.50 · Development

Hybrid ODP restores table textures and structured equations. Hybrid ODS keeps independent conditional rules live. All 118 hybrid files reopened. The ODF-only XML check passed 116 files and separate validation of embedded MathML brought the total to 118. [Validation report](docs/RC50.es.md)

## Helion Suite 1.0.0-rc.49 · Development

Hybrid ODF preserves editable paragraphs and tables. All 118 hybrid exports passed the XML schema checks. Regular exports remain at 109/118. Writer recalculated all 24 formula examples, including the six previous failures. [Validation and limitations](docs/RC49.es.md) Keep your original for advanced formatting.

## Helion Suite 1.0.0-rc.48 · Development

Docs evaluates nested numeric formulas, lazy IF branches, logical tests, rounding and mixed or absolute local addresses. Compatible scalar sums export as additions. Writer 26.8 still reports expression errors for the six combined IF and absolute-reference cases. Strict ODF · Image only exports a separate static copy using the native renderer. Keep the editable source for text, formulas and accessibility. All nine visual alternatives passed the ODF 1.3 XML checks. Editable exports remain at 109/118. [Report](docs/RC48.es.md)

## Helion Suite 1.0.0-rc.47 · Development

Docs recalculates numeric ODT table dependencies during edits, including framed tables. Undo and redo include calculated changes. Local relative arithmetic and single-range SUM, AVERAGE, MIN and MAX export in Writer syntax. Unsupported expressions and complex number formats can retain stale values. Writer passed all 12 edited files and 24 stale-cache checks. A Rust audit tool distinguishes embedded MathML from ODF document XML. [Validation history](docs/OPENDOCUMENT.md) · [Detailed report](docs/RC47.es.md)

## Helion Suite 1.0.0-rc.46 · Development

Docs recalculates dependent numeric expressions on save in ordinary and framed ODT tables. Drawings support affine matrices, scaling and skew. Simple page-relative shape groups use standard offsets to prevent overlap. Ten additional ODT examples passed strict XML checks and matched both saves in LibreOffice. Writer confirmed the edited results with Writer syntax and reported errors for OpenFormula. [Validation history](docs/OPENDOCUMENT.md) · [Detailed report](docs/RC46.es.md)

## Helion Suite 1.0.0-rc.45 · Development

Docs preserves merged cells, typed values, formulas and cell styling inside text frames, supports rotated drawings, and exports page-relative image dimensions without Writer extension attributes. Nine additional files passed strict checks after two saves. Writer confirmed an edited total of 135. One OpenFormula control still shows an expression error in Writer. [Validation history](docs/OPENDOCUMENT.md) · [Detailed report](docs/RC45.es.md)

## Helion Suite 1.0.0-rc.44 · Development

Docs supports arbitrary text angles, simple lists and rectangular text tables in nested frames. Paragraph-relative frame heights now use standard ODF percentages. All six new examples passed strict XML checks and matched in LibreOffice print comparisons after both saves. The historical strict score remains 109/118. [Validation history](docs/OPENDOCUMENT.md) · [Detailed report](docs/RC44.es.md)

## Helion Suite 1.0.0-rc.43 · Development

Docs composes 90° and 270° runs with vertical writing, preserves headings and multiple paragraphs in text frames, and omits redundant LibreOffice attributes for paragraph-relative image dimensions. Sheets and Slides were rebuilt. All six additional examples matched after two saves in LibreOffice print comparisons. Five passed strict XML checks. [Validation history](docs/OPENDOCUMENT.md) · [Detailed report](docs/RC43.es.md)

## Helion Suite 1.0.0-rc.42 · Development

Docs adds partial rotation, upright inline pictures in vertical text and paragraph frame layout. Supported page-relative text frame widths export as fixed points. Sheets and Slides were rebuilt. Historical checks remain at 193/199 pages and 109/118 strict XML checks. Seven additional ODT print pairs matched and six outputs passed the strict checks. [Validation history](docs/OPENDOCUMENT.md) · [Detailed report](docs/RC42.es.md)

## Helion Suite 1.0.0-rc.41 · Development

Docs adds native vertical columns and accounts for character borders during pagination. Slides supports standard tiled backgrounds. Sheets was rebuilt. Historical results remain at 193/199 printed pages and 109/118 strict XML checks. [Validation history](docs/OPENDOCUMENT.md) · [Detailed report](docs/RC41.es.md)

## Helion Suite 1.0.0-rc.40 · Development

Docs preserves vertical writing and draws character borders. Slides retains four table gradient types. Sheets was rebuilt. Historical visual and strict XML checks remain at 193/199 pages and 109/118 packages. [Validation history](docs/OPENDOCUMENT.md) · [Detailed report](docs/RC40.es.md)

## Helion Suite 1.0.0-rc.39 · Development

Docs uses standard chapter numbering suffixes, Sheets supports disjoint conditional style maps and Slides removes redundant clear fills. Strict XML checks improved from 108 to 109 of 118 packages. Seven still use extensions. [Validation history](docs/OPENDOCUMENT.md) · [Detailed report](docs/RC39.es.md)

## Helion Suite 1.0.0-rc.38

**[Helion Docs](https://github.com/exo273/helion-docs/releases/tag/v1.0.0-rc.38)** · Writer documents retain editable titles inside frames, the paragraph after each title and inline frames in tracked deletions. ODT round trips also preserve character borders, vector images with PNG fallbacks and more page layouts. All 59 printed pages matched, up from 47 in RC27. Page-relative box heights are resolved against the current paper size. Editing the first line break can change the extent of a leading frame.

**[Helion Sheets](https://github.com/exo273/helion-sheets/releases/tag/v1.0.0-rc.38)** · Calc workbooks retain cached formula results, numeric text masks, anchored shapes and conditional formatting priorities. Eligible numeric comparisons and literal text searches now use standard ODF style maps. Text searches currently cover printable ASCII on a populated single-column range of up to 65,536 cells. 64 of 65 pages matched, up from 57 in RC27. The remaining page contains a live clock.

**[Helion Slides](https://github.com/exo273/helion-slides/releases/tag/v1.0.0-rc.38)** · Impress presentations retain SVG master backgrounds, mixed print sizes, picture bullets and editable linear formulas. Pulse animations use reversible scaling for compatibility with Impress 24.2.7. Both packaged formula objects passed MathML 3 checks after two saves. 70 of 75 pages matched, up from 55 in RC27. The remaining pages show the current time or file location.

**[Helion Notes](https://github.com/exo273/helion-notes/releases/tag/v1.0.0-rc.38)** · This release rebuilds Notes for the RC38 suite. There are no functional changes to Notes since RC27. Notes is outside the OpenDocument comparison.

### OpenDocument validation

| Suite | Same page count | Same words in order | Identical pages | Strict XML |
|---|---:|---:|---:|---:|
| RC16 | 111/118 | 81/118 | 82/199 | 115/118 |
| RC27 | 118/118 | 115/118 | 159/199 | 108/118 |
| RC37 | 118/118 | 115/118 | 191/199 | 107/118 |
| RC38 | 118/118 | 115/118 | 193/199 | 108/118 |

**34 more pages match than in RC27.** The historical comparison uses LibreOffice PDF output at 640 pixels on the long edge. With the same clock, 198 of 199 pages matched. Printing the file location field from the same path brought the controlled comparison to 199 of 199. These numbers describe a fixed sample of printed pages. They do not measure every editing operation or certify full ODF compatibility.

Eight files still use LibreOffice extensions. Checking embedded formulas against MathML 3 separately brings the package count to 110/118. The historical series keeps its original XML test.

[Validation history](https://github.com/exo273/helion-suite/blob/v1.0.0-rc.38/docs/OPENDOCUMENT.md) · [Per-file results in Spanish](https://github.com/exo273/helion-suite/blob/v1.0.0-rc.38/docs/RC38.es.md) · [CSV](https://github.com/exo273/helion-suite/blob/v1.0.0-rc.38/docs/opendocument.csv)

### RC38 · Development milestone

OpenDocument reached 193/199 identical pages on the historical series, 198/199 with a common clock and 199/199 with a common clock and path. Eight files still use extensions. See the [validation history](docs/OPENDOCUMENT.md).

### RC37 · Development milestone

OpenDocument reached 191/199 identical printed pages on the historical series and 196/199 with a common clock. Strict XML passes increased to 107/118. See the [validation history](docs/OPENDOCUMENT.md).

### RC36 · Development milestone

OpenDocument validation reached 190 of 199 identical printed pages (95.48%). All 118 files kept their page count. Strict ODF 1.3 passes returned to 106 after resolving page-relative text box heights. See the [validation history](docs/OPENDOCUMENT.md).

### RC35 · Development milestone

OpenDocument validation reached 187 of 199 identical printed pages (93.97%). Slides reached 68 of 75 (90.67%). All 118 files retained their page count. Writer character borders required an extension, reducing strict ODF 1.3 passes from 106 to 105. See the [validation history](docs/OPENDOCUMENT.md).

### RC34 · Development milestone

OpenDocument validation reached 183 of 199 identical printed pages (91.96%). Three Impress list and indentation cases and one Calc print layout now match. All 118 files retained their page count. See the [validation history](docs/OPENDOCUMENT.md).

### RC33 · Development milestone

- Docs restores mixed vertical cell layouts and tiled backgrounds. Sheets preserves additional conditional rules and font overrides. [OpenDocument validation](docs/OPENDOCUMENT.md) reached 179 of 199 identical printed pages with 106 of 118 packages passing strict XML checks.

### RC32 · Development milestone

- Docs preserves tiled shape fills and supported freeform paths. Strict ODF 1.3 XML checks improved from 103 to 106 packages out of 118. Printed page matches held at 177 of 199. See [validation details](docs/OPENDOCUMENT.md).

### RC31 · Development milestone

- Docs preserves header and footer paints, positioned shapes and editable tables inside rounded frames. Slides retains supported external object references with offline previews.
- [OpenDocument validation](docs/OPENDOCUMENT.md) recorded 177 of 199 identical printed pages, up from 174. Strict ODF 1.3 XML passes dropped from 105 to 103 of 118 packages due to two Writer extensions.

### RC30 · Development milestone

- Docs · Preserve color, gradient, hatch, bitmap and transparency settings on supported paragraph-anchored Writer frames. Tiled header and footer backgrounds can still differ.
- Slides · Keep rotated shapes, adjacent group members, inherited colors and rounded corners on ODP export. Retain local previews for supported embedded Writer text and linear formulas, including Writer objects shown as icons. Text edits invalidate the cached preview.

[OpenDocument validation](docs/OPENDOCUMENT.md) · 174 of 199 printed pages matched, up from 167. All seven recovered pages also matched after a second save. Strict XML passes held at 105 of 118 packages.

### RC29 · Development milestone

- Docs · Retain the frame around a standalone editable paragraph in ODT, including vertical writing and relative size. Mixed content and multi-paragraph frames are still flattened.
- Slides · Render and save alternating dots and dashes on ODP lines, including absolute lengths and spacing relative to the stroke width.
- Sheets · Resolve font aliases in ODS cell styles. Avoid expanding column defaults across split trailing padding rows in full-height Calc sheets.

[OpenDocument validation](docs/OPENDOCUMENT.md) · 167 of 199 printed pages matched, up from 162. Strict XML passes fell from 107 to 105 of 118 packages due to preserved Writer extensions.

### RC28 · Development milestone

- Docs · Keep the line break after a chapter number when saving Writer outlines as ODT. Readers without the LibreOffice extension can use a tab.
- Slides · Save pulse effects as reversible ODF scaling so Impress 24.2.7 can open the presentation. Recover affected files by saving a new ODP copy in the updated Slides.
- Sheets · Preserve inherited column formatting on repeated blank ODS cells while respecting explicit row and cell styles.

[OpenDocument validation](docs/OPENDOCUMENT.md) · 162 of 199 pages matched, up from 159. Strict XML passes fell from 108 to 107 of 118 packages.

## Helion Suite 1.0.0-rc.27

[OpenDocument validation history](docs/OPENDOCUMENT.md) · [CSV](docs/opendocument.csv)

All four applications now use the same release number. Notes falls back to a solid color if its SVG helper is unavailable.

All 118 OpenDocument files retained their page counts. Identical printed pages at 640 px rose from 151 to 159 of 199 with no lost matches. Docs keeps page-relative image dimensions, Sheets retains conditional text and formula thresholds, and Slides preserves table fills and column widths. Strict ODF validation fell from 112 to 108 packages due to four additional files using LibreOffice extensions. All 297 standard tests and three interoperability checks passed.

## Helion Suite 1.0.0-rc.26 · Development milestone

All 118 OpenDocument files retained their page counts. Identical printed pages at 640 px rose from 145 to 151 of 199. No previous matches were lost. Docs preserves shared table borders, Sheets retains default font declarations and Slides keeps solid background opacity. Strict validation passed for 112 packages. All 294 standard tests and three interoperability checks passed.

## Helion Suite 1.0.0-rc.25 · Development milestone

Preserve mixed chart series and secondary axes in Sheets, compound curves in Slides and bottom anchors across paper edits in Docs. The 118 reference files retained page counts, with 145 of 199 identical rendered pages at 640 px. All four additional pages matched separately. Passed 291 standard tests and three interoperability checks.

## Helion Suite 1.0.0-rc.24 · Development milestone

All 118 OpenDocument round trips kept their page counts. Extracted words matched in order in 115 files. Identical pages rose from 141 to 145 of 199 at 640 px. Strict validation passed for 112 packages. This milestone improves native chart formatting, linked series, rotated vector shapes and vertical positioning. All 288 standard tests and four additional interoperability checks passed.

## Helion Suite 1.0.0-rc.23 · Development milestone

All 118 OpenDocument round trips kept their page counts and 115 matched extracted word order. Identical pages rose from 136 to 141 of 199 at 640 px. Strict validation improved from 110 to 112 packages. Changes cover page backgrounds, relative sizing, nested footer tables and basic SVG artwork. All 287 standard tests and four additional interoperability checks passed.

## Helion Suite 1.0.0-rc.22 · Development milestone

All 118 OpenDocument round trips kept their page counts. Extracted words matched in order in 115 files. Identical pages increased from 132 to 136 of 199 at 640 px. Improvements cover visible comments, PNG opacity and page-relative drawings. Strict schema validation passed for 110 packages, down from 112 due to retained LibreOffice relative sizing extensions. All 284 standard tests and four additional interoperability checks passed.

## Helion Suite 1.0.0-rc.21 · Development milestone

All 118 OpenDocument round trips kept their page counts and 115 matched extracted word order. Identical pages rose from 123 to 132 of 199 at 640 px. Improvements cover Calc number formats, Writer table merges, Impress frame alignment and table borders. Three files still differ in the raw text comparison. Controlled runs isolated dynamic times, a file path and extraction order. All 282 standard tests and four additional interoperability checks passed.

## Helion Suite 1.0.0-rc.20 · Development milestone

All 118 OpenDocument round trips kept their page counts. Extracted text matched in order in 115 files, up from 110. Identical rasterized pages increased from 107 to 123 of 199. Two presentations differ in live path or time fields. One spreadsheet still differs in displayed values and layout. These comparisons measure LibreOffice PDF output. All 280 regular tests and four interoperability checks passed.

## Helion Suite 1.0.0-rc.19 · Development milestone

The OpenDocument round trip retained page counts for all 118 files. Extracted words matched in order for 110 files, up from 103 in RC18. Raster comparisons matched on 107 of 199 pages, up from 104. Four files differ in word order and four in extracted text, including dynamic fields. These checks measure LibreOffice PDF output, not formula equivalence or GTK rendering. All 275 regular tests and four additional interoperability tests passed.

## Helion Suite 1.0.0-rc.18 · Development milestone

In the 118-file OpenDocument corpus, all page counts remained stable. Extracted words matched in order in 103 files, up from 96. LibreOffice print comparisons matched 104 of 199 pages at 640 pixels, up from 98. These are fixture results, not a guarantee of full compatibility.

## Helion Suite 1.0.0-rc.17 · Development milestone

All 118 OpenDocument samples retained their page counts in LibreOffice. Extracted words matched in order in 96 files, up from 81. Of 199 original pages, 98 matched at 640 pixels, up from 82. This measures LibreOffice print output, not editor fidelity or formula correctness.

## Helion Suite 1.0.0-rc.16 · Development milestone

The OpenDocument corpus now includes 18 internal and 100 external files. All 118 opened and saved. LibreOffice PDF comparisons retained page counts in 111 files, extracted word order and content in 81, and matched 82 of 199 original pages at 640 pixels, including all 59 previous reference pages with the Writer revision color controlled. GTK viewport snapshots are reviewed separately. Full fidelity remains open.

## Helion Suite 1.0.0-rc.15 · Development milestone

All 59 pages across 29 OpenDocument fixtures matched at 640 pixels after controlling the revision author color in Writer. This compares LibreOffice PDF output before and after Helion file exchange. It does not measure editor rendering or guarantee full format support.

## Helion Suite 1.0.0-rc.14 · Development milestone

OpenDocument improvements cover empty paragraph metrics in Docs, localized print fields in Sheets and master backgrounds and text spacing in Slides. Six external test cases extend coverage of lists, drawings, indentation, backgrounds, dates and merged cells.

## Helion Suite 1.0.0-rc.13 · Development milestone

Docs retains pictures in paragraph-anchored Writer text frames. Sheets improves Calc row heights, font styling and date alignment. Slides preserves Impress text insets and paragraph spacing. Nested picture display in Docs and exact text positioning remain incomplete.

## Helion Suite 1.0.0-rc.12 · Development milestone

Docs improves Writer typography and table layout. Sheets preserves per-sheet print settings in ODS. Slides exchanges editable nested lists in ODP. All 23 local samples kept their page counts and extracted word sequences. Pixel comparisons at 640 pixels on the longest side matched 44 of 44 reference pages and 3 of 9 external pages. Tracked revisions were compared with a common LibreOffice profile. These checks cover static output only.

## Helion Suite 1.0.0-rc.11 · Development milestone

Docs improves Writer paragraph spacing and ink. Sheets retains Calc column and row defaults and short dates. Slides preserves more Impress chart, table and image styling and reads simple bullets as text. All 44 pages in the original 18 files matched the source render at 640 pixels on the longest side, up from 31 in RC10. Five additional external samples retained all nine pages, but only one page matched visually. Differences include print headers, footers and typography. These local LibreOfficeDev 26.8 alpha checks cover static output only.

## Helion Suite 1.0.0-rc.10 · Development milestone

Docs preserves direct Writer master page breaks. Sheets retains explicit column widths, merged cells, plain notes and simple named ranges. Slides retains named pages and straight lines with inherited strokes. In a local LibreOfficeDev 26.8 alpha comparison, all 18 sample files kept their page count and 31 of 44 rendered pages matched at 640 pixels on the longest side. These fixture results do not establish full ODF compatibility.

## Helion Suite 1.0.0-rc.9 · Development milestone

Slides adds ODP timing for three transitions and five object effects, shared and local Helion masters for footers, numbering and logos, and improved editable chart exchange. Impress round-trip checks cover timing, master decorations and five chart types. Complex third-party layouts and custom animations can still change.

## Helion Suite 1.0.0-rc.8 · Development milestone

Docs adds ODT support for tracked text edits, anchored comments, footnotes, endnotes, paragraph bookmarks, cross-references, heading-based tables of contents and multi-column sections. Writer round-trip tests cover revision decisions and index updates. Comment threads, formatting revisions and complex section layouts still have limitations.

## Helion Suite 1.0.0-rc.7 · Development milestone

Sheets adds ODS validation rules, five editable single-series chart types and native DataPilot reports with one measure per report and one report per destination sheet. Complex reports may retain only visible values. Conditional formatting uses LibreOffice extensions. New tests check that editing source cells still updates linked data after a LibreOffice Calc round trip.

## Helion Suite 1.0.0-rc.6 · Development milestone

Sheets improves ODS exchange for OpenFormula array literals, numeric currencies, fractional seconds and elapsed time. Explicit date-time offsets are normalized to UTC. The original zone and exact display mask may change. The validation workflow now includes a LibreOffice Calc round trip for three new examples.

## Helion Suite 1.0.0-rc.5 · Development milestone

Docs, Sheets and Slides open imported OpenDocument files for editing as copies. Ctrl+S prompts for a destination on the first save. Keep the original for features that cannot yet be reproduced in a copy. Docs and Sheets list detected risks, and Slides reports unsupported objects and custom slide names.

Sheets declares ODS columns before rows. Slides exports ODP table cell alignment using the standard style attribute. The three app repositories include ODF 1.3 schema and manifest checks covering nine generated samples. These checks cover package structure and do not guarantee lossless editing.

## Helion Suite 1.0.0-rc.3 · Linux · English

AppImage builds now embed an update channel per app and architecture. The release tools generate and verify a separate zsync index for each image and accept these indexes for signing.

The four apps now start in English unless a language was already selected. Their settings support 14 interface languages and custom icons. Notes brings preferences together in one window. Docs, Slides and Sheets translate sample content and open OpenDocument templates as new files.

Packaging scripts build AppImage and Flatpak bundles. ARM64 previews were tested under QEMU emulation only. Native hardware performance and graphics remain unverified.

## Helion Suite 1.0.0-rc.3 · Linux · Español

Las AppImages incorporan un canal de actualización por aplicación y arquitectura. Las herramientas de publicación generan y verifican un índice zsync para cada imagen y permiten firmarlo por separado.

Las cuatro apps se inician en inglés si no se ha elegido otro idioma. Admiten 14 idiomas e iconos personalizados. Notes reúne las preferencias en una ventana. Docs, Slides y Sheets traducen el contenido de ejemplo y abren las plantillas de OpenDocument como archivos nuevos.

Los scripts generan paquetes AppImage y Flatpak. Las pruebas de ARM64 se hicieron únicamente bajo emulación con QEMU. Quedan por validar los gráficos y el rendimiento en hardware nativo.

## Helion Suite 1.0.0-rc.1 · Linux x86_64

Download and extract the AppImage or Flatpak TAR. Each archive includes all four apps. To install just one, follow its link.

- **[Helion Docs 1.0.0-rc.6](https://github.com/exo273/helion-docs/releases/tag/v1.0.0-rc.6)** · Edit DOCX and ODT files, check pagination on A4, Letter or Legal paper, and export to PDF.
- **[Helion Sheets 1.0.0-rc.23.3](https://github.com/exo273/helion-sheets/releases/tag/v1.0.0-rc.23.3)** · Open and save XLSX and ODS workbooks. Explore pivot tables, timelines, ETS forecasts and 3D charts.
- **[Helion Slides 1.0.0-rc.16](https://github.com/exo273/helion-slides/releases/tag/v1.0.0-rc.16)** · Use Save As for MSLIDE, PPTX or ODP. Adjust 3D chart materials and rehearse with speaker notes.
- **[Helion Notes 1.0.0-rc.2](https://github.com/exo273/helion-notes/releases/tag/v1.0.0-rc.2)** · Organize notebooks in spaces, link nested pages and export a PDF with a clickable table of contents.

**Release candidate** · Test on copies. [Verify the detached Sigstore signatures](https://github.com/exo273/helion-suite/blob/main/README.md#verify-the-signature) before installation. Download the assets and SHA256SUMS to the same directory and run `sha256sum --check --ignore-missing SHA256SUMS`. Make the AppImage executable or install the Flatpak with GNOME 51.

### Español

Descarga el TAR de AppImage o Flatpak y extráelo. Cada archivo incluye las cuatro aplicaciones. Para instalar una sola, abre su enlace.

- **[Helion Docs 1.0.0-rc.6](https://github.com/exo273/helion-docs/releases/tag/v1.0.0-rc.6)** · Edita DOCX y ODT, revisa la paginación en A4, Carta u Oficio legal y exporta a PDF.
- **[Helion Sheets 1.0.0-rc.23.3](https://github.com/exo273/helion-sheets/releases/tag/v1.0.0-rc.23.3)** · Abre y guarda libros XLSX y ODS. Prueba tablas dinámicas, escalas de tiempo, pronósticos ETS y gráficos 3D.
- **[Helion Slides 1.0.0-rc.16](https://github.com/exo273/helion-slides/releases/tag/v1.0.0-rc.16)** · Elige MSLIDE, PPTX u ODP en Guardar como. Ajusta los materiales de gráficos 3D y ensaya con notas del orador.
- **[Helion Notes 1.0.0-rc.2](https://github.com/exo273/helion-notes/releases/tag/v1.0.0-rc.2)** · Organiza cuadernos por espacios, enlaza subpáginas y exporta un PDF con índice interactivo.

**Versión candidata** · Prueba con copias. [Verifica las firmas externas de Sigstore](https://github.com/exo273/helion-suite/blob/main/README.es.md#verificar-la-firma) antes de instalar. Descarga los archivos y SHA256SUMS en la misma carpeta y ejecuta `sha256sum --check --ignore-missing SHA256SUMS`. Activa el permiso de ejecución del AppImage o instala el Flatpak con GNOME 51.

[AGPL-3.0-only](https://github.com/exo273/helion-suite/blob/v1.0.0-rc.1/LICENSE) · [Source / Código](https://github.com/exo273/helion-suite/tree/v1.0.0-rc.1) · [Third-party notices / Avisos](https://github.com/exo273/helion-suite/blob/v1.0.0-rc.1/THIRD_PARTY_NOTICES.md) · [Issues](https://github.com/exo273/helion-suite/issues)
