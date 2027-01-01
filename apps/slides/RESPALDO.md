# Copias de seguridad y recuperación

## Qué respaldar

1. Guarda tus presentaciones **.mslide** en una carpeta que entre en tus copias de seguridad. Incluye las imágenes, los vídeos y el audio que hayas enlazado por ruta. Los clips incluidos ya viajan dentro del archivo.
2. Cierra Helion Slides después de guardar. Copia los directorios de datos y configuración que correspondan a tu instalación.

| Instalación | Datos | Preferencias |
| --- | --- | --- |
| Nativa | `~/.local/share/helion-slides/` | `~/.config/helion-slides/` |
| Flatpak | `~/.var/app/io.github.exo273.HelionSlides/data/helion-slides/` | `~/.var/app/io.github.exo273.HelionSlides/config/helion-slides/` |

La instalación nativa respeta XDG_DATA_HOME y XDG_CONFIG_HOME. Los datos incluyen las plantillas, los diccionarios personales, el tema, los archivos recientes y el historial. Guarda las copias en un lugar privado. Pueden contener documentos completos y rutas locales.

## Qué hacer si se cierra la aplicación

Cada cinco segundos, si hay cambios, la ventana prepara una copia en **recovery/**. Si la aplicación se interrumpe, al iniciarla se ofrece la lista de copias pendientes. Puedes abrirla desde **Archivo → Recuperar**. Elige el documento por su nombre, fecha y hora. Se abre como una copia independiente. Revisa el contenido y usa Ctrl+S para elegir el destino. La última edición puede faltar si el proceso terminó antes de completar el guardado automático.

La copia antigua `recovery.mslide` de versiones anteriores también aparece en la lista. Descartar desde esa lista mueve la copia a **discarded/**. Descartar cambios al cerrar una ventana elimina el borrador de esa ventana.

## Cómo volver a una versión anterior

Abre el original .mslide y elige **Archivo → Historial**. Al sobrescribir un archivo se conservan hasta ocho versiones anteriores en **history/**, agrupadas por la ruta del archivo. La versión elegida se abre en otra ventana. Guárdala con otro nombre para compararla con el original. Si moviste el original y no aparece el historial, abre las copias .mslide directamente desde **history/**.

Para restaurar un respaldo externo, extrae los archivos en una carpeta nueva. Comprueba una presentación, sus notas y sus enlaces. Con la aplicación cerrada, copia las plantillas y preferencias que necesites en los directorios anteriores. Conserva los archivos actuales hasta verificar el resultado.
