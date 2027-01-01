<div align="center">
  <img src="helion-sheets.svg" width="88" alt="">
  <h1>Helion Sheets</h1>
  <p><strong>Hoja de cálculo nativa para Linux</strong><br>1.0 RC58 · Linux · Rust · GTK 4 · libadwaita</p>
  <p><strong>Español</strong> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>
  <p><a href="#start">Instalación</a> · <a href="#excel">Compatibilidad con Excel</a> · <a href="#bench">Rendimiento</a> · <a href="MANUAL.md">Manual (ES)</a></p>
</div>

**[Descargar · 1.0.0-rc.58](https://github.com/exo273/helion-sheets/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Novedades](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.es.md) · [Issues](https://github.com/exo273/helion-sheets/issues) · XLSX · ODS · CSV

**RC58**

Usa Insertar para añadir tablas dinámicas y gráficos. Desde la CLI puedes validar fórmulas, recalcular un libro y leer columnas de CSV o XLSX para combinar correspondencia.

![Helion Sheets · Pedidos con formato condicional y tres gráficos](docs/ribbon/sheets.es.png)

Versión candidata. Trabaja con copias de tus archivos.

Trabaja con libros de Excel en Linux, revisa cómo se calcula cada importe y convierte los datos en gráficos e informes. Helion Sheets usa [IronCalc](https://github.com/ironcalc/IronCalc) para las fórmulas y comparte la cinta compacta de Helion Docs y Slides.

![Helion Sheets — Funciones](editor.png)

## Inicio y preferencias

Crea un libro vacío o abre un presupuesto, un registro de pedidos o un panel de ventas con datos de ejemplo. En Inicio, **Ctrl+N** crea un archivo en blanco y **Ctrl+O** abre el selector de archivos. También puedes volver a los documentos recientes. Al abrir un archivo desde el escritorio entras directamente al editor.

Pulsa el logotipo de Helion para volver a **Inicio → Configuración** sin cerrar el trabajo actual. Docs, Slides y Sheets comparten la opción de mostrar Inicio, el destino predeterminado de Nextcloud y los ajustes de impresora, escala de grises y doble cara. En **Nextcloud**, guarda la carpeta predeterminada o URL WebDAV y vincula cada archivo con **Sincronizar ahora**. En **MCP**, elige qué ventanas pueden compartir texto y recibir propuestas. La barra lateral queda dedicada al chat y a la revisión de propuestas.

## Funciones

- **Edición.** Edita en la celda con F2, rellena rangos y busca funciones en español e inglés. Aplica formatos, combina celdas y revisa errores, enlaces y separadores por libro. Pulsa Alt+↓ para filtrar o elegir un valor de una lista.
- **Análisis.** Agrupa fechas y horas, crea campos calculados y conecta varias tablas dinámicas con segmentaciones y escalas de tiempo flotantes. Los gráficos vinculados y los orígenes ampliables acompañan al informe.
- **Archivos.** Abre XLSX, XLSM, CSV y TSV en segundo plano. Guarda una copia XLSX, exporta valores a CSV o ajusta el área de impresión para PDF. Alt+F8 permite inspeccionar VBA y VBScript sin ejecutarlos. Las copias XLSX pierden las macros.
- **Helion Core.** Sincroniza el libro guardado con Nextcloud y conecta tus agentes por chat o MCP. Revisa los datos antes de autorizar el acceso. Las filas filtradas también pueden compartirse.

**Libros de ejemplo** · [Ventas.xlsx](Ventas.xlsx) · [Pedidos.xlsx](Pedidos.xlsx) · [Resumen.xlsx](Resumen.xlsx) · [Presupuesto.xlsx](Presupuesto.xlsx)

En **Ventas.xlsx**, cambia D3 de 6 a 10. F3 pasa de 450 a 750 y ambos gráficos se actualizan. Pulsa Ctrl+Z para deshacer.

**Explorar la guía en español** · [Atajos de teclado](MANUAL.md#teclado) · [Recuperación automática](MANUAL.md#apertura-y-recuperación) · [Impresión y PDF](MANUAL.md#impresión-y-pdf) · [Agentes y Nextcloud](MANUAL.md#helion-core)

<details>
<summary>Ver tablas dinámicas, gráficos, impresión y macros</summary>

![**Análisis](dinamica.png)
![Libros de ejemplo — Ventas](grafico.png)
![PDF](impresion.png)
![VBA](macros.png)

</details>

<a name="excel"></a>

## Compatibilidad con Excel

| Prueba | Resultado |
| --- | ---: |
| Funciones con casos locales | 509 / 524 (97,14 %) |
| Fórmulas coincidentes · región automática, 15 libros | 25 319 / 25 319 |
| Coma decimal forzada · 14 libros públicos | 8 659 / 8 670 |
| 33 pronósticos ETS · diferencia porcentual absoluta media / máxima | 0,6925 % / 3,3458 % |

Las fórmulas se compararon con valores guardados al abrir y tras guardar y reabrir. El 97,14 % mide la cobertura del catálogo. La compatibilidad de formatos y resultados se comprueba por separado. Quince funciones requieren proveedores adicionales. Los pronósticos ETS son aproximados. En Excel para la Web, el ejemplo de fechas mixtas conservó los siete subtotales y el total de 4.520 tras reabrir.

[Excel · ETS · VBA (ES)](COMPATIBILITY.md) · [524 (EN / ES)](COMPATIBILITY.md#índice-de-funciones-del-motor)

<a name="bench"></a>

## Rendimiento

100.004 celdas con 25.000 multiplicaciones. Diez ejecuciones locales tras una de calentamiento, sin interfaz ni acceso a disco en los tramos medidos. No se cronometró Excel. Pulsa F9 para medir tu propio libro.

| Operación | Mediana (ms) | Min – Max (ms) |
| --- | ---: | ---: |
| Importar CSV y calcular | **346,71** | 339,30 – 359,61 |
| Recalcular sin cambios | **10,90** | 10,85 – 11,34 |
| Capturar en memoria | **12,94** | 12,29 – 14,67 |
| Reabrir XLSX en memoria | **884,25** | 867,35 – 901,81 |

[RC23.2 · CSV · 10 mediciones](benchmarks/rc23.2.csv) · [files::tests::large_import](src/files.rs) · [Rust 1.101.0 · x86_64 · Xeon E5-2650 v2](BENCHMARKS.md)

<a name="start"></a>

## Instalación

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Pango · Cairo · libsoup 3 · [Helion Core](vendor/helion-core/)

```sh
git clone https://github.com/exo273/helion-sheets.git
cd helion-sheets
export CARGO_NET_GIT_FETCH_WITH_CLI=true
cargo test --locked
cargo build --release --locked
./target/release/helion-sheets --install
```

**Vista → Idioma** ofrece 14 idiomas. Cierra todas las ventanas y vuelve a abrir Sheets. El idioma inicial es inglés. Algunos diálogos y nombres de fórmulas siguen en español.

[Helion Core](vendor/helion-core/) · [Docs](https://github.com/exo273/helion-docs) · [Slides](https://github.com/exo273/helion-slides) · [Notes](https://github.com/exo273/helion-notes)

[Manual (ES)](MANUAL.md) · [Roadmap](ROADMAP.md) · [Git](CONTRIBUTING.md) · [SVG](helion-sheets.svg) · [Sticker](helion-sheets-sticker.svg)

## Verificar la firma

Descarga el paquete y su archivo .sigstore.json en la misma carpeta. Antes de abrirlo, usa Cosign 3 con el nombre exacto del paquete. Continúa solo si aparece `Verified OK`.

```sh
file='Helion-Sheets-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-sheets/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licencia

Helion Suite se distribuye bajo la **AGPL-3.0** para mantener el proyecto libre y transparente, también en la nube. Al distribuir una versión modificada debes mantener la licencia y facilitar el código fuente correspondiente. Si la modificas para ofrecerla en red, debes ofrecer ese código gratuitamente a quienes interactúen con ella a distancia. Tus documentos (XLSX, DOCX, PDF, etc.) siguen siendo tuyos. El uso de las aplicaciones no los somete a la AGPL.

*Los componentes de terceros conservan sus licencias originales. En Helion Sheets, IronCalc usa MIT o Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
