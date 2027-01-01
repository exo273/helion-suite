# Compatibilidad de Excel en Helion Sheets 1.0 RC23.2

## Qué se comprobó

Se cotejaron 524 nombres del [índice alfabético de Microsoft](https://support.microsoft.com/en-us/excel/excel-functions-alphabetical). Se separaron los nombres agrupados, se normalizó BETA.INV y se excluyeron métodos de entidades que empiezan por punto. El motor reconoce los 524 nombres y también ECMA.CEILING. La prueba de nombres verifica que cada traducción española vuelve a identificar la misma función. La tabla indica disponibilidad en el catálogo. La compatibilidad de argumentos, cálculos y formatos se verifica por separado.

## RC23.2 · Origen con fechas mixtas

Excel para la Web comunicó una reparación de `xl/tables/table1.xml` al abrir Ampliación de RC23.1. El rango de la tabla y su filtro coincidían en A1:G612 y los siete nombres coincidían con los encabezados de Pedidos. El aviso no identificó la causa. RC23.2 usa `ROWS(HelionData1[#Data])` en el rango definido y las fórmulas matriciales de ampliación. La importación también acepta la forma anterior. En la prueba manual de RC23.2, Excel para la Web abrió Ampliación, Completa y Control sin errores ni avisos de reparación.

Los tres ejemplos de RC23.2 contienen 611 registros que suman 4.520. Para reproducir la prueba, abrir una copia y comprobar si Excel anuncia una reparación antes de actualizar.

| Libro | Origen | Total guardado | Total esperado al actualizar |
| --- | --- | ---: | ---: |
| Helion-Sheets-RC23.2-Ampliacion.xlsx | Tabla ampliada después de generar la caché | 3.260 | 4.520 |
| Helion-Sheets-RC23.2-Completa.xlsx | Tabla exportada con todos los registros | 4.520 | 4.520 |
| Helion-Sheets-RC23.2-Control.xlsx | Rango fijo sin tabla de origen | 4.520 | 4.520 |

## RC23.1 · Reparación informada por Excel para la Web

Al abrir Conexiones de RC23, Excel para la Web reparó las definiciones de caché 2 y 4 e informó que no podía actualizar HelionData1. El archivo original contiene la tabla en Pedidos!A1:G9. El mensaje no identifica el atributo reparado.

RC23.1 guarda los registros de la caché y evita forzar la actualización al abrir. Para obtener datos nuevos, usar Datos → Actualizar todo. Las referencias por nombre incluyen la hoja de origen. Los campos numéricos incluyen mínimo, máximo y el indicador de enteros. Véanse las [notas de Microsoft sobre sharedItems](https://learn.microsoft.com/en-us/openspecs/office_standards/ms-oi29500/e6bf5edd-aa4c-40b5-8f43-b3da6b664823).

La prueba manual en Excel para la Web confirmó que ambos ejemplos de RC23.1 funcionan correctamente. `Helion-Sheets-RC23.1-Conexiones.xlsx` usa la tabla `HelionData1` y `Helion-Sheets-RC23.1-Rango.xlsx` usa el intervalo fijo `Pedidos!A1:G9`. Ambos conservan los mismos tres informes. El paso 7 describe cómo repetir la prueba de filtros.

## RC23 · Importación y exportación de tablas dinámicas

El lector sigue las [relaciones de las tablas dinámicas de Excel](https://learn.microsoft.com/en-us/office/open-xml/spreadsheet/working-with-pivottables) hacia la definición de la caché y el rango o la tabla local de origen. Conserva la cuadrícula original al abrir. **Datos → Actualizar resumen** recalcula desde los datos actuales. La opción **Conservar filtros de Excel** mantiene las exclusiones por elemento importadas. Una actualización puede cambiar el orden y los estilos.

Se admite una tabla por hoja de destino con hasta cuatro niveles de filas, de una a tres medidas y un campo de columnas opcional. Se comprueban las cabeceras antes de asociar el origen. Las posiciones desplazadas y los encabezados de dos filas se respetan al actualizar. Al guardar un resumen compatible se crean una definición de tabla, una caché de libro, sus registros y las relaciones correspondientes. El origen se expresa como tabla con nombre o rango local. La extensión de Sheets conserva sus preferencias. Los encabezados del origen deben ser únicos y completos para crear las partes nativas. La caché incluye todos los registros del rango, incluso los filtrados.

En las cuatro muestras siguientes se exportaron siete tablas. Tras eliminar la extensión de resúmenes de Sheets, se reabrieron y se compararon las filas recalculadas con las originales de Sheets. La prueba adicional de cuatro niveles usa Zona → Estado → Producto → Pedido y dos medidas. Después de modificar una cantidad, GETPIVOTDATA pasó de 96 a 128 en el detalle y de 636 a 668 en el subtotal. En los cinco libros se verificaron las ocho tablas y sus registros con openpyxl 3.1.5 y se validaron las partes de tabla, caché y libro contra el esquema SpreadsheetML Transitional. No se probó la actualización en Excel de escritorio.

| Libro de prueba | Tablas editables | Comprobación tras actualizar |
|---|---:|---|
| [ExcelPivotTableSample.xlsx](https://github.com/apache/poi/blob/trunk/test-data/spreadsheet/ExcelPivotTableSample.xlsx) | 2 de 2 | 4 y 44 |
| [PivotTableWithBorder.xlsx](https://github.com/ClosedXML/ClosedXML/blob/develop/ClosedXML.Tests/Resource/TryToLoad/PivotTableWithBorder.xlsx) | 1 de 1 | 30 |
| [LoadPivotTables.xlsx](https://github.com/ClosedXML/ClosedXML/blob/develop/ClosedXML.Tests/Resource/TryToLoad/LoadPivotTables.xlsx) | 3 de 3 | 2966 en las tres tablas |
| [PivotTableWithTableSource.xlsx](https://github.com/ClosedXML/ClosedXML/blob/develop/ClosedXML.Tests/Resource/TryToLoad/PivotTableWithTableSource.xlsx) | 1 de 1 | 32 valores numéricos verificados |

Se actualizaron 7 de 7 tablas. En los dos diseños anidados se comprobaron las 48 y 32 celdas numéricas almacenadas, respectivamente. Un recuento de un campo vacío se muestra como cero donde Excel dejó una celda vacía. Los subtotales se calculan desde los registros de origen. GETPIVOTDATA distingue la medida y la ruta de cada elemento. Quedan fuera las jerarquías de más de cuatro niveles, los campos calculados, las fuentes externas, OLAP y los filtros avanzados.

En la primera muestra, cambiar el dato de origen de 1 a 11 en memoria elevó el total de 4 a 14. Se verificó la posición al guardar y reabrir. Las pruebas no certifican equivalencia visual ni todas las combinaciones de filtros.

### Campos calculados, segmentación y gráficos

- **Cálculos** permite sumar, restar, multiplicar y dividir las sumas de dos campos de origen en las dos medidas adicionales. Las expresiones se exportan en el atributo de fórmula de [cacheField](https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.spreadsheet.cachefield). Se reconoce el formato generado por Sheets con dos nombres entre comillas simples. No se garantiza la importación de expresiones arbitrarias de Excel.
- **Segmentación**. En **Datos → Segmentación → Conexiones de informe** se eligen por campo las tablas del mismo rango y hoja de origen. La tabla actual siempre pertenece al grupo. Desmarcar otra tabla conserva su filtro actual y desvincula las selecciones siguientes. Las conexiones globales de RC17 siguen siendo globales hasta editarlas. Sheets comprueba el espacio disponible antes de aplicar el filtro y agrupa los cambios en un paso de Deshacer. Para XLSX, las tablas con la misma definición de caché y selección compartida usan una sola caché y un [control x14](https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/2924f3f8-a9cb-4b09-8557-fda87770d5bd) por campo fijado. Si las agrupaciones o los campos calculados requieren cachés distintas, el vínculo entre ellas solo se mantiene en Sheets. Los filtros sin panel se guardan como filtros de elementos. Se admiten seis paneles por hoja y 200 resultados por búsqueda. Quedan fuera los controles nativos de escala de tiempo de Excel y OLAP.
- **Gráfico dinámico**. Se guarda el vínculo con el archivo, la hoja y la tabla. Se contrastó la estructura con los ejemplos [Bike Sales](https://github.com/SaiSurajMatta/Bike-Sales-Excel-Dashboard-Project) y [Sales Performance](https://github.com/mayurbarase/Sales-Performance-Dashboard-Excel). Sigue el límite de una medida por gráfico y 1.000 filas, con totales generales si hay columnas. La prueba borra los metadatos privados y verifica la recuperación de la segunda medida.
- **Fechas**. El origen numérico con años, trimestres o meses usa agrupaciones nativas si todas las fechas son válidas. Para días, horas y columnas mixtas, el origen de la caché es una hoja auxiliar muy oculta con fórmulas de Excel que referencian el rango original. Se distingue cada día y hora, se conservan las etiquetas de texto y los vacíos se agrupan como `(En blanco)`. Se admiten fechas ISO y día/mes/año. Con cálculo manual, recalcular antes de actualizar. El archivo incluye el rango ampliado hasta el momento de guardar. Con ampliación activa y una tabla de origen válida, el nombre oculto HelionRange delimita la proyección mediante INDEX y ROWS sobre la tabla. El intervalo solo incluye las filas actuales. A partir de la primera fila nueva, cada columna de la hoja auxiliar usa una fórmula matricial dinámica que toma la altura de la tabla. Se eliminó la reserva fija de 512 filas. Hace falta Excel con matrices dinámicas para ampliar directamente en Excel. En versiones anteriores, amplía el origen desde Sheets y vuelve a guardar. Las celdas ya incluidas se conservan con fórmulas individuales. En la prueba se simularon 603 filas adicionales con fechas, horas, texto y vacíos. Con y sin metadatos privados se recuperaron 611 registros por 4.520. La prueba de relectura nativa reproduce las fórmulas relativas en Rust. No comprueba el derrame en Excel de escritorio. Siguen vigentes las dimensiones de la hoja y el límite de 250.000 celdas para las operaciones de Sheets. La hoja auxiliar aumenta el tamaño del archivo. La prueba sin metadatos de Helion modifica una celda vacía, recalcula las fórmulas y actualiza la tabla en Sheets.
- **Escala de tiempo**. Se pueden fijar seis escalas flotantes por informe. Cada una conserva su posición al guardar. Una escala sin selección activa muestra todos los registros. El intervalo incluye ambos extremos y acepta años, trimestres, meses, días y horas. Las barras cuentan registros del origen. La vista previa combina los filtros activos. Se omiten los valores sin fecha mientras haya un intervalo aplicado. Si faltan 4.096 períodos o más se muestran solo los períodos con datos y los límites seleccionados. Una fecha nueva dentro de los límites entra en el resumen aunque ese período estuviera vacío. Se puede compartir la selección mediante las conexiones del campo de fecha. En XLSX, un origen directo con fechas numéricas formateadas en todas las filas permite generar una [escala nativa x15](https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/0d578770-103b-4d74-8920-6636997b6424) por informe y campo. Se escribe el control flotante, la caché y un filtro de intervalo cuyo extremo superior es el inicio del siguiente período. La lectura recupera la selección incluso sin los metadatos propios. Los informes con la misma caché física, intervalo y conexiones recíprocas comparten una caché de escala x15. Las vistas de cada hoja hacen referencia a ella. Si las definiciones de caché son incompatibles, se generan controles independientes. La prueba de relectura elimina los metadatos privados y modifica la selección de dos informes manteniendo intacto el tercero. Para horas, texto, vacíos o proyecciones se conserva el filtro de elementos y el intervalo editable en Sheets. Para filtrar días dentro de un mes proyectado se agrega un campo auxiliar con el detalle necesario.
- **Filas nuevas**. La ampliación está activada por defecto. Se detectan ediciones y pegados contiguos dentro de las columnas originales, con un límite de 250.000 celdas. Antes de escribir se comprueba el espacio de los resúmenes. Si alguno se solapa, se conserva la edición del origen y se avisa del bloqueo. Después de despejar la zona se puede ampliar manualmente. Deshacer revierte juntos el pegado y la actualización de los informes. Mantén el mismo ajuste de ampliación en los informes conectados para que sigan compartiendo el rango.
- **Ampliación en Excel**. La caché apunta por nombre a una [tabla de Excel](https://support.microsoft.com/en-us/excel/overview-of-pivottables-and-pivotcharts) cuando el origen directo tiene encabezados de texto únicos y válidos. Los informes de idéntico origen reutilizan la misma tabla. Los rangos fijos, las celdas combinadas y las superposiciones incompatibles se mantienen como rangos. En Excel escribe justo debajo o inserta una fila de tabla si la expansión está desactivada. Pulsa **Datos → Actualizar todo** para recalcular los informes.
- **Validación externa**. Open XML SDK 3.3.0 para Office 2019 informó de cero errores en doce libros con escalas compartidas, fechas y gráfico, medida calculada, paneles independientes, panel compartido, fechas mixtas, intervalo mensual, selección de días dentro de un mes, origen ampliado a 611 registros y conexiones con rango fijo. Se incluyen también dos exportaciones completas de 611 registros, con y sin tabla de origen. También se verificaron las referencias y los identificadores con openpyxl y lectura directa del XML.
- **Prueba combinada**. El ejemplo de ocho pedidos se filtró a cinco. El importe dividido por la cantidad devolvió 103 para Centro y 726/13 para Norte. Tras reabrir y quitar los filtros, el gráfico pasó de dos a tres puntos y su serie cambió de la columna G a la I. El lector independiente reconoció el gráfico, los ocho registros y la fórmula. No se ejecutó Excel de escritorio.

### Prueba pendiente en Excel de escritorio

1. Abrir una copia de `Helion-Sheets-RC23.1-Compartido.xlsx`. Verificar que no se pide reparar el libro y que Estado está conectado a Resumen 1 y Resumen 2. Resumen 3 debe permanecer independiente con un total de 3.260.
2. Con Enviado seleccionado, ambos totales deben ser 892. Ejecutar **Datos → Actualizar todo** y comprobar que se mantiene el filtro en ambos informes.
3. Quitar el filtro y comprobar 3.260 en ambas hojas. Seleccionar de nuevo Enviado, guardar, cerrar y volver a abrir. Verificar los vínculos y el total de 892.
4. En otra copia de `Helion-Sheets-RC23.1-Ejemplo.xlsx`, mover la última fecha a julio de 2026, actualizar y comprobar que aparecen 2026 T3 y 540 en la tabla y el gráfico. Registrar versión de Excel, avisos y resultados.
5. En `Helion-Sheets-RC23.1-Horas.xlsx`, cambiar Pedidos!A5 por la fecha y hora del 1 de julio de 2026 a las 09:45. Recalcular y actualizar todo. Verificar que aparece el grupo `2026-07-01 09:00`, que sigue habiendo un registro en blanco y que Pendiente continúa separado.

6. En `Helion-Sheets-RC23.1-Tiempo.xlsx`, comprobar que la caché de Pedidos cubre A1:G11 y que el filtro de febrero a abril de 2026 incluye seis registros por un total de 2.204. Mover la escala a marzo y verificar un importe de 50. Volver a febrero–abril, añadir una fila en Pedidos con fecha 15 de marzo de 2026 e importe 25 y otra del 1 de mayo con importe 80. Tras actualizar todo se esperan siete registros por 2.229 y una tabla de origen A1:G13. El arrastre y la actualización en Excel de escritorio siguen pendientes.

7. En `Helion-Sheets-RC23.1-Conexiones.xlsx`, elegir febrero en la escala de Resumen 1. Los dos primeros informes deberían pasar de cinco pedidos a dos, con un total de 810 cada uno. Resumen 3 debe conservar cinco pedidos por 2.154. Guardar y volver a abrir para comprobar las conexiones.

8. En una copia de `Helion-Sheets-RC23.2-Ampliacion.xlsx`, recalcular y usar Datos → Actualizar todo. La tabla de origen ya incluye 603 filas nuevas. Verificar los 611 registros, el total de 4.520 y el subtotal de 1.200 para el 5 de agosto de 2026 a las 12:00. Guardar y volver a abrir.

En Excel para la Web se observaron 4.520 en B9 y 1.200 para el 5 de agosto de 2026 a las 12:00. Los siete grupos coinciden con los importes esperados, incluidos los vacíos (474) y Pendiente (490). La prueba manual confirmó que, al guardar y volver a abrir Ampliación en Excel para la Web, se conservaron el total de 4.520 y los subtotales de los siete grupos.

## RC23 · Comparación ETS

Se usaron cinco libros que identifican Microsoft Excel como aplicación de origen. Se compararon 96 celdas con resultados guardados, incluidas fórmulas compartidas. No se ejecutó Excel en vivo. Son pruebas de compatibilidad en una muestra utilizada para ajustar el motor. Hay series repetidas y los resultados no miden el acierto frente a ventas futuras.

| Cálculo | Celdas | Coincidencias estrictas | Diferencia porcentual absoluta media | Máxima |
|---|---:|---:|---:|---:|
| PRONOSTICO.ETS | 33 | 0 | 0,69 % | 3,35 % |
| Intervalos CONFINT | 8 | 0 | 0,97 % | 3,08 % |
| Límites calculados con otras operaciones | 30 | 0 | 1,93 % | 7,69 % |
| Período estacional | 2 | 2 | 0 % | 0 % |
| Estadísticos y coeficientes STAT | 23 | 11 | 1,68 % | 7,69 % |

La diferencia media bajó del 0,7759 % en RC22 al 0,6925 % en RC23. La máxima se mantuvo en 3,3458 %. De los 33 pronósticos, 10 mejoraron, 5 empeoraron y 18 quedaron iguales a la precisión registrada. Se repitió la comparación tras guardar y reabrir.

En series sin estacionalidad de cuatro observaciones, si la pendiente robusta reduce ambos errores del ajuste, se promedia con la de mínimos cuadrados. Entre el segundo y el tercer ciclo, para regresiones sin ventanas, se combina la pendiente ajustada con la variación entre los dos ciclos completos.

Tras tres ciclos completos, el peso inicial p/n se atenúa cuando la señal estacional domina el error residual, con p observaciones por período y n en total. La tendencia y las fases usan ese peso w y el nivel usa min(1, w/(1−w−1/n)) para descontar un grado de libertad por la tendencia. Antes del tercer ciclo, la corrección de la pendiente entre ciclos completos se pondera por la concordancia con la regresión por fases. La concordancia usa el cociente entre las medias geométrica y aritmética de las magnitudes. Cuando las pendientes tienen signos opuestos se conserva la regresión. El ajuste del nivel preserva la tendencia en el centro de la muestra. El cálculo de los intervalos conserva el método de RC17.

Para períodos de al menos cuatro observaciones, con dos ciclos completos y más de la mitad del tercero, se usa una media móvil de un período para estimar el perfil estacional hasta el último ciclo completo. El intervalo de esta variante usa el error de las innovaciones sin la corrección por grados de libertad del ajuste por fases.

Si la detección automática inicial no identifica un ciclo en una serie de 5 a 32 datos, el motor compara regresiones estacionales con una tendencia lineal mediante el criterio de información bayesiano. Exige dos ciclos completos y al menos dos grados de libertad residuales. A partir de tres ciclos en series cortas, evalúa también la mediana de cambios entre fases equivalentes. La pendiente alternativa debe reducir tanto el error absoluto como el cuadrático desde el segundo dato. Los intervalos consideran la incertidumbre de la regresión inicial también sin estacionalidad. Estos ajustes son aproximaciones y los límites de regresión se aplican solo a la muestra.

### Reproducir las pruebas

En una carpeta para ETS, guardar los dos ejemplos de Ablebits de [funciones](https://cdn.ablebits.com/excel-tutorials-examples/excel-forecast-function.xlsx) y [modelos](https://cdn.ablebits.com/excel-tutorials-examples/excel-forecast.xlsx), además de los tres ejemplos de ExcelDemy de [funciones](https://www.exceldemy.com/wp-content/uploads/2022/01/FORECAST-Function.xlsx), [llamadas](https://www.exceldemy.com/wp-content/uploads/2022/07/Forecast-Call-Volume.xlsx) y [ventas](https://www.exceldemy.com/wp-content/uploads/2022/05/how-to-forecast-sales-in-excel.xlsx). En otra carpeta, guardar las cuatro muestras de tablas del cuadro anterior, renombrando ExcelPivotTableSample.xlsx a poi.xlsx.

```bash
SHEETS_NATIVE_PIVOTS=/ruta/tablas cargo test --locked excel_pivots -- --ignored --nocapture
SHEETS_AUDIT=/ruta/ets SHEETS_AUDIT_ETS=1 SHEETS_AUDIT_PRECISE=1 SHEETS_ETS_REFERENCE=1 cargo test --locked audit::compare_books -- --ignored --nocapture
```

Para comparar otros libros, omitir SHEETS_ETS_REFERENCE. El modo ETS imprime los resultados por celda. Usarlo solo con datos que puedan aparecer en la salida de la terminal. Añadir SHEETS_ROUNDTRIP=1 para verificar la reapertura.

## Cambios en RC10

- **Resúmenes.** El orden ascendente o descendente usa el agregado de la fila antes de calcular porcentajes. La suma usa compensación y los estadísticos muestrales se calculan de forma incremental. Con menos de dos números, la desviación y la varianza quedan vacías. Las opciones se conservan en la extensión de Sheets del XLSX. Las versiones anteriores de esa extensión se abren con los valores originales y en orden alfabético.
- **Pronósticos.** El ajuste compara la inicialización del primer ciclo con una regresión por fases sobre ciclos completos. La detección compara ciclos sin tendencia, penaliza los períodos largos y muestrea las series extensas. Las pruebas incluyen una serie con ruido y período seis, horizontes distintos, celdas vacías y meses irregulares. Se mantiene el aviso de estimación en el inspector. Véanse [PRONOSTICO.ETS](https://support.microsoft.com/en-us/excel/functions/forecast-ets-function) y [estadísticas de ETS](https://support.microsoft.com/en-us/excel/functions/forecast-ets-stat-function).
- **Datos faltantes.** La opción cero completa con ceros. La opción predeterminada interpola los huecos interiores y usa el dato más cercano en los extremos vacíos. Una serie con más del 30 % de huecos devuelve error.

## Cobertura de ejecución en RC23

El motor ejecutó 2.788 pruebas, incluidas las ocho antes omitidas. Para medir la cobertura de nombres, ejecuta desde la raíz del repositorio lo siguiente.

~~~sh
SHEETS_TRACE_FUNCTIONS=1 cargo test --manifest-path vendor/ironcalc_base/Cargo.toml --lib -- --nocapture 2> /tmp/helion-functions.log
awk '$1=="EXEC" && $2=="value" {print $3}' /tmp/helion-functions.log | sort -u | wc -l
~~~

Se observaron 507 nombres con algún resultado sin error de nivel superior, incluido ECMA.CEILING, que está fuera del índice. Una matriz puede contener errores internos. LAMBDA se evalúa por otra ruta. NA devuelve un error por definición y se comprobó con ISNA. GETPIVOTDATA se comprobó en las pruebas de la aplicación con una tabla publicada y reabierta. En total hay casos locales para **509 de 524** nombres. Los otros 15 se reconocen y se comprueba que indiquen su indisponibilidad. Esta cobertura no certifica equivalencia con Excel para todos los argumentos.

**Fórmulas → Revisar cálculos** muestra errores activos, aproximaciones ETS y llamadas sin proveedor que se ejecutaron, incluso si SI.ERROR ocultó el resultado. El buscador filtra por hoja, dirección, función señalada o error y presenta hasta cien coincidencias. Pulsa sobre una incidencia para navegar a una celda visible. El inspector no detecta todos los números incorrectos ni sustituye la auditoría de resultados guardados.

La [batería de referencia](vendor/ironcalc_base/src/test/test_helion_coverage.rs) usa identidades matemáticas, series lineales, flujos anuales y el [ejemplo ODDFYIELD de Microsoft](https://support.microsoft.com/en-us/excel/functions/oddfyield-function). Para las fechas de 1900 se contrastan el número almacenado y la representación visible, incluido el [día ficticio de Excel](https://learn.microsoft.com/en-us/troubleshoot/microsoft-365-apps/excel/wrongly-assumes-1900-is-leap-year).

Las expectativas heredadas se ajustaron para representar el calendario de Excel, la coerción de cadenas vacías directas en OR y XOR y la normalización de prefijos conocidos en el editor. Un nombre desconocido conserva el prefijo y puede cambiar a minúsculas. La prueba alemana distingue una coma de escala para miles de dos para millones. Por precaución, una agrupación incompleta como `1,234567` en la entrada inglesa queda como texto en lugar de convertirse en 1234567.

## AGREGADO en RC5

Las pruebas reproducen los [ejemplos publicados por Microsoft](https://support.microsoft.com/en-us/excel/functions/aggregate-function) y cubren las 19 operaciones y las opciones 0 a 7 mediante casos seleccionados. Para repetirlas, ejecuta `cargo test --locked aggregate_tests` y `cargo test --locked filtered_totals_roundtrip`.

- `=AGREGADO(9;3;A2:A100)` suma las celdas numéricas visibles excluyendo errores y totales anidados. Para que un error interrumpa la suma, utiliza la opción 1.
- `=AGREGADO(14;6;A2:A100;3)` busca el tercer valor más alto omitiendo errores.
- El cálculo distingue las filas ocultas manualmente de las excluidas por los filtros de valores de Sheets. Las matrices calculadas no conservan esa información de origen. También se comprueba la actualización de `SUBTOTALES` al cambiar la visibilidad.
- La prueba XLSX verifica el nombre interno `_xlfn.AGGREGATE`, vuelve a abrir el archivo y modifica un dato para comprobar que la fórmula sigue activa. No se han validado en Excel de escritorio las referencias tridimensionales ni los filtros avanzados importados.

## Comparación con libros públicos

Las 14 muestras de [Apache POI](https://github.com/apache/poi/tree/trunk/test-data/spreadsheet) se abrieron en Sheets. Con detección automática y también con punto decimal forzado, las 8.670 celdas de fórmula con resultado almacenado coincidieron tanto al abrir los libros como después de guardar y reabrir copias en memoria. Con coma decimal forzada coinciden 8.659 tanto al abrirlos como tras guardar y reabrir. Las auditorías estrictas de RC10 y RC16 confirmaron estas cifras con tolerancia relativa de 10⁻¹² y suelo absoluto de 10⁻¹². En el libro privado de costeo coincidieron las 16.649 celdas al abrir y al reabrir con detección automática. La tabla muestra la comparación con punto decimal. Para números, el margen es 10⁻⁸ multiplicado por el mayor valor entre 1 y la magnitud del resultado esperado. Se comparan también errores localizados y cadenas vacías. Un resultado almacenado puede estar desactualizado. Esta prueba no ejecuta Excel. Cada celda cuenta una vez, aunque repita la misma función.

| Libro | Celdas comparadas | Diferencias | Enlaces | Módulos VBA |
|---|---:|---:|---:|---:|
| 50755_workday_formula_example.xlsx | 3 | 0 | 0 | 0 |
| FormulaEvalTestData_Copy.xlsx | 1295 | 0 | 2 | 0 |
| FormulaSheetRange.xlsx | 2 | 0 | 0 | 0 |
| MatrixFormulaEvalTestData.xlsx | 36 | 0 | 0 | 0 |
| NewlineInFormulas.xlsx | 9 | 0 | 0 | 0 |
| SimpleMacro.xlsm | 0 | 0 | 0 | 5 |
| StructuredRefs-lots-with-lookups.xlsx | 7274 | 0 | 0 | 0 |
| ValueFunctionOfBlank.xlsx | 5 | 0 | 0 | 0 |
| evaluate_formula_with_structured_table_references.xlsx | 1 | 0 | 0 | 0 |
| formula-eval.xlsx | 1 | 0 | 0 | 0 |
| link-external-workbook-a.xlsx | 0 | 0 | 0 | 0 |
| shared_formulas.xlsx | 40 | 0 | 0 | 0 |
| sharedhyperlink.xlsx | 0 | 0 | 4 | 0 |
| xlookup.xlsx | 4 | 0 | 0 | 0 |

### Las 19 diferencias de RC5 en FormulaEvalTestData_Copy.xlsx

| Celdas | Cambio en RC6 |
|---|---|
| F27 | Conserva los paréntesis de la comparación dentro de una concatenación durante la conversión de referencias y la exportación. |
| L420 | MONEDA reconoce la salida de otra llamada a MONEDA con signo de dólar y punto decimal. |
| M936 y J1328 | Distingue un argumento escalar vacío de un rango de datos en MODE y un producto escalar con texto de una matriz en SUMPRODUCT. |
| E1324 | SUMIF usa el inicio del rango que se suma y las dimensiones del rango de criterios. Recupera la intersección implícita del criterio en fórmulas escalares antiguas. |
| E1336, G1336, F1340, G1340, K1340, G1344, I1344 y J1344 | Las tres funciones SUMX devuelven el error de división por cero cuando no existe ningún par numérico. Un par de ceros sigue siendo válido. |
| M1352, N1352 y O1352 | T sobre un rango toma su celda superior izquierda en la evaluación escalar clásica. |
| E1372, F1372 y E1444 | El libro de prueba usa punto decimal para TEXT y VALUE. En español las dos cadenas llevan coma y el texto monetario da 1 en vez de 1000. |

Los casos límite de las sumas por pares siguen los valores del libro y el [comportamiento de Apache POI](https://github.com/apache/poi/blob/trunk/poi/src/main/java/org/apache/poi/ss/formula/functions/XYNumericFunction.java). Al recalcular una copia con LibreOffice, algunos resultados difirieron de los que guarda el archivo, entre ellos los ocho casos sin pares numéricos. Se conserva como referencia el XLSX original.

### Separadores por libro

En **Fórmulas → Separadores**, elige coma o punto decimal para las conversiones de TEXTO, VALOR, MONEDA, FIJO, VALOR.NUMERO y FECHANUMERO. Sheets mantiene la sintaxis española del editor.

Al abrir un libro sin perfil, Sheets compara las conversiones de VALOR, VALOR.NUMERO, FECHANUMERO, MONEDA, TEXTO y FIJO con los resultados almacenados. Solo se consideran fórmulas que empiezan con esas funciones y tienen un resultado numérico o de texto utilizable. Si hay entre 3 y 4.096 casos y al menos tres discrepancias, Sheets prueba el punto decimal. Lo selecciona si todas las muestras coinciden y se corrigen al menos tres celdas distintas de dos o más funciones. El aviso permite elegir el perfil. Si hay contradicciones, se mantiene la coma y se informa de una discrepancia. Los resultados guardados pueden estar desactualizados y nunca se copian como valores calculados.

Al guardar, el libro conserva el perfil de coma o punto. Un perfil explícito tiene prioridad. Para forzar la coma durante la auditoría, usa `SHEETS_AUDIT_COMMA=1`.

En `FormulaEvalTestData_Copy.xlsx` se localizaron las once diferencias respecto a los valores estadounidenses almacenados.

| Celdas | Fórmula | Coma decimal | Punto decimal |
|---|---|---|---|
| D420:H420 y J420:L420 | MONEDA | Por ejemplo, $1,00 | $1.00 |
| E1372 y F1372 | TEXTO | 321,32' y $534,00' | 321.32' y $534.00' |
| E1444 | VALOR("$1,000") | 1 | 1000 |

Las diez primeras son cadenas. Solo E1444 cambia de valor numérico. Las cadenas también pueden afectar comparaciones. MONEDA conserva el símbolo $ en ambos perfiles. El perfil cambia las conversiones de fórmulas, sin modificar el idioma de la interfaz, la sintaxis de entrada ni todas las convenciones monetarias de un país.

Con [VALOR.NUMERO](https://support.microsoft.com/en-us/excel/functions/numbervalue-function), los separadores explícitos prevalecen sobre el perfil. Para evitar ambigüedades, usa `=VALOR.NUMERO("1.234,50";",";".")`. En FECHANUMERO, `03/04/2025` es el 3 de abril con coma y el 4 de marzo con punto. Se mantiene el orden de `2025-04-03`. La prueba `cargo test --locked regional_text_dates_and_amounts` comprueba ambas configuraciones antes y después de reabrir una copia.

El cambio se puede deshacer. Sheets guarda la selección de punto decimal como extensión del libro XLSX. Otras aplicaciones pueden ignorarla o eliminarla al guardar.

### Repetir el diagnóstico

Coloca las 14 muestras originales en una carpeta. Para reproducir la tabla con el formato estadounidense y fallar ante cualquier discrepancia, usa este comando.

~~~sh
SHEETS_AUDIT=/ruta/a/muestras SHEETS_AUDIT_US=1 SHEETS_AUDIT_STRICT=1 cargo test --locked audit::compare_books -- --ignored --nocapture
~~~

Añade `SHEETS_ROUNDTRIP=1` para guardar y volver a leer una copia en memoria. Omite `SHEETS_AUDIT_US` para usar la configuración propia de cada libro. Sin `SHEETS_AUDIT_STRICT`, el diagnóstico enumera las diferencias sin detener la prueba. Las pruebas locales `cargo test --locked compatibility_rc6` no requieren descargas.

## Límites del intercambio

- Los agregados simples con una referencia 3D se descomponen en una lista fija de hojas al importar. Si después insertas una hoja intermedia, revisa las fórmulas.
- Los enlaces internos a celdas pueden navegar entre hojas visibles. Los enlaces web y de correo requieren confirmación. Para otros destinos se ofrece copiar la dirección. Los datos de libros externos provienen de las copias guardadas en el XLSX cuando existen.
- La guía de VBA y VBScript es estática. Explica algunas operaciones y traduce fórmulas literales A1 en inglés. No ejecuta código, no implementa COM, no resuelve expresiones construidas en tiempo de ejecución ni guarda el proyecto VBA en una copia XLSX.

## Alcance combinado de RC8 y RC9

Las 14 muestras públicas anteriores no contienen llamadas directas a las 31 funciones de esta etapa. Para comprobarlas se añadieron [pruebas del motor](vendor/ironcalc_base/src/test/test_rc9.rs), de traducción, de la interfaz y de intercambio XLSX. Las pruebas heredadas que exigían un error de función sin implementar para ETS y SHEETS ahora verifican resultados numéricos o errores de argumento.

| Funciones | Alcance y límites |
|---|---|
| [GROUPBY](https://support.microsoft.com/en-us/excel/functions/groupby-function) y [PIVOTBY](https://support.microsoft.com/en-us/excel/functions/pivotby-function) | Una clave por eje, una medida, agregadores habituales o LAMBDA, filtro, orden de claves y total general. Las jerarquías, múltiples medidas y opciones avanzadas quedan pendientes. |
| GETPIVOTDATA | Lee resúmenes locales e importados desde una referencia dentro del resumen. Requiere que el valor buscado esté en la tabla. No reconstruye las cachés dinámicas nativas de Excel. |
| [EUROCONVERT](https://support.microsoft.com/en-us/excel/functions/euroconvert-function) y BAHTTEXT | Tipos irrevocables para los códigos de la tabla de Microsoft, con precisión intermedia opcional, y escritura de importes en tailandés. [Referencia del BCE](https://www.ecb.europa.eu/pub/pdf/other/the_first_euros_2015en.pdf#page=253). |
| DBCS, JIS y PHONETIC | Ancho completo de ASCII y katakana, lectura y conservación de anotaciones rPh de cadenas compartidas. Sin anotación se devuelve el texto base. No se infiere la pronunciación ni se procesan todas las variantes de cadenas en línea. |
| [FILTERXML](https://support.microsoft.com/en-us/excel/functions/filterxml-function) | XPath local, sin descarga implícita ni DTD. Los nodos se devuelven como texto. |
| [ENTITY](https://support.microsoft.com/en-us/excel/functions/entity-function), [FIELDVALUE](https://support.microsoft.com/en-us/excel/functions/fieldvalue-function) y [FORMATNUMBER](https://support.microsoft.com/en-us/excel/functions/formatnumber-function) | Entidades locales y campos directos, formato preferido numérico en celdas con estilo General. No se propagan todos los metadatos a través de otras expresiones ni se importan tipos vinculados de Microsoft. Un campo ausente usa el error de valor disponible en Sheets. |
| [FORECAST.ETS](https://support.microsoft.com/en-us/excel/functions/forecast-ets-function), CONFINT, SEASONALITY y STAT | Modelo aditivo con ajuste propio, intervalos normales y métricas de error. Admite ejes regulares, fechas mensuales comunes, agregación y hasta 30 % de huecos temporales. Límite de 100.000 observaciones. La detección automática y los coeficientes son estimaciones propias y pueden diferir de Excel. |

### Funciones que requieren proveedores

| Proveedor | Nombres reconocidos sin ejecución |
|---|---|
| Imágenes, red y datos en línea | IMAGE, WEBSERVICE, STOCKHISTORY, TRANSLATE, DETECTLANGUAGE |
| Cubos OLAP | CUBEKPIMEMBER, CUBEMEMBER, CUBEMEMBERPROPERTY, CUBERANKEDMEMBER, CUBESET, CUBESETCOUNT, CUBEVALUE |
| Integraciones de escritorio | CALL, REGISTER.ID, RTD |

El catálogo identifica estas funciones y la evaluación devuelve un error explícito. Con esta versión, abrir un libro no ejecuta esos complementos ni envía sus argumentos a servicios externos.

### Precisión y regresiones

SUMA aplica compensación de Neumaier y comprueba desbordamientos. VF calcula primero el factor de anualidad y utiliza ln_1p y exp_m1 para tasas diminutas. Hay pruebas de redondeo positivo y negativo, cancelación, desbordamiento, referencias circulares y recuperación al eliminar el ciclo. HOJAS acepta referencias simples. El motor sigue usando números de doble precisión.

Para exigir coincidencia de tipos y una tolerancia numérica de 10⁻¹² multiplicada por el mayor valor entre 1 y la magnitud esperada, añade `SHEETS_AUDIT_PRECISE=1` al comando de diagnóstico. Este modo detectó una discrepancia en VF en H20 de la segunda hoja de FormulaEvalTestData_Copy.xlsx que quedaba dentro del margen anterior. La prueba de regresión conserva ese caso.

Tras corregir VF, la auditoría estricta de RC9 reprodujo los resultados de las 14 muestras públicas tanto al abrir como al guardar y reabrir. Coincidieron 8.670 de 8.670 celdas con punto decimal y 8.659 con coma decimal. En un libro privado de costeo, las 16.649 celdas comparadas coincidieron en ambas configuraciones y en las dos pasadas.

## Índice de funciones del motor

| Inglés | Español en Sheets |
|---|---|
| ABS | ABS |
| ACCRINT | INT.ACUM |
| ACCRINTM | INT.ACUM.V |
| ACOS | ACOS |
| ACOSH | ACOSH |
| ACOT | ACOT |
| ACOTH | ACOTH |
| ADDRESS | DIRECCION |
| AGGREGATE | AGREGADO |
| AMORDEGRC | AMORTIZ.PROGRE |
| AMORLINC | AMORTIZ.LIN |
| AND | Y |
| ARABIC | NUMERO.ARABE |
| AREAS | AREAS |
| ARRAYTOTEXT | ARRAYTOTEXT |
| ASC | ASC |
| ASIN | ASENO |
| ASINH | ASENOH |
| ATAN | ATAN |
| ATAN2 | ATAN2 |
| ATANH | ATANH |
| AVEDEV | DESVPROM |
| AVERAGE | PROMEDIO |
| AVERAGEA | PROMEDIOA |
| AVERAGEIF | PROMEDIO.SI |
| AVERAGEIFS | PROMEDIO.SI.CONJUNTO |
| BAHTTEXT | TEXTOBAHT |
| BASE | BASE |
| BESSELI | BESSELI |
| BESSELJ | BESSELJ |
| BESSELK | BESSELK |
| BESSELY | BESSELY |
| BETA.DIST | DISTR.BETA.N |
| BETA.INV | INV.BETA.N |
| BETADIST | BETADIST |
| BETAINV | BETAINV |
| BIN2DEC | BIN.A.DEC |
| BIN2HEX | BIN.A.HEX |
| BIN2OCT | BIN.A.OCT |
| BINOM.DIST | DISTR.BINOM.N |
| BINOM.DIST.RANGE | DISTR.BINOM.SERIE |
| BINOM.INV | INV.BINOM |
| BINOMDIST | BINOMDIST |
| BITAND | BIT.Y |
| BITLSHIFT | BIT.DESPLIZQDA |
| BITOR | BIT.O |
| BITRSHIFT | BIT.DESPLDCHA |
| BITXOR | BIT.XO |
| BYCOL | BYCOL |
| BYROW | BYROW |
| CALL | LLAMAR |
| CEILING | MULTIPLO.SUPERIOR |
| CEILING.MATH | MULTIPLO.SUPERIOR.MAT |
| CEILING.PRECISE | MULTIPLO.SUPERIOR.EXACTO |
| CELL | CELDA |
| CHAR | CARACTER |
| CHIDIST | CHIDIST |
| CHIINV | CHIINV |
| CHISQ.DIST | DISTR.CHICUAD |
| CHISQ.DIST.RT | DISTR.CHICUAD.CD |
| CHISQ.INV | INV.CHICUAD |
| CHISQ.INV.RT | INV.CHICUAD.CD |
| CHISQ.TEST | PRUEBA.CHICUAD |
| CHITEST | CHITEST |
| CHOOSE | ELEGIR |
| CHOOSECOLS | CHOOSECOLS |
| CHOOSEROWS | CHOOSEROWS |
| CLEAN | LIMPIAR |
| CODE | CODIGO |
| COLUMN | COLUMNA |
| COLUMNS | COLUMNAS |
| COMBIN | COMBINAT |
| COMBINA | COMBINA |
| COMPLEX | COMPLEJO |
| CONCAT | CONCAT |
| CONCATENATE | CONCATENAR |
| CONFIDENCE | CONFIDENCE |
| CONFIDENCE.NORM | INTERVALO.CONFIANZA.NORM |
| CONFIDENCE.T | INTERVALO.CONFIANZA.T |
| CONVERT | CONVERTIR |
| CORREL | COEF.DE.CORREL |
| COS | COS |
| COSH | COSH |
| COT | COT |
| COTH | COTH |
| COUNT | CONTAR |
| COUNTA | CONTARA |
| COUNTBLANK | CONTAR.BLANCO |
| COUNTIF | CONTAR.SI |
| COUNTIFS | CONTAR.SI.CONJUNTO |
| COUPDAYBS | CUPON.DIAS.L1 |
| COUPDAYS | CUPON.DIAS |
| COUPDAYSNC | CUPON.DIAS.L2 |
| COUPNCD | CUPON.FECHA.L2 |
| COUPNUM | CUPON.NUM |
| COUPPCD | CUPON.FECHA.L1 |
| COVAR | COVAR |
| COVARIANCE.P | COVARIANCE.P |
| COVARIANCE.S | COVARIANZA.M |
| CRITBINOM | CRITBINOM |
| CSC | CSC |
| CSCH | CSCH |
| CUBEKPIMEMBER | MIEMBROKPICUBO |
| CUBEMEMBER | MIEMBROCUBO |
| CUBEMEMBERPROPERTY | PROPIEDADMIEMBROCUBO |
| CUBERANKEDMEMBER | MIEMBRORANGOCUBO |
| CUBESET | CONJUNTOCUBO |
| CUBESETCOUNT | RECUENTOCONJUNTOCUBO |
| CUBEVALUE | VALORCUBO |
| CUMIPMT | PAGO.INT.ENTRE |
| CUMPRINC | PAGO.PRINC.ENTRE |
| DATE | FECHA |
| DATEDIF | SIFECHA |
| DATEVALUE | FECHANUMERO |
| DAVERAGE | BDPROMEDIO |
| DAY | DIA |
| DAYS | DIAS |
| DAYS360 | DIAS360 |
| DB | DB |
| DBCS | DBCS |
| DCOUNT | BDCONTAR |
| DCOUNTA | BDCONTARA |
| DDB | DDB |
| DEC2BIN | DEC.A.BIN |
| DEC2HEX | DEC.A.HEX |
| DEC2OCT | DEC.A.OCT |
| DECIMAL | CONV.DECIMAL |
| DEGREES | GRADOS |
| DELTA | DELTA |
| DETECTLANGUAGE | DETECTARIDIOMA |
| DEVSQ | DESVIA2 |
| DGET | BDEXTRAER |
| DISC | TASA.DESC |
| DMAX | BDMAX |
| DMIN | BDMIN |
| DOLLAR | MONEDA |
| DOLLARDE | MONEDA.DEC |
| DOLLARFR | MONEDA.FRAC |
| DPRODUCT | BDPRODUCTO |
| DROP | DROP |
| DSTDEV | BDDESVEST |
| DSTDEVP | BDDESVESTP |
| DSUM | BDSUMA |
| DURATION | DURACION |
| DVAR | BDVAR |
| DVARP | BDVARP |
| ECMA.CEILING | ECMA.CEILING |
| EDATE | FECHA.MES |
| EFFECT | INT.EFECTIVO |
| ENCODEURL | URLCODIF |
| ENTITY | ENTIDAD |
| EOMONTH | FIN.MES |
| ERF | FUN.ERROR |
| ERF.PRECISE | FUN.ERROR.EXACTO |
| ERFC | FUN.ERROR.COMPL |
| ERFC.PRECISE | FUN.ERROR.COMPL.EXACTO |
| ERROR.TYPE | TIPO.DE.ERROR |
| EUROCONVERT | EUROCONVERT |
| EVEN | REDONDEA.PAR |
| EXACT | IGUAL |
| EXP | EXP |
| EXPAND | EXPAND |
| EXPON.DIST | DISTR.EXP.N |
| EXPONDIST | EXPONDIST |
| F.DIST | DISTR.F.N |
| F.DIST.RT | DISTR.F.CD |
| F.INV | INV.F |
| F.INV.RT | INV.F.CD |
| F.TEST | PRUEBA.F.N |
| FACT | FACT |
| FACTDOUBLE | FACT.DOBLE |
| FALSE | FALSO |
| FDIST | FDIST |
| FIELDVALUE | VALORCAMPO |
| FILTER | FILTRAR |
| FILTERXML | XMLFILTRO |
| FIND | ENCONTRAR |
| FINDB | ENCONTRARB |
| FINV | FINV |
| FISHER | FISHER |
| FISHERINV | PRUEBA.FISHER.INV |
| FIXED | FIJO |
| FLOOR | MULTIPLO.INFERIOR |
| FLOOR.MATH | MULTIPLO.INFERIOR.MAT |
| FLOOR.PRECISE | MULTIPLO.INFERIOR.EXACTO |
| FORECAST | PRONOSTICO |
| FORECAST.ETS | PRONOSTICO.ETS |
| FORECAST.ETS.CONFINT | PRONOSTICO.ETS.CONFINT |
| FORECAST.ETS.SEASONALITY | PRONOSTICO.ETS.ESTACIONALIDAD |
| FORECAST.ETS.STAT | PRONOSTICO.ETS.STAT |
| FORECAST.LINEAR | PRONOSTICO.LINEAL |
| FORMATNUMBER | FORMATONUMERO |
| FORMULATEXT | FORMULATEXTO |
| FREQUENCY | FRECUENCIA |
| FTEST | FTEST |
| FV | VF |
| FVSCHEDULE | VF.PLAN |
| GAMMA | GAMMA |
| GAMMA.DIST | DISTR.GAMMA.N |
| GAMMA.INV | INV.GAMMA |
| GAMMADIST | GAMMADIST |
| GAMMAINV | GAMMAINV |
| GAMMALN | GAMMA.LN |
| GAMMALN.PRECISE | GAMMA.LN.EXACTO |
| GAUSS | GAUSS |
| GCD | M.C.D |
| GEOMEAN | MEDIA.GEOM |
| GESTEP | MAYOR.O.IGUAL |
| GETPIVOTDATA | IMPORTARDATOSDINAMICOS |
| GROUPBY | AGRUPARPOR |
| GROWTH | CRECIMIENTO |
| HARMEAN | MEDIA.ARMO |
| HEX2BIN | HEX.A.BIN |
| HEX2DEC | HEX.A.DEC |
| HEX2OCT | HEX.A.OCT |
| HLOOKUP | BUSCARH |
| HOUR | HORA |
| HSTACK | HSTACK |
| HYPERLINK | HIPERVINCULO |
| HYPGEOM.DIST | DISTR.HIPERGEOM.N |
| HYPGEOMDIST | HYPGEOMDIST |
| IF | SI |
| IFERROR | SI.ERROR |
| IFNA | SI.ND |
| IFS | SI.CONJUNTO |
| IMABS | IM.ABS |
| IMAGE | IMAGEN |
| IMAGINARY | IMAGINARIO |
| IMARGUMENT | IM.ANGULO |
| IMCONJUGATE | IM.CONJUGADA |
| IMCOS | IM.COS |
| IMCOSH | IM.COSH |
| IMCOT | IM.COT |
| IMCSC | IM.CSC |
| IMCSCH | IM.CSCH |
| IMDIV | IM.DIV |
| IMEXP | IM.EXP |
| IMLN | IM.LN |
| IMLOG10 | IM.LOG10 |
| IMLOG2 | IM.LOG2 |
| IMPOWER | IM.POT |
| IMPRODUCT | IM.PRODUCT |
| IMREAL | IM.REAL |
| IMSEC | IM.SEC |
| IMSECH | IM.SECH |
| IMSIN | IM.SENO |
| IMSINH | IM.SENOH |
| IMSQRT | IM.RAIZ2 |
| IMSUB | IM.SUSTR |
| IMSUM | IM.SUM |
| IMTAN | IM.TAN |
| INDEX | INDICE |
| INDIRECT | INDIRECTO |
| INFO | INFO |
| INT | ENTERO |
| INTERCEPT | INTERSECCION.EJE |
| INTRATE | TASA.INT |
| IPMT | PAGOINT |
| IRR | TIR |
| ISBLANK | ESBLANCO |
| ISERR | ESERR |
| ISERROR | ESERROR |
| ISEVEN | ES.PAR |
| ISFORMULA | ESFORMULA |
| ISLOGICAL | ESLOGICO |
| ISNA | ESNOD |
| ISNONTEXT | ESNOTEXTO |
| ISNUMBER | ESNUMERO |
| ISO.CEILING | MULTIPLO.SUPERIOR.ISO |
| ISODD | ES.IMPAR |
| ISOMITTED | ISOMITTED |
| ISOWEEKNUM | ISO.NUM.DE.SEMANA |
| ISPMT | INT.PAGO.DIR |
| ISREF | ESREF |
| ISTEXT | ESTEXTO |
| JIS | JIS |
| KURT | CURTOSIS |
| LAMBDA | LAMBDA |
| LARGE | K.ESIMO.MAYOR |
| LCM | M.C.M |
| LEFT | IZQUIERDA |
| LEFTB | IZQUIERDAB |
| LEN | LARGO |
| LENB | LARGOB |
| LET | LET |
| LINEST | ESTIMACION.LINEAL |
| LN | LN |
| LOG | LOG |
| LOG10 | LOG10 |
| LOGEST | ESTIMACION.LOGARITMICA |
| LOGINV | LOGINV |
| LOGNORM.DIST | DISTR.LOGNORM |
| LOGNORM.INV | INV.LOGNORM |
| LOGNORMDIST | LOGNORMDIST |
| LOOKUP | BUSCAR |
| LOWER | MINUSC |
| MAKEARRAY | MAKEARRAY |
| MAP | MAP |
| MATCH | COINCIDIR |
| MAX | MAX |
| MAXA | MAXA |
| MAXIFS | MAX.SI.CONJUNTO |
| MDETERM | MDETERM |
| MDURATION | MDURACION |
| MEDIAN | MEDIANA |
| MID | EXTRAE |
| MIDB | EXTRAEB |
| MIN | MIN |
| MINA | MINA |
| MINIFS | MIN.SI.CONJUNTO |
| MINUTE | MINUTO |
| MINVERSE | MINVERSA |
| MIRR | TIRM |
| MMULT | MMULT |
| MOD | RESIDUO |
| MODE | MODE |
| MODE.MULT | MODA.VARIOS |
| MODE.SNGL | MODA.UNO |
| MONTH | MES |
| MROUND | REDOND.MULT |
| MULTINOMIAL | MULTINOMIAL |
| MUNIT | MUNIT |
| N | N |
| NA | NOD |
| NEGBINOM.DIST | NEGBINOM.DIST |
| NEGBINOMDIST | NEGBINOMDIST |
| NETWORKDAYS | DIAS.LAB |
| NETWORKDAYS.INTL | DIAS.LAB.INTL |
| NOMINAL | TASA.NOMINAL |
| NORM.DIST | DISTR.NORM.N |
| NORM.INV | INV.NORM |
| NORM.S.DIST | DISTR.NORM.ESTAND.N |
| NORM.S.INV | INV.NORM.ESTAND |
| NORMDIST | NORMDIST |
| NORMINV | NORMINV |
| NORMSDIST | NORMSDIST |
| NORMSINV | NORMSINV |
| NOT | NO |
| NOW | AHORA |
| NPER | NPER |
| NPV | VNA |
| NUMBERVALUE | VALOR.NUMERO |
| OCT2BIN | OCT.A.BIN |
| OCT2DEC | OCT.A.DEC |
| OCT2HEX | OCT.A.HEX |
| ODD | REDONDEA.IMPAR |
| ODDFPRICE | PRECIO.PER.IRREGULAR.1 |
| ODDFYIELD | RENDTO.PER.IRREGULAR.1 |
| ODDLPRICE | PRECIO.PER.IRREGULAR.2 |
| ODDLYIELD | RENDTO.PER.IRREGULAR.2 |
| OFFSET | DESREF |
| OR | O |
| PDURATION | P.DURACION |
| PEARSON | PEARSON |
| PERCENTILE | PERCENTILE |
| PERCENTILE.EXC | PERCENTIL.EXC |
| PERCENTILE.INC | PERCENTIL.INC |
| PERCENTOF | PORCENTAJEDE |
| PERCENTRANK | PERCENTRANK |
| PERCENTRANK.EXC | RANGO.PERCENTIL.EXC |
| PERCENTRANK.INC | RANGO.PERCENTIL.INC |
| PERMUT | PERMUTACIONES |
| PERMUTATIONA | PERMUTACIONESA |
| PHI | FI |
| PHONETIC | FONETICO |
| PI | PI |
| PIVOTBY | PIVOTARPOR |
| PMT | PAGO |
| POISSON | POISSON |
| POISSON.DIST | POISSON.DIST |
| POWER | POTENCIA |
| PPMT | PAGOPRIN |
| PRICE | PRECIO |
| PRICEDISC | PRECIO.DESCUENTO |
| PRICEMAT | PRECIO.VENCIMIENTO |
| PROB | PROBABILIDAD |
| PRODUCT | PRODUCTO |
| PROPER | NOMPROPIO |
| PV | VA |
| QUARTILE | QUARTILE |
| QUARTILE.EXC | CUARTIL.EXC |
| QUARTILE.INC | CUARTIL.INC |
| QUOTIENT | COCIENTE |
| RADIANS | RADIANES |
| RAND | ALEATORIO |
| RANDARRAY | MATRIZALEAT |
| RANDBETWEEN | ALEATORIO.ENTRE |
| RANK | RANK |
| RANK.AVG | JERARQUIA.MEDIA |
| RANK.EQ | JERARQUIA.EQV |
| RATE | TASA |
| RECEIVED | CANTIDAD.RECIBIDA |
| REDUCE | REDUCE |
| REGEXEXTRACT | REGEXEXTRACT |
| REGEXREPLACE | REGEXREPLACE |
| REGEXTEST | REGEXTEST |
| REGISTER.ID | ID.REGISTRO |
| REPLACE | REEMPLAZAR |
| REPLACEB | REEMPLAZARB |
| REPT | REPETIR |
| RIGHT | DERECHA |
| RIGHTB | DERECHAB |
| ROMAN | NUMERO.ROMANO |
| ROUND | REDONDEAR |
| ROUNDDOWN | REDONDEAR.MENOS |
| ROUNDUP | REDONDEAR.MAS |
| ROW | FILA |
| ROWS | FILAS |
| RRI | RRI |
| RSQ | COEFICIENTE.R2 |
| RTD | RDTR |
| SCAN | SCAN |
| SEARCH | HALLAR |
| SEARCHB | HALLARB |
| SEC | SEC |
| SECH | SECH |
| SECOND | SEGUNDO |
| SEQUENCE | SECUENCIA |
| SERIESSUM | SUMA.SERIE |
| SHEET | HOJA |
| SHEETS | HOJAS |
| SIGN | SIGNO |
| SIN | SENO |
| SINH | SENOH |
| SKEW | COEFICIENTE.ASIMETRIA |
| SKEW.P | COEFICIENTE.ASIMETRIA.P |
| SLN | SLN |
| SLOPE | PENDIENTE |
| SMALL | K.ESIMO.MENOR |
| SORT | ORDENAR |
| SORTBY | ORDENARPOR |
| SQRT | RAIZ |
| SQRTPI | RAIZ2PI |
| STANDARDIZE | NORMALIZACION |
| STDEV | DESVEST |
| STDEV.P | DESVEST.P |
| STDEV.S | DESVEST.M |
| STDEVA | DESVESTA |
| STDEVP | STDEVP |
| STDEVPA | DESVESTPA |
| STEYX | ERROR.TIPICO.XY |
| STOCKHISTORY | HISTORIALCOTIZACIONES |
| SUBSTITUTE | SUSTITUIR |
| SUBTOTAL | SUBTOTALES |
| SUM | SUMA |
| SUMIF | SUMAR.SI |
| SUMIFS | SUMAR.SI.CONJUNTO |
| SUMPRODUCT | SUMAPRODUCTO |
| SUMSQ | SUMA.CUADRADOS |
| SUMX2MY2 | SUMAX2MENOSY2 |
| SUMX2PY2 | SUMAX2MASY2 |
| SUMXMY2 | SUMAXMENOSY2 |
| SWITCH | CAMBIAR |
| SYD | SYD |
| T | T |
| T.DIST | DISTR.T.N |
| T.DIST.2T | DISTR.T.2C |
| T.DIST.RT | DISTR.T.CD |
| T.INV | INV.T |
| T.INV.2T | INV.T.2C |
| T.TEST | PRUEBA.T.N |
| TAKE | TAKE |
| TAN | TAN |
| TANH | TANH |
| TBILLEQ | LETRA.DE.TEST.EQV.A.BONO |
| TBILLPRICE | LETRA.DE.TES.PRECIO |
| TBILLYIELD | LETRA.DE.TES.RENDTO |
| TDIST | TDIST |
| TEXT | TEXTO |
| TEXTAFTER | TEXTODESPUÉS |
| TEXTBEFORE | TEXTOANTES |
| TEXTJOIN | UNIRCADENAS |
| TEXTSPLIT | DIVIDIRTEXTO |
| TIME | NSHORA |
| TIMEVALUE | HORANUMERO |
| TINV | TINV |
| TOCOL | TOCOL |
| TODAY | HOY |
| TOROW | TOROW |
| TRANSLATE | TRADUCIR |
| TRANSPOSE | TRANSPONER |
| TREND | TENDENCIA |
| TRIM | ESPACIOS |
| TRIMMEAN | MEDIA.ACOTADA |
| TRIMRANGE | TRIMRANGE |
| TRUE | VERDADERO |
| TRUNC | TRUNCAR |
| TTEST | TTEST |
| TYPE | TIPO |
| UNICHAR | UNICHAR |
| UNICODE | UNICODE |
| UNIQUE | ÚNICO |
| UPPER | MAYUSC |
| VALUE | VALOR |
| VALUETOTEXT | VALORATEXTO |
| VAR | VAR |
| VAR.P | VAR.P |
| VAR.S | VAR.S |
| VARA | VARA |
| VARP | VARP |
| VARPA | VARPA |
| VDB | DVS |
| VLOOKUP | BUSCARV |
| VSTACK | VSTACK |
| WEBSERVICE | SERVICIOWEB |
| WEEKDAY | DIASEM |
| WEEKNUM | NUM.DE.SEMANA |
| WEIBULL | WEIBULL |
| WEIBULL.DIST | DISTR.WEIBULL |
| WORKDAY | DIA.LAB |
| WORKDAY.INTL | DIA.LAB.INTL |
| WRAPCOLS | WRAPCOLS |
| WRAPROWS | WRAPROWS |
| XIRR | TIR.NO.PER |
| XLOOKUP | BUSCARX |
| XMATCH | XMATCH |
| XNPV | VNA.NO.PER |
| XOR | XO |
| YEAR | AÑO |
| YEARFRAC | FRAC.AÑO |
| YIELD | RENDTO |
| YIELDDISC | RENDTO.DESC |
| YIELDMAT | RENDTO.VENCTO |
| Z.TEST | PRUEBA.Z.N |
| ZTEST | ZTEST |
