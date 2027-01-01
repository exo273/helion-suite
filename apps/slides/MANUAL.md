[← Helion Slides](README.md)

<div align="center">
  <img src="helion-slides.svg" width="88" alt="">
  <h1>Helion Slides · Guía técnica</h1>
</div>

[Plan de mejoras y pruebas por versión](ROADMAP.md)

Editor de presentaciones para Linux escrito en Rust con GTK 4 y libadwaita. La versión 1.0.0-rc.16 funciona en local. El lienzo, las miniaturas y la vista de presentación comparten un motor Cairo y Pango. WebKitGTK carga los editores especializados desde los recursos incluidos.

## Inicio y preferencias

Crea una diapositiva vacía o empieza con una presentación de varias diapositivas en los estilos Helion, Atlas, Oliva u Órbita. En Inicio, **Ctrl+N** crea un archivo en blanco y **Ctrl+O** abre el selector de archivos. También puedes volver a los documentos recientes. Al abrir un archivo desde el escritorio entras directamente al editor.

Pulsa el logotipo de Helion para volver a **Inicio → Configuración** sin cerrar el trabajo actual. Docs, Slides y Sheets comparten la opción de mostrar Inicio, el destino predeterminado de Nextcloud y los ajustes de impresora, escala de grises y doble cara. En **Nextcloud**, guarda la carpeta predeterminada o URL WebDAV y vincula cada archivo con **Sincronizar ahora**. En **MCP**, elige qué ventanas pueden compartir texto y recibir propuestas. La barra lateral queda dedicada al chat y a la revisión de propuestas.

## Helion Core

