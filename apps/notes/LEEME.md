# Helion Notes 1.0.0-rc.2

Esta es la primera candidata a la versión 1.0. Conserva el formato de biblioteca de 0.17.4. Para comprobar la versión instalada ejecuta `~/.local/bin/helion-notes --version`.

Editor local para Linux con Rust, GTK 4.12+, libadwaita 1.5+, GtkSourceView 5, Hunspell 1.7 y WebKitGTK 6. La compilación incluida se preparó para CachyOS x86-64. Ejecuta `./instalar.sh` como usuario normal. Para compilar desde el código fuente con Rust estable y las cabeceras de GTK y libadwaita, ejecuta `cargo build --release --locked`, copia `target/release/helion-notes` a esta carpeta y vuelve a ejecutar el instalador.

## Idiomas y ortografía

Abre **Idioma y ortografía** con el botón **abc** de la barra superior. El español es el idioma inicial. También puedes elegir inglés, francés, alemán, italiano, portugués, neerlandés, polaco, sueco, checo, rumano, griego, ucraniano o ruso. Pulsa **Aplicar** y vuelve a abrir Helion para cambiar la interfaz. Tus notas conservan su idioma. Algunas traducciones automáticas aún requieren revisión y ciertos controles externos pueden aparecer en otro idioma.

El **Idioma de escritura** se aplica al momento de guardar la preferencia y es independiente de la interfaz. Activa **Revisar ortografía** y haz clic derecho sobre una palabra subrayada para corregirla, ignorarla temporalmente o añadirla al diccionario personal. El corrector revisa el cuerpo de la nota sin conexión, omite código, enlaces y direcciones de correo y no comprueba gramática.

Instala Hunspell 1.7 (para compilar en Debian, `libhunspell-dev`) y los diccionarios que necesites. Helion busca diccionarios del sistema y de ONLYOFFICE. También puedes colocar pares UTF-8 como `es_ES.aff` y `es_ES.dic` en `~/.local/share/helion-notes/dictionaries/` y reiniciar. Las palabras personales se guardan por idioma en `~/.local/share/helion-notes/words/` y las preferencias en `~/.config/helion-notes/language.json`.

## Editar espacios

Los 64 iconos se agrupan en ocho categorías. Busca por nombre o categoría, por ejemplo «Derecho», «Balanza» u «Oficina».

En el selector de espacios, pulsa el lápiz de cualquier fila para cambiar el nombre o el icono. El nombre del archivo de Nextcloud se conserva. Puedes consultarlo en el panel de sincronización y usar el nombre original al conectar otro equipo.

Para eliminar el espacio, pulsa la papelera y confirma. Debe quedar al menos un espacio. La eliminación afecta a todas las páginas locales del espacio, incluso las de la papelera. Los archivos remotos, las fichas y las versiones anteriores se conservan por separado.

Antes de eliminar, Helion guarda la biblioteca completa en `antes-eliminar-espacio-*.json` junto a `documentos.json`. Para recuperar esa copia, cierra Helion, respalda la carpeta de datos actual y copia el archivo de respaldo como `documentos.json`. Esto restaura todos los espacios a la fecha de la copia.

## Estudiar

Abre una página y pulsa **Estudiar** para crear fichas de pregunta y respuesta. Repasa las pendientes del espacio, muestra la solución y elige una dificultad. La primera vez, Otra vez programa 10 minutos, Difícil un día, Bien dos y Fácil cuatro. Los intervalos posteriores dependen de la respuesta anterior. En **Mis fichas** puedes corregir o eliminar una ficha. Las fichas se ocultan si su página está en la papelera. El archivo local `fichas.json` junto a `documentos.json` contiene las preguntas, respuestas y fechas de repaso. No se sincroniza con Nextcloud y puede conservar datos de páginas eliminadas. Inclúyelo en tus copias locales.

En **Asistente IA** o desde **IA** al seleccionar texto, elige selección, página o cuaderno del espacio activo. **Ver fuentes** muestra el texto y los títulos que se incluirán en la solicitud, con un máximo de 50 000 caracteres. Se excluyen las imágenes y la papelera. Pulsa Enviar para compartir las fuentes con el proveedor elegido, independientemente del permiso de lectura por MCP. Con agentes de escritorio usa Copiar y abrir y pega la respuesta en la vista editable.

