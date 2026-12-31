# OpenDocument XML regression audit

Run from this directory on locally generated Helion exports. Requires Rust, Cargo, xmllint, the OASIS ODF 1.3 document and manifest Relax NG schemas and the W3C MathML 3 Relax NG schema with its sibling files.

```sh
cargo run --locked -- /path/to/schema.rng /path/to/manifest.rng /path/to/mathml3.rng /path/to/roundtrip/*.od?
```

The first score repeats the historical check of all XML parts against the ODF document or manifest schema. The second uses MathML 3 for a formula subdocument only when a drawing references the package directory, the manifest declares the formula and XML media types and the root is MathML. Each failed package counts once per score. The output lists affected parts and experimental names for investigation.

Exit status 1 indicates a failure of the per-type checks or an execution error. This is a regression tool for trusted local fixtures. It does not certify package integrity, every relationship, visual fidelity or expression semantics. No office application is needed.
