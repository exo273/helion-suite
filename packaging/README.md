# AppImages de Helion

Los cuatro productos se empaquetan por separado. Se esperan repositorios hermanos llamados HelionDocs, HelionNotes, HelionSheets y HelionSlides. Para usar otra ubicación, asigna HELION_SRC a la raíz de la aplicación.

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

## Comprobación

Reúne una imagen de cada aplicación y arquitectura en el mismo directorio. En x86_64 instala qemu-aarch64 y ejecuta lo siguiente.

```bash
./packaging/verify.sh dist
(cd dist && sha256sum -c SHA256SUMS)
```

La prueba ejecuta las imágenes nativas sin FUSE. En ARM emulado extrae cada imagen y comprueba el ejecutable con el cargador incluido y con Sharun. Solo escribe SHA256SUMS si coinciden los ocho nombres y versiones. Antes de distribuir, comprueba también el montaje FUSE y la interfaz en hardware ARM64 real y firma los artefactos de publicación.
