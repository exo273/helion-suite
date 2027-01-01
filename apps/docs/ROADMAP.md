# Helion Docs · Plan de mejoras

Partimos de la [versión 0.1.0](https://github.com/exo273/helion-docs/commit/a7bdb81bf2ecfd038700931f73f5d90540917d73). Las versiones siguientes son propuestas. Cada casilla describe un resultado que se pueda verificar. Al completarla, enlazar la prueba o el documento de ejemplo correspondiente.

[Atajos y alcance de RC3](ATAJOS.md)

**Versión actual · 1.0.0-rc.6.** [Resultados de la RC1](VALIDACION.md). Falta el intercambio directo en Microsoft Word de escritorio antes de declarar la 1.0 estable.

## 0.1.0 · Base disponible

- [x] Editar en páginas físicas con nueve papeles, medidas personalizadas, márgenes, orientación y saltos automáticos y manuales. [Paginación](src/layout.rs)
- [x] Aplicar formato parcial, títulos, alineación, sangrías, listas sencillas, tablas básicas e imágenes en bloque. [Editor](src/editor.rs)
- [x] Abrir DOCX, guardar una copia, imprimir, exportar PDF y recuperar borradores. [Archivos](src/files.rs)
- [x] Comprobar el intercambio de [Bienvenida](Bienvenida.docx) con LibreOffice Writer. La verificación directa en Microsoft Word sigue pendiente.

## 0.1.1 · Evitar pérdidas al guardar

- [x] Detectar secciones múltiples, dibujos flotantes, campos, revisiones, comentarios y otros elementos que se simplifican u omiten. Mostrar el resultado al abrir y antes de exportar una copia. [Lector DOCX](src/word.rs)
- [x] Conservar las imágenes de un párrafo al dividirlo, unirlo o pegarlo. Cada imagen tiene su propia posición. [Modelo](src/model.rs)
- [x] Impedir que dos ventanas guarden sobre el mismo destino sin aviso. Detectar cambios externos y ofrecer recargar o guardar otra copia.
- [x] Mostrar los borradores pendientes al iniciar, con nombre, hora y vista previa. Conservarlos si se cancela el guardado o falla la escritura.

[Pruebas de guardado y recuperación](src/files.rs) · [Imágenes y DOCX](src/tests.rs) · [Avisos](src/word.rs)

**Prueba de salida.** Abrir un documento con dos imágenes juntas y un comentario, editarlo y simular una interrupción. Recuperar el borrador, comprobar los avisos y verificar que el original conserva exactamente sus bytes.

## 0.2 · Escritura cotidiana y revisión

- [x] Mantener la columna visual del cursor con ↑ y ↓. Extender la selección con Mayús o arrastrando más allá del borde entre páginas.
- [x] Añadir corrector ortográfico local con idioma por documento, sugerencias, ignorar y diccionario personal, siguiendo el flujo de Notes.
- [x] Buscar sin distinguir mayúsculas, filtrar por palabra completa y mostrar coincidencias. Permitir reemplazar dentro de la selección y deshacerlo en un paso.
- [x] Pegar texto enriquecido desde otras aplicaciones y ofrecer pegar sin formato. Conservar enlaces y añadir Ctrl+K para editarlos.
- [x] Mostrar los atajos en la cinta y permitir buscarlos con F1, como en Slides. [Teclado](src/input.rs)

[Pegado HTML](src/paste.rs) · [Revisión y búsqueda](src/review.rs) · [Ortografía](src/spell.rs) · [Navegación](src/input.rs)

**Prueba de salida.** Pegar texto con tildes, enlaces y negritas desde otra aplicación. Corregir una palabra, reemplazar solo en una selección y comprobar el resultado tras guardar y reabrir.

## 0.3 · Secciones y composición de página

- [x] Admitir saltos de sección continuos y de página siguiente. Conservar papel, orientación y márgenes por sección al abrir, editar, imprimir y exportar.
- [x] Personalizar encabezados, pies y numeración por sección, con primera página distinta, pares e impares y reinicio de numeración.
- [x] Añadir regla, tabuladores, sangría francesa, espacio antes y después, columnas y marcas de formato visibles.
- [x] Controlar líneas viudas y huérfanas, mantener párrafos juntos y evitar que un título quede solo al pie de página.

[Ejemplo DOCX](Secciones.docx) · [PDF de referencia](Secciones.pdf) · [Pruebas de secciones y paginación](src/tests.rs)

**Prueba de salida.** Crear una portada Carta sin número, dos páginas A4 numeradas y un anexo Legal horizontal. Medir cada hoja del PDF y comprobar las secciones del DOCX al reabrirlo.

## 0.4 · Estilos, listas y plantillas

- [x] Crear y editar estilos de párrafo y carácter con herencia. Actualizar los párrafos vinculados sin borrar énfasis locales.
- [x] Crear listas multinivel, reiniciar o continuar numeración y cambiar de nivel con Tab y Mayús+Tab.
- [x] Añadir una galería visual de plantillas para informes, cartas, contratos y trabajos universitarios. Guardar plantillas propias.

[Contrato DOCX](Contrato.docx) · [PDF](Contrato.pdf) · [Pruebas](src/tests.rs) · [Plantillas](src/templates.rs)

Verificado con LibreOffice Writer. Sigue pendiente la comprobación en Microsoft Word de escritorio.

**Prueba de salida.** Cambiar el estilo de todos los títulos de un contrato y conservar la numeración 1, 1.1, 1.2 y 2 después del intercambio con Word.

## 0.5 · Tablas

- [x] Representar filas y celdas de forma independiente, con varios párrafos por celda. Intro crea un párrafo y Tab en la última celda añade una fila.
- [x] Ajustar anchos y alturas arrastrando. Insertar, eliminar, combinar en horizontal, dividir y distribuir celdas.
- [x] Repetir encabezados al cambiar de página y elegir si se puede dividir una fila.
- [x] Incorporar la galería de estilos de Slides, con vista previa, fondos, texto por zona, bordes y estilos personalizados con nombre.

**Prueba de salida.** Editar una tabla de tres páginas con columnas desiguales, una celda combinada y encabezado repetido. Comparar la vista del editor, el DOCX reabierto y el PDF.

[Tabla DOCX](Tablas.docx) · [PDF](Tablas.pdf) · [Edición](src/table.rs) · [Galería](src/table_style.rs) · [Pruebas](src/tests.rs)

La muestra de 54 filas usa alturas mínimas de 32 puntos. Docs y Writer repiten el encabezado y terminan las páginas en P-19, P-39 y P-52. El DOCX guardado de nuevo en Writer se abrió en Docs conservando las tres páginas, la combinación horizontal y las proporciones de columna. Falta comprobarlo en Microsoft Word de escritorio.

## 0.6 · Imágenes y objetos

- [x] Insertar varias imágenes en línea, redimensionar con tiradores, recortar, reemplazar y añadir texto alternativo.
- [x] Elegir anclaje y ajuste de texto. Conservar proporciones y posición al cambiar márgenes.
- [x] Añadir formas, cuadros de texto y gráficos con selectores visuales y reutilizar los controles de Slides donde resulte viable.

**Prueba de salida.** Mover una foto con texto alrededor, añadir un pie y cambiar de A4 a Carta. Verificar que ningún objeto tape texto ni desaparezca al guardar.

[Informe DOCX](Objetos.docx) · [PDF](Objetos.pdf) · [Objetos](src/objects.rs) · [Formas](src/shapes.rs) · [Pruebas](src/tests.rs)

Comprobado con una fotografía local en A4 y Carta, con márgenes de 72 y 88 puntos. Writer conservó los tres objetos del informe y el texto alternativo al guardar de nuevo el DOCX. Los gráficos, formas y recuadros se intercambian como imágenes con datos de edición propios de Docs. Falta la comprobación directa en Microsoft Word.

## 0.7 · Documentos largos y referencias

- [x] Navegar por títulos desde la barra lateral, contraer apartados en el esquema y reordenarlos con su contenido.
- [x] Generar un índice actualizable, marcadores, referencias cruzadas y pies numerados para figuras y tablas.
- [x] Añadir notas al pie y al final, citas y bibliografía.
- [x] Exportar a PDF con enlaces internos, marcadores e índice navegable.

**Prueba de salida.** Insertar un capítulo al principio de una memoria de 50 páginas. Actualizar el índice, las referencias y las notas y seguir los enlaces desde el PDF.

[Cuaderno de campo DOCX](Memoria.docx) · [PDF navegable](Memoria.pdf) · [Referencias](src/refs.rs) · [Pruebas](src/tests.rs)

La prueba parte de 50 páginas. Al insertar un capítulo, el destino final pasa a la página 51 y la primera nota anterior pasa a ser la segunda. Los 13 destinos del esquema aparecen en el PDF. Writer abrió las 51 páginas y conservó las dos notas, el marcador final y el enlace al volver a guardar. Falta la comprobación directa en Microsoft Word.

## 0.8 · Revisión compartida

- [x] Importar y editar comentarios anclados con autor, fecha, respuestas y estado resuelto.
- [x] Registrar inserciones y eliminaciones. Mostrar original, marcas y versión final. Aceptar o rechazar cambios de uno en uno o en bloque.
- [x] Consultar versiones locales y restaurar una copia sin destruir la actual.

**Prueba de salida.** Intercambiar un DOCX con dos revisores, responder un comentario y aceptar solo una modificación. Comprobar en Word que las demás siguen pendientes.

**Validación en Linux.** [Ejemplo con dos revisores](Revision.docx) guardado por LibreOffice Writer y reabierto en Helion. Se conservaron el hilo resuelto, su respuesta y las dos marcas pendientes. La verificación en Microsoft Word de escritorio queda pendiente. El seguimiento abarca texto ordinario.

## 0.9 · Rendimiento, accesibilidad e idiomas

- [x] Medir apertura, escritura, desplazamiento, memoria y exportación en documentos de 10, 100 y 300 páginas. Recalcular desde el párrafo editado hasta que se estabilice la paginación.
- [x] Exponer al lector de pantalla el texto, el cursor, la selección y las celdas. Completar una sesión de edición sin ratón.
- [x] Incorporar el selector de idiomas de la suite, con español predeterminado y traducciones de la interfaz y la ayuda.
- [x] Revisar la cinta, los diálogos y las miniaturas en claro y oscuro, con escalas de 100 %, 150 % y 200 %.

**Prueba de salida.** Publicar las mediciones antes y después en el mismo equipo. Comprobar que escribir en la última página no recompone innecesariamente las anteriores.

**Alcance verificado.** [Mediciones y condiciones](RENDIMIENTO.md). Se comprobó la interfaz de accesibilidad de GTK, la edición con teclado y la navegación entre celdas. La prueba al 150 % amplía la tipografía. La candidata 1.0 añade una prueba real en el compositor Wayland al 150 %. Falta probar Orca. Los idiomas cubren la cinta y la ayuda de atajos, con traducción parcial en diálogos especializados.

## 1.0 · Validación de compatibilidad y distribución

- [x] Mantener ejemplos de prueba creados en Word, Writer y Docs. Registrar por función qué se conserva, se simplifica o se omite.
- [ ] Verificar en Microsoft Word de escritorio que los DOCX abren sin reparación. Editarlos allí, volver a abrirlos en Docs y comparar contenido, estilos, objetos y paginación con las mismas fuentes.
- [x] Automatizar las pruebas y el empaquetado nativo y Flatpak. Probar instalación limpia, actualización y recuperación en Wayland y X11.
- [x] Documentar las limitaciones restantes y distinguir la compatibilidad DOCX del soporte futuro para DOC binario, ODT y documentos cifrados.

**Prueba de salida.** Adjuntar los resultados de intercambio y distribución a la versión candidata. Cualquier pérdida de contenido sin aviso bloquea la entrega.

## Comprobaciones en cada versión

1. Ejecutar `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` y `cargo test --locked`. Añadir una prueba por cada fallo corregido.
2. Probar con un archivo externo real mediante `EXTERNAL_DOCX`. Sin esa variable, la prueba usa el ejemplo incluido y no acredita intercambio externo. [Pruebas](src/tests.rs)
3. Abrir, editar, deshacer, rehacer, guardar una copia, cerrar y reabrir. Comparar el texto y los objetos, además del número de páginas.
4. Comprobar los tamaños físicos del PDF, los saltos manuales y el ajuste automático al cambiar márgenes y zoom.
5. Actualizar el [README](README.md) y marcar únicamente las casillas verificadas.

## Después de la base local

- [ ] Explorar sincronización opcional con Nextcloud, conflictos entre equipos y edición sin conexión.
- [ ] Evaluar integración con agentes mediante MCP, con permisos por documento y vista previa de cambios.
- [ ] Estudiar el intercambio de contenido con Notes y Slides sin convertir texto editable en imágenes.
