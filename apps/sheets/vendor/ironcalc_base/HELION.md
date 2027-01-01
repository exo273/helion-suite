# IronCalc Base 0.9.1

Source from [crates.io](https://crates.io/crates/ironcalc_base/0.9.1), with the upstream license files and third-party notices included. The Cargo patch keeps imports and interactive calculations on the same engine.

Helion uses the lower midpoint for approximate text VLOOKUP and HLOOKUP probes. Other search paths retain the upstream midpoint. Unsorted tables still have no reliable approximate lookup semantics. Use sorted keys or exact matching for new workbooks.

The lexer recognizes a deleted reference after a sheet qualifier. The build script reports a stable engine version independently of the host Git repository.

RC4 exposes function names, display translation and effective links. It patches the Spanish RECEIVED name, simple 3-D aggregates on import, array XLOOKUP, exact whole-column VLOOKUP, optional OFFSET arguments, early 1900 date functions, text conversion, logical and statistical arguments, and matrix and paired sums. See the application compatibility report for coverage.

RC5 adds AGGREGATE, runtime filter state keyed by sheet ID, recalculation after visibility edits and undo/redo, and fixes SUBTOTAL 110 and 111 for hidden rows.

RC6 preserves comparison precedence in concatenations and adjusts legacy SUMIF intersection and anchoring, T references, MODE and SUMPRODUCT scalars, and empty numeric pairs in the SUMX family. An optional workbook setting selects US numeric text conversions without changing the formula editor.

RC7 extends workbook-specific numeric text settings to NUMBERVALUE, FIXED, DOLLAR and ambiguous date conversions, including conditional formatting bounds. It separates weekday arithmetic from early Excel calendar display, tightens grouping checks, supports simple mixed fractions, and fixes scientific rounding. Test-only tracing distinguishes successful dispatch from error paths. See COMPATIBILITY.md for changed expectations and limits.

RC8 and RC9 add local compatibility functions, additive ETS estimates, explicit provider errors and diagnostics, compensated SUM, FV precision fixes, and reference arguments for SHEETS. Model metadata for shared-string pronunciations and published summary tables is supplied by the Sheets integration. The support matrix and reproducible tests are in COMPATIBILITY.md.

Helion Sheets ODF RC34 applies valid differential font sizes to the computed cell style while the rule matches. The stored cell style remains unchanged.
