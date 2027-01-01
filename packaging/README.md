# AppImage y Flatpak de Helion

Los cuatro productos se empaquetan por separado. Los proyectos están en `apps/{docs,notes,sheets,slides}` y comparten `core/` y el archivo `Cargo.lock` de la raíz. Ejecuta los comandos desde la raíz de helion-suite. Para usar otra ubicación, asigna HELION_SRC a la raíz de la aplicación.

## Compilación nativa recomendada

Ejecuta en cada arquitectura, x86_64 y aarch64, con Rust, los requisitos de compilación de la aplicación y un sistema Arch con GTK 4, libadwaita, glib-networking, desktop-file-utils, patchelf, strace, curl y las herramientas de compresión. Notes y Slides necesitan WebKitGTK 6.0. Notes también usa GtkSourceView 5.

```bash
for app in Docs Sheets Slides Notes; do
  ./packaging/appimage.sh "$app" || exit 1
done
```

El script usa Cargo con el archivo de dependencias bloqueado. Si ya tienes los ejecutables nativos, indica su directorio con BIN_DIR. OUTPATH permite cambiar el destino predeterminado dist. Se conserva la versión del binario.

Seguimos la [guía AnyLinux de pkgforge](https://pkgforge-dev.github.io/Anylinux-AppImages/HOW-TO-MAKE-THESE.html). El script fija la revisión y la suma SHA-256 de quick-sharun. Empaqueta GTK y usa los controladores gráficos del equipo de destino. La detección mediante strace está desactivada para no iniciar una sesión gráfica durante el empaquetado. Antes de publicar, prueba el renderizado, las impresoras, la nube y WebKit en las distribuciones de destino.

## Vista previa ARM64 desde x86_64

La ruta experimental usa un árbol de bibliotecas ARM64 de Debian 13, QEMU en modo usuario, Sharun ARM64, el runtime AppImage tipo 2 de ARM64 y appimagetool nativo. Requiere readelf, glib-compile-schemas, update-mime-database y desktop-file-validate. Usa binarios Rust compilados para aarch64-unknown-linux-gnu con un enlazador y bibliotecas de destino compatibles. El árbol debe incluir las dependencias de las aplicaciones, los módulos GIO y GdkPixbuf con SVG, los esquemas GLib, iconos, MIME y datos de GtkSourceView.

```bash
export SYSROOT=/ruta/debian-arm64
export BIN_DIR=/ruta/target/aarch64-unknown-linux-gnu/release
export SHARUN_ARM64=/ruta/sharun
export RUNTIME_ARM64=/ruta/runtime-aarch64
./packaging/cross-arm64.sh Docs
```

El empaquetador recorre las bibliotecas requeridas por el ejecutable y los módulos. Genera la caché de lectores de imágenes con las rutas del montaje al arrancar. Verifica el origen y la integridad de los binarios externos antes de usarlos.

## Actualizaciones diferenciales de AppImage

Instala `zsyncmake` del paquete `zsync` antes de empaquetar. Usa la misma versión para verificar los paquetes. Cada aplicación genera un archivo `.AppImage` y su índice `.AppImage.zsync`. Sube ambos sin comprimir a la misma versión de GitHub Releases, sin cambiar sus nombres. El índice usa una URL relativa. Genera el índice después de cualquier cambio en el binario y firma los dos archivos por separado mediante el flujo de firma.

La información integrada apunta a `gh-releases-zsync|exo273|helion-suite|latest|Helion-<App>-*-<arquitectura>.AppImage.zsync`. Mantén un solo par por aplicación y arquitectura. El canal estable requiere una versión pública marcada como latest. Para probar un borrador, sirve ambos archivos desde un directorio local con soporte para solicitudes HTTP por rangos. En un directorio vacío, ejecuta lo siguiente con las rutas y la URL del ensayo.

```bash
zsync -i "$APPIMAGE_ANTERIOR" -o prueba.AppImage "$URL_ZSYNC"
cmp prueba.AppImage "$APPIMAGE_NUEVA"
```

Los paquetes antiguos sin información de actualización requieren elegir la primera actualización manualmente. Los paquetes nuevos se pueden consultar con `./archivo.AppImage --appimage-updateinformation`. El actualizador es externo. Flatpak mantiene su propio mecanismo de actualización.

## Comprobación

Reúne una imagen de cada aplicación y arquitectura junto con sus índices en el mismo directorio. Para verificar una sola arquitectura, añade `x86_64` o `aarch64` como segundo argumento. El manifiesto se reemplaza con los archivos verificados. En x86_64 instala qemu-aarch64 y ejecuta lo siguiente.

```bash
./packaging/verify.sh dist
(cd dist && sha256sum -c SHA256SUMS)
```

La prueba ejecuta las imágenes nativas sin FUSE. En ARM emulado extrae cada imagen y comprueba el ejecutable con el cargador incluido y con Sharun. Solo escribe SHA256SUMS si coinciden los ocho nombres y versiones. Antes de distribuir, comprueba también el montaje FUSE y la interfaz en hardware ARM64 real y firma los artefactos de publicación.

## Alcance de la prueba ARM64

Las vistas previas de Docs rc.6, Sheets rc.23.3, Slides rc.16 y Notes rc.2 se probaron en Linux x86_64 con **QEMU en modo usuario y una pantalla virtual Xvfb**. QEMU tradujo las instrucciones AArch64 de los procesos y utilizó el kernel del equipo anfitrión. No se inició una máquina virtual completa con un kernel ARM64 invitado ni se utilizó hardware ARM64 físico.

- Se verificaron la extracción de las AppImages, la versión de los ejecutables, el cargador de bibliotecas incluido y el arranque con Sharun. Para iniciar los procesos ARM64 se invocó QEMU explícitamente.
- Se observó la ventana inicial de cada aplicación con X11 y renderizado por software. Las pruebas no recorrieron todos los flujos de edición ni comprobaron todas las funciones de WebKit.
- La emulación no valida el rendimiento, la aceleración por GPU, el montaje FUSE nativo, Wayland, la integración con el escritorio ni los controladores de un dispositivo concreto. Las sumas SHA-256 solo verifican la integridad de los archivos.

Antes de publicar para ARM64, abre las imágenes directamente en un dispositivo de esa arquitectura. Prueba el inicio desde el escritorio, la edición y reapertura de archivos, la interfaz en Wayland, la impresión, WebKit y el renderizado acelerado. Registra el modelo, la distribución, el kernel y las versiones exactas de los paquetes probados. Esta comprobación corresponde a las imágenes de vista previa, no a cambios posteriores del código.

## ARM64 validation scope

The Docs rc.6, Sheets rc.23.3, Slides rc.16 and Notes rc.2 previews were tested on x86_64 Linux with **QEMU user-mode emulation and an Xvfb virtual display**. The processes shared the host kernel. Testing did not include a full VM with an ARM64 guest kernel or physical ARM64 hardware.

We checked extraction, reported versions, the bundled loader, Sharun and initial windows under X11 with software rendering. We invoked QEMU explicitly for ARM64 processes. Native FUSE mounting, GPU acceleration, Wayland, device drivers, printing, WebKit workflows and performance still require validation on real ARM64 hardware. These results apply only to the tested previews.

## Flatpak local

Se requiere Flatpak con org.gnome.Platform 51 instalado para la arquitectura del equipo, además de desktop-file-utils. Desde la raíz de HelionSuite, ejecuta lo siguiente para crear los paquetes de la rama beta en `dist/`.

```bash
for app in Docs Slides Sheets Notes; do
  ./packaging/flatpak.sh "$app" || exit 1
done
```

El script compila cada aplicación con Cargo y su archivo de bloqueo. Para reutilizar los mismos binarios que AppImage, define `BIN_DIR` con la ruta absoluta de la carpeta de binarios actualizados. Las traducciones van integradas en los ejecutables. Si cambias los catálogos, vuelve a compilarlos antes de empaquetar. Usa `OUTPATH` para elegir el directorio de salida.

La generación comprueba las bibliotecas y la versión dentro del entorno de ejecución. Los paquetes son locales y se generan sin firmar.

### Flatpak ARM64 desde x86_64

Instala el entorno GNOME 51 para aarch64 y usa binarios de publicación compilados para aarch64-unknown-linux-gnu. Se necesita un qemu-aarch64 estático. El script lo monta temporalmente para comprobar las dependencias y la versión dentro de GNOME. El emulador no forma parte del paquete.

```bash
flatpak install --user --arch=aarch64 flathub org.gnome.Platform//51
export TARGET_ARCH=aarch64
export QEMU_AARCH64=/ruta/qemu-aarch64
export BIN_DIR=/ruta/target/aarch64-unknown-linux-gnu/release
for app in Docs Slides Sheets Notes; do
  ./packaging/flatpak.sh "$app" || exit 1
done
```

Las pruebas locales incluyeron instalación en un directorio aislado y apertura de las ventanas desde los archivos instalados con `flatpak build --runtime`, QEMU, Xvfb y Cairo. En x86_64 sin emulación registrada, `flatpak run` no puede ejecutar el ldconfig de ARM64. La carga de SVG mediante procesos auxiliares también puede fallar bajo emulación. Antes de publicar, verifica el inicio con `flatpak run`, las imágenes, WebKit, Wayland y los portales de archivos en Linux ARM64 nativo.
