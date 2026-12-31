# OpenDocument validation · RC28 (unreleased)

All 118 documents kept their page count. 162 of the 199 printed pages matched exactly, up from 82 in RC16. **37 pages still differ.** Keep a copy of the original when editing imported documents.

| Format | Files | Same page count | Same words in order | Identical pages |
|---|---:|---:|---:|---:|
| Docs · ODT | 38 | 38 | 38 | 48/59 |
| Sheets · ODS | 42 | 42 | 41 | 59/65 |
| Slides · ODP | 38 | 38 | 36 | 55/75 |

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

[CSV](opendocument.csv) · [RC28 file details in Spanish](RC28.es.md) · [RC27 file details in Spanish](RC27.es.md) · [Changelog](../CHANGELOG.md)

## How to read these numbers

Each app opened and saved a copy. LibreOffice printed both versions to PDF. We compared the page counts, the ordered words extracted by pdftotext and the pixels at each page position after rasterization with pdftoppm at 640 pixels on the long edge. Missing pages count as differences. For review.odt we used one Writer session to control the author's revision color. Four clock-dependent pages in numfmt.odp remain differences in the historical series even though all nine pages matched in a separate paired run.

The XML column counts packages whose XML parts passed the ODF 1.3 document and manifest schemas. RC28 retains Writer’s chapter label line break using a LibreOffice extension with a tab fallback. Strict passes fell from 108 to 107. Nine files use extensions and two contain MathML objects. As a separate diagnostic, the XML passed after excluding loext and calcext in memory and checking math objects against MathML 3 separately. Other readers may ignore those extensions.

The pulse fixture was saved through Impress 24.2.7.2 and LibreOfficeDev 26.8 alpha and read back in Slides. The tests checked transition types, effect order, triggers, delays and durations, without measuring frame playback.

These sample results measure printed output and XML structure. Formula accuracy, native editor appearance and arbitrary documents require separate checks. Notes is outside this ODF test.
