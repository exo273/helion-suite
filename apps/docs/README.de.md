<div align="center">
  <img src="helion-docs.svg" width="80" alt="">
  <h1>Helion Docs</h1>
  <p><strong>Dokumente · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Herunterladen · 1.0.0-rc.58](https://github.com/exo273/helion-docs/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Neuerungen](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-docs/issues) · DOCX · ODT · PDF

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <strong>Deutsch</strong> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

Verfassen Sie Berichte mit Formatvorlagen, Tabellen und Seitenumbrüchen. Bearbeiten Sie DOCX-Dateien und exportieren Sie sie als PDF. Sie können Dateien offline erstellen und speichern. Synchronisation und externe Dienste erfordern Netzwerkzugriff.

[Bearbeitbares Beispiel · DOCX](showcase/de/report.docx) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.de.md) · [Handbuch (ES)](MANUAL.md) · [Installation](#install) · [Kompilieren und testen](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/de/dark/docs.webp">
  <img src="showcase/de/light/docs.webp" width="100%" alt="Jahresbericht mit regionalen Umsätzen und Säulendiagramm">
</picture>

## Bearbeitbares Beispiel

Öffnen Sie den Bericht und wechseln Sie zwischen A4, Letter und Legal. Prüfen Sie die Seitenumbrüche in den Miniaturansichten, bevor Sie die PDF-Datei speichern.

## Kompatibilität · Microsoft Word

**DOCX · ODT · PDF** · Kein binäres DOC oder verschlüsselte Dokumente.

[DOCX](Tablas.docx) · [PDF](Tablas.pdf) · [Revision.docx](Revision.docx) · [Revision.pdf](Revision.pdf) (ES)

## Helion Core

Wählen Sie eine Vorlage aus oder öffnen Sie eine aktuelle Datei. Die Anwendungen teilen die Start- und Druckeinstellungen.

**Nextcloud** · WebDAV / HTTPS

**MCP** · Legen Sie fest, was der Assistent lesen darf, und prüfen Sie die Vorschläge vor der Übernahme. Externe Anbieter können geteilte Texte und Dateien erhalten. Prüfe vor der Verbindung die Rechte.

<a name="install"></a>

## Installation

Vorabversion. Arbeiten Sie mit Kopien Ihrer Dateien.

**AppImage** · Erlauben Sie in den Dateieigenschaften die Ausführung und öffnen Sie die Datei mit einem Doppelklick.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 wird bei Bedarf separat installiert. Die Sandbox kann lokale Agenten und gemeinsame Ordner einschränken. Entpacken Sie gegebenenfalls zuerst das TAR-Archiv.

<a name="build"></a>

## Kompilieren und testen

[Helion Core](vendor/helion-core/) · `vendor/helion-core`

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Cairo · Pango · Hunspell · libsoup 3

```sh
git clone https://github.com/exo273/helion-docs.git
cd helion-docs
cargo build --release --locked
cargo test --locked
```

[Handbuch (ES)](MANUAL.md) · [ATAJOS.md](ATAJOS.md) · [VALIDACION.md](VALIDACION.md) · [RENDIMIENTO.md](RENDIMIENTO.md) · [ROADMAP.md](ROADMAP.md)

## Repositorys

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.de.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.de.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.de.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.de.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.de.md) · [Helion Core](vendor/helion-core/)

Wie kommt Helion mit Ihren Dateien zurecht? Probieren Sie zuerst die Beispiele aus. Geben Sie bei Abweichungen die Version, Ihre Distribution und die Schritte zur Reproduktion mit fiktiven Daten an.

[GitHub Issues](https://github.com/exo273/helion-docs/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-docs.svg) · [Sticker](helion-docs-sticker.svg)

## Signatur prüfen

Laden Sie das Paket und die zugehörige Datei .sigstore.json in denselben Ordner. Prüfen Sie es vor dem Öffnen mit Cosign 3 und dem genauen Paketnamen. Fahren Sie nur fort bei der Meldung `Verified OK`.

```sh
file='Helion-Docs-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-docs/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Lizenz

Helion Suite steht unter der **AGPL-3.0**, damit die Software auch in der Cloud frei bleibt. Wer eine geänderte Fassung verbreitet, muss die Lizenz beibehalten und den zugehörigen Quellcode bereitstellen. Bei einem Netzwerkdienst muss dieser Code allen, die mit der geänderten Fassung über das Netz interagieren, kostenlos angeboten werden. Ihre Dokumente (XLSX, DOCX, PDF usw.) bleiben Ihre eigenen und unterliegen durch die Nutzung der Apps nicht der AGPL.

*Drittkomponenten behalten ihre ursprünglichen Lizenzen.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
