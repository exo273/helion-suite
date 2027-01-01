[English](README.md) · **Español**

# Helion Core

Configuración → Estilos permite alternar entre la barra compacta y la cinta GTK. La [guía de la CLI](https://github.com/exo273/helion-suite/blob/main/docs/CLI.md) explica los comandos sin interfaz, las plantillas, la impresión y MCP.

Biblioteca Rust compartida por [Notes](https://github.com/exo273/helion-notes), [Docs](https://github.com/exo273/helion-docs), [Slides](https://github.com/exo273/helion-slides) y [Sheets](https://github.com/exo273/helion-sheets). Cada aplicación enlaza una revisión fija. No hay un servicio permanente ni una cuenta Helion.

## Uso

En Docs, Slides y Sheets, el botón de chat abre la conversación y permite revisar propuestas. Pulsa el logotipo para ir a Inicio → Configuración. En Nextcloud y MCP aparecen los controles de cada ventana abierta. Notes conserva sus diálogos de chat y gestión de espacios. En Configuración → Chat y agentes se guarda el proveedor predeterminado.

- **Chat.** Elige el agente y guarda la preferencia para nuevas ventanas. Codex, Kiro Crew y Gemini necesitan sus CLI locales. Hermes, DeepSeek y los servidores compatibles con Chat Completions usan libsoup. Claude Desktop, Cursor y Antigravity reciben el mensaje desde el portapapeles, con pegado manual. Cada proveedor puede aplicar sus propios permisos y tarifas. En Docs y Slides se adjuntan hasta 32 000 caracteres si se activa la opción. Se incluyen hasta 12 000 caracteres recientes del chat. Borrar la conversación elimina el contexto local.
- **Nextcloud.** Primero guarda un DOCX, MSLIDE o XLSX, selecciona una carpeta sincronizada o introduce una URL WebDAV HTTPS y pulsa Sincronizar ahora. GVfs gestiona el montaje. La carpeta se propone en los demás editores. El vínculo automático es individual y revisa el archivo guardado cada minuto mientras la ventana permanece abierta. La subida usa ETag y la comparación usa SHA-256. Cuando hay cambios remotos, la copia descargada se conserva para comparación. Abre esa copia para revisar y guardar como documento independiente o conserva la local reemplazando explícitamente la versión remota. No se fusionan binarios ni se reemplaza el archivo abierto. Notes usa su propia estrategia de sincronización por espacios.
- **MCP.** Cada ejecutable admite el argumento `--mcp` por stdio. Docs, Slides y Sheets consultan sus ventanas mediante el bus de sesión. La lectura está desactivada inicialmente. Habilitarla permite consultar el texto a clientes locales del mismo usuario, sin distinguir agentes. Las propuestas requieren un permiso adicional y se insertan solo tras aprobación en la ventana. Se pueden deshacer. No se admiten rutas arbitrarias. En Slides solo se incluyen cuadros de texto y tablas visibles, sin notas del orador. Notes mantiene `helion_search` y `helion_read` para los espacios compartidos.

Ejemplo de configuración para clientes con soporte MCP por stdio. Ajusta los comandos a rutas absolutas si el cliente no hereda el PATH del escritorio.

```json
{"mcpServers":{
  "helion-notes":{"command":"helion-notes","args":["--mcp"]},
  "helion-docs":{"command":"helion-docs","args":["--mcp"]},
  "helion-slides":{"command":"helion-slides","args":["--mcp"]}
}}
```

Las herramientas de Docs y Slides terminan en `_list`, `_read` y `_suggest`, con prefijos `helion_docs` y `helion_slides`. Los identificadores caducan al cerrar la ventana.

## Datos locales

Configuración en `$XDG_CONFIG_HOME/helion-core`, historial de copias sin caducidad automática en `$XDG_DATA_HOME/helion-core/history`. Las claves introducidas en el panel no se escriben en los perfiles. Se admiten los perfiles anteriores de Notes. La carpeta remota debe existir y no debe incluir credenciales en la URL.

## Desarrollo

Rust 2024, GTK 4.12+, libsoup 3 y D-Bus. En Arch se requieren rust, base-devel, pkgconf, gtk4 y libsoup3. Para WebDAV instala el backend DAV de GVfs. Compila con acceso al repositorio privado. En los proyectos consumidores puedes utilizar el cliente Git ya autenticado con `CARGO_NET_GIT_FETCH_WITH_CLI=true cargo build --locked`.

```sh
cargo test --locked
dbus-run-session -- xvfb-run -a cargo test --locked desktop_permissions -- --ignored
```

Para integrar un nuevo editor, conecta `panel::Document` con funciones de ruta, lectura e inserción deshacible, conserva el callback de reinicio al cambiar de archivo y haz que `--mcp` llame a `mcp::desktop` antes del arranque gráfico.

## Inicio compartido

Docs, Slides y Sheets usan `home::show` al iniciar sin archivo. El logotipo del editor vuelve a abrir Inicio en otra ventana. Las aplicaciones aportan miniaturas y acciones de creación. Los 12 archivos recientes se gestionan por aplicación.

En **Configuración** se puede omitir Inicio, indicar una carpeta local sincronizada o una URL WebDAV de Nextcloud y elegir impresora, escala de grises y dúplex. Las preferencias se guardan en el directorio de configuración de Helion Core. Guardar la ruta no vincula ni envía documentos. Cada archivo conserva su propia configuración de sincronización. La impresora debe admitir las opciones solicitadas.
