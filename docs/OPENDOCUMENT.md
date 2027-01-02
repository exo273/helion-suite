# OpenDocument validation · RC73

[RC61–RC73 · Changes, tests and per-file results](ODF-RC61-73.md)

[Report in Spanish](RC73.es.md) · [Both save cycles](rc73-audit.csv) · [Visual comparison and UNO tests](../tools/odf-audit/README.md)

Strict ODF 1.3 checks passed for all 118 files in both cycles. Exact visual matches remain at 196/199 pages. The Sheets bar page has 4.67% less absolute RGB error at 640 px. Both formulas remained editable in Impress 24.2 and 26.8 alpha. The new geometry check detected narrower frames on import in 24.2.

## RC72 archive

[Report in Spanish](RC72.es.md) · [Both save cycles](rc72-audit.csv) · [Visual comparison and UNO tests](../tools/odf-audit/README.md)

Strict ODF 1.3 XML and manifest checks passed for 118/118 files in both cycles. Exact matches remain at 196/199 pages. At 640 px the Sheets data bar page went from 2,252 to 2,058 differing pixels. Two equation pages still differ by 53 and 70 pixels. Both equations remained editable in Impress 24.2 and 26.8 alpha.

## RC71 archive

[Report in Spanish](RC71.es.md) · [Both save cycles](rc71-audit.csv) · [Visual comparison and UNO tests](../tools/odf-audit/README.md)

Strict XML and manifest checks passed for 118/118 files in both cycles. Exact matches remain at 196/199 pages. Total differing pixels fell from 2,469 to 2,375. One page with linked data bars and two equation pages still differ. Both versions of Impress preserved the original formulas through a save and reopen before editing.

## RC70 archive

[Report in Spanish](RC70.es.md) · [Both save cycles](rc70-audit.csv) · [Visual comparison and UNO tests](../tools/odf-audit/README.md)

Strict XML and manifest checks passed for 118/118 files in both cycles. Exact matches remain at 196/199 pages. Total differing pixels fell from 2,962 to 2,469. Two equation pages and one gradient bar page still differ. All eight edits across Writer, Impress and Calc survived reopening and another strict Helion save.

## RC69 archive

[Report in Spanish](RC69.es.md) · [Both save cycles](rc69-audit.csv) · [Visual comparison and UNO tests](../tools/odf-audit/README.md)

Strict exports passed XML and manifest validation for 118/118 files in both cycles. Exact pages rose to 196/199. The data bar page and two formula pages still differ. Edits in Writer, Impress and Calc survived reopening and a further strict Helion save in all eight cases across LibreOffice 24.2.7.2 and 26.8 alpha.

## RC68 archive

[Report in Spanish](RC68.es.md) · [Both save cycles](rc68-audit.csv) · [Visual comparison and UNO tests](../tools/odf-audit/README.md)

Both strict saves passed XML and manifest checks for 118/118 files and matched 195/199 pages exactly. The Writer border sample dropped from 23 differing pixels to one. The data bar page and two formula pages remain unchanged. All four Impress edits and both Calc edits survived reopening and another strict Helion save.

## RC67 archive

[Report in Spanish](RC67.es.md) · [Both save cycles](rc67-audit.csv) · [UNO test](../tools/odf-audit/README.md)

Strict XML checks passed for 118/118 files in both cycles. Exact matches remain at 195/199 pages. The data bar example improved from 2966 to 2912 differing pixels. All six copies edited in Impress and Calc across LibreOffice 24.2.7 and 26.8 alpha retained their edits after a strict Helion save.

## RC66 archive

[Report in Spanish](RC66.es.md) · [Both save cycles](rc66-audit.csv)

Strict XML checks passed for 118/118 files in both cycles. Exact page matches remain at 195/199. Character border differences dropped from 63 to 23 pixels. Linked bars have lower total RGB error. Both equations were changed through the Impress formula model and reopened in versions 24.2.7 and 26.8 alpha. All four edited copies retained the new expression through another strict Helion save.

