<p align="center"><strong>Español</strong> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

![Helion Suite · Tu oficina en Linux. Sheets y Slides con un informe trimestral](assets/es/cover.png)

# Helion Suite

**[Descargar · 1.0.0-rc.53](https://github.com/exo273/helion-suite/releases/tag/v1.0.0-rc.53)** · [Changelog](CHANGELOG.md) · [Novedades](docs/WHATS_NEW.es.md) · [OpenDocument · RC16 → RC58](docs/OPENDOCUMENT.md) · [CLI](docs/CLI.md) · [Issues](https://github.com/exo273/helion-suite/issues) · Linux x86_64 · ARM64 (QEMU) · OpenDocument (ODT, ODS, ODP)

**En main** · Prueba la cinta GTK y Helion CLI 1.0 RC1 desde el código fuente. Las descargas RC53 son anteriores a estos cambios. · [Resultados de pruebas](docs/VALIDATION.md)

Escribe un informe, revisa las cifras y presenta los resultados desde tu escritorio Linux. Helion reúne cuatro aplicaciones nativas hechas con **Rust, GTK 4 y libadwaita**. Puedes instalar cada una por separado, trabajar sin conexión y guardar tus archivos sin crear una cuenta.

**1.0 en pruebas · Linux x86_64 · AppImage y Flatpak**

[ARM64 experimental · Qué probamos con QEMU y qué falta validar](packaging/README.md#alcance-de-la-prueba-arm64)

[Anuncio](docs/ANNOUNCEMENT.md) · [Aplicaciones](#aplicaciones) · [Cómo probar Helion](#pruebas) · [Rendimiento](#rendimiento) · [Repositorios](#repositorios)

## Aplicaciones

Elige una aplicación para ver su código o descarga un ejemplo desde la última columna. En GitHub, usa **Download raw file** para obtener el archivo original.

| Aplicación | Qué puedes hacer | Versión | Ejemplo |
| --- | --- | --- | --- |
| <img src="assets/icons/docs.svg" width="22" alt=""> [Helion Docs](https://github.com/exo273/helion-docs) | Maquetar documentos y exportar PDF | 1.0.0-rc.53 | [DOCX](examples/es/report.docx) |
| <img src="assets/icons/sheets.svg" width="22" alt=""> [Helion Sheets](https://github.com/exo273/helion-sheets) | Analizar datos y estimar tendencias | 1.0.0-rc.53 | [XLSX](examples/es/sales.xlsx) |
| <img src="assets/icons/slides.svg" width="22" alt=""> [Helion Slides](https://github.com/exo273/helion-slides) | Diseñar diapositivas y ensayar | 1.0.0-rc.53 | [MSLIDE](examples/es/deck.mslide) |
| <img src="assets/icons/notes.svg" width="22" alt=""> [Helion Notes](https://github.com/exo273/helion-notes) | Organizar apuntes y estudiar | 1.0.0-rc.53 | [MD](examples/es/notes.md) |

### Docs · Del borrador al PDF

Abre un DOCX, ajusta los estilos y comprueba dónde termina cada página antes de imprimir. Cambia entre A4, Carta y Legal, inserta tablas y gráficos, y guarda una copia en PDF.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/es/dark/docs.webp">
  <img src="assets/es/light/docs.webp" width="100%" alt="Documento paginado en Helion Docs">
</picture>

### Sheets · De los pedidos al pronóstico

Abre el ejemplo XLSX y filtra los pedidos. Las barras dentro de las celdas permiten comparar importes de un vistazo. Para investigar una tendencia, agrupa datos en una tabla dinámica y usa **FORECAST.ETS** sobre una serie temporal.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/es/dark/sheets.webp">
  <img src="assets/es/light/sheets.webp" width="100%" alt="Libro de ventas con barras de datos en Helion Sheets">
</picture>

### Slides · Presenta los resultados

Edita las cifras de un gráfico y revisa la vista previa al instante. Ajusta transparencia, profundidad e iluminación en el [editor de materiales](assets/es/light/materials.webp) ([modo oscuro](assets/es/dark/materials.webp)). Ensaya con las notas del orador y conserva el original en MSLIDE para volver a editar los acabados.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/es/dark/slides.webp">
  <img src="assets/es/light/slides.webp" width="100%" alt="Diapositiva con gráficos de barras y anillo en Helion Slides">
</picture>

### Notes · Un espacio para cada proyecto

Organiza cuadernos por espacios, enlaza subpáginas y convierte apuntes en tarjetas de estudio. Exporta a PDF con índice y subpáginas. El ejemplo Markdown contiene solo el texto.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/es/dark/notes.webp">
  <img src="assets/es/light/notes.webp" width="100%" alt="Cuaderno de trabajo en Helion Notes">
</picture>

## Un escritorio compartido

- **Inicio y plantillas.** Docs, Sheets y Slides comparten preferencias de impresión y ofrecen 16 plantillas, desde actas de reunión hasta planes de ahorro y presentaciones.
- **Nextcloud opcional.** Trabaja en una carpeta sincronizada o configura WebDAV. En Notes puedes sincronizar espacios completos.
- **Chat y MCP.** Conecta un agente compatible desde la configuración. Si usas un proveedor remoto, puede recibir el contenido que compartas. [Ver el panel de chat](assets/es/light/core.webp) · [Modo oscuro](assets/es/dark/core.webp) · [Configuración de Core](https://github.com/exo273/helion-docs/tree/main/vendor/helion-core).

## Pruebas

Versión candidata. Trabaja con copias de tus archivos.

**Si ya recibiste un paquete**, comprueba su SHA-256 con las sumas de esa misma entrega. Para AppImage, activa el permiso de ejecución en las propiedades del archivo. Para Flatpak, abre el archivo con el gestor de software o usa este ejemplo para Docs.

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.53-x86_64.flatpak
```

Flatpak puede requerir la plataforma GNOME 51 y limitar el acceso a agentes locales o carpetas compartidas.

**Compatibilidad con Microsoft Office.** Trabaja sobre copias de tus DOCX, XLSX y PPTX. Comprueba la paginación, las macros, los enlaces externos y los efectos al intercambiar archivos. Docs no admite DOC binario ni documentos cifrados.

## Rendimiento

Mediana de cinco arranques por aplicación en Linux x86_64 con un Xeon E5-2650 v2. Medimos hasta que apareció la ventana en Xvfb con Cairo, con perfil nuevo y caché del sistema activa. La memoria corresponde al proceso principal un segundo después.

| Aplicación | Inicio | Memoria RSS | Apertura del ejemplo |
| --- | ---: | ---: | ---: |
| Docs | 318 ms | 174 MiB | DOCX · 390 ms |
| Sheets | 287 ms | 169 MiB | XLSX · 308 ms |
| Slides | 327 ms | 192 MiB | MSLIDE · 474 ms |
| Notes | 556 ms | 215 MiB | — |

Se midieron binarios nativos sin empaquetar. [35 mediciones de arranque y apertura](docs/startup.csv) · [Prueba independiente de cálculo en Sheets RC 23.2](docs/helion-sheets-rc23.2.csv).

## Repositorios

[Helion Docs](https://github.com/exo273/helion-docs) · [Helion Sheets](https://github.com/exo273/helion-sheets) · [Helion Slides](https://github.com/exo273/helion-slides) · [Helion Notes](https://github.com/exo273/helion-notes)

- [Helion Core](https://github.com/exo273/helion-docs/tree/main/vendor/helion-core) — Configuración, sincronización y agentes.
- [gethelion.app](https://gethelion.app)

¿Encontraste un problema? Abre una incidencia en el repositorio de la aplicación o en este proyecto. Incluye la versión, tu distribución y los pasos para reproducirlo. Usa datos ficticios al compartir ejemplos.

## Verificar la firma

Descarga el paquete y su archivo .sigstore.json en la misma carpeta. Antes de abrirlo, usa Cosign 3 con el nombre exacto del paquete. Continúa solo si aparece `Verified OK`.

```sh
file='Helion-Docs-1.0.0-rc.53-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-suite/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licencia

Helion Suite se distribuye bajo la **AGPL-3.0** para mantener el proyecto libre y transparente, también en la nube. Al distribuir una versión modificada debes mantener la licencia y facilitar el código fuente correspondiente. Si la modificas para ofrecerla en red, debes ofrecer ese código gratuitamente a quienes interactúen con ella a distancia. Tus documentos (XLSX, DOCX, PDF, etc.) siguen siendo tuyos. El uso de las aplicaciones no los somete a la AGPL.

*Los componentes de terceros conservan sus licencias originales. En Helion Sheets, IronCalc usa MIT o Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