La biblioteca [Helion Core](https://github.com/exo273/helion-core) es privada. Para compilar necesitas acceso a los dos repositorios y libsoup 3. Puedes usar `CARGO_NET_GIT_FETCH_WITH_CLI=true cargo build --locked` con Git autenticado.

- Chat usa el proveedor elegido. Activa «Incluir texto del archivo» para adjuntar su contenido. El historial local se incluye en las consultas posteriores.
- Nextcloud trabaja con la última versión guardada en .mslide. Elige una carpeta local sincronizada o una URL WebDAV HTTPS, marca la opción automática si la necesitas y pulsa «Sincronizar ahora». Las versiones remotas se guardan por separado para revisión.
- Ejecuta `helion-slides --mcp` desde tu cliente MCP. Activa la lectura en cada ventana que quieras compartir. Las herramientas `helion_slides_list`, `helion_slides_read` y `helion_slides_suggest` funcionan por el bus de sesión local. Las propuestas requieren permiso y aprobación antes de insertarse.

## Formato rápido

En **Inicio**, usa las dos letras A junto al tamaño para aumentar o reducir la fuente. El marcador aplica el resaltado y la A con una línea de color cambia el texto. Pulsa el icono para repetir el último color de esa ventana o abre la flecha para elegir uno de los 32 tonos o **Personalizar**. El menú del marcador también permite **Quitar resaltado**.

## Menús contextuales

Haz clic derecho en una miniatura, el fondo de la diapositiva o un objeto. Las opciones muestran iconos y atajos según la selección. También puedes usar **Mayús + F10** o la tecla de menú al enfocar el lienzo o una miniatura. Haz clic derecho en el fondo para quitar la selección y trabajar con la diapositiva.

## Selección visual

En **Insertar → Tabla**, mueve el puntero por la cuadrícula y haz clic para insertar una tabla vacía. También puedes usar las flechas y pulsar **Enter**. La vista previa indica columnas × filas. Para tamaños mayores, ajusta los campos numéricos hasta 32 columnas y 80 filas y pulsa **Insertar**. **Esc** cancela.

**Tamaño** ofrece una vista previa de cada tamaño de letra y admite valores personalizados. En **Exportar** las tarjetas muestran la disposición de las páginas PDF. También hay vistas previas en el patrón, las variantes de tema, los efectos de animación y la selección de pantalla.


![Editor con la presentación de bienvenida](assets/editor.png)

## Primeros pasos

1. Abre **Archivo → Abrir plantilla → Bienvenida** para empezar con una copia de [cuatro diapositivas editables](assets/Bienvenida.mslide).
2. Haz doble clic en un texto o gráfico para editar su contenido. Arrastra un objeto para moverlo y usa los ocho tiradores para cambiar su tamaño. Selecciona varios con Mayús y clic o dibuja un marco de selección.
3. Prueba los temas en **Diseño**. El tema claro u oscuro de la interfaz es independiente de los colores de la presentación.
4. Pulsa **F1** para buscar atajos de teclado. Añade notas bajo el lienzo y pulsa **F5** para presentar.
5. Guarda el original en **.mslide**. Usa **Archivo → Exportar** para compartir copias.

## Color de texto en tablas en 1.0 RC10

Abre **Estilos → + Personalizar**. Pulsa **Texto de toda la tabla** para elegir un color común. Después puedes pulsar **Aa** en el encabezado, las filas pares o impares, la primera columna o la fila de totales. Cada muestra combina el texto con su fondo y la vista previa muestra la tabla completa.

![Texto blanco y encabezado amarillo sobre el estilo Eclipse](assets/tinta-rc10.png)

La flecha junto a **Aa** recupera el contraste automático de esa zona. La flecha junto a **Texto de toda la tabla** lo recupera en todas. En modo automático, Helion evalúa el fondo de cada celda, incluidos los fondos manuales. Los colores elegidos explícitamente se respetan incluso si tienen poco contraste.

**Guardar estilo** incluye los colores del texto en la colección de la presentación. Pulsa **Aplicar** para confirmar. PPTX y ODP reciben los colores visibles. Para seguir editando las reglas por zona, conserva el original en .mslide.

## Estilos personalizados

Haz doble clic en una tabla y abre **Estilos → + Personalizar**. Puedes ajustar el encabezado, las filas pares e impares, la primera columna y la fila de totales. Cada muestra marcada **Tema** sigue la paleta de la diapositiva. Al elegir un color manual, aparece su valor hexadecimal. Pulsa la flecha junto a él para recuperar el color del tema.

![Personalizar la tabla con el estilo Aurora](assets/aurora-rc9.png)

1. Prueba los colores en la vista previa. Si una celda tiene su propio fondo, desactiva **Fondos de celda** para mostrar el del estilo.
2. Para reutilizar el diseño, escribe un nombre único y pulsa **Guardar estilo**. Puedes dejar el nombre vacío para personalizar solo la tabla actual.
3. Pulsa **Aplicar** para confirmar la tabla y los estilos añadidos. Esc descarta el borrador completo. Guarda la presentación como **.mslide**.
4. En otra tabla de la presentación, abre **Estilos → Mis estilos** y elige una miniatura. Cada tabla recibe una copia independiente. Para guardar una variante, usa un nombre nuevo.

**Archivo → Plantilla** guarda la colección junto a la paleta, el patrón y todas las diapositivas de la presentación. Para compartir un modelo corporativo, usa una copia con el contenido que quieras distribuir. Los archivos PPTX y ODP conservan el formato aplicado a las celdas, sin la colección de estilos de Helion.

## Estilos de tabla

Haz doble clic en cualquier celda y abre **Estilos**. Las nueve miniaturas muestran el encabezado, las líneas y el patrón de color de cada diseño. La vista previa usa tus datos y conserva las combinaciones de celdas.

![Galería de estilos y vista previa de Boreal](assets/estilos-rc8.png)

- Elige **Original** para recuperar el estilo del tema o prueba Nord, Salvia, Lino, Coral, Iris, Grafito, Boreal y Eclipse.
- Activa o desactiva el encabezado, las filas alternas y el énfasis en la primera columna o la última fila. **Fila de totales** destaca la última fila sin calcular valores.
- Desactiva **Fondos de celda** para ver la paleta completa del estilo. Los colores manuales quedan guardados y los bordes personalizados conservan prioridad.
- Cambia entre **Datos** y **Estilos** sin perder el borrador. **Aplicar** confirma todo en una operación y Esc descarta los cambios.

El archivo nativo guarda el diseño y sus opciones. PPTX y ODP reciben el formato de las celdas, sin vínculo con el diseño de Helion.

## Tablas y gráficos de anillo

Haz doble clic en una celda para abrir la tabla en esa posición. La cuadrícula de la izquierda permite editar los valores originales, incluso dentro de una combinación. A la derecha, la vista previa muestra las celdas combinadas y el formato final. Haz clic en ella para seleccionar otra celda. El contorno azul indica la selección y solo aparece en el editor.

![Editor de tablas con selección en la vista previa](assets/tablas-rc7.png)

- Pulsa Intro para bajar una fila. Usa **Pegar** o Ctrl+V para insertar un rango desde la celda seleccionada.
- Añade filas y columnas con los botones superiores. La cruz de cada encabezado elimina esa columna y la de cada fila elimina esa fila.
- Cambia el ancho y el alto relativos junto a la vista previa. **Formato** permite combinar celdas y elegir el fondo y los bordes. Al aplicar el formato vuelves al borrador.
- Pulsa **Aplicar** en el editor principal para confirmar toda la tabla de una vez o Esc para cancelar.

Los sectores de los gráficos circulares comparten centro y proyección. La transparencia se aplica al conjunto para evitar solapamientos oscuros en los cortes del anillo 3D.

## Editor de gráficos

En **Datos del gráfico** escribe las categorías a la izquierda y los valores a la derecha. El color de cada fila o serie coincide con la vista previa. Pulsa Intro para bajar a la celda siguiente. Puedes usar coma o punto decimal. Las celdas numéricas inválidas se marcan en rojo.

![Edición con vista previa en vivo](assets/datos-rc6.png)

**+ Fila** agrega una categoría. **+ Serie** agrega una columna de valores, salvo en gráficos circulares. Usa la cruz junto a una fila o encabezado para quitarlo. Para importar desde Calc, copia un rango con categorías y valores y pulsa **Pegar**. Un rango de varias filas y columnas puede sustituir los datos actuales. Usa Ctrl+V en una celda para pegar desde esa posición.

En **Materiales y 3D** los ajustes y la vista previa aparecen lado a lado. Pulsa **Aplicar** para guardar los cambios de ambas pestañas o Esc para descartarlos.

![Panel de materiales con todos los ajustes visibles](assets/materiales-rc6.png)

## Gráficos de cristal mate

Haz doble clic en un gráfico. En **Datos del gráfico** edita las filas y en **Materiales y 3D** revisa el resultado antes de pulsar **Aplicar**. Para comprobar la versión instalada, deja el puntero sobre el título de la ventana.

**Columnas 3D** y **Anillo 3D** ya usan **Cristal mate**. En barras, columnas, pasteles y anillos existentes elige el material manualmente para mantener intactos los diseños anteriores. Prueba 18 % de transparencia (82 % de opacidad), 45 % de rugosidad y 16 % de redondeo. Al elegir el material se conserva cualquier transparencia explícita. Sube el redondeo hasta el 100 % para obtener una sección circular en las columnas 3D.

Con profundidad positiva y una GPU compatible, un shader GLSL ES 3.0 dibuja prismas y sectores biselados con luz direccional y ambiental, reflejos GGX y Fresnel. Cairo aplica la transparencia al volumen completo y dibuja las sombras. La transmisión se aproxima con mezcla alfa, sin refracción del fondo. El motor utiliza EGL de Mesa fuera de pantalla, lee los píxeles y reutiliza imágenes en caché. Las regiones muy pequeñas, los circulares con más de 32 sectores y los equipos sin contexto compatible usan una aproximación con degradados de Cairo. Los efectos acelerados se incrustan como imágenes en PDF y SVG.

Para compilar el shader se requieren un compilador C, cabeceras EGL y GLES 3 y bibliotecas EGL y GLESv2. Si faltan las cabeceras se compila la variante Cairo. Usa `HELION_GL_DEBUG=1 helion-slides` para ver el dispositivo al mostrar un gráfico compatible o `HELION_CAIRO=1 helion-slides` para desactivar esta ruta. La prueba `cargo test hardware_frost -- --ignored --nocapture` requiere aceleración por hardware.

## Transparencia y esquinas

En **Formato → Materiales y 3D**, escribe un porcentaje o mueve el deslizador. La cuadrícula de la vista previa solo sirve de referencia y se queda fuera de la presentación.

![Controles de transparencia y redondeo](assets/transparencia.png)

- **Transparencia** regula el material completo, incluido el relieve. El 0 % lo deja opaco y el 100 % permite ver el fondo por completo. Cristal comienza en 40 % si todavía no has fijado un valor. El texto y las etiquetas de datos siguen siendo legibles. Para atenuar el objeto entero utiliza **Propiedades → Opacidad**.
- **Redondeo** suaviza las esquinas de rectángulos, polígonos, columnas, barras y sectores circulares. El valor máximo de un rectángulo corresponde a la mitad del lado menor. El control se oculta en curvas sin esquinas editables y gráficos de líneas.

Prueba los valores en el [ejemplo editable con franjas de contraste](assets/Cristal.mslide). Para conservar los ajustes de material usa el formato nativo. En otros formatos editables algunos efectos se simplifican.

## Materiales y relieve

Abre la plantilla [Materiales](assets/Materiales.mslide) o elige **Insertar → Gráfico → Columnas 3D** o **Anillo 3D**. Los valores son de ejemplo y puedes editarlos con doble clic. La galería de degradados incluye nueve combinaciones y permite seleccionar un color personalizado.

![Columnas y anillo con relieve y muestras de acabado](assets/materiales.png)

1. Selecciona una figura rellenable o un gráfico y abre **Formato → Materiales y 3D**.
2. Elige entre plano, mate, cristal, metal, perla y brillo. Ajusta la profundidad, la iluminación y la sombra. Arrastra horizontalmente la vista previa para cambiar el ángulo. Los botones **2D** y **3D** establecen la profundidad en 0 y 65.
3. Para gráficos, selecciona una de las cuatro paletas. El botón **Anillo** cambia la forma de un gráfico circular. En los gráficos de líneas se aplica relieve a los marcadores.
4. Pulsa **Aplicar** para actualizar la selección en un solo paso. Esc descarta la prueba. El degradado y los materiales son acabados alternativos para la misma figura.

Los demás acabados emplean proyección y sombreado con Cairo. El ángulo modifica la proyección, sin rotación libre de cámara. El archivo nativo guarda los parámetros. PDF, SVG e imágenes conservan el aspecto. PPTX y ODP exportan gráficos editables, incluido el anillo, con una representación simplificada de los materiales y la perspectiva.

En la cinta, pasa el puntero por las miniaturas de **Transiciones** o **Animaciones** para ver el movimiento. **Organizar → Alinear** ilustra las seis alineaciones y las dos distribuciones.

## Galerías visuales de la 1.0 RC2

En **Inicio → Forma** o **Insertar → Forma**, elige una de las 28 siluetas. Pasa el puntero sobre una figura para ver su nombre. Al pulsarla aparece en el centro de la diapositiva, seleccionada para moverla, cambiar el tamaño o aplicar un estilo. Esc cierra la galería.

![Galería de formas con una estrella resaltada](assets/formas.png)

**Insertar → Gráfico** muestra cuatro gráficos de ejemplo con los colores del tema. Al elegir uno se abre su editor de datos. **Inicio → Estilos** permite comparar las cinco opciones antes de aplicar una a la selección.

Las formas se guardan como figuras editables en PPTX. En ODP se usan rectángulos, elipses y trazados vectoriales. La geometría de los símbolos de PowerPoint puede variar ligeramente. Conserva el archivo .mslide como original.

## Rendimiento y controles de la 1.0 RC1

Al estrechar la ventana, los comandos que no caben pasan al menú **Más opciones** al final de la cinta. Las pestañas tienen flechas para desplazarse y las notas indican el formato activo.

En la pantalla de presentación, **Desvanecer**, **Deslizar** y **Empujar** reutilizan dos texturas cuando GTK selecciona Vulkan u OpenGL. Cairo dibuja cada diapositiva una vez y GTK compone los fotogramas. La caché se libera al terminar. El editor, las exportaciones y las animaciones de objetos mantienen su renderizado habitual. Las escenas con tinta, láser, pantalla en negro o blanco, multimedia de destino o superficies mayores de 8,4 megapíxeles usan la ruta anterior.

La selección es automática y local a la aplicación. Si ves artefactos, prueba `HELION_CAIRO=1 helion-slides` para desactivar la reutilización de texturas. Para probar toda la interfaz con Cairo usa `GSK_RENDERER=cairo helion-slides`. Cierra antes las ventanas de Slides para iniciar un proceso nuevo. Con una sesión gráfica y las dependencias de compilación puedes repetir la comparación con `bash tests/gpu.sh`.

## Trabajo diario

- Abre varias presentaciones desde Archivos o selecciónalas juntas con Ctrl+O. Cada ventana mantiene sus notas, selección, deshacer y recuperación. Si el documento ya está abierto, Slides muestra su ventana.
- **Archivo → Recientes** muestra los últimos 16 archivos. **Historial** permite consultar las ocho versiones anteriores de un archivo .mslide guardado en la misma ruta.
- **Buscar y reemplazar** recorre los cuadros de texto, formas compatibles, celdas y, si lo eliges, las notas del orador. Puedes distinguir mayúsculas, revisar cada coincidencia o reemplazar todas y deshacerlas con Ctrl+Z. Se omiten objetos bloqueados y datos de gráficos.
- La exportación trabaja en segundo plano. Puedes cancelar mientras se procesa el documento. La operación se detiene al terminar la página o el bloque en curso. Solo se publica el resultado completo.
- El guardado de documentos grandes evita comprimir de nuevo el JSON a partir de 1 MiB. Esto reduce el tiempo de guardado a cambio de archivos mayores. El límite de presentation.json es de 256 MB. Los clips incluidos se almacenan por separado.

Consulta [cómo hacer y restaurar copias de seguridad](RESPALDO.md).

## Intercambio con PowerPoint e Impress en 0.8.0

Al abrir un PPTX u ODP, Helion muestra las incidencias detectadas por diapositiva. Puedes revisar las fuentes sustituidas, los objetos incompatibles y los elementos convertidos en imágenes antes de guardar una copia.

PPTX conserva grupos, recortes, degradados de dos colores y efectos básicos. El logo y el pie compartidos se guardan en el patrón. ODP permite editar tablas y gráficos con datos locales.

Consulta la [matriz de compatibilidad y las pruebas reproducibles](COMPATIBILIDAD.md) para ver qué se comprobó en Impress y con una presentación creada en PowerPoint.

## Tablas, gráficos y multimedia en 0.7.0

Abre **Archivo → Abrir plantilla → Datos** o descarga [Datos.mslide](assets/Datos.mslide). La presentación compara dos plantas solares y termina con un vídeo incluido.

![Producción mensual de dos plantas en columnas apiladas](assets/datos.png)

- **Gráficos.** Haz doble clic en el gráfico de la segunda diapositiva. Puedes pegar un rango de Calc con las categorías a la izquierda y una columna por serie. Para nombrar las series, incluye una primera fila de texto. Activa la leyenda, los ejes y las etiquetas, cambia la unidad o apila barras y columnas. El gráfico circular admite una sola serie.
- **Tablas.** En la tercera diapositiva, haz doble clic en una celda y pulsa Intro para pasar a la siguiente fila. Pega un rango con Ctrl+V desde una celda. En **Formato** puedes combinar filas y columnas, ajustar sus proporciones y elegir el fondo y cada borde. El editor avisa si los datos superan 80 filas o 32 columnas.
- **Multimedia.** Pulsa F5 y Fin para ver el vídeo en la última diapositiva. Haz clic sobre el clip para pausarlo o reanudarlo. En **Insertar → Audio y vídeo**, elige entre enlazar un archivo o incluirlo en el .mslide (hasta 256 MB por archivo). Puedes activar el inicio automático. Para reparar un enlace roto, haz doble clic en el objeto y usa **Reemplazar archivo**.

La reproducción integrada se conserva en **.mslide**. Para comprobar los códecs del equipo de destino, prueba el vídeo antes de presentar.

## Animaciones y presentación en 0.6.0

Abre **Archivo → Abrir plantilla → Ensayo** para practicar con [cuatro diapositivas animadas](assets/Ensayo.mslide). En la portada, pulsa Av Pág para revelar el título y el subtítulo. Vuelve a pulsar para dar énfasis al título y ocultar el subtítulo. Re Pág recupera el paso anterior.

![Panel de animación con efectos por objeto y controles de tiempo](assets/animaciones.png)

- **Animaciones → Panel de animación** permite seleccionar un objeto en el lienzo o en la lista, añadirle varios efectos y arrastrar el número de fila para reordenarlos. Las flechas también cambian el orden. La papelera elimina un efecto. En la cinta, **Sin efecto** quita todos los efectos de la selección.
- **Al hacer clic** abre un paso. **Con la anterior** cuenta desde el inicio del efecto anterior y **Después de la anterior** desde su final. Si el primer efecto es automático, se inicia tras la transición. Cada fila tiene su propia duración y retraso en segundos. **Vista previa** simula los clics con una pausa breve. Pulsa **Aplicar** para confirmar los cambios.
- Guarda la secuencia y los tiempos de ensayo en **.mslide**. Los objetos animados de versiones anteriores conservan su orden y toman la duración inicial de la diapositiva.

![Ensayo con la etapa actual, próxima diapositiva, notas y miniaturas](assets/ensayo.png)

- **Presentación → Pantallas** permite elegir la salida del público. La consola muestra la etapa actual, la siguiente diapositiva, las notas y las miniaturas para saltar a otra página. Con dos pantallas separadas, pulsa **S** para intercambiarlas. Las notas se ocultan durante el cambio y la consola se retira si cambia la conexión de los monitores.
- **Presentación → Ensayar tiempos** inicia un ensayo desde la primera diapositiva visible. Con un solo monitor, el ensayo y la vista del presentador abren una consola local con notas. Para proyectar con una salida duplicada usa **F5** y evita compartir esa consola.
- El reloj muestra el tiempo total, el de la diapositiva actual y la hora local. **T** pausa o reanuda el cronómetro. Si vuelves a una diapositiva, se suma el tiempo de cada visita. Al terminar, pulsa **Aplicar** y guarda el archivo. Los tiempos sirven de referencia en el siguiente ensayo y el avance sigue siendo manual.

## Patrón y plantillas en 0.5.0

Abre **Diseño → Abrir plantilla → Patron** para trabajar con una copia del [ejemplo de cinco diapositivas](assets/Patron.mslide). Prueba a cambiar el logo en la segunda página y compara las miniaturas con la portada.

![Galería con ocho temas y previsualización de Órbita](assets/galeria.png)

- **Diseño → Patrón** permite elegir un diseño, mover y redimensionar sus marcadores y ajustar el tamaño del texto. Usa el selector inferior para alcanzar marcadores superpuestos. El logo, el pie, la numeración y la familia tipográfica se comparten entre diseños. El editor muestra los espacios reservados incluso cuando están vacíos.
- **Independiente** conserva el patrón y los colores actuales de la diapositiva. Vuelve a pulsar para vincularla. El indicador inferior muestra el estado. En las páginas vinculadas, las dimensiones y posiciones que cambiaste a mano se mantienen al actualizar el patrón. Las fuentes explícitas también se respetan.
- **Cambiar diseño** muestra cómo quedaría el contenido. Elige **Texto e imagen** y haz doble clic en el marcador para cargar una foto. Los objetos adicionales se conservan y pueden superponerse. Revisa la vista previa. **Restablecer diseño** recupera la posición, el tamaño, el giro y la fuente predeterminada de los marcadores desbloqueados. Ctrl+Z deshace el cambio. Al abrir un archivo nativo anterior se reconocen los diseños cuya geometría coincide. Para vincular otros usa **Cambiar diseño**.
- **Temas** ofrece ocho paletas. Tanto los temas como las plantillas admiten variantes de acento y de contraste invertido. En las plantillas puedes recorrer las páginas antes de crear la copia. Guarda una presentación reutilizable con **Archivo → Plantilla**.
- **Clasificador** se abre con la cuadrícula junto a **Presentar**. Pulsa las miniaturas o el nombre de una sección para sumar o quitar elementos. **Posición** indica dónde debe empezar el bloque después de moverlo. **Duplicar** coloca las copias después de la última seleccionada. Pulsa **Aplicar** para confirmar el conjunto de operaciones o cierra la ventana para descartarlo.

Guarda el original en **.mslide** para mantener el vínculo con el patrón. PPTX conserva el patrón básico de Helion. ODP recibe los elementos del patrón en cada diapositiva.

## Objetos y capas en 0.4.0

![Objeto girado con los ocho tiradores y el panel de capas](assets/capas.png)

- **Transformar.** Selecciona un objeto. Arrastra una esquina o un borde para redimensionarlo. Las imágenes mantienen la proporción por defecto. Mayús invierte este comportamiento. El punto superior permite girar y Mayús ajusta el ángulo en intervalos de 15°.
- **Organizar → Capas.** El panel derecho muestra delante los elementos de arriba. Arrastra una fila para cambiar su orden o usa las flechas para mover la selección. El lápiz cambia el nombre. El candado bloquea la posición y el ojo alterna la visibilidad. Los grupos se mueven, bloquean y ocultan juntos.
- **Organizar → Alinear.** Elige los bordes o centros y activa «Respecto a la diapositiva» para usar la página completa. Distribuir iguala el espacio entre bordes y muestra la separación en píxeles al pie. Usa tres objetos o más para repartir entre los extremos de la selección, o dos o más para repartir en toda la página.
- **Imágenes.** Pega una captura con Ctrl+V sobre el lienzo o arrastra archivos desde el gestor de archivos. Al traer varias imágenes juntas se distribuyen en una cuadrícula. Haz doble clic en la imagen o utiliza **Formato → Recortar** para arrastrar el marco y ajustar sus bordes. Restablecer recupera la imagen completa. El original se conserva en el archivo nativo.

Una capa oculta y sus conectores se conservan en .mslide. Se omiten en las miniaturas, la presentación y las exportaciones, incluso cuando eliges incluir las diapositivas ocultas. Guarda una copia nativa para volver a editar las capas.

## Edición directa en 0.3.0

Haz doble clic en una palabra para colocar el cursor. También puedes seleccionar un cuadro y pulsar Enter para editar o empezar a escribir para reemplazar su contenido. Un clic fuera del cuadro o Ctrl+Enter confirma la edición. Esc la cancela. Mientras escribes, la miniatura muestra los cambios y el autoguardado incluye el borrador.

Selecciona una frase y usa **Inicio** para cambiar su fuente, tamaño, color, resaltado, negrita, cursiva o subrayado. **Formato → Quitar resaltado** elimina el fondo de la selección. Para enlazar texto, selecciónalo y pulsa Ctrl+K. Admite direcciones HTTP y HTTPS. Deja la dirección vacía para quitar el enlace. Puedes abrirlo al presentar o desde el PDF.

Usa **Viñetas** o **Lista numerada** sobre uno o varios párrafos. Tab aumenta la sangría y Mayús+Tab la reduce. Haz clic derecho en una palabra subrayada por el corrector para ver sugerencias.

Esta entrega incluye las correcciones previstas para 0.2.1. Al exportar PDF, folletos o todas las imágenes, puedes decidir si se incluyen las diapositivas ocultas. Al pegar se respeta el contenido más reciente del portapapeles. Duplicar conserva los grupos y sus conexiones internas. Abrir un archivo con una recuperación pendiente mantiene la solicitud de apertura.

## Herramientas

- Cinta compacta, miniaturas reordenables, secciones, diapositivas ocultas, comentarios locales y notas del orador.
- Ocho diseños y ocho temas. Ajustes comunes de tipo de letra, logo, pie, numeración y paleta. Tamaños panorámicos, clásico y personalizado.
- Cuadros de texto con autoajuste, columnas, listas, alineación y formato por selección. Sustitución de familias como Calibri por Carlito según las fuentes instaladas.
- Formas, conectores, imágenes, recorte centrado o circular, capas, grupos, bloqueo, distribución, guías, reglas y cuadrícula.
- Tablas con celdas combinadas, bordes y fondos individuales. Gráficos de columnas, barras, líneas y sectores con etiquetas y unidades. Los sectores requieren valores no negativos.
- Mermaid, MathJax y Excalidraw con fuente editable. El audio y el vídeo pueden incluirse en el archivo o enlazarse por ruta local. La reproducción depende de los códecs disponibles. Conserva los archivos vinculados al mover el proyecto.
- Transiciones, secuencias de efectos por objeto y vista del presentador con notas, reloj y siguiente diapositiva. La fluidez depende del equipo.
- Español por defecto e interfaz en inglés, francés, alemán, italiano, portugués, neerlandés, polaco, sueco, checo, rumano, griego, ucraniano y ruso. Reinicia tras cambiar el idioma. Algunas traducciones automáticas requieren revisión. El corrector usa diccionarios Hunspell UTF-8 instalados.

## Teclado

Pulsa **F1** o entra en **Archivo → Atajos de teclado**. Busca una acción por su nombre o por la tecla. Durante la presentación, F1 muestra la guía del presentador. Esc cierra la guía.

La RC11 usa como referencia las combinaciones de PowerPoint para Windows que Microsoft documenta para [editar](https://support.microsoft.com/en-us/accessibility/powerpoint/use-keyboard-shortcuts-to-create-powerpoint-presentations) y [presentar](https://support.microsoft.com/en-us/accessibility/powerpoint/use-keyboard-shortcuts-to-deliver-powerpoint-presentations). Las teclas de símbolos dependen de la distribución del teclado. GNOME puede capturar algunas combinaciones antes que la aplicación, como Alt+F10. Las secuencias de acceso con Alt de la cinta de Office no están implementadas.

### Edición

| Acción | Teclas |
| --- | --- |
| Crear, abrir, guardar | Ctrl+N, Ctrl+O, Ctrl+S |
| Guardar como | Ctrl+Mayús+S o F12 |
| Imprimir con diálogo del sistema | Ctrl+P |
| Cerrar ventana, salir de la aplicación | Ctrl+W o Ctrl+F4, Ctrl+Q |
| Buscar y reemplazar | Ctrl+F o Ctrl+H |
| Deshacer, rehacer | Ctrl+Z, Ctrl+Y o Ctrl+Mayús+Z |
| Insertar, duplicar diapositiva | Ctrl+M, Ctrl+Mayús+D |
| Insertar comentario | Ctrl+Alt+M |
| Mover diapositiva, sin objetos seleccionados | Ctrl+↑ o ↓, añade Mayús para llevarla al principio o al final |
| Ir a la anterior, siguiente, primera o última | Re Pág, Av Pág, Inicio, Fin |
| Cambiar de panel | F6 o Mayús+F6 |
| Plegar o desplegar la cinta, ver capas | Ctrl+F1, Alt+F10 |
| Cuadrícula, guías | Mayús+F9, Alt+F9 |
| Zoom, ajustar a la ventana | Ctrl con +, − o rueda, Ctrl+Alt+O |

Haz clic en una miniatura para activar su diapositiva. Con el foco en el lienzo y sin objetos seleccionados, **Ctrl+C**, **Ctrl+X** y **Ctrl+V** permiten copiar, cortar y pegar diapositivas dentro de la misma ventana. **Ctrl+D** duplica la selección o, si está vacía, la diapositiva. **Ctrl+R** abre Recientes con la selección vacía y alinea a la derecha al editar texto.

| Texto y objetos | Teclas |
| --- | --- |
| Seleccionar el objeto siguiente o anterior | Tab, Mayús+Tab |
| Seleccionar todo, copiar, cortar, pegar | Ctrl+A, Ctrl+C, Ctrl+X, Ctrl+V |
| Copiar y aplicar el formato general de un objeto | Ctrl+Mayús+C, Ctrl+Mayús+V |
| Agrupar, desagrupar | Ctrl+G, Ctrl+Mayús+G |
| Bajar o subir una capa | Ctrl+Mayús+[ o ] |
| Mover, ajustar con precisión o en pasos grandes | Flechas, Ctrl+flechas, Mayús+flechas |
| Editar, confirmar, cancelar | F2 o Intro, Ctrl+Intro, Esc |
| Negrita, cursiva, subrayado y enlace | Ctrl+B, Ctrl+I, Ctrl+U, Ctrl+K |
| Fuente, aumentar y reducir tamaño | Ctrl+T o Ctrl+Mayús+F, Ctrl+Mayús+> o < |
| Alinear a izquierda, centro o derecha | Ctrl+L, Ctrl+E, Ctrl+R |
| Subíndice y superíndice del objeto seleccionado | Ctrl+=, Ctrl+Mayús++ |
| Aumentar o reducir sangría dentro del texto | Tab, Mayús+Tab |
| Reproducir o pausar el medio seleccionado | Ctrl+Espacio |

### Presentación

| Acción | Teclas |
| --- | --- |
| Desde el inicio, desde la actual, vista del presentador | F5, Mayús+F5, Alt+F5 |
| Avanzar | N, Intro, Espacio, →, ↓ o Av Pág |
| Retroceder | P, Retroceso, ←, ↑ o Re Pág |
| Ver miniaturas y elegir diapositiva | Ctrl+S |
| Saltar | Inicio, Fin o número e Intro |
| Mostrar la siguiente si está oculta | H |
| Pausar el cronómetro, intercambiar pantallas | T, S |
| Láser, lápiz, borrador, cursor, ocultar cursor | Ctrl+L, Ctrl+P, Ctrl+E, Ctrl+A, Ctrl+H |
| Resaltador cuando la siguiente está visible | H |
| Ocultar o mostrar tinta, borrar todos los trazos | Ctrl+M, E |
| Alternar pantalla negra o blanca | B o punto, W o coma |
| Reproducir o pausar el primer medio visible | Alt+P o Ctrl+Espacio |
| Detener, silenciar, ajustar volumen | Alt+Q, Alt+U, Alt+↑ o ↓ |
| Saltar 3 segundos o pausar y ajustar 0,25 segundos | Alt+Mayús+Re Pág o Av Pág, Alt+Mayús+← o → |
| Salir de la presentación | Esc |

## Archivos y compatibilidad

En **Guardar como** (F12) elige **MSLIDE**, **PPTX** u **ODP**. Ctrl+S mantiene el formato del archivo activo. Conserva una copia MSLIDE para editar después las animaciones, los materiales y las capas ocultas.

El formato nativo es un ZIP con `presentation.json`. Guarda objetos, notas, imágenes y fuentes de bloques. Cada cinco segundos se comprueba si hay cambios para guardar una copia de recuperación por ventana en `~/.local/share/helion-slides/recovery/`. Tras un cierre inesperado, abre la aplicación y elige **Recuperar**. Guarda la copia con Ctrl+S. Las plantillas se almacenan en `templates` dentro del mismo directorio. Se respeta XDG_DATA_HOME.

| Formato | Alcance en 0.9 |
| --- | --- |
| PPTX | Importación y exportación básica de texto, formas, imágenes, notas y tablas. Los gráficos con datos válidos se exportan como gráficos nativos con un libro XLSX incrustado. |
| ODP | Intercambio básico con Impress. Tablas editables y gráficos de columnas, barras, líneas y sectores con tabla de datos local. |
| PDF | Diapositivas, páginas con notas o folletos de 2, 4 o 6 por hoja con líneas para apuntes. |
| PNG, JPG, SVG | Diapositiva actual o todas. |

El editor en línea trabaja en un cuadro horizontal de una columna. En cuadros girados o de varias columnas se vuelve a aplicar la distribución de presentación al confirmar. Los estilos parciales y los enlaces se conservan en .mslide y se exportan a PDF y PPTX. ODP mantiene formato básico por cuadro. Las sangrías pueden variar al abrir en Impress.

El intercambio PPTX incluye listas numeradas y con viñetas, superíndices y subíndices, espaciado, columnas, celdas con color y combinaciones horizontales y verticales. Se conservan las transiciones de desvanecer, deslizar y empujar hacia la izquierda con su duración. La importación de gráficos lee los datos almacenados en el XML del gráfico. Admite hasta 31 series de 80 puntos cada una, salvo en gráficos circulares. Un gráfico incompatible se señala mediante un aviso en la diapositiva. Las animaciones por objeto siguen siendo propias de .mslide.

Los archivos de Office se abren como copias sin ruta de guardado nativa. Revisa las fuentes, los diseños, los objetos complejos y los efectos al intercambiar archivos. Las pruebas en LibreOffice cubren ejemplos sencillos. Quedan por comprobar PowerPoint de escritorio, un proyector físico y pasadores USB.

## Instalación

En Linux x86-64 con bibliotecas compatibles, extrae el paquete y ejecuta `./instalar.sh` desde la carpeta HelionSlides. El instalador coloca el ejecutable en `~/.local/bin`, registra la aplicación, el icono y la extensión .mslide para el usuario actual. También puedes ejecutar `./helion-slides` desde la carpeta extraída.

### Paquete Flatpak

El paquete x86-64 requiere GNOME Platform 51. Instala el paquete local con `flatpak install --user ./Helion-Slides-1.0.0-rc.16-x86_64.flatpak`. Usa `flatpak run io.github.exo273.HelionSlides` para abrirlo. El paquete usa los selectores de archivos del escritorio y tiene sus propios datos. Para el corrector puedes añadir los pares .aff y .dic en el subdirectorio dictionaries de los datos de la aplicación. Para empaquetarlo desde el binario compilado ejecuta `bash packaging/flatpak.sh` con la plataforma 51 instalada.

### Compilación

Para compilar instala Rust estable con edición 2024, Cargo, pkg-config, GTK 4.12 o posterior, libadwaita 1.5 o posterior, WebKitGTK 6.0, Cairo, Pango, Hunspell y sus archivos de desarrollo. Para instalar el lanzador necesitas shared-mime-info, desktop-file-utils y gtk-update-icon-cache. Para multimedia instala GStreamer y los complementos correspondientes.

```sh
cargo test --locked
cargo build --release --locked
cp "${CARGO_TARGET_DIR:-target}/release/helion-slides" .
./instalar.sh
```

Los recursos de los editores se incluyen en `engines/assets` y sus licencias en `engines/licenses`. La base de exportación PPTX deriva de la plantilla de python-pptx. Consulta [su licencia](assets/LICENSE-python-pptx).

## Plantillas de OpenDocument

En **Archivo → Abrir**, selecciona una plantilla **.otp** para empezar una copia nueva. Al guardar, elige un nombre y selecciona **ODP** para seguir trabajando en OpenDocument. La plantilla original se conserva. Conserva una copia MSLIDE para mantener el patrón y los efectos avanzados.