## RC65 archive

[Report in Spanish](RC65.es.md) · [Both save cycles](rc65-audit.csv)

Strict XML checks passed for 118/118 files in both cycles. Both test equations survived an Impress save as structured MathML. Exact page matches remain at 195/199. Equation rendering improved, the data bars have lower total RGB error across a slightly larger area, and the character border difference remains unchanged.

## RC64 archive

[Report in Spanish](RC64.es.md) · [Both save cycles](rc64-audit.csv)

Strict saves passed ODF 1.3 XML checks for 118/118 files in both cycles. Text matched throughout. Docs and Sheets reduced pixel differences in the two outstanding pages. Impress retained both equations as MathML on resave, but its typesetting changed two more pages. Exact matches now total 195/199. The intermediate files written by Impress failed strict checks. Both passed after another strict save in Helion.

## RC63 archive

[Report in Spanish](RC63.es.md) · [Both save cycles](rc63-audit.csv)

Strict mode passed ODF 1.3 XML checks for all 118 files and matched 197/199 pages in both cycles. Docs matched 58/59, Sheets 64/65 and Slides 75/75. Character borders and data bars still differ. Helion keeps inline equations editable. Impress dropped their MathML when resaving both examples, so the fidelity profile remains the default.

## RC62 archive

[Report in Spanish](RC62.es.md) · [Per-file audit](rc62-audit.csv)

| Save profile | Controlled page matches | ODF 1.3 XML only | Separate MathML 3 validation |
| --- | ---: | ---: | ---: |
| Fidelity (default) | 199/199 | 114/118 | 116/118 |
| Strict | 195/199 | 118/118 | 118/118 |

The two rows represent separate outputs. Fidelity preserves Writer character borders and Calc data bars. Strict mode changes those two examples and two equation layouts. Schema results held through two saves. The visual comparison uses the first save and reuses RC61 renders for 41 spreadsheets with identical package contents.

Select **Settings → Styles → Save in strict ODF 1.3** or set `HELION_ODF_PROFILE=strict` for a process. Use `HELION_ODF_PROFILE=fidelity` to override a saved strict preference.

## RC61 archive

[Report in Spanish](RC61.es.md) · [Per-file audit](rc61-audit.csv)

The full 118-file comparison matched 189/199 pages directly and 194/199 under controlled conditions. Docs matched 55/59, Sheets 65/65 and Slides 74/75 under controls. Both pages of each spreadsheet regression matched after two saves.

Ordinary saves preserve native Calc bars on imported sheets. This costs one additional schema exception. Ordinary XML passed 115/118 using ODF alone and 117/118 with MathML validated separately. Hybrid exports passed 118/118 in both cycles and use cell shading for bars.

## RC58 archive

[RC58 report](RC58.es.md) · [Per-file audit](rc58-audit.csv)

Ordinary exports matched 183/199 pages directly and 190/199 with time, path and review controls. All 118 files passed validation by part type. Applying only the ODF schema to all XML parts gave 116/118 ordinary and 118/118 hybrid. Two presentations now package MathML as separate formula parts.

## RC57 archive

[RC57 report](RC57.es.md) · [Per-file audit](rc57-audit.csv)

ODP · Print now retains editable equations in Impress 24.2.7.2. Three decks printed identically before and after an unedited save. Editing can change spacing. The ordinary export benchmark separately matched 181 of 199 pages at 640 pixels. See the audit for differences.

## RC56 archive

[RC56 report](RC56.es.md) · [Per-file audit](rc56-audit.csv)

Both ordinary and hybrid exports passed the ODF 1.3 XML checks on 118 files through two save cycles. No loext or calcext elements or attributes were found in those outputs. Some features use visual approximations and Helion processing instructions. Use ODP · Print for printing matrices in Impress 24.2 and keep a separate editable original.

