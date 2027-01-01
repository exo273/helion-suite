# Helion CLI 0.3

Build the four applications from source with headless support. Build the launcher from the suite directory and install it beside the application binaries or put the binaries on PATH.

```sh
mkdir -p ~/.local/bin
rustc --edition 2024 -O tools/helion.rs -o ~/.local/bin/helion
helion --help
helion sheets --help
```

The launcher runs the matching local binary with `--headless`. For example, `helion-docs --headless info report.docx` works without the launcher. These commands run before GTK starts and require the application's runtime libraries and fonts, but no display server or running desktop instance.

## Automatic routing and batch conversion

The launcher identifies each input by its extension. It accepts the common LibreOffice command forms below. No LibreOffice installation is needed. The launcher does not interpret UNO filter strings or LibreOffice filter JSON.

```sh
helion --version
helion --headless --convert-to pdf --outdir exports *.docx *.xlsx *.pptx
helion convert report.odt budget.ods talk.odp --to pdf --outdir exports
helion convert report.docx report.pdf --pages 1,3-5 --title "Annual report"
helion convert talk.pptx review.pdf --watermark DRAFT --pdf-version 1.5
helion convert budget.xlsx second.pdf --index 2
helion convert talk.pptx cover.jpg --pages 1 --width 1920 --quality 92
helion convert report.docx illustration.svg --pages 2 --dpi 96
helion thumbnails talk.pptx --outdir previews
helion info budget.xlsx
helion --cat report.docx
```

Batch mode creates the destination directory if needed and defaults to the working directory. It prints generated paths to stdout. Input files are processed sequentially. Duplicate destination names are rejected before conversion. If an individual file fails, the others are still attempted. Successfully written files remain on disk and the batch returns a nonzero exit code.

## Pages, images and PDF

All four applications export PDF, PNG, JPEG and SVG. Input page numbers start at 1. Ranges are inclusive and preserve the order given. For example, `--pages 4,1-2` exports three pages. Repeated, descending and out-of-bounds selections fail. If omitted, all printable pages are exported.

* A single image uses the requested filename. With multiple pages, filenames include the source page number, for example `talk-001.png` and `talk-003.png`. Each image is written separately. Existing output paths are checked before rendering.
* Images default to 96 DPI. Set `--width` in pixels (1–16384) or `--dpi` (1–1200). Thumbnails default to 320 pixels wide. An image can contain up to 40 million pixels and neither dimension may exceed 32767 pixels. JPEG quality defaults to 90 out of 100.
* PDF supports `--title`, `--watermark` and `--pdf-version 1.4` or `1.5`. Watermarks are visible overlays. There is no PDF encryption or PDF/A mode.
* Docs remaps internal links and outlines to the exported pages. Slides uses slide order. Sheets prints all sheets by default, fitting to page width with charts and single print areas. Use `--index` to choose one sheet before selecting printed pages. Multiple print areas on one sheet are unsupported.
* Notes paginates the selected note on A4 using its title, plain text and text representations of blocks. Media appear as placeholders. Use HTML for rich content. The input must be a Helion library JSON file.

## Application-specific examples

```sh
helion docs new draft.docx
helion docs convert draft.docx draft.pdf
helion slides info talk.pptx
helion slides convert talk.pptx talk.pdf
helion sheets text budget.xlsx --index 2
helion sheets convert orders.csv orders.xlsx
helion notes convert library.json page.html --index 1
```

| App | Input | Other output formats |
| --- | --- | --- |
| Docs | DOCX, ODT, OTT | DOCX, ODT, TXT |
| Slides | MSLIDE, PPTX, ODP, OTP | MSLIDE, PPTX, ODP, TXT |
| Sheets | XLSX, XLSM, ODS, OTS, CSV, TSV | XLSX, ODS, CSV, TSV |
| Notes | Helion library JSON | Library JSON, HTML or TXT |

* `info INPUT` writes JSON metadata to stdout. `text INPUT` writes plain text or a tab-separated sheet.
* `new OUTPUT` creates a default file. `convert INPUT OUTPUT` selects the format from the output extension. Keep the original. Conversion may drop unsupported features, including macros. The CLI does not run VBA.
* Append `--index N` for Sheets text, CSV or TSV and Notes text, HTML or TXT. Counting starts at 1. Delimited output defaults to the first sheet and Notes to the library's current page. CSV output uses semicolons. Notes only reads the file supplied.
* Choose a fresh output name in an existing directory on a filesystem supporting hard links. The CLI never overwrites an existing path. Errors go to stderr. Success returns zero, processing failures return 1 and invalid command syntax returns 2. A missing executable returns 127.

Run `bash tools/test-cli.sh` to exercise the installed commands in a temporary directory.
