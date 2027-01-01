# Helion Sheets RC23.2 · Mediciones y compatibilidad

[Español](README.es.md) · [English](README.md) · [Resultados CSV](benchmarks/rc23.2.csv) · [Informe de compatibilidad](COMPATIBILITY.md)

## Tiempo de cálculo

Se midió el código de [a47850b](https://github.com/exo273/helion-sheets/commit/a47850b) en Linux x86_64, con un Intel Xeon E5-2650 v2 a 2,60 GHz y Rust 1.101.0. Se usó el perfil de pruebas de Cargo con la configuración del [proyecto](Cargo.toml), que optimiza IronCalc a nivel 2. Los tiempos corresponden a Sheets en ese entorno. No se comparó la velocidad con Microsoft Excel ni se midió la interfaz gráfica.

La [prueba de importación](src/files.rs) crea en memoria una cabecera y 25.000 filas de cuatro columnas. Cada fila termina en una multiplicación como `=B2*C2`. El resultado de la última fila debe ser 6 antes y después de volver a abrir la copia XLSX.

| Columna del CSV | Qué mide | Mediana de 10 ejecuciones |
| --- | --- | ---: |
| `csv_import_ms` | Importación del texto UTF-8, carga del modelo y cálculo inicial | 346,71 ms |
| `recalc_ms` | Segunda evaluación del mismo libro sin editar entradas | 10,90 ms |
| `snapshot_ms` | Preparación de la copia en memoria, sin serializar | 12,94 ms |
| `xlsx_decode_ms` | Lectura del XLSX desde memoria y preparación del modelo | 884,25 ms |

No se suman las fases. La generación del CSV, la serialización del XLSX y la lectura o escritura de archivos quedan fuera de los intervalos medidos. La prueba no predice el tiempo de un libro con búsquedas, gráficos o dependencias complejas.

### Repetir la medición

Desde la raíz del repositorio, con las dependencias ya descargadas, ejecuta en Bash el siguiente bloque. Descarta la primera ejecución y toma los cuatro tiempos de la línea que empieza por `100004 celdas`. Para cada columna se ordenan los diez valores y se promedian los dos centrales antes de redondear.

```bash
for run in {0..10}; do
  echo "run $run"
  cargo test --locked --offline files::tests::large_import -- --exact --nocapture || break
done
```

## Coincidencia de resultados con Excel

El [auditor](src/audit.rs) compara las celdas de fórmula con un resultado almacenado en el archivo original. Se hicieron dos pasadas, una al abrir y otra tras guardar y reabrir una copia en memoria. Ambas dieron los mismos recuentos. Cada celda cuenta una sola vez por pasada, aunque varias usen la misma función. Se comprueba el tipo y para los números se acepta una diferencia absoluta de hasta `1e-12 × max(1, abs(valor esperado))`.

| Muestra | Perfil de separadores | Coincidencias por pasada | Diferencias |
| --- | --- | ---: | ---: |
| 14 libros públicos de Apache POI | Automático | 8.670 / 8.670 | 0 |
| Los mismos 14 libros | Punto decimal | 8.670 / 8.670 | 0 |
| Los mismos 14 libros | Coma decimal | 8.659 / 8.670 | 11 |
| Un libro privado de costeo | Automático | 16.649 / 16.649 | 0 |

El total automático de 25.319 incluye el libro privado, que no se distribuye. Los archivos públicos figuran en el [inventario de muestras](COMPATIBILITY.md#comparación-con-libros-públicos). Las [once diferencias regionales](COMPATIBILITY.md#separadores-por-libro) proceden de un mismo libro. Los valores almacenados pueden estar desactualizados. Esta comparación no ejecuta Excel en directo.

Para repetir la parte pública con las 14 muestras en una carpeta, sustituye la ruta y ejecuta los comandos en una terminal sin variables de auditoría previas. El diagnóstico puede imprimir valores del libro.

```bash
export SHEETS_AUDIT=/ruta/a/las/14/muestras
export SHEETS_AUDIT_PRECISE=1
for pass in direct reload; do
  if [ "$pass" = reload ]; then export SHEETS_ROUNDTRIP=1; fi
  cargo test --locked audit::compare_books -- --ignored --nocapture
  SHEETS_AUDIT_US=1 cargo test --locked audit::compare_books -- --ignored --nocapture
  SHEETS_AUDIT_COMMA=1 cargo test --locked audit::compare_books -- --ignored --nocapture
done
```

### Cobertura, pronósticos y apertura en Excel

- **Catálogo.** Hay casos locales para 509 de 524 nombres del [índice revisado](COMPATIBILITY.md#índice-de-funciones-del-motor). El 97,14 % describe cobertura de nombres. No mide todas las combinaciones de argumentos ni la fidelidad de los archivos.
- **ETS.** Se revisaron por separado 96 celdas de cinco libros utilizados para ajustar el motor. En 33 pronósticos directos, ninguno coincidió dentro de la tolerancia estricta. La diferencia porcentual absoluta media fue del 0,6925 % y la máxima del 3,3458 %. El [desglose](COMPATIBILITY.md#rc23--comparación-ets) separa pronósticos, intervalos y estadísticas. La comparación no mide el acierto frente a observaciones futuras.
- **Excel para la Web.** Las pruebas manuales de RC23.1 y RC23.2 cubrieron cinco ejemplos. En Ampliación se conservaron los siete subtotales y el total de 4.520 al reabrir. La [prueba de fechas mixtas](COMPATIBILITY.md#rc232--origen-con-fechas-mixtas) documenta el caso de 611 registros. Queda pendiente comprobar estos flujos en Excel de escritorio.
