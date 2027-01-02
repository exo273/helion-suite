# Source validation · RC73

[Changes and audits by version](ODF-RC61-73.md) · [RC73 report](RC73.es.md) · [Changelog](../CHANGELOG.md)

Local Linux x86_64 checks on the RC73 source before pushing to GitHub

| Check | Result |
| --- | --- |
| Rust workspace | 484 passed, 0 failed, 45 ignored |
| ODF audit tool | 3 passed, 0 failed |
| Locked workspace build | Passed with a GTK deprecation warning in the installer |
| Headless CLI integration script | Passed, including expected failures for invalid templates |

Run from the repository root with the desktop dependencies installed.

```sh
cargo test --locked --workspace -j 4 --no-fail-fast
(cd tools/odf-audit && cargo test --locked --all-targets)
cargo build --locked --workspace
HELION_BIN="${CARGO_TARGET_DIR:-$PWD/target}/debug/helion" bash tools/test-cli.sh
```

The ODF corpus, rendering comparisons and office editing checks are separate. See the [audit instructions](../tools/odf-audit/README.md) for the required tools and input files.

## Earlier validation · GTK ribbon and Helion CLI 1.0 RC1

[What’s new](WHATS_NEW.md) · [Novedades](WHATS_NEW.es.md) · [Changelog](../CHANGELOG.md)

## Rust tests

Each initial source revision was extracted with `git archive` and tested on Linux x86_64 with `cargo test --offline --locked` using a local dependency cache. To reproduce with a fresh cache, run `cargo test --locked` in each checkout. Ignored cases are excluded from the pass count.

| Source | Passed | Failed | Ignored |
| --- | ---: | ---: | ---: |
| [Docs](https://github.com/exo273/helion-docs/tree/ac1650d458e61ee86018aeb5d9ddbf9361d0584e) | 133 | 0 | 16 |
| [Slides](https://github.com/exo273/helion-slides/tree/b8d2654ba67d898fed71425b87de6f49180a8102) | 107 | 0 | 12 |
| [Sheets](https://github.com/exo273/helion-sheets/tree/dc7423e25081aacf024744fbd987fbd402b754bd) | 149 | 0 | 8 |
| [Notes](https://github.com/exo273/helion-notes/tree/a0fbdf3f745eafac19fd95e3f1ace5ff8644d2ca) | 45 | 0 | 1 |
| [Suite launcher](https://github.com/exo273/helion-suite/tree/c4363238a4f2f15d1f900527112bcaddf3b8e019) | 1 | 0 | 0 |
| Shared Core library, tested separately | 17 | 0 | 3 |
| **Total** | **452** | **0** | **40** |

Public checkouts account for 435 passing tests. For RC58 each application included its own snapshot of Core. The [unified workspace](WORKSPACE.md) now uses one shared crate.

The final Sheets checkout was retested after fixing conditional formatting on Calc reimport. The separate LibreOffice 24.2 check reopened the saved workbook with four rules and verified that values still change the formatting.

## Integration checks

* **Headless workflows passed.** Install the [launcher and four app executables](CLI.md) on PATH and run `bash tools/test-cli.sh` from the suite root. The [script](../tools/test-cli.sh) clears the display variables, uses temporary profiles and checks conversion, spreadsheet operations, template merges and MCP requests. It substitutes a test command for the printer.
* **Example outputs verified.** The [two sample contacts](recipients.csv) produced three slides and a combined document. Text extracted from the PDF contained both names and the expected Priority and Standard labels. [Run the example](WHATS_NEW.md#one-spreadsheet-two-outputs).
* **Desktop review.** The [gallery](WHATS_NEW.md) shows the four running apps under Xvfb in English and Spanish. A separate GTK test checked that commands survived switching toolbar styles. It is excluded from the totals above.

This run covered local source builds. It did not test RC53 distribution packages, ARM64 hardware or physical printers.

## OpenDocument · RC58 audit

The [existing audit](rc58-audit.csv) covers 118 files. RC58 rerendered nine files and reused comparisons for 109 unchanged cases. These figures come from that audit, independently of the Rust test run.

| Format | Direct page matches | Matches with time, path and review controls |
| --- | ---: | ---: |
| ODT | 54 / 59 | 55 / 59 |
| ODS | 60 / 65 | 61 / 65 |
| ODP | 69 / 75 | 74 / 75 |
| **Total** | **183 / 199 (92.0%)** | **190 / 199 (95.5%)** |

Nine pages still differ after controls. Ordinary exports passed the ODF schema alone in 116 of 118 cases. Two equation documents require separate MathML checks. With ODF XML and MathML 3 validated by part type, all 118 ordinary exports and all 118 hybrid exports passed. These results apply to the tested corpus. See the [method and release history](OPENDOCUMENT.md).
