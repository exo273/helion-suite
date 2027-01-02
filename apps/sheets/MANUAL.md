[← Helion Sheets](README.md) · Manual en español

<div align="center">
  <img src="helion-sheets.svg" width="88" alt="">
  <h1>Helion Sheets</h1>
</div>

Hoja de cálculo de escritorio para Linux, escrita en Rust con GTK4 y libadwaita. Comparte la cinta compacta de [Docs](../docs) y [Slides](../slides). [Helion Core](../../core) aporta el panel de agentes, MCP y Nextcloud.

![Panel de ventas con importes y unidades por pedido](editor.png)

## Abrir y guardar libros

En **Guardar como** elige **XLSX** u **ODS**. Usa ODS para intercambiar hojas, datos, fórmulas compatibles y estilos básicos con Calc. Revisa los resultados después de convertir el libro. Conserva una copia XLSX si usas gráficos, filtros o tablas dinámicas. **Guardar** (Ctrl+S) escribe en el mismo archivo XLSX u ODS que abriste. Si el libro tiene elementos que pueden perderse, Sheets te avisa antes del primer guardado. Los archivos XLSM, CSV, TSV y OTS se guardan siempre como copia.

## Helion Sheets 1.0 RC23.3

Pulsa **F1** para consultar los [atajos de teclado](#teclado). La RC23.3 añade la edición de referencias con F4, Ctrl+Intro para rellenar selecciones y accesos al formato, la cinta y las estadísticas.

### Compatibilidad de RC23.2

La ampliación de orígenes con fechas mixtas usa referencias explícitas al cuerpo de la tabla. En la [prueba manual de Excel para la Web](COMPATIBILITY.md), Ampliación, Completa y Control se abrieron sin errores ni avisos de reparación. Al guardar y volver a abrir Ampliación, la tabla dinámica conservó el total de 4.520 y los siete subtotales.

Las tablas dinámicas exportadas conservan la caché al abrir. En Excel, usa **Datos → Actualizar todo** después de modificar el origen. Los ejemplos [Conexiones y Rango](COMPATIBILITY.md) funcionaron en la prueba manual de RC23.1 en Excel para la Web.

El catálogo reconoce los 524 nombres del índice revisado. Hay casos de cálculo local para 509 y 15 necesitan servicios o complementos aún no conectados.

- **Escala de tiempo.** Selecciona una tabla dinámica y abre **Datos → Escala de tiempo**. Elige la columna de fecha y el nivel de detalle, desde años hasta horas. Arrastra sobre las barras o mueve **Desde** y **Hasta**. Revisa el resumen y pulsa **Aplicar**. Pulsa **Fijar en la hoja** para dejar la escala visible. Mueve el panel desde el título y arrastra sobre las barras para actualizar los informes al soltar. El botón de borrado muestra todas las fechas. Cerrar el panel conserva el filtro. Para restablecer todas las fechas desde el diálogo usa **Quitar filtro temporal** y aplica el cambio. Si la columna contiene fechas reales de Excel y el origen es directo, el XLSX incorpora un control nativo para años, trimestres, meses o días. Para conectar varios informes del mismo origen, selecciona el campo de fecha en **Datos → Segmentación → Conexiones de informe** y marca los informes antes de aplicar la escala. Si las cachés son compatibles, los controles comparten el intervalo en XLSX. Las horas y los orígenes proyectados mantienen el filtro de Sheets.
- **Origen ampliable.** Al escribir o pegar registros inmediatamente debajo del origen, Sheets amplía el rango y actualiza los informes y gráficos vinculados. Una fila vacía separa el bloque del siguiente. En **Datos → Tabla dinámica** puedes desmarcar **Incluir filas nuevas** para mantener un rango fijo. En XLSX, los orígenes directos compatibles se guardan como tablas con nombre. En Excel agrega las filas al final de la tabla y pulsa **Datos → Actualizar todo**. Con fechas mixtas, las fórmulas de la hoja auxiliar se amplían con la tabla en Excel con matrices dinámicas. Recalcula antes de actualizar los informes. Consulta los [límites de ampliación](COMPATIBILITY.md).
- **Segmentaciones compartidas.** Crea varias tablas dinámicas en hojas distintas con el mismo rango de origen. En **Datos → Segmentación**, elige el campo, abre **Conexiones de informe**, marca las tablas que deben responder a la selección y pulsa **Aplicar** o **Fijar en la hoja**. El filtro y Deshacer afectan a todo el grupo. Puedes mover el panel desde su título.
- **Fechas.** Puedes agrupar por año, trimestre, mes, día u hora. Si la columna mezcla fechas y texto, elige el intervalo explícitamente. Los valores sin fecha conservan su nombre y los vacíos aparecen como **(En blanco)**. Para conservar estas categorías en XLSX, Sheets genera una hoja oculta con fórmulas vinculadas al rango original. Consulta los [límites al actualizar en Excel](COMPATIBILITY.md).
- **Gráficos dinámicos.** Al guardar una tabla compatible en XLSX, el gráfico incluye el vínculo PivotChart nativo. Doce libros de ejemplo pasaron la validación del SDK Open XML de Microsoft. La actualización en Excel de escritorio sigue pendiente de verificación.
- **Análisis interactivo.** Crea campos calculados, combina segmentaciones y vincula gráficos a una medida de la tabla dinámica.
- **Tablas de Excel.** Sheets importa resúmenes con hasta cuatro niveles de filas y hasta tres medidas desde un rango local o una tabla con nombre. El informe de compatibilidad enumera los que se pueden actualizar. Al guardar, Sheets reconstruye la tabla dinámica y su caché en formato XLSX nativo.
- **Validación ETS.** Se compararon 96 celdas de cinco libros guardados por Excel. Los 33 pronósticos directos tuvieron una diferencia porcentual absoluta media del 0,69 % y máxima del 3,35 %. Consulta el [desglose y las limitaciones](COMPATIBILITY.md) antes de usar las estimaciones.
- **Tablas dinámicas.** Cambia entre valores y porcentajes del total general, de cada fila o de cada columna. Ordena las filas por etiqueta o por el valor agregado. La vista previa se actualiza al cambiar las opciones.
- **Pronósticos.** El ajuste ETS compara distintas tendencias iniciales. Las celdas vacías y las fechas omitidas comparten el límite del 30 % de datos faltantes.
- **Importación regional.** Para libros externos sin perfil, Sheets contrasta los cálculos con resultados almacenados y avisa si detecta que conviene usar punto decimal. Puedes cambiarlo en **Fórmulas → Separadores**. El idioma del editor se conserva.
- **Fórmulas → Revisar cálculos** permite buscar errores y saltar a la celda. También señala pronósticos estimados y funciones sin proveedor, incluso dentro de SI.ERROR.
- **Agrupación y análisis.** AGRUPARPOR y PIVOTARPOR admiten una medida y una clave por eje. IMPORTARDATOSDINAMICOS consulta los resúmenes creados en Sheets. La familia PRONOSTICO.ETS utiliza un modelo aditivo propio.
- **Precisión.** SUMA conserva términos pequeños durante cancelaciones y VF mejora el cálculo con tasas diminutas. Se comprueban referencias circulares y redondeo de importes.
- **Intercambio.** Se agregaron conversiones locales, consultas XPath, anotaciones fonéticas, entidades con campos y formatos numéricos asociados a fórmulas.

- **Fórmulas → Separadores.** Elige cómo interpretar el texto numérico en cada libro. Con coma decimal, `1,000` equivale a 1. Con punto decimal, equivale a 1000. La fecha de texto `03/04/2025` corresponde al 3 de abril con coma o al 4 de marzo con punto. Para intercambiar datos entre regiones, usa fechas ISO como `2025-04-03` o la función FECHA.
- **Importación.** Revisa los avisos de VALOR, VALOR.NUMERO y FECHANUMERO cuando el cálculo difiera del resultado almacenado. Puedes deshacer el cambio de perfil.
- **Presentación.** FIJO y MONEDA usan los separadores del libro. El motor muestra fracciones mixtas simples y corrige la agrupación de miles, el redondeo científico y las primeras fechas de 1900.
- **Compatibilidad XLSX.** Se corrigieron las comparaciones dentro de concatenaciones, los rangos de SUMAR.SI, los pares sin números de la familia SUMX y los casos escalares de MODE, T y SUMAPRODUCTO.

- **AGREGADO.** Elige entre 19 operaciones y ocho opciones para tratar filas ocultas, errores y totales anidados. Los filtros de valores se aplican también al cálculo de SUBTOTALES.
- **Fórmulas → Funciones.** Busca por nombre en español o inglés. Si pegas una fórmula como `=IF(A1>1.5,SUM(B1:D1),0)`, puedes revisar la traducción antes de insertarla. Comprueba la sintaxis cuando el editor indique que la insertará sin cambios.
- **Enlaces.** Usa Ctrl + clic o el menú contextual de una celda con enlace. Los enlaces externos permiten copiar el destino y los de web o correo también se pueden abrir tras confirmación.
- **Macros.** Alt+F8 muestra la guía de lectura, que ahora reconoce más operaciones de libro, hipervínculos y fórmulas literales.

Consulta el [informe de compatibilidad](COMPATIBILITY.md) para ver las funciones, muestras, pruebas y diferencias conocidas.

## Cambios anteriores

- **Listas vinculadas.** Abre la flecha de la celda o pulsa **Alt+↓**. Escribe para filtrar y pulsa Intro para elegir el primer resultado. En **Datos → Validación** puedes usar un rango como `=A1:A20` o `='Datos de origen'!$B$2:$B$100`. Se admite una fila o columna y se muestran hasta 300 coincidencias a la vez.
- **Buscar hoja.** La lupa junto a **+** permite localizar una hoja visible por nombre sin recorrer las pestañas.

- **Cálculo.** Se ajustaron las búsquedas aproximadas de texto y la lectura de referencias eliminadas. Para obtener resultados fiables con BUSCARV, ordena la primera columna o usa FALSO para buscar coincidencias exactas.
- **Vínculos de Excel.** Si el XLSX incluye datos externos en caché, Sheets puede crear hojas locales llamadas «Vínculo 1», «Vínculo 2» y similares. Las fórmulas compatibles se recalculan con esas copias. Pueden estar incompletas o desactualizadas. Sheets no abre el archivo externo. Al guardar, las copias quedan en el nuevo libro y los rangos de columnas completas se limitan a la última fila guardada. Revísalas antes de compartirlo.
- **Estilos.** Las celdas con relleno usan texto automático con contraste y la cuadrícula muestra los bordes de Excel.

Antes de guardar un libro importante sobre el original, haz una copia de seguridad. Para comprobarlo, abre **Archivo → Compatibilidad** y compara el resultado en la aplicación de origen. Los avisos no cubren todos los elementos de Excel.

- **Importación CSV.** Sheets lee cada registro directamente en un libro nuevo y calcula al final. Reconoce los separadores indicados con `sep=` (coma, punto y coma, tabulador o barra vertical). Al detectar el separador ignora las comas, los puntos y coma y los saltos de línea entre comillas. La importación sigue limitada a 250.000 celdas.
- **Macros.** Alt+F8 resuelve referencias dentro de bloques `With` anidados e identifica índices variables en `Cells`, asignaciones, casos, bucles, formatos y combinaciones de celdas. Los índices variables se muestran como expresiones. Los controles principales del visor están disponibles en 14 idiomas. La explicación del código sigue en español.
- **Accesibilidad.** La cuadrícula comunica su nombre y la descripción de la selección mediante AT-SPI. El selector de módulos, cada panel y sus botones para copiar tienen etiquetas independientes.

### Pruebas de compatibilidad

En Linux se volvieron a guardar Presupuesto, Ventas y Resumen desde LibreOffice Calc. Sheets importó los tres archivos, comprobó los totales de E7 y el número de hojas, y generó nuevas copias que Calc pudo volver a leer. Estas pruebas cubren los datos de los ejemplos. Quedan pendientes la comparación directa en Excel de escritorio y la prueba de lectura de voz con Orca.

Para reproducirlas, define `SHEETS_OFFICE_FIXTURES` con la carpeta de los tres XLSX guardados desde Calc y ejecuta `cargo test --locked office_interop`. Puedes indicar una carpeta vacía en `SHEETS_OFFICE_OUTPUT` para inspeccionar las copias. Las variables `SHEETS_XLS_FIXTURE` y `SHEETS_XLSM_FIXTURE` habilitan la lectura de archivos de prueba con VBA, como los del [repositorio de Calamine](https://github.com/tafia/calamine/tree/master/tests).

## Compatibilidad y macros

Abre un libro **XLSM** y pulsa **Alt+F8** en la cuadrícula o elige **Fórmulas → Macros**. El selector cambia de módulo. A la izquierda aparece el código VBA original y a la derecha una guía de lectura en español. Los números indican la línea de origen. Puedes copiar cada panel por separado.

![Visor de un módulo de ventas con el código y las operaciones explicadas](macros.png)

- **Abrir código…** lee archivos independientes VBS (VBScript), BAS y CLS en UTF-8, UTF-16 con marca de orden de bytes o Windows-1252. También inspecciona el proyecto VBA de XLS, XLSM, XLAM, XLSB y XLTM sin importar sus hojas. Cierra el visor y vuelve a abrirlo para regresar al código del libro.
- **Traducción estática.** El lector usa [Calamine](https://docs.rs/calamine/latest/calamine/vba/struct.VbaProject.html) para extraer módulos. El traductor de Sheets en Rust identifica procedimientos, declaraciones, algunas condiciones y bucles, referencias Range y Cells, asignaciones, fórmulas, formato y limpieza. Mantiene las expresiones sin evaluar y señala las instrucciones desconocidas. No ejecuta código, eventos de apertura ni funciones VBA. No interpreta controles, automatización COM ni macros de Excel 4.0.
- **Límites.** Hasta 8 MiB por proyecto binario, archivo XLS completo o archivo de texto y 8 MiB de código extraído. La vista previa admite hasta 256 KiB y 5000 líneas por módulo.
- **Guardado.** Conserva el XLSM original. La copia XLSX, la recuperación automática y la exportación CSV no incluyen macros. Las fórmulas que dependen del código pueden dar resultados incorrectos. Antes de guardar, revisa **Archivo → Compatibilidad** para detectar posibles pérdidas de vínculos, conexiones, tablas dinámicas de Excel, objetos, imágenes y firmas. La revisión es parcial.
- **Navegación.** Ctrl+← y Ctrl+→ buscan el siguiente bloque de datos de la fila actual sin recorrer las demás filas.

## Idiomas, accesibilidad y teclado

En **Vista → Idioma** elige el idioma de la interfaz, confirma y vuelve a abrir Sheets tras cerrar todas sus ventanas. El español es el idioma inicial. La cinta y los comandos principales también están disponibles en inglés, francés, alemán, italiano, portugués, neerlandés, polaco, sueco, checo, rumano, griego, ucraniano y ruso. Algunos diálogos y avisos aún usan español. Los nombres de las funciones y el formato regional de las fórmulas siguen en español. El ajuste se guarda en el archivo de configuración de Sheets y no modifica los datos del libro.

Pulsa **F1** para ver los atajos. **Mayús+F10** o la tecla Menú abren las opciones de la selección o de la pestaña de hoja enfocada. El clic derecho ofrece operaciones diferentes en una celda, un rango, una cabecera de fila o columna y una pestaña. En un resumen también puedes actualizar la tabla dinámica.

La cuadrícula comunica a las tecnologías de asistencia la hoja, coordenadas, valor y extensión del rango. Indica si puedes abrir una lista o filtro con **Alt+↓**. La barra de fórmulas, los controles de navegación y varios selectores tienen nombres accesibles. La cuadrícula se dibuja en un único control y no expone cada celda como un elemento independiente.

## Tablas dinámicas

Abre [Resumen.xlsx](Resumen.xlsx) y selecciona **Resumen 1**. En **Datos → Tabla dinámica** puedes cambiar los campos y ver los resultados antes de actualizar. Para crear otro resumen, vuelve a la hoja **Pedidos**.

![Importes por zona y producto con comparación visual](dinamica.png)

1. Selecciona A1:G9 con los encabezados y pulsa **Insertar → Tabla dinámica**. Una sola celda dentro de un filtro usa su rango. Sin filtro, Sheets toma el área usada como punto de partida.
2. Elige **Zona** para las filas, **Producto** para las columnas e **Importe** para los valores. Con **Suma**, los ocho pedidos dan un total de 3.260. También puedes elegir recuento de valores no vacíos, recuento numérico, promedio, mínimo, máximo, producto, desviación estándar muestral o varianza muestral. Los totales se calculan sobre los registros de origen. Los porcentajes usan esos mismos totales aunque estén ocultos. Si el denominador es cero, cambia a **Valores** o ajusta el filtro.
3. Prueba el filtro **Estado → Pendiente**. Quedan dos pedidos por un total de 1.350. **Solo filas visibles** respeta los filtros activos del origen. La comparación muestra hasta seis grupos cuando hay totales por fila o una única columna de valores.
4. Pulsa **Crear tabla dinámica** para generar una hoja nueva. Si cambias un valor en el origen, vuelve a la hoja del resumen y pulsa **Datos → Actualizar resumen**. Si hay filas vacías intermedias y quieres ampliar el rango manualmente, usa **Datos → Tabla dinámica → Ampliar hasta la fila…**.

La actualización es manual y sustituye los datos y estilos del resumen. Si al crecer encuentra celdas vecinas con contenido, se detiene. Puedes deshacer la creación y la actualización. Insertar o eliminar filas o columnas dentro de la salida puede desvincularla de su origen.

En **Más campos** puedes añadir tres subgrupos de filas y subtotales. Prueba **Zona → Producto**. La pestaña **Cálculos** permite agregar dos medidas adicionales, tanto agregados como campos calculados.

### Precio medio por zona

1. En **Cálculos**, elige **Importe**, **Σ ÷ Σ** y **Cantidad**. Escribe **Precio medio**. El total divide 3.260 por 41 unidades. Cada grupo y subtotal vuelve a calcular la operación sobre sus propias sumas. Con divisor cero se deja la celda vacía.
2. Guarda el resumen. En **Datos → Gráfico dinámico** elige la medida y el diseño. Si usas columnas, activa los totales generales. El gráfico sigue la posición de la medida entre los valores y omite los subtotales y el total general en Sheets.
3. En **Datos → Segmentación**, selecciona **Zona** y marca **Centro** y **Norte**. Cambia a **Estado** y marca **Enviado** y **Listo**. Verás cinco registros. La vista previa muestra el primer gráfico vinculado. **Aplicar** actualiza la tabla y los gráficos en un paso que puedes deshacer.
4. **Todos** quita la selección del campo actual. **Quitar filtros** dentro de la ventana borra todas las segmentaciones. El filtro de valor de la tabla y los filtros importados se administran por separado.
5. Pulsa **Fijar en la hoja** para mantener el campo visible al desplazarte. Puedes fijar hasta seis campos. La cruz cierra el panel y conserva el filtro. Para ver todos los datos del campo, pulsa el botón de limpieza antes de cerrarlo.

### Resumir por fechas

Elige una columna de fechas en filas o columnas. En **Fechas**, el modo **Automático** conserva el detalle si todo cae en un mismo mes. Para una distancia entre meses extremos de 1 a 11 usa meses, de 12 a 35 usa trimestres y desde 36 usa años. **Sin agrupar** conserva el detalle aunque el rango crezca. Las etiquetas incluyen el año, por ejemplo `2025 T1` y `2025-02`.

Cada resumen admite un campo de columnas opcional y un filtro por valor. El origen admite hasta 256 columnas y 250.000 celdas. El resultado admite hasta 50.000 celdas y 254 grupos de columnas. Las vistas previas grandes se limitan a 30 filas y 16 columnas.

**Compatibilidad XLSX.** Cada hoja de destino admite una tabla dinámica. Usa un rango local con encabezados únicos y completos. Sheets escribe las celdas visibles, una tabla dinámica nativa con sus registros y una extensión con los ajustes del editor. La caché incluye el origen completo, incluso las filas filtradas. Si faltan encabezados o están repetidos, se conservan las celdas y los ajustes de Sheets sin crear la tabla nativa. Consulta las [pruebas y límites](COMPATIBILITY.md).

## Impresión y PDF

Abre **Archivo → Panel de ventas**, pulsa **Ctrl+P** en la cuadrícula y cambia la orientación a **Horizontal**. Revisa la vista previa y elige **Exportar PDF** o **Imprimir** para abrir el diálogo del sistema.

![Vista previa de impresión en A4 horizontal](impresion.png)

- **Alcance.** Elige la hoja activa o la selección. Para conservar un rango rectangular en XLSX, selecciona las celdas y pulsa **Archivo → Área de impresión**. Se usará al abrir la vista previa. **Quitar área** elimina esa preferencia. Ambas acciones admiten deshacer.
- **Papel.** A4, Carta, Legal, Oficio, A3 o A5, en vertical u horizontal. Márgenes de 7, 15 o 25 mm. Puedes ajustar al ancho, usar el tamaño real o reducir el contenido a una página.
- **Paginación.** Usa las flechas para navegar. Puedes repetir la primera fila visible del rango, numerar las páginas e incluir cuadrícula y gráficos. Se omiten las filas ocultas por filtros.
- **Gráficos.** La hoja activa amplía el espacio para incluirlos. La selección y el área guardada recortan los gráficos al rango y solo incluyen aquellos cuya esquina superior izquierda queda dentro. Si una figura cruza un salto de página, prueba **Una página**.

Se admite un área por hoja, hasta dos millones de celdas y 2000 páginas por operación. Los ajustes de papel, escala y presentación se eligen para cada impresión. No se guardan con el área en XLSX.

## Apertura y recuperación

- **Abrir libros.** La lectura de XLSX, XLSM, CSV y TSV, el cálculo inicial y la preparación de filtros se ejecutan en segundo plano. Puedes seguir trabajando en las otras ventanas. **Cancelar** cierra el progreso y descarta el resultado. Si IronCalc está procesando una etapa, el trabajo termina en el siguiente punto de cancelación.
- **Recuperar cambios.** Cada 15 segundos se revisan los libros modificados. Sheets prepara una copia local de las ediciones confirmadas y conserva la anterior hasta que termina de escribir la nueva. Tras un cierre inesperado, vuelve a abrir Sheets o usa **Archivo → Recuperar**. Abre la copia y guárdala con otro nombre. **Más tarde** la deja disponible.
- **Medir el recálculo.** Pulsa **F9** en la cuadrícula o usa **Fórmulas → Recalcular**. La barra de estado indica cuánto tardó el motor en milisegundos.

Las copias se guardan como XLSX en `$XDG_DATA_HOME/helion-sheets/recovery` (normalmente `~/.local/share/helion-sheets/recovery`). Son locales y tienen los mismos límites de compatibilidad que el guardado XLSX. Guardar el libro o descartar sus cambios elimina la copia correspondiente. Exportar CSV la conserva. Una edición todavía en curso o posterior a la última copia completa puede perderse.

## Panel de ventas

Abre **Archivo → Panel de ventas** o descarga [Ventas.xlsx](Ventas.xlsx). Cambia D3 de 6 a 10. El importe de F3 pasa de 450 a 750, la barra de datos se alarga y ambos gráficos se actualizan. Pulsa Ctrl+Z para volver al valor inicial.

- **Insertar → Gráfico.** Selecciona un rango con categorías y valores. Elige las dos columnas y revisa la vista previa mientras cambias el tipo, la paleta, el material, las etiquetas o el relieve. Arrastra el gráfico para moverlo. Haz doble clic para editarlo o eliminarlo.
- **Formato → Estilos de tabla.** Elige entre nueve estilos y combina encabezado, filas alternas, primera columna y totales. Se aplica formato al rango sin crear una tabla estructurada de Excel ni añadir fórmulas.
- **Inicio → Condicional.** Usa barras de datos, escalas de color, umbrales o duplicados. Para cambiar o quitar una regla, selecciona su rango exacto.

![Vista previa y materiales del gráfico](grafico.png)

Los gráficos admiten una serie de hasta 1000 filas en la misma hoja. Puedes elegir columnas, barras, línea, circular o anillo. El XLSX lleva gráficos editables con referencias a celdas. El relieve y los materiales son efectos visuales de Helion que pueden cambiar o perderse en otros editores. Los gráficos externos no compatibles pueden perderse al guardar una copia.

## Ordenar, filtrar y validar

Abre **Archivo → Pedidos de ejemplo** o descarga [Pedidos.xlsx](Pedidos.xlsx). Cada pedido tiene zona, cantidad, importe calculado y estado.

1. En **Datos → Ordenar**, elige Zona ascendente e Importe descendente. Puedes combinar hasta tres criterios. Comprueba el rango y la casilla de encabezados antes de aplicar. Las columnas fuera de la selección permanecen en su sitio.
2. Abre la flecha de **Estado**, pulsa **Ninguno**, marca **Pendiente** y aplica. Puedes combinarlo con el filtro de Zona. En una tabla nueva selecciona el rango con encabezados y usa **Datos → Filtro** o **Ctrl+Mayús+L**. La lista muestra los primeros 250 resultados de la búsqueda. **Quitar filtros** elimina el filtro de la hoja.
3. Usa la lista de G3 para cambiar el estado. Prueba escribir 0 en D3. La regla permite enteros entre 1 y 500. **Datos → Validación** admite listas separadas por punto y coma y límites para enteros o decimales. Las reglas permiten celdas vacías y comprueban entradas literales. No evalúan fórmulas de validación personalizadas.
4. En **Vista → Liberar** desbloquea la hoja. Selecciona B2 y pulsa **Inmovilizar** para mantener la primera fila y la columna A visibles. También hay botones independientes para fijar solo una de ellas.

Cada hoja admite un rango de filtro por valores. Ordenar un rango incluye las filas ocultas. Los filtros afectan a la vista y las fórmulas siguen calculando sobre el rango completo. Insertar o eliminar filas y columnas quita el filtro de esa hoja. Sheets conserva en XLSX los paneles, los filtros simples y las reglas compatibles. Verifica los resultados al intercambiar archivos con otras aplicaciones.

## Ejemplo de fórmulas

Abre **Archivo → Presupuesto de ejemplo** o descarga [Presupuesto.xlsx](Presupuesto.xlsx). Cambia B3 de 850 a 900 y pulsa Intro. El total de E7 pasa de 3.733,00 a 3.783,00. Pulsa Ctrl+Z para deshacer.

Para escribir una fórmula, selecciona una celda y empieza con `=`. El editor usa nombres en español, coma decimal y punto y coma entre argumentos. Para sumar una columna, selecciona el rango y pulsa **Σ Autosuma**. Comprueba el destino en la barra de fórmulas y confirma con Intro.

## Edición en la cuadrícula

- **Edición directa.** Escribe para sustituir el contenido o pulsa F2 o doble clic para editarlo. La celda y la barra de fórmulas comparten el texto. Esc cancela el cambio.
- **Referencias con el ratón.** En B9 escribe `=SUMA(`, arrastra desde B3 hasta B6, cierra el paréntesis y pulsa Intro. El rango se resalta en azul. También puedes seleccionar una referencia en el texto de la fórmula para sustituirla por otra.
- **Relleno.** Selecciona B9 y arrastra el cuadrado verde de la esquina inferior derecha hasta D9. Las referencias relativas se ajustan a cada columna. El relleno funciona en los dos sentidos de un eje y puede reemplazar datos del destino. Ctrl+Z revierte el arrastre.
- **Ancho.** Arrastra la separación entre dos letras de la cabecera. Una guía vertical muestra el límite y la barra de estado indica el ancho. Suelta para aplicarlo.

Los gestos de referencia y relleno operan en la hoja actual. Para hacer referencia a otra hoja, escribe su nombre en la fórmula.

## Funciones

- Libros con varias hojas, pestañas, duplicación, cambio de nombre y eliminación.
- Cuadrícula que dibuja las celdas visibles, selección por arrastre, búsqueda, zoom y temas claro, oscuro y del sistema.
- Barra de fórmulas, referencias entre hojas, recálculo y selector de funciones. El motor de cálculo y el intercambio XLSX usan [IronCalc](https://github.com/ironcalc/IronCalc).
- Copia con ajuste de referencias dentro del libro, pegado tabular, relleno hacia abajo y a la derecha. Suma, promedio y recuento en la barra inferior para selecciones de hasta 50.000 celdas.
- Tamaño y estilo de letra, color y relleno, alineación, combinación de celdas, dimensiones de filas y columnas, números, porcentajes, fechas y moneda.
- Lectura de XLSX, XLSM y texto delimitado UTF-8. Guardado en XLSX y exportación de los valores visibles de la hoja activa a CSV con punto y coma.

## Teclado

La asignación toma como referencia los [atajos de Excel para Windows](https://support.microsoft.com/en-us/accessibility/excel/keyboard-shortcuts-in-excel). Estos atajos se usan en la cuadrícula. Los campos de texto mantienen la edición nativa de GTK.

| Teclas | Acción |
| --- | --- |
| F4 en una fórmula | Alternar A1 → $A$1 → A$1 → $A1 → A1 en la referencia bajo el cursor o en las referencias seleccionadas |
| Ctrl+Intro en el editor | Aplicar la entrada al rango seleccionado, ajustando referencias relativas. Ctrl+Z deshace el relleno completo |
| Ctrl+Mayús+G | Ver celdas con datos y fórmulas de la hoja y el libro, hojas e informes dinámicos |
| Ctrl+Mayús+* | Seleccionar la región de datos alrededor de la celda activa |
| Ctrl+F1 | Plegar o desplegar la cinta |
| Alt+H / N / M / A / W / F | Inicio, Insertar, Fórmulas, Datos, Vista o Archivo. Esc devuelve el foco desde la pestaña a la cuadrícula |
| Ctrl+2 / 3 / 4 / 5 | Negrita, cursiva, subrayado o tachado |
| Ctrl+Mayús+! / @ / # | Número con dos decimales, hora o fecha |
| Ctrl+Mayús+$ / % / ^ / ~ | Moneda, porcentaje sin decimales, científico o general |
| Ctrl+; / Ctrl+Mayús+: | Preparar la fecha o la hora local como valor fijo. Intro confirma la entrada |
| Ctrl+&grave; | Mostrar fórmulas o resultados en la cuadrícula |
| Ctrl+' | Copiar la entrada de la celda superior al editor sin desplazar referencias |
| Ctrl+K | Introducir un destino y revisar la fórmula HIPERVINCULO antes de confirmar |
| Ctrl++ / Ctrl+− | Elegir insertar o eliminar filas o columnas completas |
| Ctrl+T / Ctrl+L | Abrir los estilos de tabla para el rango |
| Mayús+F3 / Alt+F1 | Abrir el selector de funciones o el editor de gráficos |
| Alt+Re Pág / Av Pág | Desplazarse una pantalla a la izquierda o derecha |
| Ctrl+Alt+= / Ctrl+Alt+− | Ajustar el zoom en cinco puntos porcentuales |
| Ctrl+F12 / Mayús+F12 / Ctrl+Mayús+F12 | Abrir, guardar o imprimir |
| Ctrl+W / Ctrl+F4 | Cerrar la ventana del libro |
| Alt+F8 | Inspeccionar macros |
| F1 | Consultar los atajos |
| F5 / F6 | Ir a una celda / alternar entre la cuadrícula y la barra de fórmulas |
| Mayús+F10 / Menú | Abrir el menú contextual |
| Ctrl+flechas | Ir al borde del bloque de datos o al siguiente bloque |
| Ctrl+Mayús+flechas | Ampliar la selección hasta ese límite |
| Ctrl+Espacio / Mayús+Espacio | Seleccionar columnas / filas en el área usada |
| Ctrl+Re Pág / Av Pág | Ir a la hoja visible anterior / siguiente |
| Mayús+F11 / F12 | Crear hoja / guardar como |
| Ctrl+D / Ctrl+R | Rellenar abajo / a la derecha desde la primera fila o columna del rango, o desde la celda vecina en una selección individual |
| Alt+= | Autosuma |
| Alt+↓ / Ctrl+Mayús+L | Abrir lista o filtro / activar o quitar filtro |
| Ctrl+1 | Abrir opciones de formato |
| Ctrl+N / O / S / Mayús+S | Nuevo, abrir, guardar, guardar como |
| Ctrl+P | Abrir la vista previa de impresión y PDF |
| F9 / Ctrl+Alt+F9 | Recalcular el libro y mostrar el tiempo |
| F2 o doble clic | Editar dentro de la celda |
| Intro / Tab / Esc | Confirmar y bajar, avanzar, cancelar |
| Mayús + flechas | Extender selección |
| Ctrl+Inicio / Fin | Ir a A1 o al final del área usada |
| Ctrl+G / F | Ir a una referencia o buscar |
| Ctrl+C / X / V | Copiar, cortar, pegar |
| Ctrl+Z / Y | Deshacer, rehacer |
| Ctrl+B / I / U | Negrita, cursiva, subrayado |

### Diferencias con Excel para Windows

Se usan las combinaciones internacionales de Microsoft. Los símbolos dependen del teclado y el escritorio puede reservar algunas teclas. Para escribir punto y coma en muchos teclados españoles se necesita Mayús. La cinta admite acceso directo a sus pestañas principales. Las secuencias de letras para los comandos de cada pestaña varían respecto a Office.

Ctrl+T y Ctrl+L abren la galería de estilos. Aplicar un estilo por sí solo no crea una tabla estructurada de Excel. Ctrl+1 ofrece un menú de formatos y Ctrl+K prepara una fórmula editable. F4 solo alterna referencias al editar una fórmula. El recálculo se limita al libro activo. Ctrl+Intro valida las entradas antes de aplicar el rango, rechaza celdas combinadas y limita la entrada repetida a 64 MiB.

## Alcance de la compatibilidad

**Guardar** escribe sobre el archivo XLSX u ODS abierto. Si el archivo cambió en otro programa, Sheets no lo sobrescribe. Haz una copia de seguridad de los libros importantes y revisa el resultado antes de usarlo en producción. No se garantiza la conservación de formatos complejos, gráficos, tablas dinámicas ni funciones exclusivas de Excel. XLS solo admite inspección de macros. XLSM admite lectura y se guarda como copia XLSX sin macros. El CSV pierde estilos y fórmulas. Las operaciones masivas con rangos, incluido el intercambio CSV, tienen un límite de 250.000 celdas. El guardado manual, el recálculo con F9 y la captura en memoria para la recuperación pueden causar pausas en libros grandes.

## Helion Core

El botón de chat de la cabecera abre la conversación. Para vincular un XLSX guardado, pulsa el logotipo y ve a Configuración → Nextcloud. La sincronización trabaja sobre el archivo guardado completo. Guarda los cambios antes de sincronizar. Si habilitas el modo automático, Core comprueba el vínculo cada minuto con la ventana abierta.

El servidor MCP local se ejecuta por stdio con `~/.local/bin/helion-sheets --mcp`. Ofrece `helion_sheets_list`, `helion_sheets_read` y `helion_sheets_suggest`. Abre la aplicación y autoriza el acceso en Configuración → MCP para la ventana correspondiente. Al compartir texto se envían referencias y valores de la hoja activa, hasta las primeras 1.000 filas y 100 columnas, con un corte aproximado de 128 kB. La hoja expuesta cambia al cambiar de pestaña. Los filtros visuales no excluyen filas del texto compartido. Revisa el texto sugerido y la celda de destino antes de pegarlo.

## Compilar e instalar

Se necesita Rust con edición 2024, pkg-config, GTK 4.14+, libadwaita 1.5+, Pango, Cairo y libsoup 3. Helion Core se incluye en `../../core`.

```sh
git clone https://github.com/exo273/helion-suite.git
cd helion-suite/apps/sheets
cargo test --locked
cargo build --release --locked
"${CARGO_TARGET_DIR:-../../target}/release/helion-sheets" --install
```

El instalador coloca el ejecutable en `~/.local/bin`, registra el lanzador y los iconos del usuario e instala un presupuesto de ejemplo. Para probar la interfaz en una sesión gráfica aislada, ejecuta `cargo test --locked editor_smoke -- --ignored`.

Consulta la [hoja de ruta](ROADMAP.md).

## Recursos del proyecto

[Logo](helion-sheets.svg) · [Icono tipo sticker](helion-sheets-sticker.svg) · [Convenciones de commits](CONTRIBUTING.md)

## Plantillas de OpenDocument

En **Archivo → Abrir**, selecciona una plantilla **.ots** para empezar una copia nueva. Al guardar, elige un nombre y selecciona **ODS** para seguir trabajando en OpenDocument. La plantilla original se conserva. Comprueba los resultados de las fórmulas y conserva una copia XLSX si usas tablas dinámicas o gráficos.
