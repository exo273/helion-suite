# Contributing to Helion Suite

English · [Español](CONTRIBUTING.es.md)

We welcome fixes, translations, documentation and reproducible bug reports. Open [issues](https://github.com/exo273/helion-suite/issues) and [pull requests](https://github.com/exo273/helion-suite/pulls) here for all four apps, Core, the CLI and the installer. Target `main` in this repository. The old app repositories are archived.

## Start with a small change

1. Search existing issues. For a large feature or a file format change, describe your plan first so others can flag compatibility concerns. Small fixes can go straight to a PR.
2. [Fork the repository](https://github.com/exo273/helion-suite/fork), clone your fork, then create a branch from the current upstream version.

```sh
git clone https://github.com/YOUR-USERNAME/helion-suite.git
cd helion-suite
git remote add upstream https://github.com/exo273/helion-suite.git
git fetch upstream
git switch -c fix/sheets-filter upstream/main
```

For a bug report, include the app version, Linux distribution, package type, steps, expected behavior and actual result. Use a small file with fictional data. Remove personal metadata, credentials, server addresses and private paths from files, logs and screenshots.

## Build on Linux

Install current stable Rust with Cargo and Rust 2024 support. Run commands from the repository root. Install the native dependencies on Ubuntu 24.04 with the following commands.

```sh
sudo apt-get update
sudo apt-get install -y build-essential pkg-config libgtk-4-dev libadwaita-1-dev \
  libsoup-3.0-dev libwebkitgtk-6.0-dev libgtksourceview-5-dev libhunspell-dev \
  fonts-liberation poppler-utils graphviz
cargo run --locked -p helion-docs
```

The last command opens a window. For headless work, start with the tests below. On other distributions see [library versions](docs/WORKSPACE.md). If the linker cannot find `-lhunspell`, see the temporary library path in the [workspace workflow](.github/workflows/workspace.yml).

## Which tests should I run?

| Change | Quick check |
| --- | --- |
| Docs | `cargo test --locked -p helion-docs` |
| Sheets | `cargo test --locked -p helion-sheets` |
| Slides | `cargo test --locked -p helion-slides` |
| Notes | `cargo test --locked -p helion-notes` |
| Core or shared behavior | `cargo test --locked -p helion-core`, then the affected apps |
| Installer and updates | `cargo test --locked -p helion-installer` plus Core tests |
| CLI, templates or MCP | `cargo test --locked -p helion-cli`, then the full checks below |
| Translations | Run the affected package tests and reopen the app in the changed language and in English. Check long labels and dialogs. |
| Documentation only | Check links, examples and `git diff --check`. State which commands you verified. |

For code changes, run the same checks as the workspace CI before requesting review. Building the entire workspace puts the CLI next to the app binaries it launches. Run these commands in the same shell.

```sh
cargo test --workspace --locked
cargo build --workspace --locked
HELION_BIN="$(realpath "${CARGO_TARGET_DIR:-target}/debug/helion")" bash tools/test-cli.sh
git diff --check
```

The [headless smoke test](tools/test-cli.sh) uses temporary files and exercises conversions, spreadsheets, templates, printing with a test backend and MCP. Check the exit status. It deliberately tries invalid input too.

### Extra checks by feature

* **Bug fixes** — Add a regression test that fails before the fix. Use `cargo test --locked -p helion-docs -- --list` to find test names. Substitute the relevant package.
* **File formats** — Open, edit, save a copy and reopen it. Check values, editability and layout. For ODF, run the relevant command below. The [Docs](.github/workflows/odf-docs.yml), [Sheets](.github/workflows/odf-sheets.yml) and [Slides](.github/workflows/odf-slides.yml) workflows also show how to generate fixtures and run external LibreOffice tests. Record the LibreOffice version if used.
* **UI** — Include before and after screenshots, desktop, scale factor and theme. Try keyboard navigation, light and dark mode and a narrow window.
* **Ignored tests** — Read the test prerequisites before running one by name. Some need a separate GTK session, D-Bus, network access or an isolated home directory. Keep tests away from real profiles and printers.

```sh
cargo test --locked -p helion-docs -- odt:: --test-threads=1
cargo test --locked -p helion-sheets -- ods:: pivot::odf:: save_format:: --test-threads=1
cargo test --locked -p helion-slides -- office::od:: office::motion:: office::master:: office::exchange::editable_odp files::format_exchange save_format:: --test-threads=1
```

## Submit your change

Keep each commit focused. Use a short imperative English subject, a blank line, then its Spanish equivalent with the same type and scope. Use lowercase scopes. Common types include `fix`, `feat`, `test`, `docs`, `perf`, `build` and `refactor`.

```text
fix(sheets): preserve empty rows when clearing a filter

fix(sheets): conservar las filas vacías al quitar un filtro
```

Review the staged diff with `git diff --cached`. Leave unrelated formatting and generated binaries out. Push with `git push -u origin HEAD`, then open a PR against `exo273/helion-suite:main`. Explain the user-visible change, link any issue, list commands and results, and mention skipped checks or known limitations. Draft PRs are welcome for work in progress.

The project uses [AGPL-3.0-only](LICENSE). Preserve third-party notices and document new dependencies in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) where applicable.
