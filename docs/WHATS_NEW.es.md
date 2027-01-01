# Novedades de Helion Suite

[English](WHATS_NEW.md) · [Historial](../CHANGELOG.md) · [Pruebas](VALIDATION.md)

Estos cambios están disponibles en **main**. Los [paquetes RC53](https://github.com/exo273/helion-suite/releases/tag/v1.0.0-rc.53) son anteriores a esta vista previa. La versión 1.0 RC1 corresponde al lanzador de la CLI. La RC58 identifica el trabajo de OpenDocument en Docs, Sheets y Slides.

## Una cinta para el escritorio

En **Configuración → Estilos** puedes elegir la cinta o mantener la barra compacta. La cinta combina nombres de acciones, iconos GTK y dibujos propios para gráficos, formas y tablas. Cada aplicación conserva su color. En ventanas estrechas, las flechas o el menú de opciones permiten acceder a los comandos restantes.

### [Helion Slides](https://github.com/exo273/helion-slides)

Pausa y reanuda el medio seleccionado desde Presentación con Ctrl+Espacio. Insertar permite agregar audio y vídeo. Las plantillas PPTX, ODP y MSLIDE pueden repetir diapositivas completas.

![Controles de presentación y resultados trimestrales](ribbon/slides.es.png)

### [Helion Sheets](https://github.com/exo273/helion-sheets)

Usa Insertar para añadir tablas dinámicas y gráficos. Desde la CLI puedes validar fórmulas, recalcular un libro y leer columnas de CSV o XLSX para combinar correspondencia.

![Pedidos con formato condicional y tres gráficos](ribbon/sheets.es.png)

### [Helion Docs](https://github.com/exo273/helion-docs)

Inserta tablas y gráficos desde la cinta. Usa plantillas DOCX y ODT para repetir párrafos con formato, elegir texto según una condición y combinar registros de una hoja de cálculo.

![Herramientas de inserción y tabla de ventas por región](ribbon/docs.es.png)

### [Helion Notes](https://github.com/exo273/helion-notes)

El editor mantiene Insertar, Formato, Estilo e Información en el panel lateral. Elige la cinta para ver los iconos con sus nombres. La CLI permite consultar bibliotecas y exportar notas.

![Formato y colores junto a la nota de bienvenida](ribbon/notes.es.png)

## Una hoja de cálculo, dos resultados

Compila el [lanzador y las aplicaciones](CLI.md) y ejecuta estos comandos desde la carpeta de la suite. Los [dos contactos de ejemplo](recipients.csv) generan un documento y una presentación de tres diapositivas. Puedes editar la [plantilla de texto](members.docx) o la [plantilla de presentación](members.pptx).

```sh
helion sheets records docs/recipients.csv
helion docs merge docs/members.docx docs/recipients.csv --combined list.docx
helion slides merge docs/members.pptx docs/recipients.csv --combined list.pptx
helion convert list.docx list.pdf
```

Usa `--dry-run` en la combinación para verificar primero los destinos. La combinación rechaza archivos existentes. Para crear archivos separados, usa una plantilla por registro con `--outdir`.

El [servidor MCP unificado](CLI.md#unified-mcp-server) ofrece cinco herramientas por entrada y salida estándar. Opera con tus permisos de archivos. Conecta solo clientes de confianza. La impresión física requiere activación explícita.

## OpenDocument

En la [comparación RC58](RC58.es.md) coincidieron **183 de 199 páginas** de forma directa y **190** al controlar la hora, las rutas y la revisión. Persisten diferencias en nueve páginas. Consulta las [pruebas](VALIDATION.md) para conocer los límites y las comprobaciones de esquemas.
