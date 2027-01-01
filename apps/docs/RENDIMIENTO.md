# Mediciones de Helion Docs 0.9

Mismo equipo Linux x86-64, Intel Xeon E5-2650 v2 a 2,60 GHz. Se utilizó el perfil de pruebas de Cargo sin optimización, una ejecución por tamaño en procesos separados. En cada casilla se muestra **0.8 → 0.9**. Son observaciones puntuales y las diferencias pequeñas pueden deberse a variabilidad de la máquina.

| Páginas | Apertura (ms) | Edición por carácter (ms) | Pintado por página (ms) | PDF (ms) | Pico RSS (KiB) |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 10 | 61,67 → 44,45 | 12,60 → 0,29 | 1,321 → 1,468 | 7,95 → 8,51 | 47 916 → 48 516 |
| 100 | 229,28 → 231,82 | 121,20 → 0,99 | 0,947 → 0,739 | 70,09 → 67,68 | 64 352 → 58 180 |
| 300 | 629,70 → 635,13 | 362,81 → 2,48 | 0,699 → 0,691 | 202,37 → 202,22 | 107 972 → 82 968 |

## Qué se midió

- Cada DOCX sintético tiene ocho párrafos de texto por página y saltos explícitos entre páginas. Apertura incluye lectura y primera composición.
- Edición es la media de diez inserciones consecutivas al final del documento, incluyendo historial y composición. El tiempo hasta ver la tecla en pantalla incluye además GTK, accesibilidad y dibujo.
- El recorrido simula el desplazamiento buscando cada página por su coordenada vertical y pintándola en Cairo. No mide la fluidez del compositor de escritorio.
- PDF mide exportación en memoria. El pico del proceso se lee de VmHWM tras exportar e incluye la preparación de datos.
- El caso de 300 páginas baja a un solo párrafo recompuesto por pulsación. Los documentos complejos mantienen la ruta completa descrita en el [README](README.md). La prueba incremental compara líneas, coordenadas y páginas con una composición nueva después de editar texto en dos columnas.

## Reproducir

```sh
cargo test --locked incremental_pages_match_full
for n in 10 100 300; do
    DOCS_PAGES=$n cargo test --locked benchmark_pages -- --ignored --nocapture
done
```

La referencia usa el código de 79ef741 con la misma prueba benchmark_pages de [src/tests.rs](src/tests.rs), omitiendo la aserción sobre el contador recomposed añadido en 0.9.

## Interfaz

Se ejecutaron keyboard_and_accessibility y visual_matrix en Xvfb con renderizado Cairo. Se revisaron temas claro y oscuro, la cinta, las miniaturas y el diálogo de idioma. Se usaron escala GTK 1 con español, escala tipográfica 1,5 con alemán y escala GTK 2 con inglés. La matriz genera capturas en el directorio indicado por DOCS_SHOTS. El modo de 150 % aproxima el aumento de texto y queda pendiente la comprobación del escalado fraccional de Wayland.

![Vista compacta al 200 %](compacta.png)
