<div align="center">
  <img src="helion-notes.svg" width="80" alt="">
  <h1>Helion Notes</h1>
  <p><strong>Notas · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Descargar · 1.0.0-rc.58](https://github.com/exo273/helion-notes/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Novedades](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.es.md) · [Issues](https://github.com/exo273/helion-notes/issues) · Markdown · PDF

<p align="center"><strong>Español</strong> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

**RC58**

El editor mantiene Insertar, Formato, Estilo e Información en el panel lateral. Elige la cinta para ver los iconos con sus nombres. La CLI permite consultar bibliotecas y exportar notas.

![Helion Notes · Formato y colores junto a la nota de bienvenida](docs/ribbon/notes.es.png)

<p><a href="#instalación">Instalación</a> · <a href="#idiomas-y-ortografía">Idiomas</a> · <a href="#primeros-pasos">Primeros pasos</a> · <a href="#estudio">Estudio</a> · <a href="#nextcloud">Nextcloud</a> · <a href="#chat-y-agentes">Agentes</a> · <a href="#atajos">Atajos</a> · <a href="LEEME.md">Manual</a></p>

Helion Notes guarda la biblioteca en tu equipo. Puedes escribir, buscar, organizar tareas, repasar fichas y exportar a PDF sin cuenta ni conexión. Si trabajas en varios equipos, puedes sincronizar espacios con **Nextcloud**. Si usas agentes, puedes enviarles fuentes concretas o habilitar consultas de solo lectura mediante **MCP**.

[Ejemplo editable · MD](showcase/es/notes.md) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.es.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/es/dark/notes.webp">
  <img src="showcase/es/light/notes.webp" width="100%" alt="Cuadernos con portadas ilustradas">
</picture>

### AppImage · Flatpak

Versión candidata. Trabaja con copias de tus archivos.

**AppImage** · Activa el permiso de ejecución en las propiedades del archivo y ábrelo con doble clic.

**Flatpak** · Helion Notes · GNOME 51

```sh
flatpak install --user ./Helion-Notes-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 se instala por separado si hace falta. El aislamiento puede limitar los agentes locales y las carpetas compartidas. Si recibiste un TAR, extráelo primero.

## Instalación

**Actualización desde una instalación anterior.** Si tu biblioteca está en otra ubicación, cierra la aplicación y haz una copia antes de actualizar. En una instalación vacía, copia `documentos.json`, `recuperacion.json`, `versiones/` y `fichas.json` si existen a `${XDG_DATA_HOME:-$HOME/.local/share}/helion-notes/`. No sobrescribas una biblioteca existente. Comprueba tus notas antes de reconectar Nextcloud. El nombre remoto es `Helion-<espacio>.json`. Actualiza los clientes MCP con la configuración de esta página y reinícialos.

### Desde el código fuente

Necesitas Git, Rust estable con Cargo y soporte para la edición 2024, un compilador de C, `glib-compile-resources` y `pkg-config`. Instala también las bibliotecas de desarrollo de GTK 4.12 o posterior, libadwaita 1.5 o posterior, GtkSourceView 5, WebKitGTK 6, Hunspell 1.7 y libsoup 3. Graphviz es opcional y se usa para los diagramas simples.

En CachyOS o Arch Linux, si aún no tienes estas dependencias, puedes instalarlas con Pacman. Si ya gestionas Rust con rustup, omite el paquete `rust`.

```bash
sudo pacman -S --needed base-devel git rust gtk4 libadwaita gtksourceview5 webkitgtk-6.0 libsoup3 graphviz hunspell hunspell-es_es hunspell-en_us
```

[Helion Core](vendor/helion-core/) · `vendor/helion-core`

```bash
git clone https://github.com/exo273/helion-notes.git
cd helion-notes
cargo build --release --locked
cp "${CARGO_TARGET_DIR:-target}/release/helion-notes" ./helion-notes
./instalar.sh
```

Abre **Helion Notes** desde el menú de aplicaciones o ejecuta `~/.local/bin/helion-notes`. El instalador añade el ejecutable, el lanzador, el icono y los recursos de los editores a tu perfil de usuario. Los motores web ya están compilados. Para instalar la aplicación no necesitas Node.js ni npm.

### Desde un paquete compilado

Si tienes el paquete para CachyOS x86-64, instala las bibliotecas de ejecución indicadas arriba, extrae el archivo y ejecuta `./instalar.sh` dentro de la carpeta `HelionNotes`. El repositorio Git contiene el código fuente y los recursos. El ejecutable se incluye en el paquete compilado.

Para **actualizar**, cierra Helion, haz una [copia de la biblioteca](#datos-y-recuperación) y repite la instalación con el paquete nuevo. Si compilaste desde Git, ejecuta `git pull --ff-only` y repite los pasos desde `cargo build`.

## Idiomas y ortografía

Abre **Configuración** desde la barra superior. El idioma inicial es inglés. Puedes elegir entre 14 idiomas. Pulsa **Aplicar** y vuelve a abrir Helion para cambiar la interfaz. Tus notas conservan su idioma. Algunas traducciones automáticas aún requieren revisión y ciertos controles externos pueden aparecer en otro idioma.

El **Idioma de escritura** se aplica al momento de guardar la preferencia y es independiente de la interfaz. Activa **Revisar ortografía** y haz clic derecho sobre una palabra subrayada para corregirla, ignorarla temporalmente o añadirla al diccionario personal. El corrector revisa el cuerpo de la nota sin conexión, omite código, enlaces y direcciones de correo y no comprueba gramática.

Instala Hunspell 1.7 (para compilar en Debian, `libhunspell-dev`) y los diccionarios que necesites. Helion busca diccionarios del sistema y de ONLYOFFICE. También puedes colocar pares UTF-8 como `es_ES.aff` y `es_ES.dic` en `~/.local/share/helion-notes/dictionaries/` y reiniciar. Las palabras personales se guardan por idioma en `~/.local/share/helion-notes/words/` y las preferencias en `~/.config/helion-notes/language.json`.

## Primeros pasos

Para explorar la aplicación con una biblioteca de ejemplo independiente, ejecuta lo siguiente después de instalar.

```bash
~/.local/bin/helion-ejemplos
```

Prueba **Estudio de color** para cambiar entre tabla, galería y Kanban. En **Taller de diagramas**, pulsa **Editar** sobre un bloque para ver su fuente. Abre Helion normalmente cuando quieras trabajar en tu biblioteca personal.

### Crea tu primer cuaderno

1. Elige un espacio o crea uno con **Nuevo espacio**. Puedes separar, por ejemplo, estudios y trabajo.
2. Pulsa **Ctrl+N**, escribe el título y pulsa **Intro**. En **Info**, asigna un nombre de cuaderno. Las páginas con el mismo nombre de cuaderno se agrupan en la biblioteca.
3. Escribe `/` en una línea vacía para insertar un bloque. Elige **Página** para crear una subpágina o **Tarjeta** para mostrarla con vista previa. Vuelve a la página superior con **Alt+↑**.
4. En **Estilo**, elige una ilustración o una imagen local y pulsa **Usar como portada del cuaderno**.
5. Pulsa **Ctrl+H** y abre **Cuadernos**. Puedes alternar entre cuadrícula y lista. Helion recuerda la vista elegida.

**Editar espacio**

Buscar icono… · Oficina · Derecho · Balanza · Medicina · Ingeniería · Artes y medios · [Lucide](icons/LICENSE-Lucide)

Hay 64 iconos distribuidos en ocho categorías. Puedes buscar por nombre o categoría. Pulsa el lápiz junto al nombre de un espacio para cambiar su nombre o icono. Al eliminarlo, Helion guarda primero una copia local de la biblioteca. El nombre remoto no cambia.

`antes-eliminar-espacio-*.json`

![Biblioteca de cuadernos con portadas ilustradas y vistas previas de las páginas](docs/cuadernos.png)

## Escritura y organización

**Navegación.** Abre varias páginas en pestañas, marca favoritas y consulta las tareas del espacio. El índice lateral muestra la jerarquía de páginas y los encabezados del documento. **Ctrl+K** busca por título, cuaderno y contenido, incluidas las subpáginas.

**Enlaces internos.** Escribe `[[`, elige una página y pulsa **Intro**. Ábrela con **Ctrl+clic**. El destino conserva los enlaces entrantes y el vínculo sigue funcionando si cambia el título. Una referencia a otra nota y una subpágina tienen usos distintos. Solo las subpáginas y tarjetas forman parte de la jerarquía que se exporta a PDF.

**Edición por bloques.** Arrastra el tirador ⠿ del margen para mover un párrafo, una tabla o un bloque completo. Haz clic en él para insertar, duplicar, reordenar o eliminar. En **Formato → Más opciones** puedes convertir un párrafo en página o tarjeta.

**Listas y tareas.** Escribe `-`, `1.` o `[]` seguido de un espacio. **Intro** continúa la lista, **Tab** cambia el nivel y **Ctrl+Intro** alterna una tarea. Los prefijos `#`, `##`, `###` y `>` seguidos de texto y **Intro** crean títulos, subtítulos, encabezados y citas.

**Formato y diseño.** Selecciona texto para acceder a la barra flotante. El panel derecho reúne estilos de párrafo, alineación, sangría, color y resaltado personalizado. Puedes aplicar **Enfoque**, **Bloque**, **Marco** o **Línea** con un color independiente del texto.

| Diseño de página | Bloques y colecciones |
| --- | --- |
| ![Editor claro con portada y cuatro decoraciones de párrafo](docs/decoraciones.png) | ![Selección de texto con barra flotante, tarjeta y colección en vista Kanban](docs/kanban.png) |

La interfaz ofrece los modos **Sistema**, **Claro** y **Oscuro**. Cada página admite su propio tema, fuente, tamaño, interlineado y fondo plano, degradado o de puntos. La galería incluye doce temas y permite guardar combinaciones de papel, borde, texto y fondo exterior. Arrastra la portada para ajustar el encuadre o cambia el zoom entre el 100 y el 250 %.

### Tablas, colecciones y contenido técnico

| Herramienta | Qué puedes hacer |
| --- | --- |
| Tablas | Editar celdas, ordenar por columna, mover filas, ajustar alineación y formato numérico, copiar y pegar TSV desde Calc. Hasta 200 filas y 24 columnas de texto simple, sin fórmulas de hoja de cálculo. |
| Colecciones | Alternar entre tabla, galería y Kanban sobre los mismos registros. Arrastrar fichas entre Pendiente, En curso y Listo. |
| Código | Editar con números de línea, sangría automática y resaltado de sintaxis mediante GtkSourceView. |
| Diagramas | Crear esquemas sencillos con Graphviz y exportarlos a SVG, o editar diagramas Mermaid. |
| Matemáticas | Escribir expresiones TeX y previsualizarlas con MathJax. No se procesan documentos LaTeX completos. |
| Pizarrón | Dibujar con Excalidraw y conservar la fuente editable junto a la vista previa. |
| Imágenes y archivos | Importar PNG, JPEG, `.mmd`, `.mermaid`, `.tex` y `.excalidraw` de hasta 32 MiB mediante **Insertar → Imagen o archivo fuente**. |

Mermaid, MathJax y Excalidraw se ejecutan localmente en WebKitGTK. Guarda el bloque para actualizar su vista previa. Las fotos insertadas se ajustan a un máximo de 1600 × 1200 y se almacenan como PNG. Conserva los originales si necesitas la resolución completa.

## Estudio

### Fichas y repaso espaciado

Abre una página y pulsa **Estudiar**. Escribe una pregunta y una respuesta o selecciona antes un fragmento para usarlo como respuesta. Las fichas quedan vinculadas a la página y se repasan por espacio. En **Mis fichas** puedes corregirlas o eliminarlas.

Pulsa **Mostrar respuesta** y califica cuánto te costó recordarla. Los botones indican el próximo intervalo. Para una ficha nueva se aplican estos plazos.

| Otra vez | Difícil | Bien | Fácil |
| --- | --- | --- | --- |
| 10 minutos | 1 día | 2 días | 4 días |

Los siguientes intervalos se ajustan según el repaso anterior. Las fichas funcionan sin IA y su progreso se guarda en el equipo.

### Asistente de estudio y escritura

1. Pulsa **IA** en la barra de selección o **Estudiar → Asistente IA**.
2. Elige **Selección**, **Página** o **Cuaderno** y una tarea entre resumen, esquema, preguntas, fichas, redacción o consulta libre.
3. Abre **Ver fuentes** para revisar los títulos y el texto que recibirá el proveedor. El límite es de 50 000 caracteres. Si lo superas, reduce el alcance.
4. Envía la solicitud, revisa la respuesta y comprueba las citas. Puedes editar la propuesta antes de guardarla.

**Crear nota** añade enlaces a las fuentes proporcionadas. **Reemplazar selección** inserta texto plano y guarda antes una versión de la página. **Guardar fichas** acepta una pareja por línea con el formato `pregunta | respuesta`. Las fichas se vinculan a la página abierta.

> [!IMPORTANT]
> Al enviar fuentes al asistente compartes ese texto con el proveedor elegido, aunque el espacio no esté habilitado para MCP. Las imágenes y las páginas de la papelera se excluyen. Cambiar de tarea, alcance o proveedor borra la propuesta de la ventana.

## Exportación

| Formato | Alcance y contenido |
| --- | --- |
| **PDF** · Ctrl+P | Página abierta y sus subpáginas y tarjetas visibles, en orden jerárquico. Incluye portada si está activa, texto seleccionable, decoraciones, imágenes, tablas y vistas previas. |
| **HTML** · Exportar página | Página activa con formato básico, tablas, decoraciones y vistas previas estáticas. La portada y el contenido de las subpáginas quedan fuera. |

El PDF se genera localmente en A4, con fondo blanco y tipografía de impresión. Si hay subpáginas, incluye índice interactivo, marcadores anidados y navegación para volver al índice o subir un nivel. Para exportar solo una rama, abre su página principal antes de pulsar **Ctrl+P**.

## Helion Core

La biblioteca [Helion Core](vendor/helion-core/) comparte el transporte MCP, la configuración de agentes y la sincronización con Docs, Sheets y Slides. El código necesario para compilar viene incluido.

En **Configuración → Chat y agentes**, pulsa **Guardar** para elegir el proveedor de las nuevas ventanas de la suite. La última carpeta de Nextcloud vinculada se propone en espacios nuevos. Los permisos y vínculos existentes siguen siendo independientes.

## Nextcloud

Cada espacio se configura por separado. Puedes utilizar una carpeta gestionada por el cliente de escritorio o una carpeta WebDAV existente en Nextcloud.

1. **Configuración → General** → **Nextcloud**
2. Elige la carpeta local sincronizada o pega la URL HTTPS de WebDAV que muestra Nextcloud en Archivos. Para WebDAV, GNOME gestiona la autenticación mediante GVfs. Evita incluir credenciales en la URL.
3. Pulsa **Sincronizar ahora**. En el segundo equipo, crea un espacio vacío del mismo nombre, selecciona la misma carpeta y sincroniza.
4. Activa **Sincronización automática** si quieres que Helion compruebe los cambios al iniciar, después de editar y cada minuto mientras esté abierta. Vuelve a la biblioteca para aplicar las descargas.

Se guarda un JSON por espacio con las páginas, la papelera, las imágenes insertadas y los bloques editables. Las portadas externas, las fichas de estudio, el historial local, las preferencias del escritorio y los permisos MCP quedan fuera.

**Si hay un conflicto**, la sincronización automática se detiene para ese espacio. Pulsa **Sincronizar ahora** y compara las páginas que difieren. Puedes descargar una copia o elegir qué versión de todo el espacio conservar. La otra queda en un espacio local independiente. Helion no fusiona ediciones simultáneas.

## Chat y agentes

Abre **Chat y agentes** para elegir proveedor. Puedes conversar, adjuntar el texto de la página abierta o consultar un espacio habilitado para MCP. El chat conserva hasta 16 000 caracteres de historial reciente para dar contexto al siguiente mensaje. Cambiar de modo conserva ese contexto. Usa el botón de limpiar para empezar otra conversación.

| Proveedor | Cómo se conecta |
| --- | --- |
| Codex | Ejecuta `codex exec` con la sesión de la CLI, en modo efímero y de solo lectura, con consola y búsqueda web desactivadas. |
| Kiro Crew | Usa `kirocrew chat -m -` con la sesión, herramientas y permisos del agente instalado. |
| Claude Desktop, Antigravity y Cursor | **Copiar y abrir** lleva el mensaje al portapapeles y abre el cliente. Pégalo allí y revísalo antes de enviarlo. Para usar la respuesta en el asistente, pégala en la vista editable. |
| Hermes Agent | Requiere su servidor de API. La dirección inicial es `http://127.0.0.1:8642/v1` y el modelo es `hermes-agent`. |
| DeepSeek | Usa una clave de API introducida en la ventana o la variable `DEEPSEEK_API_KEY`. El servicio puede generar cargos. |
| Personalizado | Admite servidores compatibles con Chat Completions. Indica la URL base, el modelo y, si corresponde, la clave. Para conexiones remotas usa HTTPS. |

Las claves introducidas en la ventana se descartan al cerrarla o cambiar de proveedor. El botón de guardar conserva la dirección y el modelo. Para consultas con herramientas, el servidor HTTP debe admitirlas o tener su propia conexión MCP.

### Servidor MCP de solo lectura

Helion expone `helion_search` y `helion_read` mediante la entrada y salida estándar del proceso. Ambas herramientas excluyen la papelera. La lectura devuelve texto y omite el contenido de las imágenes.

- Para registrar Helion en los clientes compatibles instalados, revisa y ejecuta [`./conectar-agentes.py`](conectar-agentes.py) con Python 3 después de instalar. El script modifica las configuraciones detectadas de Codex, Claude Desktop, Cursor, Antigravity y Kiro. Reinicia los clientes.
- Para configurar otro cliente manualmente, usa una ruta absoluta y adapta este ejemplo al formato de su configuración.

```json
{
  "mcpServers": {
    "helion": {
      "command": "/home/usuario/.local/bin/helion-notes",
      "args": ["--mcp"]
    }
  }
}
```

En **Configuración → Chat y agentes**, activa **Compartir este espacio por MCP** solo donde quieras permitir la lectura. Los clientes externos pueden consultar **todos los espacios habilitados**. Al desmarcar la opción se revocan futuras consultas. El contenido ya entregado al agente puede permanecer en su historial. Los permisos de Helion solo regulan sus propias herramientas.

## Datos y recuperación

Los espacios comparten un archivo local. Si no has definido `XDG_DATA_HOME`, encontrarás los datos en `~/.local/share/helion-notes/`.

| Archivo o carpeta | Contenido |
| --- | --- |
| `documentos.json` | Biblioteca, espacios, páginas, bloques, imágenes insertadas y vistas previas. |
| `recuperacion.json` | Copia local que Helion ofrece recuperar si falta el archivo principal o está dañado. |
| `versiones/` | Hasta 30 versiones automáticas y manuales por página. |
| `fichas.json` | Preguntas, respuestas y fechas de repaso locales. Puede conservar fichas de páginas eliminadas. |
| `antes-nextcloud-*` | Copias locales previas a una importación desde Nextcloud. |

En **Info → Guardar versión** puedes crear un punto de restauración. En **Historial de versiones**, elige una fecha para abrirla como copia o restaurar el contenido y diseño anteriores. La restauración conserva la ubicación actual de la página.

> [!TIP]
> Para hacer una copia de seguridad, cierra Helion y copia toda la carpeta `${XDG_DATA_HOME:-$HOME/.local/share}/helion-notes/` en otro dispositivo. Incluye por separado las imágenes de portada, que se referencian por su ruta local. Helion guarda los archivos JSON sin cifrado propio. Utiliza ubicaciones privadas para los datos y las copias.

## Atajos

| Acción | Teclas |
| --- | --- |
| Nueva página · Guardar · Biblioteca | Ctrl+N · Ctrl+S · Ctrl+H |
| Buscar en la barra lateral · Abrir buscador rápido | Ctrl+F · Ctrl+K |
| Alternar panel izquierdo · derecho | Ctrl+L · Ctrl+R |
| Pestaña siguiente · anterior · cerrar | Ctrl+Tab · Ctrl+Mayús+Tab · Ctrl+W |
| Volver a la página superior | Alt+↑ |
| Insertar un bloque o buscar una acción | Ctrl+Espacio o `/` en una línea vacía |
| Crear un enlace interno · Abrirlo | `[[` · Ctrl+clic |
| Negrita · Cursiva · Subrayado | Ctrl+B · Ctrl+I · Ctrl+U |
| Aumentar · reducir sangría de lista | Tab · Mayús+Tab |
| Marcar o desmarcar una tarea | Ctrl+Intro |
| Mover un párrafo | Alt+Mayús+↑ o Alt+Mayús+↓ |
| Deshacer · Rehacer | Ctrl+Z · Ctrl+Y |
| Exportar a PDF | Ctrl+P |

## Desarrollo

El proyecto usa Rust y GTK para la interfaz. Los editores de Mermaid, MathJax y Excalidraw utilizan recursos locales de [`engines/`](engines/). El resto de la aplicación se encuentra en [`src/`](src/).

```bash
cargo fmt --check
cargo test --locked
HELION_EJEMPLOS=1 cargo run --locked
```

Para reconstruir únicamente los recursos web, instala Node.js y npm y ejecuta los siguientes comandos desde la raíz del repositorio.

```bash
cd engines
npm ci
bash prepare.sh
```

Consulta el [manual de uso](LEEME.md) para ver ejemplos de diagramas, los ajustes de cada agente y los pasos de recuperación. Las [licencias de los componentes web](engines/licenses/) se distribuyen junto con sus recursos.

## Repositorios

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.es.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.es.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.es.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.es.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.es.md) · [Helion Core](vendor/helion-core/)

¿Qué tal funciona Helion con tus archivos? Prueba primero los ejemplos. Si encuentras una diferencia, indica la versión, tu distribución y los pasos para repetirla con datos ficticios.

[GitHub Issues](https://github.com/exo273/helion-notes/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-notes.svg) · [Sticker](helion-notes-sticker.svg)

## Verificar la firma

Descarga el paquete y su archivo .sigstore.json en la misma carpeta. Antes de abrirlo, usa Cosign 3 con el nombre exacto del paquete. Continúa solo si aparece `Verified OK`.

```sh
file='Helion-Notes-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-notes/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licencia

Helion Suite se distribuye bajo la **AGPL-3.0** para mantener el proyecto libre y transparente, también en la nube. Al distribuir una versión modificada debes mantener la licencia y facilitar el código fuente correspondiente. Si la modificas para ofrecerla en red, debes ofrecer ese código gratuitamente a quienes interactúen con ella a distancia. Tus documentos (XLSX, DOCX, PDF, etc.) siguen siendo tuyos. El uso de las aplicaciones no los somete a la AGPL.

*Los componentes de terceros conservan sus licencias originales.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