## RC55 archive

[RC55 details](RC55.es.md) · [Per-file checks](rc55-audit.csv)

Ordinary exports passed the XML checks in 113 of 118 cases. Hybrid passed all 118 twice. Helion recovered six editable equations after saves by Impress 24.2 and 26.8 Dev. Impress expands merged spans and 24.2 can clip inline equations. Use LibreOffice ODP for printing in 24.2.

## RC54 archive

[RC54 details](RC54.es.md) · [Per-file results](rc54-audit.csv)

All 118 portable hybrid packages passed the ODF 1.3 XML schema checks in two consecutive hybrid exports. MathML 3 was checked separately. Ordinary exports passed for 109 of 118 files. The hybrid equation previews print in Impress but may replace editable formulas when resaved there. Use the LibreOffice ODP profile for that workflow.

## RC53 archive

### OpenDocument validation

Helion reopened and re-exported **118/118** portable hybrid files and **80/80** LibreOffice copies. The latter use LibreOffice extensions. The ODF 1.3 XML checks passed for 116 hybrid files. All 118 passed when embedded equations were checked against MathML 3. The 199-page visual comparison is historical and was not repeated for RC53.

369 general tests passed across Docs, Sheets and Slides. Another 36 were skipped by default. Three targeted interoperability tests passed separately. LibreOffice checks covered selected examples. Keep the originals when testing.

| Export | ODT | ODS | ODP | Reopened in Helion |
|---|---:|---:|---:|---:|
| Portable hybrid | 38 | 42 | 38 | 118/118 |
| LibreOffice profile | — | 42 | 38 | 80/80 |

[Per-file results](rc53-audit.csv) · [Spanish report](RC53.es.md) · [Earlier page comparisons](opendocument.csv)

## Try the changes

Open the [spreadsheet](../examples/rc53/conditional.ods) in Calc. Change D2 from 3 to 15. F2 changes from 96 to 480 and the native bar grows. The screenshot shows the result in Calc 24.2.7.2.

![Recalculated amounts](../assets/rc53/calc.png)

Print the [merged matrix](../examples/rc53/merged.odp) from Impress. The fraction spans two columns. The variable on the left spans both rows. The preview comes from LibreOfficeDev 26.8.

![Merged matrix print layout](../assets/rc53/matrix.png)

The table below was resized in Impress 24.2.7.2 using UNO. The first column is 5.4 cm wide and the first row is 3.9 cm tall. The automation set the outer frame to the sum of the track dimensions. The fills followed the cells automatically.

![Cell fills after resizing](../assets/rc53/table.png)

## Historical visual comparison · RC16 to RC48

All 118 documents kept their page count. 193 of the 199 printed pages matched exactly, up from 82 in RC16. **Six pages differ in the historical series.** With a common clock one differs. With the same path and clock all 199 match on this sample. Keep a copy of the original when editing imported documents.

| Format | Files | Same page count | Same words in order | Identical pages |
|---|---:|---:|---:|---:|
| Docs · ODT | 38 | 38 | 38 | 59/59 |
| Sheets · ODS | 42 | 42 | 41 | 64/65 |
| Slides · ODP | 38 | 38 | 36 | 70/75 |

## Progress on a fixed sample

RC5–RC14 introduced editing imported copies, formula and chart exchange, text revisions, presentation timing and layout fixes. In RC15, 59 pages matched across 29 files. RC16 expanded the sample to 18 internal files and 100 external examples, including stress cases. The table starts there to keep the denominator consistent. RC25 also checked four extra pages separately.

