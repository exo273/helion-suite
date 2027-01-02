# Changelog

## 1.0.0-rc.73

Compact tabs, chart dragging and linked gradient bars in strict ODS export.

### Contributions by Elias Khanzada ([@enzuru](https://github.com/enzuru))
* [#8 · Sheets](https://github.com/exo273/helion-suite/pull/8) Clicking a cell while editing a formula respects the insertion context and avoids unwanted references.
* [#7 · Sheets](https://github.com/exo273/helion-suite/pull/7) Formula errors follow the selected language.

## 1.0.0-rc.61 · OpenDocument in Sheets

All 65 spreadsheet pages in the validation set matched after the ordinary save. Sheets samples intermediate colors and preserves native Calc data bars on imported sheets. Choose hybrid export for extension-free XML. It represents bar intensity through cell shading.

[Full audit](../../docs/OPENDOCUMENT.md) · [Per-file results](../../docs/rc61-audit.csv)

## 1.0.0-rc.60 · Sheets and language improvements

Thank you to [Elias Khanzada (@enzuru)](https://github.com/enzuru) for three contributions to Helion Sheets.

* [#4](https://github.com/exo273/helion-suite/pull/4) New sheets use the interface language. Existing sheet names stay unchanged.
* [#5](https://github.com/exo273/helion-suite/pull/5) Select row or column headers, then drag the selection to reorder it. Undo restores the move in one step.
* [#6](https://github.com/exo273/helion-suite/pull/6) Use Ctrl+S to save opened XLSX and ODS files in place. Use Save As to keep the original.

During review we fixed Unicode name collisions and formula error locations, prevented moves that would split dropdown sources, and preserved XLSX worksheet protection attributes. Sheets checks for external changes from the start of import. When a file version is unavailable, save a copy. Keep backups of important workbooks, especially when converting formats.

Filter, validation, pivot table, print and import messages now use the selected language.

## 1.0.0-rc.59 · Update preferences

Check for a new version in Settings → General without installing it. Choose automatic updates independently for this app with Helion Suite Installer 0.2. Flatpak updates remain with Flatpak.

En Configuración → General puedes buscar versiones sin instalarlas. Activa las actualizaciones diarias solo para esta aplicación con Helion Suite Installer 0.2. Flatpak gestiona sus propias actualizaciones.


## 1.0.0-rc.58 · GTK ribbon and Helion CLI 1.0 RC1

Reopen conditional formatting after a Calc save. Sheets checks the band formulas and colors before restoring editable data bars and color scales, including rules inherited from column defaults.

Use the Insert tab for PivotTables and charts. From the CLI, validate formulas, recalculate a workbook and read named columns from CSV or XLSX for mail merge.

Edit cells and sheets in JSON batches, choose CSV encodings and separators, and navigate overflowing tabs with localized arrows.

[Interface](docs/ribbon/sheets.en.png) · [CLI guide](https://github.com/exo273/helion-suite/blob/main/docs/CLI.md) · [Validation](https://github.com/exo273/helion-suite/blob/main/docs/VALIDATION.md)

### OpenDocument

Revalidated 42 ODS files. The print comparison matched 60 of 65 pages directly and 61 with synchronized dynamic fields. Continuous color scales and data bars remain open.

## 1.0.0-rc.57

Retested ordinary and hybrid ODS through two save cycles. All 42 files passed the XML checks. The print comparison flags dynamic fields, stepped scales and text-based data bars.

## 1.0.0-rc.56

Ordinary ODS saves now use dynamic style maps for eligible scales and bars. External readers may show stepped results. Use LibreOffice ODS for continuous bars in Calc.

## 1.0.0-rc.55

Use standard ODF style maps for additional numeric intervals, duplicate and unique values on eligible single-column ranges.

## 1.0.0-rc.54

Standard ODS exports now use ODF style maps for independent comparisons alongside Calc-only features. Overlapping ranges keep their priority chains together.

## 1.0.0-rc.53

Choose **LibreOffice · ODS** in print preview for continuous Calc data bars on independent ranges. Other columns can keep portable style maps. The portable hybrid option uses eight lengths per sign and supports dynamic color scales. Overlapping rules can fall back to static formatting. The Calc copy adjusts light text on dark backgrounds for legibility.

The LibreOffice ODS option combines native continuous Calc data bars with standard style maps on independent ranges. Portable hybrid ODS remains available.

## 1.0.0-rc.52

Hybrid ODS exports eight dynamic bands per sign for supported automatic data bars. Matching maps and metadata restore the continuous rule in Sheets.

## 1.0.0-rc.51

Hybrid ODS now emits dynamic color bands for supported scales and restores the continuous scale when the corresponding maps and metadata survive.

## 1.0.0-rc.50

Hybrid ODS keeps compatible conditional rules live alongside static color scales and bars. Added multi-column comparisons, intervals and single-column duplicate and unique checks.

## 1.0.0-rc.49

Hybrid ODS exports the entire workbook from print preview. Unsupported conditional formatting becomes static cell styling while cell formulas remain editable. Keep your original for advanced formatting.

## 1.0.0-rc.48

Strict ODF · Image only exports a separate static copy using the native renderer. Keep the editable source for text, formulas and accessibility. Available from the Print preview. The selected print area of the active sheet is rendered as one image per output sheet.

## 1.0.0-rc.47

Rebuilt without functional changes. All 132 general tests and the separate interoperability check passed. The OpenDocument corpus was exported and printed again.

## 1.0.0-rc.46

Rebuilt without functional changes. 132 general tests and the separate interoperability check passed. Historical print comparisons carry forward from RC45.

## 1.0.0-rc.45

Rebuilt without functional changes. 132 general tests and the separate interoperability check passed. Historical print comparisons carry forward from RC44.

## 1.0.0-rc.44

Rebuilt without functional changes. 132 general tests and the separate interoperability check passed. Historical print comparisons carry forward from RC43.

## 1.0.0-rc.43

Rebuilt for RC43 without functional changes. All 42 spreadsheets kept their page count and 64 of 65 printed pages matched. With a common clock all 65 matched.

## 1.0.0-rc.42

Rebuilt without functional changes. All 42 ODS files kept their page count. Printed comparisons matched on 64/65 historical pages and 65/65 with the same clock.

## 1.0.0-rc.41

Rebuilt without functional changes. All 42 ODS samples retained their page count. The dynamic clock check passed in both time zones.

## 1.0.0-rc.40

Rebuilt for RC40 without functional changes. All 42 ODS samples retained pagination. Printed output matched on 64 of 65 pages historically and all 65 with a controlled clock.

## 1.0.0-rc.39

Independent populated single-column targets can now use standard ODF style maps across multiple columns, with a shared limit of 65,536 cells. Gaps, partial overlaps and unsupported rules retain the Calc fallback. Calc 24.2.7 preserved all three targets in the additional test.

## 1.0.0-rc.38

Calc workbooks retain cached formula results, numeric text masks, anchored shapes and conditional formatting priorities. Eligible numeric comparisons and literal text searches now use standard ODF style maps. Text searches currently cover printable ASCII on a populated single-column range of up to 65,536 cells. 64 of 65 pages matched, up from 57 in RC27. The remaining page contains a live clock. Import now avoids duplicating matching conditional rules that Calc stores in both range and cell styles.

### RC38 · Development milestone

ODS now writes eligible literal contains-text rules as standard style maps with a relative OpenFormula expression. This covers printable ASCII terms on one populated column range. Other cases retain Calc extensions.

### RC37 · Development milestone

ODS can now use standard style maps for numeric comparisons on a single populated column range. Rules remain editable after reopening. Other ranges and more complex formats retain the Calc extension path. SolverModel.ods now passes the strict XML check.

### RC36 · Development milestone

Retain Calc text display masks on numeric values. Export explicit single-line formula string results and test that numeric and text caches reflect edits to referenced cells.

### RC35 · Development milestone

Read, display, print and save simple two-cell anchored rectangles and ellipses in ODS. Adjust the anchor range when inserting or deleting rows and columns. Transforms, shape text and complex fills remain unsupported.

### RC34 · Development milestone

Keep adjacent Calc conditions on the same range in priority order. Apply conditional font sizes in the grid and restore the base size when the rule stops matching. Retain the named Default typeface for printed headers and footers.

### RC33 · Development milestone

- Exchange Calc range comparisons, unique values, errors, averages, rankings and formula rules based at the start of the target range. Preserve explicit font overrides. Conditional font size survives export but the grid renders the base size.

### RC29 · Development milestone

Resolve font aliases in ODS cell styles. Avoid expanding column defaults across split trailing padding rows in full-height Calc sheets.

### RC28 · Development milestone

Preserve inherited column formatting on repeated blank ODS cells while respecting explicit row and cell styles.

## 1.0.0-rc.27

### Helion Suite RC27

Round-trip ODS text conditions and formula thresholds for color scales and data bars. Three additional printed pages matched (57/65). Text rules use the LibreOffice calcext extension.

### Helion Suite RC26

Resolve the default cell font alias and retain the family, pitch, generic family and point size in ODS styles. Both pages of the merged number format sample now match, bringing the total to 54 of 65.

### Helion Suite RC25

Preserve mixed bar, line and area series with shared categories and secondary Y axes in sheet level ODS charts. Verify range updates after row insertion.

### Helion Suite RC24

Keep native chart formatting, distinct frame and canvas dimensions, and up to 256 linked series of one type with shared categories in sheet-level ODS charts. The chart import sample now matches all three pages. Identical pages increased to 52 of 65.

### Helion Suite RC23

Verified all 42 ODS round trips with unchanged page counts and 51 of 65 identical pages. No spreadsheet behavior changes in this suite milestone.

### Helion Suite RC22

Preserve visible ODS comment placement, alignment, fill and padding. Three more pages match the reference, bringing the total to 51 of 65. All 42 spreadsheets kept their page counts.

### Helion Suite RC21

Preserve automatic Calc formats for direct references and date/time formulas, regional date masks, 12-hour clocks and double border dimensions. All 42 ODS files kept their page counts. Identical pages increased from 45 to 48 of 65.

### Helion Suite RC20

Keep explicitly assigned font sizes even when they equal the engine default. Retain the US dollar prefix on compatible ODS cells and direct references. Date, time and percentage display differences remain in cachedValue.ods.

### Helion Suite RC19

Preserve text wrapping, rotation and Thai numeral formatting when saving populated ODS cells. Keep supplemental cell formats aligned when inserting or deleting rows and columns.

### Helion Suite RC18

ODS import now recalculates fixed arrays, including SORT and UNIQUE, and handles implicit intersection for standalone scalar ranges. Supported formats include abbreviated months, fractions, percentages and scientific notation. Direct unstyled references can inherit number formats. Positive literal FLOOR and CEILING calls with a redundant mode now work.

### Helion Suite RC17

ODS exchange retains visible comments, sheets excluded from printing and single-series sheet charts with local range references. Filter results are saved as collapsed rows without their criteria. Sheet-level charts are preserved for exchange, with visual editing still pending.

### Helion Suite RC16

ODS import keeps repeated blank row heights in compact ranges, including edits within a million-row sheet. The reader handles a malformed numeric boolean with corroborating TRUE text. Added an opt-in GTK grid capture test.

### Helion Suite RC15

ODS exchange retains supported slash dates, twelve-hour timestamps, fractional second masks, vertical cell alignment and uniform header and footer fonts. Display precision is separate from the stored time value.

### Helion Suite RC14

ODS print styles retain single-paragraph headers and footers with plain text, sheet names, live page numbers and page counts, including localized labels. Multi-region layouts and rich formatting are outside this support.

### Helion Suite RC13

ODS exchange preserves populated row heights, font names and sizes, underline, strikethrough and explicit alignment for numeric cells, including dates.

### Helion Suite RC12

ODS exchange retains per-sheet print margins, page dimensions, orientation and explicitly hidden headers and footers. Custom header and footer contents are not reproduced. Font and row metrics can differ in Calc.

### Helion Suite RC11

ODS import resolves cell, row and column formatting in that order, including repeated cells across different column defaults. Short dates such as 1-Feb-11 keep their abbreviated display. Unstyled columns use a Calc-compatible width.

### Helion Suite RC10

ODS exchange retains merged ranges, plain cell notes with authors, explicit column widths and simple sheet or workbook range names. Tests verify recalculation after changing a named input. Relative names, named expressions, repeated annotations and complex note formatting remain limited.

### Helion Suite RC7

Sheets reads and writes ODS validation lists, cell ranges and numeric bounds. Large blank validated ranges use repeated rows and cells. Decimal thresholds now follow the calculation locale.

Column, bar, line, pie and doughnut charts remain editable with one linked series on the same sheet. Native DataPilot reports support one local report per destination sheet with row and column fields and one numeric measure. More complex reports can fall back to visible cells. Chart styling, 3D effects and pivot links may change.

Numeric conditions, duplicate highlighting, data bars and color scales use the LibreOffice calcext extension. Other readers may ignore them. The interoperability tests check all four feature groups after a Calc save and reopen.

### Helion Suite RC6

Sheets now converts literal OpenFormula arrays in both directions, normalizes explicit date-time offsets to UTC and writes fractional seconds up to microsecond precision. Elapsed times can be negative or longer than a day. ODS currency cells with explicit three-letter codes retain numeric values, codes and a corresponding display format. A bare dollar sign does not identify a currency.

Validation covers five ODS exports and reopens the array, time and money samples after a LibreOffice Calc save. Display masks are normalized. Time zones are not stored separately. The spreadsheet engine still uses floating-point numbers. Literal arrays do not establish full compatibility with multi-cell array formulas.

### Helion Suite RC5

ODS exports declare column widths before rows, including on empty sheets. Compatibility notices identify features at risk, including currency, merged cells and named ranges. Saving over a hard link to the imported original is blocked.

ODS expands repeated formulas with relative and fixed references and preserves inherited cell colors and font styles.

New installations start in English. Existing language preferences are preserved. Settings offers 14 interface languages and previews for built in and custom PNG or SVG icons. The restart notice uses the current interface language.

Sample workbooks translate sheet names, chart titles and order status options while preserving formulas. Open OTS templates as new workbooks. ODS import retains formatted empty cells and Boolean values.

## Cambios pendientes de publicación

ODS expande fórmulas repetidas con referencias relativas y fijas y conserva los colores y estilos de fuente heredados de las celdas.

Las instalaciones nuevas se inician en inglés. Se conserva el idioma elegido anteriormente. Configuración permite elegir entre 14 idiomas y previsualizar los iconos incluidos o personalizados en PNG o SVG. El aviso de reinicio usa el idioma activo.

Los ejemplos traducen nombres de hojas, títulos de gráficos y estados de pedidos sin cambiar las fórmulas. Las plantillas OTS se abren como libros nuevos. La importación ODS conserva celdas vacías con formato y valores booleanos.

## Helion Sheets 1.0.0-rc.23.3 · Linux x86_64

Open and save XLSX and ODS workbooks. Explore pivot tables, timelines, ETS forecasts and 3D charts.

Check formulas after conversion. Keep XLSX copies for pivot tables and charts. Macros are not preserved when saving.

**Release candidate** · Test on copies. [Verify the detached Sigstore signatures](https://github.com/exo273/helion-sheets/blob/main/README.md#verify-the-signature) before installation. Download the assets and SHA256SUMS to the same directory and run `sha256sum --check --ignore-missing SHA256SUMS`. Make the AppImage executable or install the Flatpak with GNOME 51.

### Español

Abre y guarda libros XLSX y ODS. Prueba tablas dinámicas, escalas de tiempo, pronósticos ETS y gráficos 3D.

Revisa las fórmulas al convertir. Conserva una copia XLSX para tablas dinámicas y gráficos. Las macros no se conservan al guardar.

**Versión candidata** · Prueba con copias. [Verifica las firmas externas de Sigstore](https://github.com/exo273/helion-sheets/blob/main/README.es.md#verificar-la-firma) antes de instalar. Descarga los archivos y SHA256SUMS en la misma carpeta y ejecuta `sha256sum --check --ignore-missing SHA256SUMS`. Activa el permiso de ejecución del AppImage o instala el Flatpak con GNOME 51.

[AGPL-3.0-only](https://github.com/exo273/helion-sheets/blob/v1.0.0-rc.23.3/LICENSE) · [Source / Código](https://github.com/exo273/helion-sheets/tree/v1.0.0-rc.23.3) · [Third-party notices / Avisos](https://github.com/exo273/helion-sheets/blob/v1.0.0-rc.23.3/THIRD_PARTY_NOTICES.md) · [Issues](https://github.com/exo273/helion-sheets/issues)
