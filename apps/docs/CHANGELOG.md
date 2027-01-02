# Changelog

## 1.0.0-rc.73

Compact tabs and strict ODT export with improved character borders.

### Contributions by Elias Khanzada ([@enzuru](https://github.com/enzuru))
* [#9 · Docs](https://github.com/exo273/helion-suite/pull/9) Selection highlighting follows centered and right-aligned text.

## 1.0.0-rc.60 · Language improvements

Review, references, templates and DOCX verification now use the selected language in more places.

## 1.0.0-rc.59 · Update preferences

Check for a new version in Settings → General without installing it. Choose automatic updates independently for this app with Helion Suite Installer 0.2. Flatpak updates remain with Flatpak.

En Configuración → General puedes buscar versiones sin instalarlas. Activa las actualizaciones diarias solo para esta aplicación con Helion Suite Installer 0.2. Flatpak gestiona sus propias actualizaciones.


## 1.0.0-rc.58 · GTK ribbon and Helion CLI 1.0 RC1

Insert a table or chart from the ribbon. Use native DOCX and ODT templates to repeat formatted paragraphs, select text with conditions and merge spreadsheet records.

Inspect and edit Unicode text ranges and table cells, replace matches, and export selected pages or print through CUPS. Spanish spell checking can fall back to the bundled dictionary.

[Interface](docs/ribbon/docs.en.png) · [CLI guide](https://github.com/exo273/helion-suite/blob/main/docs/CLI.md) · [Validation](https://github.com/exo273/helion-suite/blob/main/docs/VALIDATION.md)

### OpenDocument

Revalidated 38 ODT files. The print comparison matched 54 of 59 pages directly and 55 with a shared review profile. Vertical text and character decorations remain open.

## 1.0.0-rc.57

Retested ordinary and hybrid ODT through two save cycles. All 38 files passed the XML checks. The fresh print comparison identified differences in vertical text, character borders, frame styling and review content.

## 1.0.0-rc.56

Use standard text frames for tables in rounded shapes and an underline fallback for character borders. Helion retains additional geometry and edge properties in processing instructions that other editors may discard.

## 1.0.0-rc.55

Use standard rotated spans for bottom-up text in ODT cells and frames. Restore the container direction on Helion reimport.

## 1.0.0-rc.54

Revalidated 38 ODT files through two portable hybrid export cycles. No changes to the Writer exporter.

## 1.0.0-rc.53

Edit ODT tables inside frames and recalculate supported numeric expressions during edits, undo and redo. Writer compatibility now covers nested conditions and mixed or absolute local references, including six previously failing examples. Vertical text, rotated runs and nested frames retain more structure. Check complex number formats, unsupported formulas and simplified character borders before replacing an original.

Revalidated 38 ODT documents with the unchanged hybrid exporter.

## 1.0.0-rc.52

Revalidated the unchanged hybrid exporter on 38 ODT documents.

## 1.0.0-rc.51

Retested the unchanged hybrid exporter on 38 ODT files.

## 1.0.0-rc.50

Retested the existing hybrid ODT exporter on 38 documents. No changes to the Docs exporter in this build.

## 1.0.0-rc.49

Writer recalculated all six previously failing conditional formulas with absolute and mixed references. Hybrid ODT uses standard text frames, rotated spans and simplified character borders. Keep your original for advanced formatting.

## 1.0.0-rc.48

Docs evaluates nested numeric formulas, lazy IF branches, logical tests, rounding and mixed or absolute local addresses. Compatible scalar sums export as additions. Writer 26.8 still reports expression errors for the six combined IF and absolute-reference cases. Strict ODF · Image only exports a separate static copy using the native renderer. Keep the editable source for text, formulas and accessibility. Available from the File menu.

## 1.0.0-rc.47

Docs recalculates numeric ODT table dependencies during edits, including framed tables. Undo and redo include calculated changes. Local relative arithmetic and single-range SUM, AVERAGE, MIN and MAX export in Writer syntax. Unsupported expressions and complex number formats can retain stale values.

## 1.0.0-rc.46

Docs recalculates dependent numeric expressions on save in ordinary and framed ODT tables. Drawings support affine matrices, scaling and skew. Simple page-relative shape groups use standard offsets to prevent overlap. Unsupported expressions, cyclic references and formatted inputs may retain cached values. Writer 26.8 still reports expression errors for the OpenFormula controls. Fixed offsets do not enforce automatic separation after manual repositioning.

## 1.0.0-rc.45

Docs preserves merged cells, typed values, formulas and cell styling inside text frames, supports rotated drawings, and exports page-relative image dimensions without Writer extension attributes. Simple numeric range sums refresh on save. Other formulas may retain stale cached results. Writer 26.8 reports an expression error in the OpenFormula control before and after import. Page-relative axes use fixed physical dimensions in other editors.

## 1.0.0-rc.44

Docs supports arbitrary text angles, simple lists and rectangular text tables in nested frames. Paragraph-relative frame heights now use standard ODF percentages. Cursor placement and selection follow oblique text in horizontal and vertical writing. Complex cell styles, formulas, merged cells and transformed frames remain limited.

## 1.0.0-rc.43

Docs composes 90° and 270° runs with vertical writing, preserves headings and multiple paragraphs in text frames, and omits redundant LibreOffice attributes for paragraph-relative image dimensions. Frame support covers direct paragraphs and headings, including empty paragraphs, manual line breaks and text following the frame. Nested frames and internal lists or tables remain limited.

## 1.0.0-rc.42

Horizontal lines now support 90° and 270° text runs. Vertical columns keep inline pictures upright. Paragraph frames use offsets, padding, solid fills and wrapping. Supported page-relative frame widths export as fixed points to avoid a Writer extension. Changing paper size later will not rescale those widths. Nested rotations and multi-paragraph frames remain limited.

## 1.0.0-rc.41

Native vertical columns now work in text paragraphs, table cells and standalone text frames, including pointer hits and PDF output. Character padding, strokes and shadows affect wrapping and pagination. Redundant character edge resets are omitted. Mixed inline rotation, floating frames and embedded pictures still have limitations.

## 1.0.0-rc.40

ODT now preserves inherited vertical writing modes and text rotation on save. The editor and PDF renderer draw character borders and shadows. Full native vertical layout and reflow for border padding remain pending.

## 1.0.0-rc.39

Numbered headings now keep the line break after the chapter label using the standard number suffix. Older Writer extension markers remain readable. The sample passed ODF 1.3 validation and matched in Writer 24.2.7 and LibreOfficeDev 26.8.

## 1.0.0-rc.38

Writer documents retain editable titles inside frames, the paragraph after each title and inline frames in tracked deletions. ODT round trips also preserve character borders, vector images with PNG fallbacks and more page layouts. All 59 printed pages matched, up from 47 in RC27. Page-relative box heights are resolved against the current paper size. Editing the first line break can change the extent of a leading frame.

### RC38 · Development milestone

Keep the editable title frame separate from following paragraph text and retain inline boxes in tracked deletions. All 59 printed ODT pages matched on the validation sample.

### RC37 · Development milestone

All 38 ODT files retained their page count and word sequence. 57/59 printed pages matched. This validation round did not change Writer import or export.

### RC36 · Development milestone

Keep simple inline SVGs alongside PNG fallbacks. Resolve page-relative text box heights to points for strict ODF 1.3 output. The exported height stays fixed if the paper size changes after reopening.

### RC35 · Development milestone

Keep separate character and paragraph borders, padding and shadows on ODT round trips. Character borders use Writer extensions and may be omitted by other readers.

### RC33 · Development milestone

- Preserve explicit column widths and cell indents in supported left-aligned tables with vertical and horizontal text.
- Keep centered repeating fills using anchored background rectangles for headers and footers with known dimensions and for empty paragraphs.

### RC32 · Development milestone

- Retain repeated PNG and JPEG shape fills, freeform paths, polygons and polylines on supported paragraph anchors. Header and footer tiles can still shift.
- Write full-page images and simple non-overlapping header shapes using standard ODF dimensions and positions. Other editors may require manual resizing when changing paper size.

### RC31 · Development milestone

- Preserve separate header and footer colors, embedded PNG and JPEG backgrounds, margins and supported anchored shapes. Tiled backgrounds can still differ.
- Keep editable tables inside standalone rounded Writer shapes and retain diamond geometry. Non-overlap and nested tables use Writer extensions.

### RC30 · Development milestone

Preserve color, gradient, hatch, bitmap and transparency settings on supported paragraph-anchored Writer frames. Tiled header and footer backgrounds can still differ.

### RC29 · Development milestone

Retain the frame around a standalone editable paragraph in ODT, including vertical writing and relative size. Mixed content and multi-paragraph frames are still flattened.

### RC28 · Development milestone

Keep the line break after a chapter number when saving Writer outlines as ODT. Readers without the LibreOffice extension can use a tab.

## 1.0.0-rc.27

### Helion Suite RC27

Keep page-relative dimensions for floating Writer images on ODT export. Four additional pages matched in LibreOffice (47/59). Two files now use loext sizing attributes outside the strict ODF 1.3 schema.

### Helion Suite RC26

Keep the default collapsing border model in Writer tables. Three additional rendered pages match the reference, bringing the total to 43 of 59.

### Helion Suite RC25

Recalculate bottom anchored shapes after paper and margin edits. Export standard page coordinates and remember the offset through the generated style name. Renaming that style in another editor can break the link.

### Helion Suite RC24

Import paragraph-anchored rectangles and ellipses and resolve page-relative vertical offsets at import. Both page boundary samples now match the Writer reference. Identical pages increased to 40 of 59.

### Helion Suite RC23

Preserve page colors, tiled and stretched PNG backgrounds, and basic nested footer tables with shared borders. Editing the footer as plain text replaces its table structure. Page-relative images now use standard sizing by default. Four more pages match the reference, bringing the total to 38 of 59.

### Helion Suite RC22

Keep relative page image dimensions, color adjustments and simple vector shapes with a PNG fallback in ODT. Four pages across two documents still differ, with 37,802 differing pixels instead of 471,445 at 640 px. Both documents retain LibreOffice extensions for relative sizing.

### Helion Suite RC21

Keep horizontal merges, covered cells, border styles and per-side padding in ODT tables. All 38 documents kept their page counts and word order. The visual comparison stayed at 34 of 59 identical pages.

### Helion Suite RC20

Preserve empty inline text boxes anchored within tracked ODT deletions. All 38 Writer fixtures now match in extracted word order.

### Helion Suite RC19

Preserve minimum table row heights, vertical cell writing modes and common chapter numbering styles in ODT. Standalone shapes containing a table now import as editable document blocks. Their floating position can change.

### Helion Suite RC17

ODT exchange retains numbered list formats, table page breaks, page-anchored PNGs and revision visibility. Simple text boxes become editable inline text. Position and vector fidelity can change.

### Helion Suite RC16

The editor and print renderer draw imported paragraph-anchored ODT rectangles, ellipses and triangles in layer order. Added an opt-in GTK viewport capture test.

### Helion Suite RC15

ODT exchange now preserves paragraph-anchored rectangles, ellipses and standard isosceles triangles, list label alignment, bullet fonts and direct indents. Writer default tab spacing and kerning survive export. Page sizes skip empty layout defaults. Shape support is limited to simple fills and untransformed geometry.

### Helion Suite RC14

ODT export retains the typeface and size of empty paragraphs so spacer lines keep their height in Writer.

### Helion Suite RC13

ODT round trips now preserve embedded PNG, JPEG and placeable WMF pictures inside paragraph-anchored text frames, including position, size and opacity. This covers file exchange only. The editor does not display these nested pictures yet.

### Helion Suite RC12

ODT exchange resolves font aliases, document defaults and relative sizes. It retains a legacy Writer spacing mode, first-row table headers, uniform cell padding and solid borders. Floating frames can still move.

### Helion Suite RC11

ODT imports use single spacing, zero trailing margin and black ink for unstyled paragraphs. Explicit colors and spacing take precedence. A normal line height resets inherited spacing.

### Helion Suite RC10

ODT import preserves page breaks from master pages applied directly to a paragraph. Styles that only inherit paragraph formatting do not introduce an extra break. The Writer regression fixture retains all three pages.

### Helion Suite RC8

Docs exchanges ODT insertions, deletions, anchored comments, footnotes, endnotes, paragraph bookmarks and text or page references. Heading-based tables of contents with a title can be updated in Docs. Column sections, tab positions, proportional line spacing and paragraph pagination settings now survive export.

One bookmark per paragraph is retained. Replies become separate comments and resolution status is lost. Formatting revisions, rich note content, custom index templates and nested or unequal column layouts can change or flatten. Repeated table objects with embedded notes or comments are rejected to bound memory use.

The interoperability test reopens Writer exports, accepts and rejects edits, checks note bodies and updates an index after renaming a heading.

### Helion Suite RC5

ODT saves now show compatibility warnings on subsequent saves. Imports identify notes, bookmarks, comments and tracked changes at risk.

ODT import respects inherited page breaks after paragraphs. Writer no longer starts a new page for every exported paragraph.

New installations start in English. Existing language preferences are preserved. Settings offers 14 interface languages and previews for built in and custom PNG or SVG icons. The restart notice uses the current interface language.

New documents and sample tables use the selected language. Open OTT templates as new documents. ODT import and export now preserve hyperlinks, nested lists, continued numbering, headers, footers, page numbers and the spelling language. Import handles repeated rows and keeps covered cells in their original columns.

## Cambios pendientes de publicación

La importación ODT respeta los saltos de página posteriores heredados. Writer ya no inicia una página por cada párrafo exportado.

Las instalaciones nuevas se inician en inglés. Se conserva el idioma elegido anteriormente. Configuración permite elegir entre 14 idiomas y previsualizar los iconos incluidos o personalizados en PNG o SVG. El aviso de reinicio usa el idioma activo.

Los documentos nuevos y las tablas de ejemplo usan el idioma elegido. Las plantillas OTT se abren como documentos nuevos. ODT conserva enlaces, listas anidadas, numeración continuada, encabezados, pies, números de página e idioma de revisión. La importación admite filas repetidas y respeta la posición de las celdas cubiertas.

## Helion Docs 1.0.0-rc.6 · Linux x86_64

Edit DOCX and ODT files, check pagination on A4, Letter or Legal paper, and export to PDF.

ODT supports basic text formatting, tables and images. Keep a DOCX copy for advanced objects and revisions.

**Release candidate** · Test on copies. [Verify the detached Sigstore signatures](https://github.com/exo273/helion-docs/blob/main/README.md#verify-the-signature) before installation. Download the assets and SHA256SUMS to the same directory and run `sha256sum --check --ignore-missing SHA256SUMS`. Make the AppImage executable or install the Flatpak with GNOME 51.

### Español

Edita DOCX y ODT, revisa la paginación en A4, Carta u Oficio legal y exporta a PDF.

ODT conserva formato básico, tablas e imágenes. Mantén una copia DOCX para los objetos avanzados y las revisiones.

**Versión candidata** · Prueba con copias. [Verifica las firmas externas de Sigstore](https://github.com/exo273/helion-docs/blob/main/README.es.md#verificar-la-firma) antes de instalar. Descarga los archivos y SHA256SUMS en la misma carpeta y ejecuta `sha256sum --check --ignore-missing SHA256SUMS`. Activa el permiso de ejecución del AppImage o instala el Flatpak con GNOME 51.

[AGPL-3.0-only](https://github.com/exo273/helion-docs/blob/v1.0.0-rc.6/LICENSE) · [Source / Código](https://github.com/exo273/helion-docs/tree/v1.0.0-rc.6) · [Third-party notices / Avisos](https://github.com/exo273/helion-docs/blob/v1.0.0-rc.6/THIRD_PARTY_NOTICES.md) · [Issues](https://github.com/exo273/helion-docs/issues)
