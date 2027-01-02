# OpenDocument XML regression audit

Run from this directory on locally generated Helion exports. Requires Rust, Cargo, xmllint, the OASIS ODF 1.3 document and manifest Relax NG schemas and the W3C MathML 3 Relax NG schema with its sibling files.

```sh
cargo run --locked -- /path/to/schema.rng /path/to/manifest.rng /path/to/mathml3.rng /path/to/roundtrip/*.od?
```

The first score repeats the historical check of all XML parts against the ODF document or manifest schema. The second uses MathML 3 for a formula subdocument only when a drawing references the package directory, the manifest declares the formula and XML media types and the root is MathML. Each failed package counts once per score. The output lists affected parts and experimental names for investigation.

Exit status 1 indicates a failure of the per-type checks or an execution error. This is a regression tool for trusted local fixtures. It does not certify package integrity, every relationship, visual fidelity or expression semantics. No office application is needed.

## Exercise Calc and Impress

For the optional application test use LibreOffice's Python interpreter with PyUNO. Run the script from this directory with the target installation's actual `program/soffice` path, a directory of trusted local strict exports, and a new output directory. The test uses an isolated profile, a random local pipe and temporary copies of the three inputs.

```sh
/path/to/program/python check_uno.py /path/to/program/soffice /path/to/strict1 /tmp/helion-edits
```

The client loads the target program's UNO type registries. Using an older registry can disconnect the bridge while fetching a sheet even when listing sheet names succeeds. The check changes the first formula object in `math.odp` and `fdo77027.odp` to `b = 27`. It edits Orders.D2 in `conditional.ods`, recalculates and verifies that Orders.F2 changes from 96 to 480 and remains a formula after reopening. All edits use the application model. Reimport the resulting files in Helion and validate the new strict saves separately. The edited files written by LibreOffice may use vendor extensions.
