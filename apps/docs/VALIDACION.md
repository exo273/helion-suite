# Helion Docs 1.0.0-rc.1

**Estado de la candidata** · Linux x86-64. Falta verificar la apertura sin reparación y la edición en Microsoft Word de escritorio. Importar un ejemplo que guarda Word y validarlo en Helion cubre solo una dirección del intercambio.

## Corpus de pruebas

La prueba `release_corpus` abre cada documento, añade texto, deshace y rehace, comprueba la copia serializada en memoria, guarda en una ruta temporal y vuelve a abrir. Verifica texto, posiciones, descripciones y bytes PNG de las imágenes, recuentos de comentarios y cambios y páginas del documento editado. Las páginas se comparan dentro de Helion en el mismo equipo.

| Archivo | Procedencia y función | Páginas | Resultado |
| --- | --- | ---: | --- |
| [Word16](fixtures/Word16.docx) | Microsoft Office Word 16, tablas anidadas | 1 | Conserva cada fragmento una vez. La tabla interna se aplana con aviso. |
| [Writer](fixtures/Writer.docx) | Writer, texto en español | 1 | Conserva párrafos, eñes y tildes. |
| [Bienvenida](Bienvenida.docx) | Docs, encabezados y tabla | 2 | Pasa también por Writer. |
| [Contrato](Contrato.docx) | Docs, estilos y listas | 1 | Se recuperan texto y estilos comprobados. Las listas complejas pueden simplificarse. |
| [Memoria](Memoria.docx) | Docs, índice, citas y notas | 51 | Se comprueba el texto visible. Otro editor puede convertir referencias dinámicas en texto. |
| [Objetos](Objetos.docx) | Docs, tres imágenes | 1 | Conserva las tres imágenes. Otros editores pueden descartar los datos de edición de formas y gráficos. |
| [Revision](Revision.docx) | Docs, dos revisores | 1 | Writer conserva la respuesta, el estado resuelto y los cambios pendientes comprobados. |
| [Secciones](Secciones.docx) | Docs, papel y orientación | 4 | Conserva tamaños y saltos probados. Word puede redistribuir líneas. |
| [Tablas](Tablas.docx) | Docs, filas y estilos | 3 | Conserva contenido. Se simplifican combinaciones verticales y estilos de terceros. |

Word16 es el archivo sin modificar `features/steps/test_files/blk-paras-and-tables.docx` del [paquete python-docx 1.2.0](https://pypi.org/project/python-docx/1.2.0/) con [licencia MIT](fixtures/LICENSE-python-docx). La propiedad Application indica Microsoft Office Word y AppVersion indica 16.0000. El segundo ejemplo se generó en LibreOfficeDev 26.8 a partir de texto independiente. Los otros siete se volvieron a guardar con Writer en un perfil temporal antes de ejecutar sus pruebas específicas.

## Límites y protección de datos

- Se conserva el texto visible de los controles de contenido compatibles, sin su comportamiento interactivo. Los guiones opcionales y no separables se importan como caracteres Unicode.
- Las macros se omiten. Los objetos incrustados, fórmulas, símbolos especiales, imágenes vinculadas y movimientos de revisiones pueden cambiar u omitirse. Helion advierte sobre los casos detectados. Algunas diferencias de formato solo se ven al comparar los documentos.
- Si una parte XML comprobada está dañada, se detiene la importación. La verificación al guardar se refiere al DOCX del editor y compara el modelo importado con su copia. No comprueba igualdad visual, todos los metadatos ni la identidad binaria de las imágenes en cada guardado. La prueba del corpus sí compara sus PNG.
- DOC binario, ODT y documentos cifrados requieren conversión externa. Un contenedor binario de Office puede corresponder a DOC o a un paquete cifrado.

## Pruebas y paquetes

El ejecutable de [empaquetado en Rust](tools/release.rs) ejecuta formato, Clippy, pruebas, tres tamaños de rendimiento y siete conversiones en Writer. Se comprobaron 63 pruebas distintas contando las gráficas y las que requieren archivos externos. El Flatpak se construye con GNOME Platform 51. Usa los portales de archivos y no solicita acceso general al directorio personal.

En perfiles temporales se probaron instalación nativa limpia y actualización desde 0.9.0 conservando un archivo local modificado. Se comprobó el arranque con un DOCX y se ejecutaron recuperación de borradores, teclado y capturas en claro y oscuro en X11 con Xvfb y Wayland con GNOME Shell al 150 %. Para Flatpak se verificaron instalación y actualización en un repositorio de usuario aislado y la versión en el entorno de ejecución. La recuperación gráfica se probó con el ejecutable de pruebas de GTK. Queda pendiente una sesión completa con Orca.

Para repetir las pruebas gráficas, ejecuta `cargo test --locked --no-run` y conserva la ruta del ejecutable de pruebas que muestra Cargo. Compila el controlador con `rustc --edition 2024 tools/desktop.rs -o target-desktop`. En cada sesión gráfica aislada ejecuta `./target-desktop RUTA_BINARIO_ANTERIOR dist/helion-docs RUTA_EJECUTABLE_PRUEBAS`. El controlador imprime la ruta temporal de las capturas.

## Validación pendiente en Windows

1. Instalar las mismas fuentes de la máquina Linux y anotar la versión de Word. Abrir copias de los siete DOCX de Helion. Registrar cualquier reparación o advertencia.
2. Comparar tamaños de papel, páginas, encabezados, vínculos, tablas, objetos y notas con los PDF de referencia disponibles. Registrar las diferencias de fuentes.
3. Editar un párrafo y un estilo en cada copia. En Revision, responder al hilo y aceptar una sola marca. Guardar los archivos en otra carpeta.
4. Reabrirlos en Helion y cotejar texto, estilos, imágenes, comentarios, marcas restantes y paginación. Adjuntar los resultados antes de etiquetar la versión estable. Una pérdida de contenido sin aviso bloquea la publicación estable.