Puedes pedir resúmenes, esquemas, preguntas, fichas, revisión de redacción o una consulta libre. Comprueba las citas antes de guardar. Crear nota enlaza las páginas aportadas como contexto. Reemplazar selección inserta texto plano y conserva una versión anterior. Para importar fichas revisa que cada línea tenga el formato `pregunta | respuesta`. Se vinculan a la página abierta. Cambiar el alcance, la tarea o el proveedor limpia la propuesta.

## Prueba rápida

Ejecuta `./ejemplos.sh` desde esta carpeta o `~/.local/bin/helion-ejemplos` después de instalar. Los ejemplos se guardan aparte en `$XDG_DATA_HOME/helion-notes/ejemplos/documentos.json`. En Estudio de color, abre la tarjeta y cambia la colección entre tabla, galería y Kanban. En Taller de diagramas pulsa Editar en cada bloque. En Tirada de otoño prueba las celdas y el editor de código.

## Escribir

Crea una página con Ctrl+N. Pulsa Intro en el título para escribir. Selecciona texto y usa el panel derecho, o pulsa Ctrl+B, Ctrl+I y Ctrl+U. Pulsa una casilla para marcarla. Para agrupar páginas escribe el mismo nombre de cuaderno en Info. Las vistas de la izquierda abren la biblioteca del espacio activo. Para restaurar, abre la página en la papelera y pulsa la flecha de restauración.

Ctrl+L y Ctrl+R alternan los paneles. Ctrl+F busca en títulos, carpetas y contenido. El guardado es automático y Ctrl+S lo fuerza. Deshacer y rehacer se aplican a la edición de texto y bloques de la página abierta. La exportación HTML conserva el texto con formato básico y no incorpora la portada.

## Pestañas, buscador y enlaces

Cada página se abre en una pestaña del espacio activo. Ctrl+Tab y Ctrl+Mayús+Tab recorren las pestañas. Ctrl+W cierra la actual sin eliminar la página. Al cambiar de pestaña se conserva la posición del cursor y el historial de deshacer. Las pestañas duran una sesión y se cierran si Nextcloud reemplaza la biblioteca.

Pulsa Ctrl+K para buscar en títulos, cuadernos y texto del espacio, incluidas las subpáginas. Elige con las flechas y pulsa Intro. Esc cancela.

Escribe `[[` en el cuerpo de la nota para enlazar otra página del espacio. Selecciona el destino y pulsa Intro. Ctrl+clic abre el enlace. El texto se puede editar y conserva su destino aunque cambie el título de la página. El panel izquierdo del destino muestra los enlaces entrantes. El PDF incluye el texto de estos enlaces y conserva su índice propio de subpáginas.

## Exportar a PDF

Abre una página y pulsa **Ctrl+P** o elige **Exportar página → Exportar a PDF** en la barra superior. También puedes usar **Exportar PDF** en el panel de información. Elige el nombre y la carpeta de destino.

Helion genera el PDF localmente en A4 con fondo blanco y texto seleccionable. Incluye la portada si está activada, las decoraciones, imágenes, tablas y vistas previas de diagramas y fórmulas. El PDF incluye la página abierta y todas sus subpáginas y tarjetas visibles, en orden jerárquico. Para exportar una sola rama, ábrela antes de pulsar Ctrl+P.

Si hay subpáginas, Helion añade un índice clickeable, marcadores anidados para el lector de PDF y numeración. Cada sección empieza en una hoja nueva. Usa **Volver al índice** para regresar a la hoja del índice que contiene esa sección o **Página superior** para subir un nivel.

## Datos

La biblioteca se guarda en `$XDG_DATA_HOME/helion-notes/documentos.json`, normalmente `~/.local/share/helion-notes/documentos.json`. Para hacer una copia externa, cierra la aplicación y copia la carpeta de datos completa y tus imágenes de portada. Las portadas personalizadas se referencian por su ruta local. La sincronización con Nextcloud es opcional. Los archivos locales no se cifran en la aplicación. Las imágenes insertadas y las vistas previas se incluyen en el JSON. Usa Helion Notes 0.6 o posterior para abrir los bloques nuevos.

