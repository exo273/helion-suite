# Helion workspace

[Docs](../apps/docs) · [Sheets](../apps/sheets) · [Slides](../apps/slides) · [Notes](../apps/notes) · [Core](../core) · [CLI](CLI.md)

## Build and test

Use Rust 2024 and Cargo on Linux with pkg-config, GTK 4.14+, libadwaita 1.5+, libsoup 3, Hunspell, WebKitGTK 6.0 and GtkSourceView 5 development packages. Install Graphviz for Notes diagrams and Poppler utilities for PDF tests. The [Linux workflow](../.github/workflows/workspace.yml) lists Ubuntu packages.

```sh
git clone https://github.com/exo273/helion-suite.git
cd helion-suite
cargo build --workspace --locked --release
cargo test --workspace --locked
export HELION_BIN="${CARGO_TARGET_DIR:-$PWD/target}/release/helion"
bash tools/test-cli.sh
```

The root package builds the CLI. Use `--workspace` for everything or `-p helion-sheets` for a single application. Executables share the target directory. The four applications use the same [Core crate](../core) and [lockfile](../Cargo.lock). The [packaging scripts](../packaging) build individual AppImages and Flatpaks from this checkout.

## Historial y compilación

Desde la raíz, usa `cargo build --workspace --release --locked` para compilar las cuatro aplicaciones y el lanzador. Para compilar solo una, usa por ejemplo `cargo build -p helion-docs --release --locked`. Las pruebas de toda la suite se ejecutan con `cargo test --workspace --locked`. No se necesita acceso privado.

## Source history

Each application and Core entered the suite through a merge preserving the original parent commit. Before that merge, files were at the root of their own repository. Use the original revision to inspect those paths. For example, `git log docs/v1.0.0-rc.58 -- src` shows the Docs sources before migration.

| Project | Original main | Original commits on main | Imported tag prefix |
| --- | --- | ---: | --- |
| Suite | [`38ed2978f2`](https://github.com/exo273/helion-suite/commit/38ed2978f23831a9c684f07c0bb5ab6a649cb0c8) | 122 | unchanged |
| Docs | [`5fea84180d`](https://github.com/exo273/helion-suite/commit/5fea84180d8c646943f16937990b95ed4ffeacb8) | 548 | `docs/` |
| Sheets | [`dc7423e250`](https://github.com/exo273/helion-suite/commit/dc7423e25081aacf024744fbd987fbd402b754bd) | 620 | `sheets/` |
| Slides | [`c0c7bc9de7`](https://github.com/exo273/helion-suite/commit/c0c7bc9de7dec735b80e7ff7521e96a80cd98ede) | 513 | `slides/` |
| Notes | [`a86baf2e5e`](https://github.com/exo273/helion-suite/commit/a86baf2e5e2cce043c67bb5bc4d11eb340747462) | 371 | `notes/` |
| Core | [`0ec432a426`](https://github.com/exo273/helion-suite/commit/0ec432a42610196f0fe305072cb8cf709087e267) | 29 | none |

The import preserves 2,280 original commits, including 77 reachable only through tags. The six suite tags keep their original names. The 26 app tags use the prefixes above. Use a full clone and `git fetch --tags` to include older tagged histories.

La integración conserva 2.280 commits originales, incluidos 77 que solo se alcanzan desde etiquetas. Los nombres de las seis etiquetas de la suite se mantienen. Las 26 etiquetas de las aplicaciones llevan los prefijos de la tabla. Usa `git fetch --tags` para consultar esas versiones.

Existing releases remain in their original repositories. Verify each signature with the workflow identity of the repository that published the asset. For new issues, use [Helion Suite](https://github.com/exo273/helion-suite/issues).
