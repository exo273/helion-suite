# Cómo contribuir a Helion Suite

[English](CONTRIBUTING.md) · Español

Puedes aportar correcciones, traducciones, documentación o informes de errores. Usa las [incidencias](https://github.com/exo273/helion-suite/issues) y los [pull requests](https://github.com/exo273/helion-suite/pulls) de este repositorio para las cuatro aplicaciones, Core, el CLI y el instalador. La rama de destino es `main`. Los repositorios anteriores están archivados.

## Primeros pasos

Busca incidencias similares. Si quieres añadir una función grande o cambiar un formato de archivo, comparte primero tu propuesta para revisar posibles problemas de compatibilidad. Para una corrección pequeña puedes abrir directamente un PR.

Al informar de un fallo, indica la versión, la distribución Linux, el paquete utilizado, los pasos para reproducirlo y el resultado esperado y observado. Crea un ejemplo mínimo con datos ficticios. Revisa que los archivos, registros y capturas estén libres de metadatos personales, credenciales, direcciones de servidores y rutas privadas.

[Crea un fork](https://github.com/exo273/helion-suite/fork), sustituye `TU-USUARIO` por tu usuario de GitHub y crea una rama desde la versión actual.

```sh
git clone https://github.com/TU-USUARIO/helion-suite.git
cd helion-suite
git remote add upstream https://github.com/exo273/helion-suite.git
git fetch upstream
git switch -c fix/sheets-filter upstream/main
```

## Compilar en Linux

Instala Rust estable actualizado con Cargo y soporte para la edición 2024. Ejecuta los comandos desde la raíz del repositorio. En Ubuntu 24.04 puedes instalar las dependencias y abrir Docs así.

```sh
sudo apt-get update
sudo apt-get install -y build-essential pkg-config libgtk-4-dev libadwaita-1-dev \
  libsoup-3.0-dev libwebkitgtk-6.0-dev libgtksourceview-5-dev libhunspell-dev \
  fonts-liberation poppler-utils graphviz
cargo run --locked -p helion-docs
```

Si trabajas sin pantalla, pasa directamente a las pruebas. Para otras distribuciones consulta las [versiones de las bibliotecas](docs/WORKSPACE.md). Si el enlazador no encuentra `-lhunspell`, revisa cómo se configura la ruta temporal en el [flujo de integración](.github/workflows/workspace.yml).

## Qué pruebas ejecutar

| Cambio | Comprobación rápida |
| --- | --- |
| Docs | `cargo test --locked -p helion-docs` |
| Sheets | `cargo test --locked -p helion-sheets` |
| Slides | `cargo test --locked -p helion-slides` |
| Notes | `cargo test --locked -p helion-notes` |
| Core o funciones compartidas | `cargo test --locked -p helion-core` y las apps afectadas |
| Instalador y actualizaciones | `cargo test --locked -p helion-installer` y las pruebas de Core |
| CLI, plantillas o MCP | `cargo test --locked -p helion-cli` y las comprobaciones completas |
| Traducciones | Prueba el paquete y vuelve a abrir la app en el idioma modificado y en inglés. Revisa etiquetas largas y diálogos. |
| Solo documentación | Comprueba enlaces, ejemplos y `git diff --check`. Indica qué comandos verificaste. |

Antes de pedir revisión de un cambio de código, ejecuta estas comprobaciones en la misma terminal. La compilación completa deja el CLI junto a los ejecutables de las apps que invoca.

```sh
cargo test --workspace --locked
cargo build --workspace --locked
HELION_BIN="$(realpath "${CARGO_TARGET_DIR:-target}/debug/helion")" bash tools/test-cli.sh
git diff --check
```

La [prueba sin interfaz](tools/test-cli.sh) usa archivos temporales y cubre conversiones, hojas de cálculo, plantillas, impresión simulada y MCP. También provoca errores deliberadamente. Comprueba el código de salida del script.

### Comprobaciones adicionales

* **Errores**. Añade una prueba que reproduzca el fallo antes de la corrección. Para ver los nombres disponibles usa `cargo test --locked -p helion-docs -- --list` con el paquete correspondiente.
* **Formatos de archivo**. Abre un ejemplo, edítalo, guarda una copia y vuelve a abrirla. Comprueba valores, edición y diseño. Para ODF usa el comando correspondiente de abajo. Los flujos de [Docs](.github/workflows/odf-docs.yml), [Sheets](.github/workflows/odf-sheets.yml) y [Slides](.github/workflows/odf-slides.yml) explican cómo generar ejemplos y ejecutar pruebas externas con LibreOffice. Indica qué versión usaste.
* **Interfaz**. Incluye capturas del antes y el después, escritorio, escala y tema. Prueba teclado, modo claro y oscuro y una ventana estrecha.
* **Pruebas omitidas**. Lee los requisitos antes de ejecutar una prueba por nombre. Algunas necesitan una sesión GTK independiente, D-Bus, red o un directorio de usuario aislado. Evita usar perfiles e impresoras reales.

```sh
cargo test --locked -p helion-docs -- odt:: --test-threads=1
cargo test --locked -p helion-sheets -- ods:: pivot::odf:: save_format:: --test-threads=1
cargo test --locked -p helion-slides -- office::od:: office::motion:: office::master:: office::exchange::editable_odp files::format_exchange save_format:: --test-threads=1
```

## Enviar los cambios

Dedica cada commit a un cambio concreto. Escribe un título breve en inglés y, tras una línea en blanco, su equivalente en español. Usa el mismo tipo y ámbito en minúsculas. Los tipos habituales son `fix`, `feat`, `test`, `docs`, `perf`, `build` y `refactor`.

```text
fix(sheets): preserve empty rows when clearing a filter

fix(sheets): conservar las filas vacías al quitar un filtro
```

Revisa los cambios con `git diff --cached`. Excluye binarios y cambios de formato ajenos a la tarea. Ejecuta `git push -u origin HEAD` y abre el PR hacia `exo273/helion-suite:main`. Explica el efecto para el usuario, enlaza la incidencia si existe e indica los comandos, resultados, pruebas omitidas y limitaciones. Puedes abrir un borrador mientras trabajas.

El proyecto utiliza [AGPL-3.0-only](LICENSE). Conserva los avisos de terceros y documenta las dependencias nuevas en [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) cuando corresponda.