## Espacios y cuadernos

Usa Nuevo espacio y el selector superior para separar bibliotecas. Los espacios son filtros dentro del mismo archivo local. Tu biblioteca anterior se integra en Mi espacio. Las carpetas se muestran como cuadernos. Un cuaderno existe mientras tenga páginas activas. Las páginas de la papelera se pueden restaurar.

Desde Info puedes mover una página de espacio o asignarle un cuaderno. En Estilo elige una ilustración o una imagen local y pulsa Usar como portada del cuaderno. Esto vincula la miniatura del cuaderno a esa página. Sin una portada fijada, la galería elige la última página creada con portada. Ctrl+H vuelve a la biblioteca. El selector de cuadrícula o lista conserva tu preferencia.

## Índice, páginas y tarjetas

En Formato o Insertar elige Página o Tarjeta. Se abre la nueva página para escribir. Usa Alt+↑ o la flecha superior para volver. El enlace aparece en la posición del cursor. Quitar el enlace conserva la página en el índice. Las subpáginas sin enlace aparecen sobre el cuerpo. Duplicar conserva las referencias a las subpáginas originales. Las tarjetas muestran la portada si está activada. En Info puedes cambiar la presentación de una subpágina o hacerla independiente. El índice de la izquierda incluye la jerarquía y los encabezados del documento actual.

Mover una página de espacio o cuaderno mueve sus descendientes y la separa de su página superior. Al enviar una página a la papelera, sus subpáginas siguen accesibles en la biblioteca. Restaurarla recupera sus enlaces. La búsqueda incluye las subpáginas. Duplicar y exportar HTML afectan solo al contenido de la página activa.

## Apariencia

El selector superior cambia toda la aplicación entre Sistema, Claro y Oscuro. En Estilo puedes personalizar el papel, borde, texto y fondo exterior de la página actual. Escribe un nombre y pulsa el icono de guardar para reutilizar los cuatro colores como tema. Guardar con el mismo nombre actualiza esa paleta. El tema Sistema de la página sigue el modo de la aplicación. Los demás mantienen su paleta.

En **Estilo → Galería de temas** puedes buscar entre doce temas y tus paletas guardadas. Las miniaturas muestran el título y un fragmento de la nota. Pulsa una miniatura para aplicar sus colores o Esc para salir. En **Tipografía y fondo** elige la fuente, el tamaño del texto, el interlineado y un fondo plano, degradado o de puntos. Estos ajustes se conservan por página y se heredan al crear subpáginas. Las paletas guardadas reutilizan los cuatro colores de forma independiente.

Arrastra la portada en el editor para cambiar el encuadre. Si apenas sobra imagen, el primer arrastre amplía al 125 %. En **Estilo → Portada** el zoom admite del 100 al 250 %. La flecha junto al zoom restablece el centro y el tamaño original. La biblioteca, las tarjetas y el PDF adaptan el encuadre a cada marco. No se modifica la imagen original. El PDF conserva su fondo blanco y tipografía de impresión.

## Listas, tablas y diagramas

Para empezar una lista escribe `-`, `1.` o `[]` seguido de un espacio. Intro continúa la lista y en una línea vacía sale del nivel actual. Tab y Mayús+Tab ajustan la sangría. Ctrl+Intro alterna la tarea. También puedes seleccionar varias líneas y elegir Viñetas, Números o Tareas en Insertar.

En Insertar elige Tabla. Pulsa una celda para editarla. Intro baja una fila y crea una al llegar al final. Los botones añaden filas y columnas después de la seleccionada. El menú de tres puntos mueve, elimina y ordena por columna conservando el encabezado. El botón de copiar usa texto con tabulaciones. Para traer celdas de Calc, cópialas y elige Pegar tabla TSV. Admite hasta 200 filas y 24 columnas de texto simple, sin fórmulas ni saltos dentro de una celda.

