# Helion CLI 1.0 RC2

## Install on Linux

[Download Installer 0.3](https://gethelion.app/en/downloads/) and select CLI with the apps you need. Or run the following from the installer download folder.

```sh
chmod +x ./helion-installer-$(uname -m)
./helion-installer-$(uname -m) --install --all
export PATH="$HOME/.local/bin:$PATH"
helion --version
```

A pre-existing command is preserved. In that case use the alternate path printed by the installer, including in your MCP configuration. [Standalone binaries and signatures](https://github.com/exo273/helion-suite/releases/tag/cli-v1.0.0-rc.2) are available for x86_64 and ARM64. The launcher needs a matching application engine for each file type. It looks for sibling executables when named `helion`, then managed AppImages, then native commands on PATH. Flatpak alone does not supply these engines to the launcher.

## Build from source

From the [workspace root](WORKSPACE.md), build the launcher and all four applications together. Keep their binaries in the same directory or on PATH.

```sh
cargo build --workspace --release --locked
export PATH="${CARGO_TARGET_DIR:-$PWD/target}/release:$PATH"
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

## Mail merge and bulk generation

Use the [sample contacts](recipients.csv), [letter](letter-plan.json) and [slide deck](roster-plan.json) from the suite directory. Install the matching Sheets binary alongside Docs and Slides or on PATH, including for CSV input.

```sh
helion sheets records contacts.xlsx --sheet Members
helion docs merge docs/letter-plan.json docs/recipients.csv --outdir letters --name 'member-{{id}}' --format pdf --json
helion docs merge invitation.docx contacts.xlsx --index 1 --outdir invitations --dry-run
helion slides merge docs/roster-plan.json docs/recipients.csv --combined roster.pptx
```

Use a header row with unique nonempty names. Match the trimmed names exactly in placeholders. Blank records are skipped. UTF-8 CSV supports comma, semicolon, tab and pipe separators. CSV fields remain literal, including leading zeros. Workbook records use displayed strings from the selected sheet (one-based index, first by default). Check the records command before merging dates and amounts. The reader limits input to 250,000 cells and merge accepts up to 32 MiB of record JSON.

With `--outdir`, each row supplies the variables for one file. Use a JSON plan or put `{{customer}}` directly into an existing document or presentation. The default names start at record-0001 with DOCX or PPTX output. Supply a filename stem without directories to `--name`. Use `--format` for the extension. Merge creates files locally and does not send email.

With `--combined`, a native template or JSON plan receives `rows` and `count`. The output extension selects the format. Use a loop to create a slide or paragraph per record.

### Native templates in Docs and Slides

Open a DOCX or ODT in Docs. Type the following four paragraphs. For PPTX, ODP or MSLIDE, make four slides, one per line. Put each control directive alone in its own paragraph or as the only nonempty object text on a dedicated slide. The directive paragraphs or slides disappear from the result.

```text
Members ({{count}})
{{#each rows as member}}
{{member.customer}} · {{#if member.plan == Pro}}Priority{{else}}Standard{{/if}}
{{/each}}
```

Save the files as `members.docx` and `members.pptx`, or copy the [Docs template](members.docx) and [Slides template](members.pptx) to the suite root. Run these commands from the suite root with the [sample contacts](recipients.csv).

```sh
helion docs merge members.docx docs/recipients.csv --combined list.docx
helion slides merge members.pptx docs/recipients.csv --combined list.pptx
helion docs render members.docx - -o one.docx <<'JSON'
{"count":1,"rows":[{"customer":"Ana","plan":"Pro"}]}
JSON
```

The sample CSV produces one heading and two member paragraphs, or one title slide and two member slides. For one file per contact, use `--outdir` with a template referencing `{{customer}}` and `{{plan}}` directly.

* Use `{{#if active}}` for a truth test or `{{#if plan == Pro}}` for a case-sensitive text comparison. The optional `{{else}}` selects the alternate content. Close with `{{/if}}`.
* Use `{{#each tags}}[{{item}}]{{/each}}` to repeat text in place. An explicit alias such as `as member` lets inner loops refer to outer records. Supply nested arrays via JSON. Spreadsheet fields are scalar strings.
* Nest whole blocks around multiple paragraphs or slides. Keep inline blocks within one paragraph, cell, object or notes field. Inline replacements inherit the opening character's style. Values are inserted once. Inactive branches skip variable lookup.
* Resolve reviews and disable change tracking in Docs before expanding blocks. Slides rejects locked placeholders and results with zero slides. Keep controls away from fields, headers, footers and charts. Use `--dry-run` before merging unfamiliar templates.

### Conditional operations and loops

Use these operations inside JSON plans for merge or with `--vars` on create and batch.

```json
[
  {"op":"each","var":"rows","as":"member","do":[
    {"op":"paragraph","text":"Hello {{member.customer}}"},
    {"op":"if","var":"member.plan","equals":"Pro",
     "then":[{"op":"paragraph","text":"Priority support included"}],
     "else":[{"op":"paragraph","text":"Visit the help center"}]}
  ]}
]
```

The default loop alias is `item`. Literal keys take precedence over dotted paths. Equality uses exact JSON values. Without `equals`, null, false, zero, empty collections and trimmed strings matching empty, 0, false, no or falso (case insensitive) are false. Only the selected branch expands. Missing variables fail the job. Keep plans within 32 nesting levels, 100,000 steps and 32 MiB of expanded JSON.

Use `--dry-run` to check expansion and destinations without exporting. Duplicate names and existing files are rejected. Merge stages all renders before publishing with hard links, which requires filesystem support. A render failure publishes nothing. A failure during final linking can leave the reported number of completed files.

## Unified MCP server

Run `helion mcp` over standard input and output. Example client configuration follows.

```json
{"mcpServers":{"helion-suite":{"command":"/absolute/path/to/helion","args":["mcp"]}}}
```

To register the launcher in Codex, run the following commands and start a new session.

```sh
codex mcp add helion-suite -- "$HOME/.local/bin/helion" mcp
codex mcp get helion-suite
```

Use trusted clients only. The server operates with your filesystem permissions and can modify files. Prefer absolute paths and explicit output copies. Physical printing requires starting the server with `mcp --allow-print`. Otherwise print requests require `--dry-run`.

Call `helion_cli` for suite actions or `helion_docs`, `helion_slides`, `helion_sheets` and `helion_notes` for individual apps. Start with `{"action":"--help"}`. Each argument is one string without shell quoting. For example, send these tool arguments to `helion_docs`.

```json
{"action":"create","args":["welcome.docx","-","--json"],"stdin":[{"op":"heading","text":"Welcome"}]}
```

Use `schema` to discover Docs and Slides operations. Pass a JSON object or array in `stdin` for the `-` input. Check the MCP result's `isError` flag before continuing a workflow.

## JSON authoring for Docs and Slides

Run these examples from the suite directory with the 1.0 RC2 launcher and matching application binaries. Open the [report plan](report-plan.json) or [presentation plan](presentation-plan.json) to customize them.

```sh
helion docs create report.docx docs/report-plan.json --json
helion docs create report.pdf docs/report-plan.json
helion slides create results.pptx docs/presentation-plan.json --json
helion slides create results.mslide docs/presentation-plan.json
helion docs batch report.docx - -o review.odt <<'JSON'
[{"op":"heading","text":"Review"},{"op":"paragraph","text":"Ready for approval."}]
JSON
helion slides batch results.pptx - --dry-run --json <<'JSON'
[
  {"op":"select","index":2},
  {"op":"text","text":"Reviewed","bounds":[90,610,380,48],"size":24},
  {"op":"slide","title":"Questions","notes":"Open the discussion."}
]
JSON
```

Plans are nonempty UTF-8 JSON arrays of operations, up to 32 MiB including images. Pass a file or `-` for stdin. `create` starts empty. `batch` reads an existing editable document and writes a new copy with an `.edited` suffix or a destination supplied with `-o`. Existing files are protected. Use `--dry-run` without `-o` to build the complete output in memory. Use `--json` for status, output path, byte count and content summary. Exit codes are 0 for success, 1 for plan, file or export errors and 2 for invalid CLI syntax.

### Docs operations

Docs appends content in order. Output formats are DOCX, ODT, PDF and plain TXT. Tables use rectangular arrays with up to 10,000 rows and 32 columns. Each text block occupies one paragraph. Use separate blocks for separate lines.

* `page` configures the initial section. Set `paper` (A4, A3, A5, B5, Carta, Letter, Legal, Oficio, Tabloide or Ejecutivo), `landscape`, `margins_mm` (left, top, right, bottom), `header`, `footer` and `numbers`.
* `heading` takes `text` and an optional `level` from 1 to 3. `paragraph` accepts `text` followed by optional `runs` with their own text and style. Both support `align` (left, center, right, justify).
* `list` takes an array of strings in `items`. Set `numbered` for ordered lists. `table` takes `rows`, optional repeating `header` and a first-row `fill`. Put `page-break` between blocks to start another page.
* Text styles use a nested `style` object with optional `font`, `size` in points, `color`, `highlight`, `bold`, `italic`, `strike`, `underline` and HTTP(S) `link`. Use #RRGGBB colors throughout.
* `image` takes raw `base64` image data, optional `alt` and a maximum `width_mm`. `chart` takes `kind` (column, bar, plot, pie or ring), 2–30 nonnegative numbers in `values` with positive sum, and optional `width_mm`, `alt`, `color`, `material` and `depth` (0–100). Docs renders charts as embedded illustrations for portability.

### Slides operations

Slides exports PPTX, ODP, MSLIDE and PDF. Use MSLIDE to retain Helion-specific materials. Other editors may render styles and 3D effects differently.

* `deck` sets `size` ([width, height], default 1280 × 720), `palette` (paper, ink, accent, gold), `font`, `footer` and `numbers`.
* `slide` appends a slide and selects it. Options include `background`, `title`, `subtitle`, `notes`, `transition` (0–3) and `duration` (0–60 seconds). Use `select` with a one-based `index` to add objects to an existing slide.
* All objects require `bounds` in slide coordinates [x, y, width, height]. Objects stack in plan order. `text` takes `text` and optional `font`, `size`, `color`, `align` (left, center, right), `bold`, `italic`, `underline` and `bullets`. `image` takes `base64` and optional `alt`.
* `shape` takes a preset `kind` such as rect, roundRect, ellipse, triangle or arrow, a `fill` and optional `border` and `angle`. `table` takes `rows` and optional `size`. For `chart`, specify `kind` (column, bar, plot or pie) and `rows` containing a category followed by numeric series, without a header. Pie charts take one series. Both grids support up to 80 rows and 32 columns.
* Shapes and charts accept a `surface` object with `material` (Flat, Matte, Glass, Frosted, Metal, Pearl or Gloss), `depth`, `light`, `roughness`, `transparency`, `rounding` (0–100), `angle`, `shade` and `ring` for doughnut charts.

### Editing existing files and using templates

Use `inspect` to obtain the current one-based paragraph, slide and object numbers. `find` and `inspect` return JSON without saving. Matches use zero-based Unicode character offsets with an exclusive end. An emoji can contain several Unicode characters. `replace` replaces all literal matches, ignoring case by default. Preview with `--dry-run` and inspect `summary.results` before saving. A zero match count is a successful search.

```sh
helion docs inspect report.docx
helion docs find report.docx March
helion docs replace report.docx March April -o april.docx --json
helion docs batch report.docx - -o revised.docx --json <<'JSON'
[
  {"op":"edit","paragraph":1,"start":0,"end":9,"text":"Monthly","style":{"bold":true}},
  {"op":"set-cell","paragraph":4,"column":2,"text":"12500"},
  {"op":"replace","paragraph":2,"query":"sales","with":"Revenue","whole_word":true},
  {"op":"insert-paragraph","before":2,"text":"For internal review"},
  {"op":"inspect"}
]
JSON
helion slides batch results.pptx - -o updated.pptx --json <<'JSON'
[
  {"op":"duplicate-slide","index":2},
  {"op":"move-slide","index":3,"to":1},
  {"op":"edit-object","index":1,"text":"Forecast"},
  {"op":"edit-object","index":2,"rows":[["Apr",18000],["May",19200]]},
  {"op":"update-slide","index":1,"notes":"Discuss the assumptions."},
  {"op":"find","query":"Forecast","notes":false}
]
JSON
```

Operations run in order. Positions reflect all earlier changes. Use `case_sensitive` on `find` or `replace` for exact case. Both commands accept a single-line query. Read-only operations inside a batch still follow normal copy rules unless you use `--dry-run`.

* Docs searches body paragraphs and table cells. Optional `paragraph` and `whole_word` narrow matches. Each table row counts as one paragraph. Use `set-cell` for individual columns. `edit` without offsets targets a full paragraph. Supply only `style` to keep the text or use equal offsets to insert text. Replacement inherits the first character's formatting. Text edits cannot cross fields, image anchors or cell separators. Use `delete-paragraph` with `paragraph` for ordinary paragraphs.
* Slides searches editable text, shapes, tables and notes. Restrict by `slide` or exclude notes with `notes:false`. A null object number identifies notes. Insert a slide with `slide` and optional `at`. Duplicate, move and update select the affected slide. `delete-slide` selects the following slide or the last remaining one. Use `select` before `edit-object` or `delete-object`. Objects support new bounds, text, fill, color, size or replacement rows for tables and charts. Locked objects and deletion of the last slide are protected.

### Variables and schemas for agents

```sh
printf '%s\n' '{"customer":"Ana & José","size":22}' > values.json
helion docs create letter.docx - --vars values.json <<'JSON'
[{"op":"heading","text":"Hello {{customer}}","style":{"size":"{{size}}"}}]
JSON
helion slides create template.pptx - <<'JSON'
[{"op":"slide","title":"Hello {{customer}}","notes":"Welcome {{customer}}"}]
JSON
helion slides render template.pptx values.json -o personalized.pptx --json
helion docs schema > docs.schema.json
helion slides schema > slides.schema.json
```

Use `--vars` with `create` or `batch` for JSON plans. A standalone placeholder keeps its JSON type, including arrays of rows. Inside a longer string use text, numbers or booleans. Keys and operation names are fixed. Either the plan or variables may come from stdin. Without `--vars`, markers stay literal.

Use `render` for existing files or `{"op":"render","variables":{"customer":"Ana"}}` inside a batch. Native markers support single-line scalar values in Docs body text and table cells, and Slides text, shapes, tables and speaker notes. Headers, footers and chart data are outside this scope. Expansion runs once. Missing variables in supported text fail before publishing.

The generated [Docs schema](docs.schema.json) and [Slides schema](slides.schema.json) describe expanded plans using JSON Schema draft 2020-12. Validate structure first, then use `--dry-run` against the target file to check real indexes, ranges, layout and export constraints.

## Sheets cells and formulas

Use the 1.0 RC2 launcher with a matching build of Helion Sheets. The commands use the same calculation engine as the desktop application.

```sh
helion sheets get budget.xlsx A1:C8 --index 1
helion sheets get budget.xlsx 'Annual sales!$B$2' --json
helion sheets set budget.xlsx A1 10 A2 20 B1 '=SUM(A1:A2)' --english --dry-run
helion sheets set budget.xlsx A1 10 A2 20 B1 '=SUMA(A1:A2)' -o review.xlsx
helion sheets formulas review.xlsx --range A1:C8
helion sheets validate review.xlsx --strict --json
helion sheets clear review.xlsx A1:A2 -o cleared.xlsx
helion sheets recalc review.xlsx -o refreshed.xlsx
```

Select a worksheet with `--sheet NAME`, a one-based `--index N` or a sheet-qualified address. Unqualified addresses default to the first sheet. Quote formulas and absolute references to protect shell metacharacters.

* `get` prints the displayed value or a tab-separated range. Use `--raw` for underlying values or `--formula` for expressions. JSON includes typed values, display text, formulas and errors.
* `set` applies address and value pairs in order. Use `--english` for English formulas and decimal points, or `--literal` to keep text such as `0012` and `=draft`. Use `--` before positional arguments that resemble flags.
* `clear` clears a cell or range. Both editing commands recalculate and check dependencies across the workbook. They reject new calculation errors unless you explicitly pass `--allow-errors`.
* `recalc` refreshes the entire workbook, including stored formula results. Use `--strict` to block saving on any reported validation warning or error. This also works for edits and is incompatible with `--allow-errors`.
* `formulas` lists the sheet, address, formula and displayed result. `validate` reports evaluation errors and engine warnings. Both scan all sheets unless you select a sheet or range. Validation covers evaluated results. It cannot guarantee Excel equivalence or check unexecuted conditional branches.

All six commands accept `--json`. Exit codes are 0 for success, 1 for file, selection or processing failures, 2 for invalid command syntax and 3 for failed validation. Validation fails on errors and, with `--strict`, on warnings too.

Writes always create a new XLSX or ODS file and refuse existing paths. Without `-o`, the copy gets an `.edited` or `.recalculated` suffix beside the input. ODS inputs default to ODS and other inputs to XLSX. Use `--dry-run` instead of `-o` to evaluate without saving. XLSM macros are neither executed nor preserved in copies. For custom CSV encodings and delimiters, run `helion convert` first.

## Creating and editing workbooks in batches

With CLI 0.6 and a matching Sheets binary, start from a blank workbook or apply an ordered JSON array to an existing file. A new workbook starts with one sheet called `Hoja1`. Run these examples from the suite directory with fresh output names.

```sh
helion sheets create blank.ods
helion sheets create sales.xlsx docs/sales-plan.json --json
helion sheets tabs sales.xlsx --json
helion sheets add sales.xlsx Budget -o budget.xlsx
helion sheets duplicate budget.xlsx Budget Forecast -o forecast.xlsx
helion sheets rename forecast.xlsx Forecast Projection -o projection.xlsx
helion sheets delete projection.xlsx Projection -o trimmed.xlsx
helion sheets style trimmed.xlsx Sales!A1:C1 bold=true fill=#234560 color=#FFFFFF -o report.xlsx
```

Sheet commands use names. The last visible sheet cannot be deleted. Styles accept `bold`, `italic`, `underline`, `strike` and `wrap` (true or false), `size` (1–409), `color` and `fill` (#RRGGBB), `align` (e.g. left, center, right) and `format` (e.g. `'format=#,##0.00'`).

### JSON plans for agents

Use a file as in [the sales example](sales-plan.json), or pass `-` to read UTF-8 JSON from standard input. Here is a preview that reads a recalculated value without writing a file.

```sh
helion sheets batch sales.xlsx - --dry-run --json <<'JSON'
[
  {"op":"write","at":"Sales!A4","rows":[["0014",6,1.5],["0015",5,2]]},
  {"op":"fill","range":"Sales!D2:D5","value":true},
  {"op":"clear","range":"Sales!C4"},
  {"op":"style","range":"Sales!C2:C5","properties":{"format":"0.00","italic":true}},
  {"op":"write","at":"Summary!A1","rows":[[{"formula":"=SUM(Sales!B2:B5)"}]]},
  {"op":"get","range":"Summary!A1"}
]
JSON
```

* `write` takes a starting cell and rectangular rows. Strings are literal, including leading zeros and equals signs. Numbers and booleans are typed. Use null to clear a cell and an explicit formula object for English formulas. `fill` repeats the same input throughout a range without shifting formula references.
* Sheet operations use `{"op":"add","name":"Budget"}`, `{"op":"duplicate","name":"Budget","to":"Copy"}`, `{"op":"rename","name":"Copy","to":"Scenario"}` and `{"op":"delete","name":"Scenario"}`. Qualify addresses with the current sheet name. An unqualified address uses the first sheet.
* Results in `reads` capture each `get` at its position in the plan. The final JSON also includes `sheets`, `issues` and `output`. Check the process exit status before consuming results. A failed operation or blocked validation leaves no partial copy. Use `--strict` to reject existing errors and warnings too.
* Plans are limited to 32 MiB and individual ranges to 250,000 cells. Use a single matrix for large imports to avoid recalculating after each cell. Replace `--dry-run` with `-o result.xlsx` to save the batch.

## Printing

Install the CUPS clients (lp and lpstat) and configure a local or remote CUPS scheduler. Printing uses the same headless PDF renderer as conversion. No GUI or temporary named PDF is left behind.

```sh
helion printers
helion print contract.docx --printer Office --copies 2 --paper A4 --duplex long --dry-run
helion print contract.docx --printer Office --copies 2 --paper A4 --duplex long
helion --headless --pt Office deck.pptx --pages 2-4 --color monochrome
helion -p orders.xlsx --index 2
```

* `--dry-run` renders the PDF and prints the requested settings as JSON without contacting CUPS. It does not validate printer capabilities. An empty printer name means the CUPS default.
* Explicit settings override the printer, grayscale and duplex preferences in `$XDG_CONFIG_HOME/helion-core/print.json`. Without preferences, the defaults are the system queue, color, one copy and single-sided printing.
* Use `--duplex off|long|short`, `--color color|monochrome`, `--copies 1..999`, `--paper A4` or another media name supported by the printer. Media selection is sent to CUPS and does not reflow the document. Each input produces a separate job. Success means the scheduler accepted it.
* `--list-printers` lists system queues and the CUPS default. `print` accepts Helion inputs, including Notes library JSON. For an existing PDF use the system lp command.

## CSV and TSV

```sh
helion convert orders.csv orders.xlsx --input-encoding windows-1252 --input-delimiter pipe --skip-rows 1 --as-text
helion convert orders.xlsx export.csv --delimiter comma --quote-all --bom --line-ending crlf
helion convert orders.csv converted.tsv --input-encoding latin1 --output-encoding utf-16
helion --headless --infilter="Text - txt - csv (StarCalc):59,34,76,2" --convert-to xlsx orders.csv
helion --headless --convert-to "csv:Text - txt - csv (StarCalc):44,34,76,1" orders.xlsx
```

* Input defaults to UTF-8 or the encoding indicated by a UTF-8 or UTF-16 BOM. Output defaults to UTF-8 without BOM and LF. Use `--input-encoding`, `--output-encoding`, `--bom` and `--line-ending lf|crlf`. UTF-16 includes a BOM by default. Explicit UTF-16LE and UTF-16BE only add one on request. Invalid sequences and characters outside the target encoding produce errors.
* Supported labels include UTF-8, UTF-16LE, UTF-16BE, Windows-1252, ISO-8859-1, ASCII and legacy encodings from encoding_rs. Specify the legacy input encoding explicitly.
* Choose `--input-delimiter` and `--output-delimiter` from comma, semicolon, tab, pipe or a literal graphic ASCII character. Use `--input-quote` and `--output-quote` to change the default double quote. `--quote-all` quotes every field. Shorthand `--encoding`, `--delimiter` and `--quote` affect the output if delimited, otherwise the input.
* `--skip-rows N` skips N logical records before import. `--as-text` preserves identifiers, leading zeros and formula strings as literal text in the workbook. Delimited files carry no cell types. Other software may interpret formula strings again when reopening a CSV.
* The [LibreOffice CSV filter syntax](https://help.libreoffice.org/latest/en-US/text/shared/guide/csv_params.html) supports a subset here. Use the first four positions for a single ASCII separator code, quote code, encoding (76 UTF-8, 1 Windows-1252, 12 Latin-1 or a supported label) and first record (one-based, import only). Additional nonempty fields are rejected.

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
