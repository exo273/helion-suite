# Helion Slides · Plan de mejoras

Punto de partida — [0.2.0](https://github.com/exo273/helion-slides/commit/7d6abd47f1d845d29ac4422abc0c2aa0339aec16). Las versiones siguientes son propuestas. Cada casilla representa un resultado que se puede probar.

La versión actual permite crear, guardar y presentar en local. Ya tiene cinta, miniaturas, temas, diseños, notas, tablas, gráficos multiserie, herramientas de presentación y exportación. La 1.0 RC4 supera 41 pruebas generales y cinco específicas. La compatibilidad con PowerPoint de escritorio sigue pendiente de verificación.

## 0.2.1 · Correcciones incluidas en 0.3.0

- [x] **Pegado entre aplicaciones.** Copiar una forma, copiar después texto en otra aplicación y pegar en Slides debe insertar el texto más reciente. Duplicar tampoco debe reemplazar el portapapeles. [Código](src/tools.rs)
- [x] **Recuperación al abrir desde Archivos.** Con una copia pendiente, abrir otro archivo y descartar la recuperación debe abrir el archivo solicitado. Si se recupera el trabajo, ofrecer guardarlo antes de continuar. [Código](src/files.rs)
- [x] **Diapositivas ocultas.** Indicar cuántas hay y ofrecer incluirlas o excluirlas en PDF, folletos e imágenes por lote. Comprobar también Inicio y Fin al presentar. [Exportación](src/files.rs) y [presentación](src/show.rs)
- [x] **Grupos.** Al duplicar dos grupos conectados, conservar los grupos y conectores internos con identificadores independientes de los originales. [Código](src/tools.rs)

## 0.3 · Escribir directamente sobre la diapositiva

- [x] Doble clic para colocar el cursor en la palabra elegida. Escribir con un cuadro seleccionado inicia la edición. Esc cancela y un clic fuera confirma.
- [x] Aplicar negrita, cursiva, subrayado, color, resaltado, tamaño y enlaces a una selección parcial. Reflejar el formato activo en Inicio.
- [x] Editar viñetas y numeración por párrafo con sangría, Tab y Mayús+Tab. Mantener el corrector y las sugerencias en el lienzo.
- [x] Conservar el formato parcial al deshacer, rehacer, guardar, presentar y exportar a PDF y PPTX. Abrir archivos anteriores sin convertirlos manualmente.

**Prueba de salida.** En la plantilla Bienvenida, destacar solo «Slides», editar a 150 % de zoom y comparar el resultado tras reabrir y exportar. El cursor y el texto deben coincidir con la posición del ratón.

## 0.4 · Manipular objetos con precisión

- [x] Ocho tiradores de tamaño, control de rotación y ajuste proporcional para fotografías. Respetar la rotación al seleccionar.
- [x] Panel de capas a la derecha con nombre, visibilidad, bloqueo y reordenación. Añadir subir o bajar una posición.
- [x] Alinear a cada borde, al centro o a la selección. Mostrar distancias al distribuir objetos.
- [x] Pegar capturas e imágenes desde el sistema, arrastrar archivos desde Archivos y recortar con un marco desplazable.

**Prueba de salida.** Construir una cuadrícula de imágenes, recortar una sin deformarla y mover un grupo sin perder los conectores.

## 0.5 · Patrón visual y plantillas

- [x] Editor del patrón con marcadores de título, texto, imagen, pie, logo y número. Distinguir propiedades heredadas de cambios locales.
- [x] Cambiar el diseño de una diapositiva existente sin perder contenido. Restablecer el diseño y deshacer el cambio.
- [x] Galería de temas y plantillas con miniaturas, previsualización y variantes.
- [x] Vista de clasificador para seleccionar, mover y duplicar varias diapositivas o secciones completas.

**Prueba de salida.** Verificado el cambio de logo y tipografía en veinte diapositivas más una portada independiente, con guardado nativo y relectura del PPTX en Slides. [Pruebas](src/design.rs) · [Ejemplo](assets/Patron.mslide)

## 0.6 · Animaciones y presentación

- [x] Panel de animaciones con arrastre, varios efectos por objeto, duración y retraso independientes de la transición.
- [x] Sincronizar «Con la anterior» y «Después de la anterior». Previsualizar la secuencia y retroceder un paso.
- [x] Mostrar al orador la etapa de animación que ve el público. Elegir e intercambiar monitores y recuperar la vista al desconectar el proyector.
- [x] Ensayar tiempos, pausar el cronómetro y saltar mediante miniaturas sin proyectar las notas.

**Verificación.** Se probaron dos salidas virtuales independientes en GNOME Wayland, el intercambio, el retroceso y la desconexión de una salida. La ventana del público contiene solo el lienzo. La prueba gráfica se ejecuta en una sesión dedicada con `cargo test dual_output -- --ignored`. [Secuencias](src/animation.rs) · [Presentación](src/show.rs)

- [ ] Repetir la prueba con un proyector físico y un pasador USB. Av Pág y Re Pág se comprobaron mediante eventos de teclado.

## 0.7 · Tablas, gráficos y multimedia

- [x] Editar celdas directamente, pegar rangos desde Calc, ajustar filas y columnas, combinar en vertical y aplicar bordes individuales.
- [x] Admitir varias series, leyenda, ejes, unidades, etiquetas y gráficos apilados. Avisar al superar el límite actual de 80 filas.
- [x] Elegir entre enlazar o incluir audio y vídeo en el archivo. Añadir reproducción dentro del lienzo, inicio automático y reparación de enlaces rotos.

**Prueba de salida.** Transportar un archivo con vídeo incluido a otro equipo sin acceso a la ruta original y editar un gráfico de dos series.

**Verificación de 0.7.0.** [Datos.mslide](assets/Datos.mslide) reprodujo el vídeo en una sesión aislada tras retirar el original. Se editó el gráfico de dos series y se verificaron los valores exportados a PPTX con LibreOffice Impress. Se probó el pegado de datos tabulados exportados por Calc. Falta repetir el traslado en otro equipo físico.

## 0.8 · Intercambio con PowerPoint e Impress

- [x] Mostrar al importar un informe por diapositiva de fuentes sustituidas, objetos incompatibles y elementos convertidos en imágenes.
- [x] Conservar patrones, diseños, grupos, recortes, degradados y efectos compatibles en PPTX. Evitar que una segunda exportación duplique elementos del patrón.
- [x] Mantener tablas y gráficos editables en ODP.
- [x] Comparar archivos creados en PowerPoint, Impress y Slides al abrir, editar, guardar y volver a abrir. Registrar diferencias en texto, geometría, notas y reproducción.

**Prueba de salida.** Publicar una matriz de compatibilidad por función con aplicaciones y versiones realmente probadas. Distinguir fidelidad visual de editabilidad.

**Resultados de 0.8.0.** [Matriz de compatibilidad](COMPATIBILIDAD.md) y [prueba reproducible](tests/intercambio.sh). Se usaron un archivo creado en PowerPoint 16, conversiones de Impress y originales de Helion. Sigue pendiente verificar la aplicación de escritorio de Microsoft. Los patrones externos complejos y los efectos avanzados tienen límites descritos en la matriz.

## 0.9 · Trabajo diario y preparación de 1.0

- [x] Varias presentaciones abiertas, recientes, búsqueda y reemplazo, historial y recuperación independiente por documento.
- [x] Medir apertura, edición, memoria y guardado con 100 diapositivas y fotografías grandes. Evitar bloqueos durante exportaciones largas y permitir cancelarlas.
- [x] Revisar cobertura de traducciones, navegación por teclado, etiquetas AT-SPI, contraste y escalado fraccionario.
- [ ] Completar una sesión con lector de pantalla y voz y la revisión lingüística por hablantes de cada idioma.
- [x] Probar instalación limpia y actualizaciones en Wayland y X11. Preparar paquete Flatpak y documentación de respaldo.

### Verificación de 0.9.0

- Se revisaron las 311 claves de los 13 catálogos además del español de origen. AT-SPI expuso los nombres de los controles de apertura, guardado, deshacer y notas. Se comprobó el tema claro y el oscuro en escritorios virtuales X11 al 100 % y GNOME Wayland al 150 %.
- La instalación limpia y la actualización desde 0.8 conservaron una plantilla modificada. El paquete Flatpak se instaló en un directorio de prueba independiente y se abrió con GNOME Platform 51. [Respaldo](RESPALDO.md).
- La prueba [de ventanas](tests/ventanas.sh) abre dos copias de Bienvenida, evita abrir dos veces la misma ruta, deshace, rehace, guarda y comprueba los borradores independientes. Se comprobó la cancelación de una exportación PDF en curso con un destino existente.
- La prueba hundred_slides usó 100 diapositivas y diez inserciones de la misma foto JPEG de 3440 × 1440. La última ejecución midió 345 ms de lectura, 24 ms para 100 ediciones de notas con historial, 119 ms de guardado y 150 MiB de memoria residente máxima del proceso. Mide el modelo sin interfaz ni decodificación de imágenes. El ZIP pasó de 18,9 a 25,7 MB. La primera medición con compresión tardó 11,25 s en guardar. Para repetir, define SLIDES_PHOTO con la ruta del JPEG y ejecuta la prueba ignorada library::hundred_slides. Se compiló el binario de pruebas con opt-level=2 y las dependencias del perfil de pruebas.

## 1.0.0-rc.1 · Estabilidad y presentación

- [x] Resguardar los arrastres si otro comando cambia los objetos. Validar geometría, estilos y transiciones antes de renderizar. Limitar la caché de fotos decodificadas a 20 entradas y 128 MiB por hilo, sin retener los originales.
- [x] Agrupar comandos de la cinta en un menú cuando falta ancho, mostrar el formato de notas activo y traducir los nuevos controles en los 13 catálogos.
- [x] Comparar tres transiciones con [la prueba de composición](tests/gpu.sh) sobre la plantilla Datos. En la Radeon RX 580 con Wayland, 60 fotogramas de 1920 × 1080 fuera de pantalla con lectura de píxeles tardaron 1,13 s frente a 0,57 s al reutilizar texturas en Vulkan y 1,05 s frente a 0,52 s en OpenGL. Con Cairo tardaron 0,64 s frente a 0,79 s, por lo que se conserva el dibujo directo. Estas cifras incluyen preparar las texturas y no miden la frecuencia del monitor. La prueba compara también los píxeles a mitad de cada efecto.
- [x] Repetir el intercambio con LibreOffice, la recuperación entre ventanas, la presentación en dos monitores virtuales y el ensayo con 100 diapositivas.
- [ ] Antes de declarar estable la 1.0, revisar archivos en PowerPoint de escritorio y ensayar con un proyector físico. Queda pendiente la revisión con lector de pantalla y hablantes nativos.

## 1.0.0-rc.2 · Galerías visuales

- [x] Ampliar de 6 a 28 formas con previsualizaciones agrupadas y nombres accesibles en los 14 idiomas de la interfaz.
- [x] Previsualizar los cuatro tipos de gráfico y los cinco estilos con la paleta de la diapositiva.
- [x] Comprobar los 28 tipos y la posición vertical al reabrir MSLIDE, PPTX y ODP con `cargo test editable_shapes_roundtrip`. Con la variable SLIDES_SHAPE_TEST se puede indicar un directorio de salida vacío para inspeccionar los tres archivos. Se revisaron las exportaciones en LibreOffice Impress.

## 1.0.0-rc.3 · Materiales y galerías

- [x] Seis materiales para formas y gráficos. Vista previa con ángulo, profundidad, sombra e iluminación. Cuatro paletas para gráficos y dos modelos con relieve.
- [x] Galería de degradados, demostraciones de movimiento en la cinta y diagramas para alinear y distribuir.
- [x] La prueba `materials_and_editable_charts` reabre la plantilla nativa, genera PNG y PDF y verifica que los anillos mantengan sus datos en PPTX y ODP. Con SLIDES_FINISH_TEST se puede indicar un directorio vacío para inspeccionar los resultados.
- [ ] Conservar los efectos de volumen al intercambiar gráficos editables con otras aplicaciones.

## 1.0.0-rc.4 · Transparencia y esquinas

- [x] Componer cada volumen antes de aplicar la transparencia. Comprobar los canales alfa de formas, barras, columnas y sectores.
- [x] Ajustar el redondeo en la vista previa, permitir entrada numérica y guardar las preferencias en el objeto.
- [x] Verificar los extremos de transparencia sobre un fondo de contraste y reabrir un rectángulo redondeado desde MSLIDE, PPTX y ODP.

## 1.0.0-rc.5 · Cristal mate y editor integrado

- [x] Incluir datos y materiales en el mismo diálogo y guardar los cambios en una operación.
- [x] Probar en Radeon RX 580 el sombreado GLSL, el cambio de rugosidad y la transparencia exterior del prisma.
- [x] Comprobar el ejemplo de columnas y anillo con aceleración y con Cairo. Verificar la persistencia de los ajustes en MSLIDE.

## 1.0.0-rc.6 · Edición de gráficos

- [x] Previsualizar las ediciones de datos y mostrar los colores de categorías y series.
- [x] Eliminar filas y series por posición, conservando los nombres y valores de las demás.
- [x] Mostrar la galería, los seis ajustes, la vista previa y la paleta sin desplazamiento en el panel de materiales.

## 1.0.0-rc.7 · Tablas y anillos

- [x] Abrir la celda pulsada y sincronizar la selección con la vista previa.
- [x] Editar el contenido y las proporciones en vivo. Mantener el formato en el borrador hasta confirmar.
- [x] Verificar el ajuste de combinaciones, bordes y tamaños al eliminar filas y columnas.
- [x] Comprobar el centro y la opacidad del anillo en cuatro ángulos con OpenGL y Cairo.

## 1.0.0-rc.8 · Estilos de tabla

- [x] Añadir nueve miniaturas con vista previa interactiva, encabezado, bandas y énfasis de filas y columnas.
- [x] Permitir ocultar los fondos personalizados de forma reversible.
- [x] Comprobar la persistencia del diseño nativo y los fondos de las tablas editables en PPTX y ODP.

## 1.0.0-rc.9 · Estilos personalizados

- [x] Vincular los cinco colores de tabla a la paleta y permitir sustituir cada uno individualmente.
- [x] Guardar estilos por nombre en la presentación y las plantillas nativas.
- [x] Comprobar la reutilización tras reabrir el documento y la herencia de diapositivas independientes.

## 1.0.0-rc.10 · Color de las letras en tablas

- [x] Elegir un color de texto común o por zona y volver al contraste automático.
- [x] Conservar el fondo de los estilos oscuros al entrar en Personalizar.
- [x] Comprobar que los estilos guardados y los archivos nativos conservan los colores y que PPTX y ODP incluyen el color aplicado.

## 1.0 RC11 · Teclado

- [x] Guía contextual con buscador en F1 y combinaciones visibles en los botones de la cinta.
- [x] Duplicar, copiar y reordenar diapositivas, mover objetos, aplicar formato y cambiar de panel con el teclado.
- [x] Abrir el diálogo de impresión desde Ctrl+P y activar el lápiz con la misma combinación al presentar.
- [x] Navegar con N y P, elegir una diapositiva desde Ctrl+S, controlar la tinta y añadir controles de reproducción.

## 1.0 RC12 · Galerías visuales

- [x] Cuadrícula de inserción de tablas y tamaños de letra compartidos con Docs.
- [x] Vistas previas de exportación, patrón, variantes, animaciones y pantalla.

## 1.0 RC13 · Menús contextuales

- [x] Acciones con iconos y atajos para objetos, selección múltiple, fondo y miniaturas.

## Comprobaciones para cada entrega

1. Ejecutar `cargo fmt --check` y `cargo test --locked`. Añadir una prueba de regresión por cada fallo corregido cuando sea automatizable.
2. Abrir una copia de [Bienvenida](assets/Bienvenida.mslide), editarla, deshacer, guardar, reabrir, presentar y exportar.
3. Revisar los modos claro y oscuro, la cinta compacta y el escalado a 100 % y 150 %.
4. Marcar únicamente lo verificado y documentar en el README cualquier limitación de intercambio.