Los diagramas simples requieren Graphviz instalado en /usr/bin/dot. Usa Insertar → Diagrama → Editar. Elige una plantilla o escribe una conexión por línea. Usa LR para orientar de izquierda a derecha y TB de arriba abajo. Repite un nombre para conectar ramas. Una pregunta crea un rombo.

```
TB
Borrador -> ¿Listo?
¿Listo? -> Publicar
¿Listo? -> Corregir -> Borrador
```

Puedes guardar el diagrama como SVG. La exportación HTML incluye tablas y diagramas. Para deshacer un cambio de bloque usa la flecha superior o Ctrl+Z en el cuerpo del documento. El historial se reinicia al cambiar de página. 

## Color y resaltado

Selecciona texto o sitúa el cursor en una palabra. En Formato elige Texto o Resaltado y pulsa un color. Personalizado abre el selector del sistema para cualquiera de los dos. Automático quita la tinta personalizada y deja que la aplicación adapte el contraste al resaltado. Sin resaltado elimina solo el fondo. Si eliges ambos colores, se respetan aunque tengan poco contraste.

Despliega Más opciones para ver los estilos de párrafo, la alineación, la sangría, la fuente de página y Limpiar formato. Página y Tarjeta están en Insertar.

## Edición por bloques

Pasa el puntero por un párrafo, una tabla o un bloque incrustado. Arrastra el tirador ⠿ del margen izquierdo y suéltalo donde aparezca la línea de color. Cada párrafo se mueve completo, aunque ocupe varias líneas en pantalla.

Haz clic en ⠿ para insertar debajo, duplicar, subir, bajar o eliminar. Duplicar una referencia a una subpágina conserva el vínculo al original. Ctrl+Z deshace el cambio y Ctrl+Y lo rehace.

Escribe `# Título`, `## Subtítulo`, `### Encabezado` o `> Cita` y pulsa Intro al final del párrafo para aplicar el formato. Con Mayús+Intro conservas los caracteres literales.

## Herramientas de edición

Escribe `/` en una línea vacía o pulsa Ctrl+Espacio. Filtra las acciones escribiendo, elige con ↑ o ↓ y pulsa Intro. Esc cierra el menú. Selecciona texto para abrir la barra flotante y aplicar formato o resaltado translúcido. Usa Alt+Mayús+↑ o ↓ para mover párrafos y las flechas del bloque para reordenarlo. Formato → Más opciones permite convertir un párrafo en página o tarjeta.

En las tablas, haz clic en una celda para cambiar la alineación, negrita y formato numérico. Ctrl+V pega datos tabulados desde esa celda. Las colecciones tienen tres vistas sobre los mismos registros. El tablero usa Pendiente, En curso y Listo. Cambia el estado con el selector o arrastra el asa hacia otra columna.

## Archivos y motores locales

En Insertar → Imagen o archivo fuente puedes importar PNG, JPEG, .mmd, .mermaid, .tex y .excalidraw de hasta 32 MiB. Las fotos se guardan como PNG ajustado a 1600 × 1200. Conserva el original para mantener su resolución. El botón de guardar de cada bloque exporta su fuente o la imagen PNG.

Mermaid, MathJax y Excalidraw se ejecutan localmente en una ventana WebKitGTK. Guarda el bloque para actualizar la fuente editable y la vista previa. La exportación HTML incluye la vista previa estática. TeX admite expresiones matemáticas de MathJax. Los documentos LaTeX completos, los recursos web y la edición colaborativa quedan fuera de esta versión.

Los recursos ya vienen compilados en `engines/assets`. Para reconstruirlos entra en `engines`, ejecuta `npm ci` y luego `bash prepare.sh`. Las licencias están en `engines/licenses`.

## Decoraciones de párrafo

Sitúa el cursor en un párrafo o selecciona varios. En **Formato → Decoraciones** pulsa Enfoque para una barra lateral, Bloque para un fondo translúcido, Marco para un contorno o Línea para un trazo inferior. Al elegir un estilo se activa **Color → Decoración**. Usa la paleta o Personalizado. Automático recupera el color original de cada estilo. Puedes recolorear una selección con varias decoraciones sin modificar los párrafos sin decorar. El borrador de la sección elimina la decoración sin quitar la tinta ni el resaltado. También puedes buscar los estilos con Ctrl+Espacio.