| RC | Same page count /118 | Same words in order /118 | Identical pages /199 | Strict XML /118 |
|---|---:|---:|---:|---:|
| 16 | 111 | 81 | 82 | 115 |
| 17 | 118 | 96 | 98 | 115 |
| 18 | 118 | 103 | 104 | 113 |
| 19 | 118 | 110 | 107 | 112 |
| 20 | 118 | 115 | 123 | 112 |
| 21 | 118 | 115 | 132 | 112 |
| 22 | 118 | 115 | 136 | 110 |
| 23 | 118 | 115 | 141 | 112 |
| 24 | 118 | 115 | 145 | 112 |
| 25 | 118 | 115 | 145 | 112 |
| 26 | 118 | 115 | 151 | 112 |
| 27 | 118 | 115 | 159 | 108 |
| 28 | 118 | 115 | 162 | 107 |
| 29 | 118 | 115 | 167 | 105 |
| 30 | 118 | 115 | 174 | 105 |
| 31 | 118 | 115 | 177 | 103 |
| 32 | 118 | 115 | 177 | 106 |
| 33 | 118 | 115 | 179 | 106 |
| 34 | 118 | 115 | 183 | 106 |
| 35 | 118 | 115 | 187 | 105 |
| 36 | 118 | 115 | 190 | 106 |
| 37 | 118 | 115 | 191 | 107 |
| 38 | 118 | 115 | 193 | 108 |
| 39 | 118 | 115 | 193 | 109 |
| 40 | 118 | 115 | 193 | 109 |
| 41 | 118 | 115 | 193 | 109 |
| 42 | 118 | 115 | 193 | 109 |
| 43 | 118 | 115 | 193 | 109 |
| 44 | 118 | 115 | 193 | 109 |
| 45 | 118 | 115 | 193 | 109 |
| 46 | 118 | 115 | 193 | 109 |
| 47 | 118 | 115 | 193 | 109 |
| 48 | 118 | 115 | 193 | 109 |

[CSV](opendocument.csv) · [RC48 file details in Spanish](RC48.es.md) · [RC47 file details in Spanish](RC47.es.md) · [RC46 file details in Spanish](RC46.es.md) · [RC45 file details in Spanish](RC45.es.md) · [RC44 file details in Spanish](RC44.es.md) · [RC43 file details in Spanish](RC43.es.md) · [RC42 file details in Spanish](RC42.es.md) · [RC41 file details in Spanish](RC41.es.md) · [RC40 file details in Spanish](RC40.es.md) · [RC39 file details in Spanish](RC39.es.md) · [RC38 file details in Spanish](RC38.es.md) · [RC37 file details in Spanish](RC37.es.md) · [RC36 file details in Spanish](RC36.es.md) · [RC35 file details in Spanish](RC35.es.md) · [RC34 file details in Spanish](RC34.es.md) · [RC33 file details in Spanish](RC33.es.md) · [RC32 file details in Spanish](RC32.es.md) · [RC31 file details in Spanish](RC31.es.md) · [RC30 file details in Spanish](RC30.es.md) · [RC29 file details in Spanish](RC29.es.md) · [RC28 file details in Spanish](RC28.es.md) · [RC27 file details in Spanish](RC27.es.md) · [Changelog](../CHANGELOG.md)

## How to read these numbers

Each app opened and saved a copy. LibreOffice printed both versions to PDF. We compared the page counts, the ordered words extracted by pdftotext and the pixels at each page position after rasterization with pdftoppm at 640 pixels on the long edge. Missing pages count as differences. For review.odt we used one Writer session to control the author's revision color. Four clock-dependent pages in numfmt.odp remain differences in the historical series even though all nine pages matched in a separate paired run.

The XML column counts packages whose XML parts passed the ODF 1.3 document and manifest schemas. Strict passes rose from 103 in RC31 to 106 in RC32. RC35 retained Writer character borders through loext, lowering strict passes to 105. RC36 restored 106 strict passes by resolving a text box height against the section paper in relh-page.odt. RC37 raised the count to 107 using standard numeric style maps in SolverModel.ods. RC38 raised this to 108 with conditionalformat_containstext.ods. In RC38 eight files used extensions and two contained MathML objects. A separate diagnostic passed after excluding loext and calcext in memory and checking math objects against MathML 3 separately. Other readers may ignore those extensions.

