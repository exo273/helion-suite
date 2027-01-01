[← Helion Docs](README.md)

<div align="center">
  <img src="helion-docs.svg" width="88" alt="">
  <h1>Helion Docs · Guía técnica</h1>
</div>

[Hoja de ruta y pruebas por versión](ROADMAP.md) · [Compatibilidad con Word](#compatibilidad-con-word)

Procesador de textos local para Linux. La candidata 1.0.0-rc.6 incorpora verificación del DOCX antes de guardar y pruebas de intercambio reproducibles. Usa la cinta compacta, las miniaturas y los temas de Helion Slides. El editor, la composición de páginas, los archivos DOCX y el instalador están escritos en Rust. La interfaz usa GTK4 y libadwaita. Pango mide las líneas y Cairo dibuja las páginas y el PDF.

## Inicio y preferencias

Crea un documento en blanco o elige un informe ejecutivo, una carta formal, un contrato o un trabajo universitario. En Inicio, **Ctrl+N** crea un archivo en blanco y **Ctrl+O** abre el selector de archivos. También puedes volver a los documentos recientes. Al abrir un archivo desde el escritorio entras directamente al editor.

Pulsa el logotipo de Helion para volver a **Inicio → Configuración** sin cerrar el trabajo actual. Docs, Slides y Sheets comparten la opción de mostrar Inicio, el destino predeterminado de Nextcloud y los ajustes de impresora, escala de grises y doble cara. En **Nextcloud**, guarda la carpeta predeterminada o URL WebDAV y vincula cada archivo con **Sincronizar ahora**. En **MCP**, elige qué ventanas pueden compartir texto y recibir propuestas. La barra lateral queda dedicada al chat y a la revisión de propuestas.

## Helion Core

La biblioteca [Helion Core](https://github.com/exo273/helion-core) es privada. Para compilar necesitas acceso a los dos repositorios y libsoup 3. Puedes usar `CARGO_NET_GIT_FETCH_WITH_CLI=true cargo build --locked` con Git autenticado.

- Chat usa el proveedor elegido. Activa «Incluir texto del archivo» para adjuntar su contenido. El historial local se incluye en las consultas posteriores.
- Nextcloud trabaja con la última versión guardada en .docx. Elige una carpeta local sincronizada o una URL WebDAV HTTPS, marca la opción automática si la necesitas y pulsa «Sincronizar ahora». Las versiones remotas se guardan por separado para revisión.
- Ejecuta `helion-docs --mcp` desde tu cliente MCP. Activa la lectura en cada ventana que quieras compartir. Las herramientas `helion_docs_list`, `helion_docs_read` y `helion_docs_suggest` funcionan por el bus de sesión local. Las propuestas requieren permiso y aprobación antes de insertarse.

## Formato rápido

En **Inicio**, usa las dos letras A junto al tamaño para aumentar o reducir la fuente. El marcador aplica el resaltado y la A con una línea de color cambia el texto. Pulsa el icono para repetir el último color de esa ventana o abre la flecha para elegir uno de los 32 tonos o **Personalizar**. El menú del marcador también permite **Quitar resaltado**.

## Selección visual

En **Insertar → Tabla**, mueve el puntero por la cuadrícula y haz clic para insertar una tabla vacía. También puedes usar las flechas y pulsar **Enter**. La vista previa indica columnas × filas. Para tamaños mayores, ajusta los campos numéricos hasta 32 columnas y 80 filas y pulsa **Insertar**. **Esc** cancela.

**Tamaño** ofrece una vista previa de cada tamaño de letra y admite valores personalizados. Hay tarjetas para interlineado, secciones, listas multinivel, estilos, filas y columnas, ajuste de imágenes y referencias. El borde de color identifica el ajuste activo en las galerías de formato.


![Documento de ejemplo en Helion Docs](editor.png)

## Candidata 1.0.0-rc.4

El editor dibuja las páginas visibles y un margen de desplazamiento. La selección y el cursor se superponen al contenido de la página. Al escribir en documentos con tablas o imágenes reutiliza las imágenes decodificadas y la composición de párrafos sin cambios. La exportación sigue procesando todas las páginas.

## Candidata 1.0.0-rc.3

**Pendiente de validación en Word de escritorio.** Consulta los [resultados de compatibilidad y distribución](VALIDACION.md) antes de trabajar con archivos importantes. Conserva siempre los originales.

Al guardar un DOCX desde el editor, Helion vuelve a abrir los bytes en memoria. Si la lectura falla o detecta diferencias en el texto, las notas, el número o descripción de las imágenes, los comentarios o el texto de las revisiones, cancela la escritura. Esta comprobación cubre el contenido ya importado. Las diferencias visuales y los elementos omitidos al leer el archivo original requieren revisión adicional.

En **Guardar como** elige **DOCX** u **ODT**. ODT permite intercambiar texto, formato básico, tablas e imágenes con Writer. Conserva una copia DOCX para las revisiones, secciones y objetos avanzados. DOC binario y archivos de Office cifrados quedan fuera de esta versión. Para editarlos, abre el original en una aplicación compatible y guarda una copia DOCX sin contraseña si corresponde.

## Empezar

Abre **Archivo → Bienvenida** para experimentar con una copia de la [guía editable](Bienvenida.docx). En **Disposición → Papel** elige un formato. **Personalizar** permite introducir el ancho, el alto y los cuatro márgenes en milímetros. Las medidas se aplican a la sección donde se encuentra el cursor.

![Selector de papel](papel.png)

| Papel | Medidas en mm |
| --- | --- |
| A4 | 210 × 297 |
| Carta · Letter | 215,9 × 279,4 |
| Legal | 215,9 × 355,6 |
| Oficio | 215,9 × 330,2 |
| A3 | 297 × 420 |
| A5 | 148 × 210 |
| B5 ISO | 176 × 250 |
| Tabloide | 279,4 × 431,8 |
| Ejecutivo | 184,15 × 266,7 |

Cuando un párrafo llega al margen inferior, continúa en la siguiente página. El cambio de zoom conserva los saltos. Pulsa **Ctrl+Intro** para iniciar un párrafo en otra página o **Mayús+Intro** para saltar de línea. Las miniaturas permiten desplazarse entre hojas.

## Rendimiento, teclado e idiomas en 0.9.0

**Vista → Idioma de la interfaz** o **Ctrl + Alt + Mayús + L** abre el selector. Elige un idioma, pulsa **Aplicar** y reinicia Docs. La preferencia es independiente del idioma de corrección de cada documento. El español es el idioma inicial. También hay catálogos para inglés, francés, alemán, italiano, portugués, neerlandés, polaco, sueco, checo, rumano, griego, ucraniano y ruso. Cubren la cinta, la ayuda de atajos, el estado y los controles frecuentes. Algunos diálogos avanzados, mensajes y documentos de ejemplo siguen en español. Los catálogos incluyen traducciones automáticas con revisión parcial.

Pulsa **F6** para pasar del documento a la cinta. Usa las flechas entre pestañas, **Tab** para avanzar a los controles y **Esc** o **F6** para volver al documento. En una tabla, **Tab** y **Mayús + Tab** cambian de celda. **F1** permite buscar comandos en el idioma seleccionado.

El lienzo implementa GtkAccessibleText y comunica el texto, cursor, selección y posición en la tabla. Se verificaron las consultas de GTK y una secuencia de edición por teclado en una pantalla virtual. Queda pendiente una sesión con Orca. La cabecera se compacta por debajo de 860 píxeles lógicos. Usa **Vista → Ajustar ancho** si la hoja no cabe.

La composición incremental reutiliza párrafos antes y después de una edición local cuando coinciden el flujo de página y los estilos. Los cambios estructurales y documentos con listas, tablas, campos, imágenes o secciones adicionales utilizan la composición completa. Consulta las [mediciones reproducibles](RENDIMIENTO.md).

## Revisión compartida en 0.8.0

Prueba el [DOCX de dos revisores](Revision.docx) y compara el resultado con el [PDF final](Revision.pdf). La ampliación del año ya se aceptó. El cambio de martes a jueves sigue pendiente como una eliminación y una inserción.

1. En **Revisar → Autor**, comprueba qué nombre se incluirá en el archivo. Por defecto se usa el nombre de la cuenta local.
2. Selecciona texto y pulsa **Ctrl + Alt + M**. En **Comentarios** puedes editar, responder, resolver y reabrir el hilo.
3. Activa **Control de cambios** con **Ctrl + Mayús + E**. El editor subraya las inserciones en verde y marca el punto de las eliminaciones en rojo.
4. Abre **Comparar vistas** para leer el original, las marcas o el resultado final. En **Cambios** puedes ir al texto y aceptar o rechazar cada marca por separado o todas juntas. Desactivar el seguimiento conserva las marcas pendientes.
5. Guarda el DOCX para intercambiar las revisiones. El PDF muestra la versión final sin marcas.

El seguimiento cubre inserciones y eliminaciones de texto ordinario. Los cambios de formato, saltos de párrafo, campos, objetos y estructura de tablas quedan fuera del seguimiento. Conserva una copia del original si necesitas revertir esas operaciones.

**Revisar → Versiones** permite guardar una instantánea del documento y abrir versiones anteriores en ventanas independientes. Al sobrescribir el mismo DOCX se conserva automáticamente una copia local del archivo anterior. El historial está asociado a la ruta del archivo y puede contener texto eliminado. Para conservar una versión recuperada, usa **Guardar como** con otro nombre.

## Documentos largos en 0.7.0

Abre el [cuaderno de campo de 51 páginas](Memoria.docx) o prueba los enlaces del [PDF](Memoria.pdf). En la primera página, el último recorrido lleva a la página 51.

1. Aplica **Título 1**, **Título 2** o **Título 3** a los apartados. Abre **Referencias → Esquema** para navegar, plegar los subtítulos en la barra lateral o mover un apartado con sus páginas, imágenes y tablas. Las flechas intercambian apartados del mismo nivel.
2. Sitúa el cursor al principio del párrafo donde quieras insertar el **Índice**. Pulsa **F9** después de editar y antes de guardar, imprimir o exportar. En el editor usa **Ctrl + clic** para seguir un enlace interno.
3. **Marcador** nombra el párrafo actual. **Referencia cruzada** inserta el texto de un destino o su número de página. **Numerar pie** añade un pie debajo del párrafo o de la tabla, con una secuencia para figuras y otra para tablas.
4. **Nota al pie** y **Nota al final** añaden llamadas numeradas. Coloca el cursor junto a una llamada y usa **Editar nota o cita** para cambiar el contenido. Si las notas superan el espacio reservado al pie de la página, el excedente continúa al final del documento.
5. En **Cita** escribe la referencia bibliográfica completa. Usa **Bibliografía** para listar las fuentes en orden de aparición. Las entradas idénticas comparten número. El formato de cada fuente se escribe manualmente.

El DOCX utiliza marcadores, hipervínculos y notas nativos. Docs guarda su propia información de actualización para índices, pies, citas y referencias. Otros editores pueden conservar el texto visible y descartar esa información. Guarda una copia original de Docs. El PDF ofrece un panel de marcadores y enlaces internos.

## Imágenes y objetos en 0.6.0

Abre el [informe de ejemplo](Objetos.docx) y compáralo con su [PDF](Objetos.pdf). En **Insertar**, elige **Imagen** para añadir una foto PNG o JPEG en la posición del cursor. También puedes pegarla desde el portapapeles.

- Haz clic para seleccionar el objeto y arrastra una esquina para cambiar su tamaño sin deformarlo. Arrastra el centro para cambiar su posición en el texto o mover el anclaje a otro párrafo.
- Haz doble clic o usa **Editar objeto** para definir el ancho en puntos, añadir texto alternativo y elegir cómo se distribuye el texto. Puedes recortar las fotos por los cuatro lados con vista previa. El recorte conserva la imagen original en el DOCX.
- **En línea** permite varias imágenes por párrafo. **Izquierda** y **Derecha** reservan un lateral del párrafo y el texto recupera el ancho completo debajo de la imagen. **Centrado** reserva una franja completa. Se admite un objeto flotante por párrafo. En las tablas se usa la disposición en línea.
- **Reemplazar** cambia la imagen, conserva el ancho, el anclaje y el texto alternativo y reinicia el recorte. **Pie de imagen** añade un párrafo editable debajo del párrafo de anclaje.
- **Forma** incluye las 28 siluetas de Helion Slides. **Cuadro de texto** crea un recuadro de texto breve. **Gráfico** ofrece columnas, líneas, circular y anillo. Introduce entre 2 y 30 valores no negativos separados por espacios. Se admite la coma decimal y al menos un valor debe ser mayor que cero.

Docs guarda una representación PNG de cada objeto y sus datos de edición en el DOCX. En Word y Writer se muestran como imágenes. Otros editores pueden eliminar los datos internos al guardar. Conserva una copia de Docs para volver a editar los valores, el texto y los colores.

## Tablas en 0.5.0

Abre el [ejemplo de tres páginas](Tablas.docx) y compáralo con el [PDF](Tablas.pdf). Para empezar desde cero, usa **Insertar → Tabla**. Con el cursor en una celda, abre la pestaña **Tabla**.

- **Intro** añade un párrafo en la celda. **Mayús+Intro** inserta un salto de línea. **Tab** avanza y crea una fila al final. **Mayús+Tab** retrocede.
- Arrastra el borde interno entre dos columnas para repartir su ancho o el borde inferior de una fila para cambiar su altura mínima. **Distribuir** iguala los anchos o las alturas mínimas.
- **Filas** y **Columnas de tabla** permiten insertar o eliminar. **Combinar** une las celdas seleccionadas de una fila o la celda actual con la siguiente. **Dividir** vuelve a separar una celda combinada por sus primeros saltos de párrafo.
- **Opciones de fila** permite repetir la primera fila y controlar si la fila actual puede dividirse entre páginas. Una fila más alta que una página continúa en la siguiente.
- **Estilos de tabla** ofrece nueve diseños, vista previa con una muestra de los datos y controles de fondo, texto y bordes. Puedes diferenciar encabezado, filas pares e impares, primera columna y totales. Escribe un nombre antes de aplicar para guardar el estilo en este equipo. Reutilizar un nombre actualiza ese estilo. El DOCX conserva el aspecto aplicado.

## Estilos, listas y plantillas en 0.4.0

En **Archivo → Plantillas** puedes abrir un informe ejecutivo, una carta formal, un contrato o un trabajo universitario. Cada miniatura representa la primera página. La plantilla se abre en un documento nuevo. **Archivo → Guardar plantilla** conserva el contenido completo, las imágenes y el formato en una copia local. Sustituye los datos personales por marcadores antes de guardarla. La instalación nativa usa `~/.local/share/helion-docs/templates/` por defecto.

- **Inicio → Estilos** muestra los estilos de párrafo y carácter. Elige un estilo para aplicarlo o pulsa el lápiz para editarlo. Al crearlo, selecciona una base del mismo tipo y deja vacías las propiedades que quieras heredar.
- En las cuatro plantillas, cambia el color o la familia de **Títulos del documento** para actualizar los tres niveles sin modificar sus tamaños. Las propiedades de formato local que difieren de la base se conservan.
- **Formato → Multinivel** activa numeración decimal o viñetas. Tab aumenta el nivel y Mayús+Tab lo reduce, hasta nueve niveles. En tablas, Tab sigue navegando entre celdas. El menú permite reiniciar en 1 o continuar la lista anterior.
- Abre el [contrato editable](Contrato.docx) y su [PDF](Contrato.pdf) para comprobar la secuencia 1, 1.1, 1.2 y 2. Es un ejemplo de formato con campos por completar.

## Secciones y composición en 0.3.0

Abre el [ejemplo de cuatro páginas](Secciones.docx) y compáralo con su [PDF](Secciones.pdf). La portada Carta va sin número, las dos hojas A4 usan números 1 y 2 y el anexo Legal horizontal continúa con el 3.

1. Coloca el cursor al comienzo del anexo y elige **Disposición → Sección → Página siguiente**. La barra de estado indica la sección activa. Para quitar el salto, vuelve a **Sección** y elige usar la anterior.
2. Cambia el papel, la orientación y los márgenes. El salto **Continuo** comparte hoja si se conservan las medidas y los márgenes y no se reinicia la numeración. El encabezado de la hoja compartida pertenece a la sección que la inició.
3. En **Insertar → Encabezado y pie**, define el texto y la numeración general. Activa primera página o páginas pares distintas cuando corresponda. El valor 0 continúa la numeración y el 1 la reinicia.
4. En **Disposición → Columnas**, elige de una a doce columnas iguales y su separación. El texto llena cada columna antes de pasar a la siguiente. La última página no se equilibra automáticamente.
5. En **Disposición → Párrafo**, introduce los tabuladores izquierdos en milímetros, la sangría de primera línea (negativa para francesa) y los espacios antes y después. Puedes evitar viudas y huérfanas, mantener todas las líneas juntas o conservar el párrafo junto al siguiente cuando haya espacio.
6. **Vista → Regla** muestra centímetros sobre las hojas. **Marcas ¶** señala espacios, tabulaciones y saltos. Ambas ayudas son solo de pantalla.

## Escritura y revisión

- **F7** abre el corrector local por documento. Elige el idioma, revisa sugerencias, corrige o ignora cada palabra. El diccionario personal se guarda en `~/.local/share/helion-docs/words/`. Se necesitan diccionarios Hunspell UTF-8. Puedes colocar los pares `.dic` y `.aff` en `~/.local/share/helion-docs/dictionaries/`. La revisión es manual.
- **Ctrl+V** admite HTML básico del portapapeles, incluidos negrita, cursiva, subrayado y enlaces. **Ctrl+Mayús+V** usa texto sin formato. Los estilos CSS complejos, RTF e imágenes incrustadas en HTML no se importan.
- **Ctrl+K** permite añadir o editar un enlace en la selección o bajo el cursor. Vacía la dirección para quitarlo.
- **↑ y ↓** recuerdan la columna visual. Usa Mayús para extender la selección o arrastra hacia el borde de la ventana para desplazarte entre páginas.
- **F1** busca atajos por nombre o tecla. La cinta muestra las combinaciones al pasar el puntero.

## Edición

- **Inicio y Formato** incluyen fuentes, tamaño, color, resaltado, negrita, cursiva, tachado, subrayado, tres niveles de títulos, alineación, viñetas y numeración.
- **Insertar** añade imágenes, fechas, símbolos, tablas, encabezado, pie y número de página. Usa Tab y Mayús+Tab para recorrer las celdas. En **Tabla** puedes añadir filas o columnas y convertir las celdas en texto tabulado.
- **Disposición** permite ajustar también la orientación, las sangrías y el interlineado.
- **Revisar** permite contar palabras, buscar con o sin distinción de mayúsculas y filtrar palabras completas. Selecciona un fragmento antes de abrir Buscar y marca **Solo en la selección inicial** para limitar los cambios. Ctrl+Z revierte el reemplazo conjunto.
- **Vista** controla las miniaturas, el zoom y la apariencia clara, oscura o del sistema. El papel conserva su fondo blanco.
- **Archivo** abre DOCX, guarda documentos, exporta PDF e imprime. **Recuperar** permite abrir los borradores guardados cada ocho segundos en el directorio de datos de la aplicación, de forma predeterminada en `~/.local/share/helion-docs/recovery/`. El inicio muestra los borradores pendientes con fecha y extracto. Se conservan al cancelar o fallar el guardado y se eliminan al guardar el documento o descartar los cambios.

### Teclado

[Guía de atajos de Docs](ATAJOS.md) · [Referencia oficial de Microsoft Word](https://support.microsoft.com/en-us/accessibility/word/keyboard-shortcuts-in-word)

**F1** abre el buscador. **Mayús + F10**, la tecla de menú o el clic derecho muestran las acciones de la selección, el objeto o la tabla. En RC3, **Ctrl + Mayús + S** abre los estilos, **Ctrl + Mayús + L** activa las viñetas y **Ctrl + Mayús + M** reduce la sangría.

| Acción | Teclas |
| --- | --- |
| Ayuda | F1 |
| Nuevo, abrir, guardar | Ctrl+N, Ctrl+O, Ctrl+S |
| Guardar como | F12 |
| Buscar y reemplazar | Ctrl+F o Ctrl+H |
| Seleccionar todo, copiar, cortar, pegar | Ctrl+A, Ctrl+C, Ctrl+X, Ctrl+V |
| Deshacer y rehacer | Ctrl+Z, Ctrl+Y |
| Negrita, cursiva y subrayado | Ctrl+B, Ctrl+I, Ctrl+U |
| Izquierda, centro, derecha, justificar | Ctrl+L, Ctrl+E, Ctrl+R, Ctrl+J |
| Interlineado sencillo, 1,5 o doble | Ctrl+1, Ctrl+5, Ctrl+2 |
| Imprimir | Ctrl+P |
| Acercar o alejar | Ctrl+rueda |

## Compatibilidad con Word

Puedes editar DOCX y ODT. Al abrir un archivo existente, el primer guardado solicita una copia con otro nombre para preservar el original. Los siguientes guardados de esa ventana actualizan la copia. Los formatos binarios DOC y los archivos cifrados quedan fuera de esta versión.

Si otra ventana tiene el destino abierto, Docs pide otro nombre. Si la copia cambia en disco, permite abrir la versión externa en otra ventana o guardar aparte. Al abrir y al exportar una copia, Docs avisa de los elementos detectados que podrían perderse. La detección es parcial.

El lector admite un subconjunto de WordprocessingML. Se admiten secciones continuas y de página siguiente, encabezados y pies de texto y numeración decimal al pie. Las columnas desiguales, los saltos de página par o impar, los tabuladores no alineados a la izquierda y los encabezados con objetos pueden simplificarse. La impresión en papel mixto depende del controlador y las bandejas disponibles. Las tablas admiten anchos proporcionales, alturas mínimas y uniones horizontales. Las combinaciones verticales, tablas anidadas y estilos externos complejos pueden simplificarse. Se admiten varias imágenes en línea por párrafo e hipervínculos de texto. Los anclajes absolutos y contornos complejos, estilos avanzados, numeraciones romanas, alfabéticas o personalizadas, campos avanzados, notas con formato complejo y revisiones estructurales pueden simplificarse o perderse. Comprueba el contenido antes de compartirlo. Para conservar la composición visible usa **Exportar PDF**. Word puede ajustar líneas y páginas de otro modo, especialmente cuando sustituye fuentes.

Se ha comprobado el intercambio con LibreOffice Writer. Falta la verificación directa en Microsoft Word de escritorio. LibreOffice no se necesita para ejecutar la aplicación.

## Instalación

En Linux x86-64 con las bibliotecas de GTK4, libadwaita y Hunspell, descomprime el paquete nativo y ejecuta `./helion-docs --install` en la carpeta HelionDocs. Instala el ejecutable en `~/.local/bin` y registra el lanzador en el directorio de aplicaciones del usuario. El instalador utiliza el icono azul del conjunto Helion.

El paquete Flatpak necesita GNOME Platform 51. Instálalo con `flatpak install --user ./Helion-Docs-1.0.0-rc.6-x86_64.flatpak`. Su identificador es `io.github.exo273.HelionDocs`.

## Compilación y pruebas

Se necesitan Rust estable con soporte de la edición 2024, Cargo, pkg-config, GTK 4.14 o posterior, libadwaita 1.5 o posterior, Cairo, Pango y Hunspell con sus archivos de desarrollo. Se recomienda instalar Liberation Serif y Liberation Sans.

```sh
cargo build --locked
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo run --locked -- Bienvenida.docx
```

Para las pruebas de intercambio, vuelve a guardar Bienvenida.docx desde Writer en otro directorio y pasa su ruta con la variable EXTERNAL_DOCX. La variable DOCS_FIXTURES permite escribir pares de archivos DOCX y PDF de prueba en un directorio existente.

### Generar los paquetes

Desde la raíz del proyecto y con LibreOffice, desktop-file-utils, Flatpak, GNOME Platform 51, las herramientas de compilación y las dependencias instaladas, ejecuta lo siguiente.

```sh
rustc --edition 2024 tools/release.rs -o target-release
./target-release
```

Los paquetes y las sumas SHA-256 se crean en `dist/`. El programa de empaquetado ejecuta las pruebas ordinarias, las de intercambio con Writer y las mediciones de rendimiento. Las pruebas gráficas se ejecutan por separado en sesiones aisladas, como se describe en [Validación](VALIDACION.md).

## Plantillas de OpenDocument

En **Archivo → Abrir**, selecciona una plantilla **.ott** para empezar una copia nueva. Al guardar, elige un nombre y selecciona **ODT** para seguir trabajando en OpenDocument. La plantilla original se conserva. Revisa las listas, las secciones y el formato de página.