Cada párrafo de texto admite una decoración independiente. Las filas con tablas, imágenes u otros bloques incrustados se omiten. Las decoraciones se guardan con el documento y se exportan a HTML.

## Historial y recuperación

En **Info → Guardar versión** puedes crear un punto de restauración antes de editar. Helion guarda el estado anterior al primer cambio de una página y agrupa los cambios posteriores en intervalos de un minuto mientras la editas. Conserva las últimas 30 versiones por página, incluidas las manuales, en la carpeta local `versiones/`. El historial comienza con esta versión de Helion y permanece en el equipo.

Abre **Info → Historial de versiones** y selecciona una fecha para ver un extracto de texto. **Abrir como copia** crea otra página. **Restaurar** guarda primero el estado actual y recupera el título, contenido, bloques y diseño. Conserva el cuaderno y la página superior actuales. Los enlaces dependen de que sus destinos sigan disponibles. Las imágenes externas de portada siguen dependiendo del archivo original.

Cada guardado de la biblioteca actualiza también `recuperacion.json`. Si el archivo principal falta o está dañado, al abrir Helion puedes recuperar la última copia válida. Se conserva el archivo dañado con el prefijo `danada-`. Ambas copias viven en el mismo directorio. Mantén también copias externas para cubrir una avería del disco.

## Nextcloud

Selecciona un espacio y abre Nextcloud en la barra izquierda. Pega la URL HTTPS de WebDAV que aparece en la configuración de Archivos de Nextcloud, o selecciona una carpeta que el cliente de escritorio ya sincronice. GNOME gestiona el inicio de sesión de WebDAV mediante GVfs. Usa una contraseña de aplicación cuando el servidor lo requiera. La URL debe apuntar a una carpeta existente y no debe incluir credenciales.

Pulsa **Sincronizar ahora** en cada equipo. Helion guarda un JSON por espacio. Incluye la papelera, las subpáginas, las imágenes insertadas y los bloques editables. Las rutas de portadas externas, permisos MCP y preferencias de escritorio quedan fuera. El archivo contiene texto legible. Usa una carpeta privada. Para descargar en otro equipo, crea un espacio vacío del mismo nombre y elige la misma carpeta.

La opción **Sincronización automática** está marcada al configurar un espacio nuevo. En las conexiones de versiones anteriores, actívala una vez por espacio. El cambio de la casilla se guarda al instante en conexiones existentes. Si cambias de carpeta, pulsa **Sincronizar ahora** para confirmar el nuevo destino.

Con Helion abierto, la app comprueba cada espacio conectado al arrancar, unos segundos después de editar y cada minuto. Las descargas esperan a que vuelvas a la biblioteca para no interrumpir la escritura. Coloca el puntero sobre Nextcloud para consultar el estado. Si cierras Helion antes de la subida, los cambios guardados se revisarán al abrir de nuevo. Si WebDAV solicita autenticación, vuelve a pulsar **Sincronizar ahora**.

Si ambos lados cambiaron, la sincronización automática deja el conflicto pendiente. Pulsa **Sincronizar ahora** para comparar los títulos de las páginas que difieren. **Usar este equipo** o **Usar Nextcloud** selecciona la versión de todo el espacio y conserva la otra en un espacio local independiente. **Cancelar** deja ambos lados intactos. También puedes usar **Descargar copia** para examinar el contenido antes de decidir. Helion no fusiona ediciones concurrentes. Antes de importar, guarda una copia local de la biblioteca en el directorio de datos con el prefijo `antes-nextcloud-`. Si usas el cliente de escritorio, espera a que termine de sincronizar entre equipos.

## Chat y agentes

Elige **Chat y agentes**. Codex usa `codex exec` en modo efímero, de solo lectura y con la búsqueda web y la consola desactivadas. Requiere Codex CLI reciente con sesión iniciada. El mensaje, hasta 16 000 caracteres del historial reciente y el contexto elegido se envían al proveedor. La página se adjunta como texto únicamente cuando se elige esa opción. Cierra el chat para descartar el historial en Helion. El uso del servicio está sujeto a los límites y condiciones de tu cuenta.

