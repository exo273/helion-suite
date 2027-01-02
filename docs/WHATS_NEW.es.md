# Novedades de Helion Suite

[English](WHATS_NEW.md) · [Historial](../CHANGELOG.md) · [Pruebas](VALIDATION.md)

## RC73 · Selección de texto y edición de fórmulas

Gracias a Elias Khanzada ([@enzuru](https://github.com/enzuru)) por tres contribuciones. En Docs, la selección sigue el texto centrado y alineado a la derecha ([#9](https://github.com/exo273/helion-suite/pull/9)). En Sheets, un clic durante la edición de fórmulas evita referencias involuntarias ([#8](https://github.com/exo273/helion-suite/pull/8)) y los errores se muestran en el idioma elegido ([#7](https://github.com/exo273/helion-suite/pull/7)).

## Cambios de escritorio desde la RC60

Docs, Sheets y Slides muestran pestañas compactas desde el primer documento. Puedes cambiar de archivo sin perder el estado de cada editor. La barra compacta incorpora iconos pequeños con el color de cada aplicación.

En Sheets, los gráficos se colocan donde sueltas el puntero, incluso al cruzar columnas inmovilizadas o desplazadas. Si sueltas el gráfico en el mismo sitio, conservas el historial de rehacer.

## RC73 · Barras de datos en columnas anchas

La exportación ODS estricta alarga las barras con degradado en columnas anchas y conserva los vínculos a las celdas. La auditoría ahora mide las dimensiones de las ecuaciones al abrir en Impress. [Resultados](RC73.es.md)

## RC72 · Barras de datos en Sheets

La exportación ODS estricta suaviza la primera franja del degradado y conserva el color de la regla. [Resultados](RC72.es.md)

## RC71 · Barras de datos vinculadas

Sheets mejora la alineación de los degradados entre filas. La auditoría comprueba las ecuaciones después de guardar en Impress y los valores del gráfico tras recalcular en Calc. [Resultados](RC71.es.md)

## RC70 · Ecuaciones editables y barras de datos

Slides ajusta las ecuaciones con márgenes en Impress y Sheets mejora los degradados en columnas anchas. Siguen pendientes tres páginas en la comparación estricta. [Resultados](RC70.es.md)

## RC69 · Texto y barras de datos en OpenDocument

Docs iguala las 59 páginas de referencia en modo estricto. Sheets mejora la alineación y el color de las barras. Quedan tres páginas con diferencias en la suite. [Resultados](RC69.es.md)

## RC68 · Bordes de texto en Writer

Al guardar en ODT estricto, el marco detrás del texto con sombra y bordes abiertos queda transparente. En la muestra solo difiere un píxel. [Comparación y pruebas de edición](RC68.es.md)

## RC67 · Barras de datos en OpenDocument

Sheets ajusta la alineación y separación de las barras en ODS estricto. Las pruebas de edición abarcan Calc e Impress en dos versiones de LibreOffice. [Auditoría](RC67.es.md)

## RC66 · Edición de OpenDocument

El guardado estricto mejora la superposición de bordes y el tono de las barras de datos. Comprobamos la edición de fórmulas en dos versiones de Impress. [Auditoría](RC66.es.md)

## RC65 · Espaciado de ecuaciones y barras de datos

Slides recupera los márgenes laterales de fórmulas compatibles sin acumular espacios al guardar en estricto. Sheets ajusta el ancho y el color de las barras vinculadas. [Auditoría](RC65.es.md)

## RC64 · Ecuaciones editables en Impress

Al guardar en ODP estricto, Impress recibe primero la ecuación. Las dos fórmulas probadas se conservaron al guardar en Impress, con pequeñas diferencias de espaciado. También mejoraron los bordes en relieve de Docs y las barras de datos de Sheets. [Auditoría](RC64.es.md)

## RC63 · Más fidelidad en OpenDocument estricto

Los dos guardados estrictos reprodujeron 197 de 199 páginas, incluidas todas las de Slides. Para editar ecuaciones en Impress conviene mantener el perfil predeterminado. Consulta el [informe](RC63.es.md).

## RC62 · Elige cómo guardar archivos OpenDocument

El perfil predeterminado conserva los bordes de Writer y las barras de datos de Calc. Si necesitas XML estricto, activa **Guardar en ODF 1.3 estricto** en **Configuración → Estilos**. Pueden cambiar los bordes, las barras y las ecuaciones. Consulta la [comparación de perfiles](RC62.es.md).

## RC61 · OpenDocument en Sheets

Coincidieron las 65 páginas de hojas de cálculo del corpus. Sheets mejora los tonos intermedios y conserva las barras nativas de Calc en hojas importadas. La copia híbrida usa la intensidad del fondo para evitar extensiones.

[Auditoría completa](RC61.es.md) · [Resultados por archivo](rc61-audit.csv)

## RC60 · Sheets y mejoras de idioma

Gracias a [Elias Khanzada (@enzuru)](https://github.com/enzuru) por tres contribuciones a Helion Sheets.

* [#4](https://github.com/exo273/helion-suite/pull/4) Las hojas nuevas usan el idioma de la interfaz. Las existentes conservan su nombre.
* [#5](https://github.com/exo273/helion-suite/pull/5) Selecciona los encabezados de filas o columnas y arrástralos para cambiar su orden. Puedes deshacer el movimiento en un solo paso.
* [#6](https://github.com/exo273/helion-suite/pull/6) Usa Ctrl+S para guardar archivos XLSX y ODS sobre el original. Para conservarlo, elige Guardar como.

Durante la revisión corregimos las colisiones de nombres Unicode y el origen de los errores de fórmulas. También impedimos movimientos que dividirían el origen de una lista desplegable y conservamos los atributos de protección de hojas XLSX. Sheets comprueba los cambios externos desde el inicio de la importación. Si la versión del archivo no está disponible, guarda una copia. Mantén respaldos de los libros importantes, especialmente al convertir formatos.

Más diálogos y mensajes respetan el idioma elegido en Docs, Sheets, Slides, Notes y Core. El instalador 0.3.1 incorpora controles traducidos. El CLI se mantiene en 1.0 RC2.

## RC59 · Actualizaciones por aplicación

En Configuración → General, busca versiones sin instalarlas y elige qué aplicaciones se actualizan a diario. Al pasar del instalador 0.1 al 0.2, ejecuta el nuevo instalador una vez y selecciona tus aplicaciones. El canal firmado se sirve desde gethelion.app. Flatpak sigue gestionando sus propias actualizaciones.

La **RC58** incluye las cuatro aplicaciones con comandos sin interfaz. El lanzador independiente de la CLI 1.0 RC1 y su servidor MCP se compilan desde el [código fuente](CLI.md).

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