RC48 re-exported all editable packages. The comparable scores reuse unchanged Slides and Sheets parts and the earlier path and revision controls. All nine additional image-only alternatives passed XML checks and printed with visible content. These static copies are excluded from editable counts. Docs evaluates nested numeric formulas, lazy IF branches, logical tests, rounding and mixed or absolute local addresses. Compatible scalar sums export as additions. Writer 26.8 still reports expression errors for the six combined IF and absolute-reference cases.

RC47 reran all 118 exports. The direct comparison against archived PDFs matched 187/199 pages. The comparable historical score uses the earlier numfmt.odp result after verifying identical package parts and pairs review.odt under the same author colors. With time and path controls all 199 pages matched. Writer evaluated the translated local formulas in 12/12 examples and 24/24 altered-cache controls. The [XML audit tool](../tools/odf-audit) reports 109/118 using the historical schemas and 111/118 with MathML 3 for referenced formula parts. Seven files still require extensions.

RC46 retained the historical scores. Docs recalculates dependent numeric expressions on save in ordinary and framed ODT tables. Drawings support affine matrices, scaling and skew. Simple page-relative shape groups use standard offsets to prevent overlap. All 38 ODT files were printed again. ODS and ODP print results carry forward from RC45. Ten additional files passed strict validation after two saves. Twelve edited samples stored the expected values. Writer printed the correct results for the six Writer-syntax cases and reported errors for the six OpenFormula cases.

RC45 retained the historical scores. Docs preserves merged cells, typed values, formulas and cell styling inside text frames, supports rotated drawings, and exports page-relative image dimensions without Writer extension attributes. All 38 ODT files were printed again. ODS and ODP print results carry forward from RC44. Nine additional examples passed strict validation. One matched the original expression error in Writer and is a negative control. A separate edit changed a Writer sum from 42 to 135 after saving.

RC44 retained the historical scores. Docs supports arbitrary text angles, simple lists and rectangular text tables in nested frames. Paragraph-relative frame heights now use standard ODF percentages. Six new ODT files passed strict checks and matched their originals in LibreOffice after two saves. All 38 historical ODT files were printed again. ODS and ODP print results carry forward from RC43.

RC43 retained the historical scores. Docs composes 90° and 270° runs with vertical writing, preserves headings and multiple paragraphs in text frames, and omits redundant LibreOffice attributes for paragraph-relative image dimensions. Six additional ODT examples matched the original in LibreOffice after both saves. Five passed strict validation. The bottom-to-top frame still uses loext:writing-mode.

RC42 retained the historical scores. Seven additional ODT print pairs matched in LibreOfficeDev 26.8, including successive saves of the mixed image example. Six outputs passed the strict checks. A bottom-to-top text frame still requires an extension. Supported page-relative text frame widths become fixed after export.

RC41 retained the historical scores. The native Docs vertical layout checks are independent of LibreOffice print comparisons. Two extra examples passed ODF 1.3 validation after eliminating redundant edge resets and converting a constant gradient to solid fill. The latter changed 56 edge pixels. Seven packages in the historical set still require extensions.

RC40 retained all RC39 scores. Six additional double-save checks passed. A separate four-gradient table matched across successive saves in each tested Impress version (24.2.7 and 26.8). Historical print comparisons reuse reference renders for identical packages. These scores measure LibreOffice output. Native vertical layout remains incomplete.

RC39 passed 109/118 strict checks after moving chapter breaks to standard numbering suffixes. Checking embedded MathML separately gives 111/118. Seven packages still require extensions. The historical comparison reuses the RC38 result for the identical numfmt.odp package because the calendar date changed. Both clock zones and the common path check were repeated.

