# Helion CLI

Build the four applications from source with headless support. Build the launcher from the suite directory and install it beside the application binaries or put the binaries on PATH.

```sh
mkdir -p ~/.local/bin
rustc --edition 2024 -O tools/helion.rs -o ~/.local/bin/helion
helion --help
helion sheets --help
```

The launcher runs the matching local binary with `--headless`. For example, `helion-docs --headless info report.docx` works without the launcher. These commands run before GTK starts and require the application's runtime libraries and fonts, but no display server or running desktop instance.

## Examples

```sh
helion docs new draft.docx
helion docs convert draft.docx draft.pdf
helion slides info talk.pptx
helion slides convert talk.pptx talk.pdf
helion sheets text budget.xlsx --index 2
helion sheets convert orders.csv orders.xlsx
helion notes convert library.json page.html --index 1
```

| App | Input | Output for new or convert |
| --- | --- | --- |
| Docs | DOCX, ODT, OTT | DOCX, ODT, PDF, TXT |
| Slides | MSLIDE, PPTX, ODP | MSLIDE, PPTX, ODP, PDF, TXT |
| Sheets | XLSX, XLSM, ODS, OTS, CSV, TSV | XLSX, ODS, CSV, TSV |
| Notes | Helion library JSON | Library JSON, HTML or TXT |

* `info INPUT` writes JSON metadata to stdout. `text INPUT` writes plain text or a tab-separated sheet.
* `new OUTPUT` creates a default file. `convert INPUT OUTPUT` selects the format from the output extension. Keep the original. Conversion may drop unsupported features, including macros. The CLI does not run VBA.
* Append `--index N` for Sheets text, CSV or TSV and Notes text, HTML or TXT. Counting starts at 1. Sheets defaults to the first sheet and Notes to the library's current page. CSV output uses semicolons. Notes only reads the file supplied.
* Choose a fresh output name in an existing directory on a filesystem supporting hard links. The CLI never overwrites an existing path. Errors go to stderr. Success returns zero, processing failures return 1 and invalid command syntax returns 2. A missing executable returns 127.

Run `bash tools/test-cli.sh` to exercise the installed commands in a temporary directory.
