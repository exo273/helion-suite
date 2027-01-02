# Changelog

## 1.0.0-rc.73

Compact tabs and editable MathML in strict ODP export. Impress 24.2 can narrow the formula frame on import.

## 1.0.0-rc.60 · Language improvements

Media, library and MCP messages now use the selected language in more places.

## 1.0.0-rc.59 · Update preferences

Check for a new version in Settings → General without installing it. Choose automatic updates independently for this app with Helion Suite Installer 0.2. Flatpak updates remain with Flatpak.

En Configuración → General puedes buscar versiones sin instalarlas. Activa las actualizaciones diarias solo para esta aplicación con Helion Suite Installer 0.2. Flatpak gestiona sus propias actualizaciones.


## 1.0.0-rc.58 · GTK ribbon and Helion CLI 1.0 RC1

Pause and resume selected media from Slide Show with Ctrl+Space. Insert still adds audio and video. Native PPTX, ODP and MSLIDE templates can repeat entire slides.

Edit objects and notes, reorder slides and generate a deck from a workbook. RC58 improves merged matrix spacing in Impress and keeps ordinary ODP equations in MathML.

[Interface](docs/ribbon/slides.en.png) · [CLI guide](https://github.com/exo273/helion-suite/blob/main/docs/CLI.md) · [Validation](https://github.com/exo273/helion-suite/blob/main/docs/VALIDATION.md)

### OpenDocument

Ordinary ODP now stores equations as standalone MathML without generating StarMath. The SVG preview of a merged matrix uses content-sized tracks. Existing linear formula previews are retained only while current. Use the hybrid profile for validators that apply the ODF schema to every XML part.

## 1.0.0-rc.57

ODP · Print now pairs a packaged MathML equation with an SVG preview. Merged matrices use explicit cell positions and a centered frame. Editing in Impress 24.2 can change spacing. Helion restores merged cells only when the saved math still matches.

## 1.0.0-rc.56

Use ODP · Print for an SVG-first copy of equations in Impress 24.2. Keep an editable original as Impress may save only the image. Ordinary ODP uses grouped vector gradients and bitmap fills behind editable table cells.

## 1.0.0-rc.55

Ordinary and hybrid ODP files now expose inline MathML to Impress as editable objects. Sparse matrices survive reimport. Impress may expand spans and version 24.2 can crop inline matrices on print. Use LibreOffice ODP for printing there.

## 1.0.0-rc.54

Portable hybrid ODP stores supported equations as inline MathML with an SVG alternative generated from the current expression. Merged matrix spans, fractions and limits print without StarMath. Choose LibreOffice ODP when resaving in Impress to retain editable formula objects.

## 1.0.0-rc.53

Choose **LibreOffice · ODP** to attach stretched gradients and tiled fills directly to editable table cells in Impress. Supported merged matrices retain MathML spans and gain a StarMath print layout. Impress automation may also need to update the outer frame when resizing a row. Portable hybrid ODP keeps grouped backgrounds.

Added a StarMath print layout for supported merged matrices. LibreOffice ODP attaches stretch and tile backgrounds to editable table cells.

## 1.0.0-rc.52

Preserve merged MathML matrix cells. Resize individual rows and columns independently and realign grouped hybrid fills when Impress leaves a stale frame.

## 1.0.0-rc.51

Hybrid ODP groups table backdrops with their table. Added matrix, combined index and operator limit support in embedded MathML.

## 1.0.0-rc.50

Hybrid ODP uses protected bitmap backdrops for editable tables and retains supported MathML equations as embedded formula objects. Added fractions, powers, subscripts and roots.

## 1.0.0-rc.49

Hybrid ODP keeps table contents editable, renders gradient backgrounds as cell images with fallback colors and turns embedded equations into linear text. Keep your original for advanced formatting.

## 1.0.0-rc.48

Strict ODF · Image only exports a separate static copy using the native renderer. Keep the editable source for text, formulas and accessibility. Available from the Export dialog.

## 1.0.0-rc.47

Rebuilt without functional changes. All 96 general tests and the separate interoperability check passed. The OpenDocument corpus was exported and printed again.

## 1.0.0-rc.46

Rebuilt without functional changes. 96 general tests and the separate interoperability check passed. Historical print comparisons carry forward from RC45.

## 1.0.0-rc.45

Rebuilt without functional changes. 96 general tests and the separate interoperability check passed. Historical print comparisons carry forward from RC44.

## 1.0.0-rc.44

Rebuilt without functional changes. 96 general tests and the separate interoperability check passed. Historical print comparisons carry forward from RC43.

## 1.0.0-rc.43

Rebuilt for RC43 without functional changes. All 38 presentations kept their page count and 70 of 75 printed pages matched. With a common clock and path all 75 matched.

## 1.0.0-rc.42

Rebuilt without functional changes. All 38 ODP files kept their page count. Printed comparisons matched on 70/75 historical pages and 75/75 when controlling the path and clock.

## 1.0.0-rc.41

Repeated PNG table backgrounds can use standard ODF background images. We keep the Impress extension for exact tile dimensions. Full-intensity gradients with identical endpoints export as solid colors. The extra sample retained its interior color with 56 changed edge pixels.

## 1.0.0-rc.40

Table cells retain linear, axial, radial and ellipsoid gradients with explicit angle units. Two successive saves of the gradient sample matched within each tested Impress version (24.2.7 and 26.8). Advanced fills still use extensions.

## 1.0.0-rc.39

Transparent table cells use the standard ODF background without a redundant graphic extension. Gradient and tiled fills still need the Impress extension.

## 1.0.0-rc.38

Impress presentations retain SVG master backgrounds, mixed print sizes, picture bullets and editable linear formulas. Pulse animations use reversible scaling for compatibility with Impress 24.2.7. Both packaged formula objects passed MathML 3 checks after two saves. 70 of 75 pages matched, up from 55 in RC27. The remaining pages show the current time or file location.

### RC38 · Development milestone

Read inline linear MathML and retain packaged formulas with non-stretching operators and regenerated StarMath annotations for simple expressions. Both sample objects passed MathML 3 checks after two saves.

### RC37 · Development milestone

ODP import follows the first slide’s master layout. Mixed paper sizes and oversized print layouts survive ODP export while the editor keeps its bounded canvas. The historical comparison reached 70/75 pages. At a common clock instant 74/75 matched.

### RC36 · Development milestone

Preserve static full-page SVG artwork from Impress masters, including the original frame geometry and local gradients. External resources, scripting and CSS selectors are excluded.

### RC35 · Development milestone

Preserve fixed author fields and stretched PNG image frames across ODP saves. Two more printed pages now match Impress, bringing the sample to 68 of 75.

### RC34 · Development milestone

Preserve per-level PNG bullet dimensions, spacing and inherited outline font sizes in Impress lists. Keep single-line hanging indents stable across repeated ODP saves.

### RC31 · Development milestone

- Keep relative and HTTPS links on supported external ODP objects with local previews. Slides does not fetch the source. Replacing or cropping the preview discards the original link.

### RC30 · Development milestone

Keep rotated shapes, adjacent group members, inherited colors and rounded corners on ODP export. Retain local previews for supported embedded Writer text and linear formulas, including Writer objects shown as icons. Text edits invalidate the cached preview.

### RC29 · Development milestone

Render and save alternating dots and dashes on ODP lines, including absolute lengths and spacing relative to the stroke width.

### RC28 · Development milestone

Save pulse effects as reversible ODF scaling so Impress 24.2.7 can open the presentation. Recover affected files by saving a new ODP copy in the updated Slides.

## 1.0.0-rc.27

### Helion Suite RC27

Preserve two-color linear gradients and tiled PNG fills in ODP table cells with LibreOffice extensions. Keep column widths stable across frame rounding differences. Printed matches rose to 55/75.

### Helion Suite RC26

Preserve whole percentage opacity on solid Impress page backgrounds and preview over white. Choosing a new background resets opacity. Rendered matches increased to 54 of 75.

### Helion Suite RC25

Import, draw and export compound ODP paths including cubic and quadratic Bézier curves. Support rotation followed by translation and limit paths to 4096 elements.

### Helion Suite RC24

Render and export rotated ODP polygons and polylines with stroke caps, joins and simple dash patterns. All six shapes in the closed-shapes sample now match the reference print. Identical pages increased to 53 of 75.

### Helion Suite RC23

Keep simple SVG primitives alongside a PNG fallback in ODP. All 38 presentations retained their page counts. Identical pages increased to 52 of 75.

### Helion Suite RC22

Retain editable opacity and original image bytes for fitted PNGs in ODP. The transparency sample now matches the reference, bringing the total to 51 of 75 identical pages. All 38 presentations kept their page counts.

### Helion Suite RC21

Preserve text frame alignment separately from paragraph alignment and retain table cell padding and border widths in ODP. All 38 presentations kept their page counts. Identical pages increased from 44 to 50 of 75.

### Helion Suite RC20

Inherit presentation styles by family. Keep per-level bullet fonts, scaling and indentation, shared table cell styles and line breaks in merged cells. Matching LibreOffice PDF pages increased from 29 to 44 out of 75.

### Helion Suite RC19

Preserve local PNG list markers, numbered label punctuation and spacing, automatic frame width and standalone author, filename, date and time fields in ODP. Editing the field text replaces it with literal text.

### Helion Suite RC18

ODP exchange supports editable simple Writer text and linear MathML expressions inside embedded objects. Complex layouts and typography remain limited. Edits outside the supported math subset fall back to text.

### Helion Suite RC17

ODP text frames retain custom bullet characters by level in the editor and when exported. Each text frame uses one marker per level.

### Helion Suite RC16

Zero-width strokes render as hairlines at the current zoom. Added an opt-in GTK canvas capture test.

### Helion Suite RC15

ODP import and export retain text frame auto-shrink, the first paragraph’s left inset for auto-fitted text, paragraph font fallback and zero-width hairlines. Mixed paragraph indents can still differ.

### Helion Suite RC14

ODP exchange preserves font-independent line spacing on text frames, inherited solid master colors, unfilled master backgrounds and page margins for border-sized backgrounds. Per-master page dimensions and bitmap fills remain limited.

### Helion Suite RC13

ODP text boxes retain padding, vertical alignment, paragraph margins and first-paragraph alignment and line spacing. Link hit testing follows the vertical text offset. Impress text baselines can still differ.

### Helion Suite RC12

Text frames now exchange nested bullets and decimal lists through editable paragraphs, up to nine levels. Single-span paragraphs can override font family, size, color, weight and italics. Custom markers and numbering restarts can change.

### Helion Suite RC11

ODP exchange retains chart series colors, table backgrounds, uniform header and body text colors, borders and vertical alignment. Unmodified PNG images that fit their frames avoid resampling. Simple Impress bullets import as editable characters. Multilevel list semantics are not preserved.

### Helion Suite RC10

ODP import and export preserve custom slide names and native straight lines with their endpoints, angle and inherited line colors and widths. Duplicate slide names receive a numeric suffix. Complex transformations, markers and dash patterns may still differ.

### Helion Suite RC9

Slides now writes native ODP timing for fade, slide and push transitions and five object effects. Supported presets retain click order, delays, durations and concurrent or sequential starts. Other directions, custom paths and interactive triggers may change or be omitted.

Shared and local Helion masters carry footers, page numbers and logo images. Logos are rendered as PNG. Arbitrary third-party master layouts are not reconstructed. Editable charts support data arranged by row on import. Doughnuts use circular series and distinct point colors.

The validation workflow checks seven ODF 1.3 packages and reopens three presentations saved by LibreOffice Impress. These checks cover structure and editable data. They do not measure animation playback fidelity.

### Helion Suite RC5

ODP table cells use the standard vertical alignment attribute. Opening an ODP starts a protected editing session. Save proposes a separate file and export also checks for aliases of the original. Custom slide names are flagged in the import report.

ODP preserves hidden slides when exchanging presentations with Impress.

New installations start in English. Existing language preferences are preserved. Settings offers 14 interface languages and previews for built in and custom PNG or SVG icons. The restart notice uses the current interface language.

Presentation templates now translate slide text, chart labels and speaker notes. Open OTP templates as new presentations. ODP import preserves text spacing.

## Cambios pendientes de publicación

ODP conserva las diapositivas ocultas al intercambiar presentaciones con Impress.

Las instalaciones nuevas se inician en inglés. Se conserva el idioma elegido anteriormente. Configuración permite elegir entre 14 idiomas y previsualizar los iconos incluidos o personalizados en PNG o SVG. El aviso de reinicio usa el idioma activo.

Las plantillas traducen textos, etiquetas de gráficos y notas del orador. Las plantillas OTP se abren como presentaciones nuevas. La importación ODP conserva los espacios del texto.

## Helion Slides 1.0.0-rc.16 · Linux x86_64

Use Save As for MSLIDE, PPTX or ODP. Adjust 3D chart materials and rehearse with speaker notes.

Keep an MSLIDE copy for layers, effects and slide masters. Check exported presentations before sharing.

**Release candidate** · Test on copies. [Verify the detached Sigstore signatures](https://github.com/exo273/helion-slides/blob/main/README.md#verify-the-signature) before installation. Download the assets and SHA256SUMS to the same directory and run `sha256sum --check --ignore-missing SHA256SUMS`. Make the AppImage executable or install the Flatpak with GNOME 51.

### Español

Elige MSLIDE, PPTX u ODP en Guardar como. Ajusta los materiales de gráficos 3D y ensaya con notas del orador.

Guarda una copia MSLIDE para las capas, efectos y patrones. Revisa la presentación antes de compartirla.

**Versión candidata** · Prueba con copias. [Verifica las firmas externas de Sigstore](https://github.com/exo273/helion-slides/blob/main/README.es.md#verificar-la-firma) antes de instalar. Descarga los archivos y SHA256SUMS en la misma carpeta y ejecuta `sha256sum --check --ignore-missing SHA256SUMS`. Activa el permiso de ejecución del AppImage o instala el Flatpak con GNOME 51.

[AGPL-3.0-only](https://github.com/exo273/helion-slides/blob/v1.0.0-rc.16/LICENSE) · [Source / Código](https://github.com/exo273/helion-slides/tree/v1.0.0-rc.16) · [Third-party notices / Avisos](https://github.com/exo273/helion-slides/blob/v1.0.0-rc.16/THIRD_PARTY_NOTICES.md) · [Issues](https://github.com/exo273/helion-slides/issues)