RC38 reached 96.98% on the historical series. The two recovered Writer pages contain text frames and tracked changes. With the RC37 clock control 198/199 matched. Printing the two versions of extfile_field.odp sequentially from the same temporary path also matched, bringing the controlled result to 199/199. The filename field remains dynamic. All six targeted samples matched again after a second save. These are printed comparisons on a fixed sample, not a claim of complete support.

Both embedded formula objects passed MathML 3 validation, manifest and reference checks and preserved their presentation tokens. Using the appropriate schema for those parts gives 110/118 packages, reported separately from the historical column. Inline export lost the formulas in LibreOffice printing, so Slides retains packaged MathML.

RC37 reached 95.98% on the historical series. The recovered page in canvas-slide.odp keeps its 500 cm square paper size. With a common clock the result is 196/199 (98.49%), including Slides 74/75, Sheets 65/65 and Docs 57/59. The five extra matches measure timing differences, not five additional converter fixes. Only extfile_field.odp and two Writer documents still differ in this paired comparison.

The [clock check](../tools/odf_clock.rs) runs the two time-dependent pairs at 17:30 UTC on 29 February 2024 and 06:30 on 1 March in UTC+13. Both runs must match in extracted text and rasterized pixels, and the text must change between zones. Build the [test clock](../tools/odf_wall.rs) and runner as indicated in the source on 64-bit GNU/Linux. The override only applies to the LibreOffice child processes. Use trusted test documents. The CSV retains the original historical methodology.

RC36 reached 95.48% overall. The three recovered pages cover an SVG master background, a numeric value with a text display mask and an inline vector QR code. The volatile NOW() field in cachedValue.ods still differs from the historical baseline. All four pages matched in a separate paired Calc session.

RC35 reached 93.97% overall and 90.67% in Slides. The recovered pages cover a stretched PNG, a fixed author field, two anchored ellipses and character borders. All six pages in the four affected files matched after a second save.

RC34 reached 91.96% on the fixed sample. The recovered pages cover PNG bullets, nested numbering, a hanging indent and the printed header and footer in SolverModel. All nine pages in seven targeted files matched after a second save. Sheets also applies conditional font sizes in computed styles.

RC33 restored the mixed writing directions in btlr-cell.odt and centered fills in fillbitmap3.odt. Both pages stayed identical after a second save. A separate ODS control retained ten conditional expressions through Sheets, Calc and Sheets again. In RC33 the grid used the base font size when a rule specifies a different size. Strict XML passes remained at 106.

RC32 uses standard dimensions for full-page images and resolved positions for simple header collisions. Three packages regained strict XML passes without changing the printed pages. The tiled shape in fillbitmap3.odt now matches, with differences remaining in the header and footer. A separate two-save freeform test passed the ODF schemas and produced identical Writer output. It is outside the sample.

RC31 recovered two Writer pages and one Impress page. Writer extensions preserve non-overlapping header shapes and an editable table inside a rounded shape. These two files account for the lower strict score. Tiled fills still differ in fillbitmap3.odt. Slides retains supported relative and HTTPS object references with cached previews, without refreshing remote data. All four targeted examples produced the same print after a second save as after the first.

RC30 recovered six Impress pages and one Writer page. All seven matched after a second save in Helion. The fixtures cover grouped rotation, rounded corners, simple embedded text, linear formulas, icon previews and frame fills. Linked objects and tiled header and footer backgrounds still differ.

RC29 regenerated all 118 copies. A fresh check of the final RC28 Sheets importer exposed a failure on date.ods when blank rows filled the entire sheet in multiple runs. The RC28 visual baseline reflects its previously generated copy. RC29 opens and saves this file within the existing memory budget.

The pulse fixture was saved through Impress 24.2.7.2 and LibreOfficeDev 26.8 alpha and read back in Slides. The tests checked transition types, effect order, triggers, delays and durations, without measuring frame playback.

These sample results measure printed output and XML structure. Formula accuracy, native editor appearance and arbitrary documents require separate checks. Notes is outside this ODF test.
