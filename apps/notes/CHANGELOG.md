# Changelog

## 1.0.0-rc.73

Release alignment with the suite and shared Core. No Notes-specific editor changes since RC60.

## 1.0.0-rc.60 · Language improvements

Library, study, export and agent messages now use the selected language in more places.

## 1.0.0-rc.59 · Update preferences

Check for a new version in Settings → General without installing it. Choose automatic updates independently for this app with Helion Suite Installer 0.2. Flatpak updates remain with Flatpak.

En Configuración → General puedes buscar versiones sin instalarlas. Activa las actualizaciones diarias solo para esta aplicación con Helion Suite Installer 0.2. Flatpak gestiona sus propias actualizaciones.


## 1.0.0-rc.58 · GTK ribbon and Helion CLI 1.0 RC1

The editor keeps Insert, Format, Style and Info in the side panel. Choose the ribbon for labeled icons. Use the CLI to inspect a library and export individual notes.

Headless PDF output paginates note text and block descriptions. Use HTML for rich content. Spanish spelling can use the bundled dictionary.

[Interface](docs/ribbon/notes.en.png) · [CLI guide](https://github.com/exo273/helion-suite/blob/main/docs/CLI.md) · [Validation](https://github.com/exo273/helion-suite/blob/main/docs/VALIDATION.md)

## 1.0.0-rc.53

Notes is rebuilt with the RC53 suite version. There are no functional changes since RC38. Notes is outside the OpenDocument test set.

## 1.0.0-rc.38

This release rebuilds Notes for the RC38 suite. There are no functional changes to Notes since RC27. Notes is outside the OpenDocument comparison.

## 1.0.0-rc.27

Notes falls back to a solid color when the SVG helper cannot start.

New installations start in English. Existing language preferences are preserved. Settings offers 14 interface languages and previews for built in and custom PNG or SVG icons. The restart notice uses the current interface language.

Open Settings to manage appearance, spelling, Nextcloud, the preferred agent and MCP access for the active space. API keys stay in the chat session. The original welcome note follows language changes until you edit it.

## Cambios pendientes de publicación

Notes usa un color sólido si el cargador SVG no se puede iniciar.

Las instalaciones nuevas se inician en inglés. Se conserva el idioma elegido anteriormente. Configuración permite elegir entre 14 idiomas y previsualizar los iconos incluidos o personalizados en PNG o SVG. El aviso de reinicio usa el idioma activo.

Configuración reúne apariencia, ortografía, Nextcloud, el agente preferido y el acceso MCP del espacio activo. Las claves de API permanecen en la sesión de chat. La bienvenida cambia de idioma mientras siga intacta.

## Helion Notes 1.0.0-rc.2 · Linux x86_64

Organize notebooks in spaces, link nested pages and export a PDF with a clickable table of contents.

Back up your local library and external images before upgrading or enabling Nextcloud sync.

**Release candidate** · Test on copies. [Verify the detached Sigstore signatures](https://github.com/exo273/helion-notes/blob/main/README.md#verify-the-signature) before installation. Download the assets and SHA256SUMS to the same directory and run `sha256sum --check --ignore-missing SHA256SUMS`. Make the AppImage executable or install the Flatpak with GNOME 51.

### Español

Organiza cuadernos por espacios, enlaza subpáginas y exporta un PDF con índice interactivo.

Haz una copia de la biblioteca local y de las imágenes externas antes de actualizar o activar la sincronización con Nextcloud.

**Versión candidata** · Prueba con copias. [Verifica las firmas externas de Sigstore](https://github.com/exo273/helion-notes/blob/main/README.es.md#verificar-la-firma) antes de instalar. Descarga los archivos y SHA256SUMS en la misma carpeta y ejecuta `sha256sum --check --ignore-missing SHA256SUMS`. Activa el permiso de ejecución del AppImage o instala el Flatpak con GNOME 51.

[AGPL-3.0-only](https://github.com/exo273/helion-notes/blob/v1.0.0-rc.2/LICENSE) · [Source / Código](https://github.com/exo273/helion-notes/tree/v1.0.0-rc.2) · [Third-party notices / Avisos](https://github.com/exo273/helion-notes/blob/v1.0.0-rc.2/THIRD_PARTY_NOTICES.md) · [Issues](https://github.com/exo273/helion-notes/issues)