Con Claude Desktop, **Copiar y abrir** pone el mensaje en el portapapeles. Pégalo en la aplicación instalada y lee la respuesta allí. Helion no inicia sesión por ti ni accede a los tokens de Claude.

Para registrar el servidor local después de una instalación nueva, ejecuta `./conectar-agentes.py` y reinicia los clientes. El registro se conserva al actualizar. Para otros clientes MCP usa el ejecutable instalado en `~/.local/bin/helion-notes` con la opción `--mcp` mediante stdio. Expande la ruta absoluta si el cliente no interpreta la tilde.

Activa **Compartir este espacio por MCP** solo en los espacios que quieras exponer a los agentes conectados. Los clientes externos pueden consultar todos los espacios habilitados. En Codex y las llamadas de herramientas gestionadas directamente por Helion, el modo de consulta limita las herramientas de Helion al espacio activo. Los agentes externos conservan sus propios permisos. Las herramientas `helion_search` y `helion_read` son de solo lectura y excluyen la papelera. Desmarcar la casilla revoca futuras consultas, sin borrar información ya recibida por los clientes. La biblioteca de ejemplos y la personal se gestionan por separado.

## Proveedores de chat en 0.8

En **Chat y agentes**, abre el selector superior. Cambiar de proveedor borra la conversación de la ventana. El historial reciente se incluye al continuar, incluso si cambias de modo de contexto. Pulsa el icono de limpiar para empezar desde cero.

- **Kiro Crew** usa el comando instalado `kirocrew chat -m -`. Requiere una sesión configurada. Conserva las herramientas y permisos del agente, sin activar la aprobación automática. Los permisos MCP se aplican a las herramientas de Helion y no restringen otras capacidades del agente.
- **Antigravity y Cursor** abren sus aplicaciones de escritorio con el mensaje copiado. Pega con Ctrl+V y revisa antes de enviar. Los clientes pueden solicitar autorización para activar MCP. El registro de Kiro usa `~/.kiro/settings/mcp.json`, el de Cursor usa `~/.cursor/mcp.json` y el de Antigravity usa `~/.gemini/config/mcp_config.json`.
- **Hermes Agent** requiere su servidor de API en ejecución. La dirección inicial es `http://127.0.0.1:8642/v1` y el modelo es `hermes-agent`. Si el servidor pide autenticación, introduce la clave en el campo protegido. Para usar Helion como servidor MCP nativo de Hermes en el mismo equipo, añade la entrada siguiente dentro de `mcp_servers` de `~/.hermes/config.yaml` adaptando la ruta a tu usuario.

```yaml
mcp_servers:
  helion:
    command: "/home/usuario/.local/bin/helion-notes"
    args: ["--mcp"]
```

- **DeepSeek** usa `https://api.deepseek.com/chat/completions`. Escribe una clave de API o define `DEEPSEEK_API_KEY` en el entorno de Helion. El modelo inicial es `deepseek-flash`. Las llamadas pueden generar cargos.
- **Personalizado** acepta servidores compatibles con Chat Completions. Introduce la URL base como `http://127.0.0.1:11434/v1`, un nombre de modelo disponible en ese servidor y la clave si corresponde. También puedes pegar la URL completa terminada en `/chat/completions`. Para servidores remotos utiliza HTTPS. El botón de guardar conserva solo la dirección y el modelo, fuera de la biblioteca.

En los proveedores HTTP, el modo de consulta del espacio requiere que el servidor admita llamadas de herramientas o disponga de una conexión MCP propia. Helion puede enviar al proveedor los resultados de búsqueda y el texto de las páginas consultadas. La conexión HTTP admite hasta cinco rondas por mensaje. Usa Solo conversación o Adjuntar texto si tu modelo no implementa herramientas. Las claves escritas en la ventana se descartan al cerrar o cambiar de proveedor. Evita poner credenciales en las URL.
