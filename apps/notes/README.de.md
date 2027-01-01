<div align="center">
  <img src="helion-notes.svg" width="80" alt="">
  <h1>Helion Notes</h1>
  <p><strong>Notizen · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Herunterladen · 1.0.0-rc.58](https://github.com/exo273/helion-notes/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Neuerungen](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-notes/issues) · Markdown · PDF

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <strong>Deutsch</strong> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

<p><a href="#install">Installation</a> · <a href="#language">Sprache und Rechtschreibung</a> · <a href="#start">Erste Schritte</a> · <a href="#study">Lernen</a> · <a href="#sync">Nextcloud</a> · <a href="#chat">Chat und Agenten</a> · <a href="#shortcuts">Tastenkürzel</a></p>

Schreiben Sie in Blöcken, verknüpfen Sie Seiten und erstellen Sie Lernkarten aus Ihren Notizen. Ihre Bibliothek bleibt auf Ihrem Computer.

Schreiben, suchen, Aufgaben verwalten, Karten wiederholen und PDFs exportieren geht auch offline und ohne Konto. Synchronisierung und KI sind optional.

[Bearbeitbares Beispiel · MD](showcase/de/notes.md) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.de.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/de/dark/notes.webp">
  <img src="showcase/de/light/notes.webp" width="100%" alt="Notebooks mit illustrierten Covern">
</picture>

### AppImage · Flatpak

Vorabversion. Arbeiten Sie mit Kopien Ihrer Dateien.

**AppImage** · Erlauben Sie in den Dateieigenschaften die Ausführung und öffnen Sie die Datei mit einem Doppelklick.

**Flatpak** · Helion Notes · GNOME 51

```sh
flatpak install --user ./Helion-Notes-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 wird bei Bedarf separat installiert. Die Sandbox kann lokale Agenten und gemeinsame Ordner einschränken. Entpacken Sie gegebenenfalls zuerst das TAR-Archiv.

<a name="install"></a>

## Installation

Schließen Sie die Anwendung und sichern Sie Ihre Bibliothek vor dem Upgrade. Überschreiben Sie niemals eine bestehende Bibliothek. Überprüfen Sie Ihre Notizen, bevor Sie sich wieder mit Nextcloud verbinden.

<a name="build"></a>

### Aus dem Quellcode bauen

Installieren Sie einen C-Compiler und die folgenden Entwicklungspakete. Graphviz ist optional für einfache Diagramme.

Git · Rust 2024 + Cargo · `pkg-config` · GTK ≥ 4.12 · libadwaita ≥ 1.5 · GtkSourceView 5 · WebKitGTK 6 · Hunspell 1.7 · libsoup 3

Verwenden Sie unter Arch Linux oder CachyOS den Befehl unten. Überspringen Sie das Rust-Paket, wenn Sie bereits Rostup verwenden.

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

Öffnen Sie die Anwendung aus dem Desktop-Menü. Der Installer fügt die Launcher-, Icon- und Editor-Ressourcen zu Ihrem Benutzerprofil hinzu. Die Web-Komponenten sind bereits aufgebaut.

`~/.local/bin/helion-notes`

<a name="package"></a>

### Vorkompiliertes Paket

Installieren Sie die oben aufgeführten Laufzeitbibliotheken. Extrahieren Sie das Archiv und führen Sie das Installationsprogramm im Anwendungsordner aus. Nur das vorgefertigte Paket enthält die ausführbare Datei.

CachyOS x86-64 · `cd HelionNotes` → `./instalar.sh`

Um ein Upgrade von der Quelle aus durchzuführen, schließen Sie die Anwendung, sichern Sie Ihre Daten und führen Sie die folgenden Befehle aus.

```bash
git pull --ff-only
cargo build --release --locked
cp "${CARGO_TARGET_DIR:-target}/release/helion-notes" ./helion-notes
./instalar.sh
```

<a name="language"></a>

## Sprache und Rechtschreibung

Englisch ist die Standardsprache. Verwenden Sie die Schaltfläche in der oberen Leiste, um aus den vierzehn oben aufgeführten Sprachen auszuwählen. Wenden Sie die Änderung an und starten Sie die Anwendung neu. Ihre Notizen bleiben unverändert.

**Einstellungen → Allgemein** → Oberflächensprache → Anwenden

**Einstellungen → Allgemein** → Rechtschreibung prüfen → Schreibsprache

Die Schreibsprache ändert sich sofort und ist unabhängig von der Schnittstelle. Klicken Sie mit der rechten Maustaste auf ein unterstrichenes Wort, um es zu korrigieren, es vorübergehend zu ignorieren oder es Ihrem Wörterbuch hinzuzufügen.

Der Offline-Rechtschreibprüfer überspringt Code, Links und E-Mail-Adressen. Es überprüft den körper der notiz nur für die rechtschreibung.

Installieren Sie die Wörterbücher, die Sie benötigen. Sie können Systemwörterbücher oder solche verwenden, die in ONLYOFFICE enthalten sind. Legen Sie für zusätzliche Sprachen beide UTF-8-Wörterbuchdateien in den Ordner unten und starten Sie ihn neu.

Hunspell 1.7 · Debian `libhunspell-dev` · `~/.local/share/helion-notes/dictionaries/` → `es_ES.aff` + `es_ES.dic`

<a name="start"></a>

## Erste Schritte

Führen Sie diesen Befehl nach der Installation aus, um eine separate Beispielbibliothek zu erkunden.

```bash
~/.local/bin/helion-ejemplos
```

Probieren Sie den Tisch, die Galerie und die Kanban Ansichten im ersten Beispiel aus. Bearbeiten Sie einen Block im zweiten Beispiel, um seine Quelle zu sehen. Starten Sie die Anwendung normalerweise, um zu Ihren eigenen Notizen zurückzukehren.

**Estudio de color** · **Taller de diagramas**

<a name="book"></a>

### Dein erstes Notizbuch

1. Wählen Sie einen Raum oder erstellen Sie einen, um Arbeit und Studium zu trennen.

2. Erstellen Sie eine Seite, geben Sie einen Titel ein und drücken Sie Enter. Weisen Sie im Informationsfeld einen Notizbuchnamen zu. Seiten mit dem gleichen Notizbuchnamen werden zusammen angezeigt.

3. Geben Sie einen Schrägstrich in eine leere Linie ein, um eine Unterseite oder eine Karte mit einer Vorschau zu erstellen. Verwenden Sie die Parent Page Shortcut, um zurück zu gehen.

4. Öffnen Sie das Style Panel und wählen Sie eine Illustration oder ein lokales Bild für das Notebook-Cover.

5. Kehren Sie zur Bibliothek zurück und öffnen Sie Ihre Notizbücher. Die Anwendung erinnert sich an Ihre Auswahl der Raster- oder Listenansicht.

**Ctrl+N** → Neue Seite · `/` → Seite oder Karte · **Alt+↑** → Mutterseite · **Ctrl+H** → Notizbücher

**Bereich bearbeiten**

Symbol suchen… · Büro · Jura · Waage · Medizin · Ingenieurwesen · Kunst und Medien · [Lucide](icons/LICENSE-Lucide)

Klicken Sie auf den Stift neben einem Bereich, um dessen Namen oder Symbol zu ändern. Vor dem Löschen erstellt Helion eine lokale Sicherung der Bibliothek. Der Name auf dem Server bleibt gleich.

`antes-eliminar-espacio-*.json`

![Dein erstes Notizbuch](docs/cuadernos.png)

<a name="write"></a>

## Schreiben und Organisieren

Öffnen Sie Seiten in Tabs, markieren Sie Favoriten und sehen Sie Aufgaben für den aktuellen Bereich. Die Seitenleiste zeigt Unterseiten und Überschriften. Die Schnellsuche umfasst Titel, Notizbücher und Seiteninhalte.

`[[` → **Enter** · **Ctrl+🖱** · **Ctrl+K**

Geben Sie zwei öffnende eckige Klammern ein, wählen Sie eine Seite aus und drücken Sie Enter. Halten Sie Strg und klicken Sie auf den Link, um es zu öffnen. Links überleben Titeländerungen. Nur Unterseiten und Karten gehören zur Seitenhierarchie im PDF.

Ziehen Sie den Griff in den Rand, um einen Block zu bewegen. Klicken Sie darauf, um Blöcke einzufügen, zu duplizieren, neu zu ordnen oder zu löschen. Mit erweiterten Formatierungsoptionen können Sie einen Absatz in eine Seite oder Karte umwandeln.

`-` · `1.` · `[]` · `#` · `##` · `###` · `>`

Geben Sie einen Listenmarker gefolgt von einem Leerzeichen ein. Drücken Sie Enter, um die Liste fortzusetzen, oder Tab, um das Level zu ändern. Verwenden Sie ein bis drei Hash-Zeichen für Überschriften oder ein größeres Zeichen für ein Zitat. Geben Sie den Text ein und drücken Sie Enter.

Wählen Sie Text aus, um die Floating Toolbar anzuzeigen. Verwenden Sie das richtige Panel, um Ausrichtung, Einrückung, Textfarbe und Hervorhebung anzupassen. Absatz Dekorationen haben ihre eigenen Farben.

Fokus · Block · Rahmen · Linie

Wählen Sie eine helle oder dunkle Schnittstelle oder folgen Sie dem Systemthema. Jede Seite hat ihre eigene Schriftart, Abstand und Hintergrund. Wählen Sie aus zwölf Themen oder speichern Sie Ihre eigene Kombination aus Papier, Rahmen, Text und Hintergrundfarben.

Ziehen Sie die Abdeckung, um das Erntegut anzupassen. Zoom reicht von 100% bis 250%.

![Schreiben und Organisieren](docs/decoraciones.png)

![Tabellen, Sammlungen und technische Inhalte](docs/kanban.png)

<a name="tools"></a>

### Tabellen, Sammlungen und technische Inhalte

- **Tabelle · TSV** — Bearbeiten Sie Zellen, sortieren Sie Spalten, verschieben Sie Zeilen und fügen Sie Tabellendaten aus Calc ein. Tabellen unterstützen bis zu 200 Zeilen und 24 Spalten Klartext ohne Tabellenkalkulationsformeln.

- **Sammlung · Kanban** — Wechseln Sie zwischen Tabellen-, Galerie- und Kanban-Ansichten der gleichen Datensätze. Ziehen Sie Karten zwischen den Spalten, um ihren Status zu ändern.

- **Code · GtkSourceView** — Verwenden Sie Zeilennummern, automatische Einrückung und Syntax Hervorhebung.

- **Graphviz · Mermaid** — Erstellen Sie einfache Diagramme und exportieren Sie sie als SVG oder bearbeiten Sie Mermaid-Diagramme.

- **Mathematik · TeX / MathJax** — Vorschau mathematischer Ausdrücke. Vollständige LaTeX Dokumente werden nicht unterstützt.

- **Whiteboard · Excalidraw** — Behalten Sie die editierbare Zeichnung neben ihrer Vorschau.

- **Bilder und Dateien · PNG, JPEG, `.mmd`, `.mermaid`, `.tex`, `.excalidraw`** — Importieren Sie Bilder oder bearbeitbare Quelldateien bis zu 32 MiB.

Die Web-Editoren laufen lokal. Speichern Sie den Block, um seine Vorschau zu aktualisieren. Fotos werden als PNG-Bilder mit einer maximalen Größe von 1600 × 1200 Pixeln gespeichert. Bewahren Sie die Originale für eine vollständige Auflösung auf.

<a name="study"></a>

## Lernen

<a name="cards"></a>

### Karteikarten und verteiltes Wiederholen

Öffnen Sie eine Seite und erstellen Sie eine Frage und Antwort. Sie können zuerst Text auswählen, um ihn als Antwort zu verwenden. Karten sind mit ihrer Quellseite verknüpft und nach Speicherplatz gruppiert. Sie können sie später bearbeiten oder löschen.

Enthüllen Sie die Antwort und bewerten Sie, wie schwer es war, sich zu erinnern. Die erste Überprüfung verwendet die folgenden Intervalle. Spätere Intervalle hängen von Ihrer vorherigen Bewertung ab. Fortschritt wird lokal gespeichert und Review funktioniert ohne KI.

Noch mal | Schwer | Gut | Leicht
--- | --- | --- | ---
10 min | 24 h | 48 h | 96 h

<a name="ai"></a>

### Lern- und Schreibassistent

1. Öffnen Sie den Assistenten aus der Auswahl-Toolleiste oder dem Studienpanel.

2. Wählen Sie eine Auswahl, eine Seite oder ein Notizbuch. Fordern Sie eine Zusammenfassung, einen Überblick, Fragen, Karteikarten, Schreibhilfe oder eine benutzerdefinierte Aufgabe an.

3. Überprüfen Sie die Quellen vor dem Senden. Reduzieren Sie den Umfang, wenn Sie 50.000 Zeichen überschreiten.

4. Überprüfen Sie die Antwort und die Zitate. Bearbeiten Sie das Ergebnis, bevor Sie es speichern.

Eine neue Notiz verlinkt zurück zu den Quellen. Durch Ersetzen einer Auswahl wird eine Version zuerst gespeichert und Klartext eingefügt. Um Karteikarten zu speichern, stellen Sie eine Frage und Antwort auf jede Zeile, die durch eine vertikale Leiste getrennt ist.

> [!IMPORTANT]
> Sendende Quellen teilen ihren Text mit dem gewählten Anbieter, auch wenn der Space nicht über MCP geteilt wird. Bilder und gelöschte Seiten sind ausgeschlossen. Das Ändern der Aufgabe, des Umfangs oder des Anbieters löscht den Entwurf.

<a name="export"></a>

## Export

- **PDF · Ctrl+P** — Exportieren Sie die aktuelle Seite mit ihren sichtbaren Unterseiten und Karten in der Reihenfolge. Das Dokument enthält das optionale Cover, den auswählbaren Text, Dekorationen, Bilder, Tabellen und Vorschauen.

- **HTML** — Exportieren Sie nur die aktuelle Seite mit grundlegenden Formatierungen, Tabellen, Dekorationen und statischen Vorschauen. Das Cover und die Kinderseiten sind ausgeschlossen.

PDF-Dateien werden lokal auf weißen A4-Seiten generiert. Dokumente mit Unterseiten enthalten einen anklickbaren Index, verschachtelte Lesezeichen und Links zurück zum Index oder zur übergeordneten Seite. Öffnen Sie zuerst eine Unterseite, um nur diesen Zweig zu exportieren.

<a name="sync"></a>

## Nextcloud

1. **Einstellungen → Allgemein** → **Nextcloud**

2. Wählen Sie einen Ordner, der vom Desktop-Client synchronisiert wird, oder fügen Sie die HTTPS-Adresse eines vorhandenen WebDAV-Ordners ein. GNOME übernimmt die Authentifizierung über GVfs. Halten Sie Anmeldeinformationen aus der Adresse heraus.

3. Jetzt synchronisieren. Erstellen Sie auf dem zweiten Computer einen leeren Speicherplatz mit dem gleichen Namen, wählen Sie den gleichen Ordner aus und synchronisieren Sie ihn erneut.

4. Automatische Synchronisierung überprüft Änderungen beim Start, nach Bearbeitungen und jede Minute, während die Anwendung geöffnet ist. Kehren Sie zur Bibliothek zurück, um Downloads anzuwenden.

`Helion-<espacio>.json`

Jeder Raum hat eine Datei mit Seiten, Papierkorb, eingebetteten Bildern und bearbeitbaren Blöcken. Externe Abdeckungen, Karteikarten, lokale Geschichte, Desktop-Einstellungen und MCP-Berechtigungen sind ausgeschlossen.

Konflikte pausieren die automatische Synchronisierung für diesen Raum. Synchronisieren Sie manuell, um Seiten zu vergleichen. Laden Sie eine Kopie herunter oder wählen Sie aus, welche Version des gesamten Speicherplatzes beibehalten werden soll. Die andere Version geht in einen separaten lokalen Raum. Simultane Edits werden nicht zusammengeführt.

<a name="chat"></a>

## Chat und Agenten

Wählen sie einen anbieter zum chatten, fügen sie die aktuelle seite als text an oder suchen sie einen freigegebenen raum ab. Die letzten 16000 zeichen der konversation bieten kontext, auch wenn sie den modus wechseln. Löschen sie den chat, um neu zu beginnen.

- **Codex · `codex exec`** — Verwendet die lokale Befehlszeilensitzung im temporären Lesemodus mit deaktiviertem Shell-Zugriff und deaktivierter Websuche.

- **Kiro Crew · `kirocrew chat -m -`** — Verwendet die Sitzung, die Tools und die Berechtigungen des installierten Agenten.

- **Claude Desktop · Antigravity · Cursor** — Kopieren Sie die Nachricht und öffnen Sie den Client. Fügen Sie die Nachricht ein und überprüfen Sie sie, bevor Sie sie senden. Fügen Sie die Antwort zurück in den Assistenten ein, um sie zu bearbeiten.

- **Hermes Agent · `http://127.0.0.1:8642/v1` · `hermes-agent`** — Starten Sie den API-Server und überprüfen Sie die Standardadresse und das Modell.

- **DeepSeek · `DEEPSEEK_API_KEY`** — Geben Sie einen API-Schlüssel ein oder verwenden Sie die Umgebungsvariable. Es können Gebühren anfallen.

- **Benutzerdefiniert · Chat Completions** — Geben Sie die Basisadresse, das Modell und den optionalen Schlüssel ein. Verwenden Sie HTTPS für Remoteverbindungen.

Die im Fenster eingegebenen Schlüssel werden verworfen, wenn Sie es schließen oder den Anbieter wechseln. Nur die Adresse und das Modell werden gespeichert. Der Server muss Tool-Aufrufe unterstützen oder eine eigene MCP-Verbindung haben, um Tools verwenden zu können.

<a name="mcp"></a>

### MCP-Server mit Lesezugriff

Die beiden Tools verwenden Standard-Input und -Output. Sie schließen gelöschte Seiten aus und geben Text ohne Bilddaten zurück.

`helion_search` · `helion_read` · **Einstellungen → Chat und Agenten** → **Teilen Sie diesen Raum über MCP**

Überprüfen Sie das Skript, bevor Sie es nach der Installation ausführen. Es ändert die Konfiguration der erkannten Clients. Starten Sie diese Clients anschließend neu.

Python 3 · [`./conectar-agentes.py`](conectar-agentes.py) · Codex, Claude Desktop, Cursor, Antigravity, Kiro

Ersetzen Sie für die manuelle Konfiguration den Beispielpfad durch Ihren absolut ausführbaren Pfad und passen Sie die Einstellungen an Ihren Client an.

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

> [!IMPORTANT]
> Aktivieren Sie die Freigabe nur für Bereiche, die Agenten lesen sollen. Externe Clients können alle aktivierten Spaces abfragen. Durch das Ausschalten des Teilens werden zukünftige Anfragen gestoppt. Zuvor freigegebene Inhalte können in der Agent-Historie verbleiben. Diese Berechtigungen gelten nur für die von dieser Anwendung bereitgestellten Tools.

<a name="data"></a>

## Daten und Wiederherstellung

Alle Räume teilen sich eine lokale Bibliothek. Schließen Sie die Anwendung und kopieren Sie den gesamten Datenordner auf ein anderes Gerät. Sichern Sie externe Cover-Bilder separat, da sie durch Pfade referenziert werden. Die Anwendung verschlüsselt diese Dateien nicht. Speichern Sie Ihre Backups an einem privaten Ort.

`${XDG_DATA_HOME:-$HOME/.local/share}/helion-notes/`

- **`documentos.json`** — Leerzeichen, Seiten, Blöcke, eingebettete Bilder und Vorschauen.

- **`recuperacion.json`** — Lokale Wiederherstellungskopie wird angeboten, wenn die Hauptdatei fehlt oder beschädigt ist.

- **`versiones/`** — Bis zu 30 automatische und manuelle Versionen pro Seite.

- **`fichas.json`** — Fragen, Antworten und Überprüfungstermine. Karten von gelöschten Seiten können bleiben.

- **`antes-nextcloud-*`** — Lokale Kopien, die vor dem Import aus Nextcloud erstellt wurden.

- **`words/`** — Persönliche Wörterbücher für jede Schreibsprache.

- **`~/.config/helion-notes/language.json`** — Schnittstellensprache und Rechtschreibpräferenzen.

Speichern Sie eine Version im Informationspanel. Wählen Sie in der Versionshistorie ein Datum aus, um eine Kopie zu öffnen oder den vorherigen Inhalt und das Design wiederherzustellen. Die Seite bleibt an ihrem aktuellen Standort.

<a name="shortcuts"></a>

## Tastenkürzel

Aktion | Tasten
--- | ---
Neue Seite · Speichern · Dokumente | Ctrl+N · Ctrl+S · Ctrl+H
Notizen suchen · Offene Seite | Ctrl+F · Ctrl+K
Dokumente · Format | Ctrl+L · Ctrl+R
Nächster Artikel · Vorherige · Tab schließen | Ctrl+Tab · Ctrl+Shift+Tab · Ctrl+W
Mutterseite | Alt+↑
Einfügen | Ctrl+Space · `/`
Linkseite · Offene Seite | `[[` · Ctrl+🖱
Fett · Kursiv · Unterstrich | Ctrl+B · Ctrl+I · Ctrl+U
Erhöhung des Gedankenstrichs · Abnahme des Einschnitts | Tab · Shift+Tab
Aufgabe | Ctrl+Enter
Block nach oben verschieben · Block nach unten verschieben | Alt+Shift+↑ · Alt+Shift+↓
Rückgängig · Wiederholen | Ctrl+Z · Ctrl+Y
Exportieren Sie PDF | Ctrl+P

<a name="dev"></a>

## Entwicklung

Führen Sie die Formatierungsprüfungen, Tests und Beispielanwendungen aus der Projektwurzel aus.

```bash
cargo fmt --check
cargo test --locked
HELION_EJEMPLOS=1 cargo run --locked
```

Installieren Sie Node.js und npm nur, wenn Sie die Webkomponenten neu erstellen möchten.

```bash
cd engines
npm ci
bash prepare.sh
```

[src/](src/) · [engines/](engines/) · [Handbuch auf Spanisch](LEEME.md) · [Lizenzen](engines/licenses/)

## Repositorys

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.de.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.de.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.de.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.de.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.de.md) · [Helion Core](vendor/helion-core/)

Wie kommt Helion mit Ihren Dateien zurecht? Probieren Sie zuerst die Beispiele aus. Geben Sie bei Abweichungen die Version, Ihre Distribution und die Schritte zur Reproduktion mit fiktiven Daten an.

[GitHub Issues](https://github.com/exo273/helion-notes/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-notes.svg) · [Sticker](helion-notes-sticker.svg)

## Signatur prüfen

Laden Sie das Paket und die zugehörige Datei .sigstore.json in denselben Ordner. Prüfen Sie es vor dem Öffnen mit Cosign 3 und dem genauen Paketnamen. Fahren Sie nur fort bei der Meldung `Verified OK`.

```sh
file='Helion-Notes-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-notes/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Lizenz

Helion Suite steht unter der **AGPL-3.0**, damit die Software auch in der Cloud frei bleibt. Wer eine geänderte Fassung verbreitet, muss die Lizenz beibehalten und den zugehörigen Quellcode bereitstellen. Bei einem Netzwerkdienst muss dieser Code allen, die mit der geänderten Fassung über das Netz interagieren, kostenlos angeboten werden. Ihre Dokumente (XLSX, DOCX, PDF usw.) bleiben Ihre eigenen und unterliegen durch die Nutzung der Apps nicht der AGPL.

*Drittkomponenten behalten ihre ursprünglichen Lizenzen.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
