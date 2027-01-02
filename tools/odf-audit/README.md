# OpenDocument XML regression audit

Run from this directory on locally generated Helion exports. Requires Rust, Cargo, xmllint, the OASIS ODF 1.3 document and manifest Relax NG schemas and the W3C MathML 3 Relax NG schema with its sibling files.

```sh
cargo run --locked -- /path/to/schema.rng /path/to/manifest.rng /path/to/mathml3.rng /path/to/roundtrip/*.od?
```

The first score repeats the historical check of all XML parts against the ODF document or manifest schema. The second uses MathML 3 for a formula subdocument only when a drawing references the package directory, the manifest declares the formula and XML media types and the root is MathML. Each failed package counts once per score. The output lists affected parts and experimental names for investigation.

Exit status 1 indicates a failure of the per-type checks or an execution error. This is a regression tool for trusted local fixtures. It does not certify package integrity, every relationship, visual fidelity or expression semantics. No office application is needed.

## Exercise Writer, Calc and Impress

For the optional application test use LibreOffice's Python interpreter with PyUNO. Run the script from this directory with the target installation's actual `program/soffice` path, a directory of trusted local strict exports, and a new output directory. The test uses an isolated profile, a random local pipe and temporary copies of the four inputs.

```sh
/path/to/program/python check_uno.py /path/to/program/soffice /path/to/strict1 /tmp/helion-edits
```

The client loads the target program's UNO type registries. Using an older registry can disconnect the bridge while fetching a sheet even when listing sheet names succeeds. The Writer check edits the last character of the framed text in `charborder.odt` and verifies that the frame reads `Character props` after reopening.

In Impress the check opens `math.odp` and `fdo77027.odp`, saves unchanged copies and reopens them to verify the original formula models. It then edits those same models to `b = 27` and verifies the saved expressions after a second reopen. The test compares the exported frame with the size and position on import and after reopening, in hundredths of a millimetre. A geometry change prints a warning separately from the edit result. Empty frames fail the test.

In Calc the check edits Orders.D2 in `conditional.ods`, recalculates and verifies that Orders.F2 changes from 96 to 480 and remains a formula after reopening. It checks the saved chart's source range and all eight cached values independently. It also checks that Calc preserves the series color and both gradient stops. All edits use the application model. Reimport the resulting files in Helion and validate the new strict saves separately. The edited files written by LibreOffice may use vendor extensions.

## Locate visual differences

Use PDFs rendered with the same fonts, office version, locale and clock. Install Poppler's pdftotext and pdftoppm, then run from this directory.

```sh
cargo test --locked --all-targets
cargo run --locked --example compare_pages -- original.pdf strict.pdf
cargo run --locked --example compare_pages -- --scale-to 1920 original.pdf strict.pdf
```

The example counts pages using text extraction and renders each pair at 640 pixels on the long side by default. Use `--scale-to` for additional checks at up to 4096 pixels. Keep the default for comparisons with the published corpus. It reports the number of differing pixels, the sum of absolute RGB channel differences and the affected rectangle in zero-based pixels with exclusive right and bottom edges. The `one_level` count includes changed pixels whose largest channel difference is one unit. The `peak` value is the largest single-channel difference on the page. Both are diagnostic only. Any pixel difference, page count or size mismatch, or tool failure yields a nonzero status. Check text content and XML separately.
