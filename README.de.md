<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <strong>Deutsch</strong> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

![Helion Suite · Ihr Büro unter Linux.](assets/de/cover.png)

# Helion Suite

**[Herunterladen · 1.0.0-rc.58](https://github.com/exo273/helion-suite/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Neuerungen](docs/WHATS_NEW.md) · [OpenDocument · RC16 → RC58](docs/OPENDOCUMENT.md) · [CLI](docs/CLI.md) · [Issues](https://github.com/exo273/helion-suite/issues) · Linux x86_64 · ARM64 (QEMU) · OpenDocument (ODT, ODS, ODP)

Schreiben Sie Dokumente, analysieren Sie Daten, erstellen Sie Präsentationen und machen Sie sich Notizen. Vier native Anwendungen, die offline funktionieren.

**Linux x86_64 · Rust · GTK 4 · libadwaita · AppImage · Flatpak**

[Ankündigung](docs/ANNOUNCEMENT.de.md) · [Installation](#install) · [Leistung](#bench) · [Repositorys](#repos)

## Anwendungen

| Helion | Kompatibilität | RC | Bearbeitbares Beispiel |
| --- | --- | --- | --- |
| <img src="assets/icons/docs.svg" width="22" alt=""> [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.de.md) | DOCX · PDF | 1.0.0-rc.58 | [DOCX](examples/de/report.docx) |
| <img src="assets/icons/sheets.svg" width="22" alt=""> [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.de.md) | XLSX · CSV | 1.0.0-rc.58 | [XLSX](examples/de/sales.xlsx) |
| <img src="assets/icons/slides.svg" width="22" alt=""> [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.de.md) | MSLIDE · PPTX · ODP | 1.0.0-rc.58 | [MSLIDE](examples/de/deck.mslide) |
| <img src="assets/icons/notes.svg" width="22" alt=""> [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.de.md) | Markdown · PDF | 1.0.0-rc.58 | [MD](examples/de/notes.md) |

### Docs · Dokumente

Verfassen Sie Berichte mit Formatvorlagen, Tabellen und Seitenumbrüchen. Bearbeiten Sie DOCX-Dateien und exportieren Sie sie als PDF. Öffnen Sie den Bericht und wechseln Sie zwischen A4, Letter und Legal. Prüfen Sie die Seitenumbrüche in den Miniaturansichten, bevor Sie die PDF-Datei speichern.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/de/dark/docs.webp">
  <img src="assets/de/light/docs.webp" width="100%" alt="Jahresbericht mit regionalen Umsätzen und Säulendiagramm">
</picture>


### Sheets · Tabellenkalkulation

Vergleichen Sie Beträge mit Datenbalken innerhalb von Zellen, analysieren Sie Aufträge mit Filtern, Formeln und Pivot-Tabellen. Sheets berechnet mit FORECAST.ETS aus 16 Quartalen mit Beispieldaten eine Prognose für die nächsten vier.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/de/dark/sheets.webp">
  <img src="assets/de/light/sheets.webp" width="100%" alt="Bestellungen mit Säulen-, Linien- und Ringdiagramm nach Region">
</picture>


### Slides · Präsentationen

Präsentieren Sie Ergebnisse mit 3D-Diagrammen, Übergängen und Vortragsnotizen. Prüfen Sie Farben und Beleuchtung direkt in der Vorschau. Beginnen Sie mit einem Folienmaster, ordnen Sie Objekte in Ebenen an und proben Sie mit den Vortragsnotizen. Speichern Sie eine Kopie als PPTX oder ODP und prüfen Sie das Ergebnis.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/de/dark/slides.webp">
  <img src="assets/de/light/slides.webp" width="100%" alt="Vierteljährliche Ergebnisse mit Spalten- und Donut-Charts">
</picture>

[Mehr Tiefe für deine Daten](assets/de/light/materials.webp) · [3D](assets/de/dark/materials.webp)


### Notes · Notizen

Organisieren Sie Notizen, verlinken Sie Seiten und erstellen Sie Karteikarten. Identifizieren Sie jedes Notizbuch anhand seines Covers. Wählen Sie beim Speichern einen Ordner aus. Notizbücher werden lokal mit optionaler Synchronisierung über Nextcloud gespeichert.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/de/dark/notes.webp">
  <img src="assets/de/light/notes.webp" width="100%" alt="Notebooks mit illustrierten Covern">
</picture>

## Helion Core

- **Docs · Sheets · Slides** — Wählen Sie eine Vorlage aus oder öffnen Sie eine aktuelle Datei. Die Anwendungen teilen die Start- und Druckeinstellungen.
- **Nextcloud** — Verbinden Sie einen synchronisierten Ordner oder Ihren WebDAV-Server. Sie können auch ganze Notizbücher synchronisieren.
- **MCP** — Legen Sie fest, was der Assistent lesen darf, und prüfen Sie die Vorschläge vor der Übernahme. Externe Anbieter können geteilte Texte und Dateien erhalten. Prüfe vor der Verbindung die Rechte.

<a name="install"></a>

## Installation

Vorabversion. Arbeiten Sie mit Kopien Ihrer Dateien.

**AppImage** · Erlauben Sie in den Dateieigenschaften die Ausführung und öffnen Sie die Datei mit einem Doppelklick.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 wird bei Bedarf separat installiert. Die Sandbox kann lokale Agenten und gemeinsame Ordner einschränken. Entpacken Sie gegebenenfalls zuerst das TAR-Archiv.

### Kompatibilität

Sie können DOCX-, XLSX- und PPTX-Dateien öffnen. Erweiterte Formatierung kann variieren. Überprüfen Sie eine Kopie, bevor Sie sie teilen.

- **Docs** — Kein binäres DOC oder verschlüsselte Dokumente.
- **Sheets** — Makros, externe Verbindungen und ETS-Prognosen mit den Originaldaten prüfen.
- **Slides** — MSLIDE-Original für Materialien und Folienmaster behalten.
- **Notes** — Die Notes-Datei enthält den Text als Markdown ohne Titelbilder.

<a name="bench"></a>

## Leistung

Median aus 5 Starts mit neuem Profil und warmem Systemcache. Sichtbares Fenster in Xvfb und Speicher des Hauptprozesses eine Sekunde später. Native Binärdatei ohne Paket.

Linux x86_64 · Xeon E5-2650 v2 · GTK Cairo

| Helion | Startzeit | RSS | Bearbeitbares Beispiel |
| --- | ---: | ---: | ---: |
| Docs | 318 ms | 174 MiB | DOCX · 390 ms |
| Sheets | 287 ms | 169 MiB | XLSX · 308 ms |
| Slides | 327 ms | 192 MiB | MSLIDE · 474 ms |
| Notes | 556 ms | 215 MiB | — |

[Startzeit · CSV](docs/startup.csv) · [Sheets RC 23.2 · CSV](docs/helion-sheets-rc23.2.csv)

<a name="repos"></a>

## Repositorys

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.de.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.de.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.de.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.de.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.de.md) · [Helion Core](https://github.com/exo273/helion-docs/tree/main/vendor/helion-core) · [gethelion.app](https://gethelion.app)

Wie kommt Helion mit Ihren Dateien zurecht? Probieren Sie zuerst die Beispiele aus. Geben Sie bei Abweichungen die Version, Ihre Distribution und die Schritte zur Reproduktion mit fiktiven Daten an.

## Signatur prüfen

Laden Sie das Paket und die zugehörige Datei .sigstore.json in denselben Ordner. Prüfen Sie es vor dem Öffnen mit Cosign 3 und dem genauen Paketnamen. Fahren Sie nur fort bei der Meldung `Verified OK`.

```sh
file='Helion-Docs-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-suite/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Lizenz

Helion Suite steht unter der **AGPL-3.0**, damit die Software auch in der Cloud frei bleibt. Wer eine geänderte Fassung verbreitet, muss die Lizenz beibehalten und den zugehörigen Quellcode bereitstellen. Bei einem Netzwerkdienst muss dieser Code allen, die mit der geänderten Fassung über das Netz interagieren, kostenlos angeboten werden. Ihre Dokumente (XLSX, DOCX, PDF usw.) bleiben Ihre eigenen und unterliegen durch die Nutzung der Apps nicht der AGPL.

*Drittkomponenten behalten ihre ursprünglichen Lizenzen. Helion Sheets verwendet IronCalc unter MIT oder Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
