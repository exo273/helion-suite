<div align="center">
  <img src="helion-sheets.svg" width="88" alt="">
  <h1>Helion Sheets</h1>
  <p><strong>Native Tabellenkalkulation für Linux</strong><br>1.0 RC58 · Linux · Rust · GTK 4 · libadwaita</p>
  <p><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <strong>Deutsch</strong> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>
  <p><a href="#start">Installation</a> · <a href="#excel">Excel-Kompatibilität</a> · <a href="#bench">Leistung</a> · <a href="MANUAL.md">Handbuch (ES)</a></p>
</div>

**[Herunterladen · 1.0.0-rc.58](https://github.com/exo273/helion-sheets/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Neuerungen](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-sheets/issues) · XLSX · ODS · CSV

Vorabversion. Arbeiten Sie mit Kopien Ihrer Dateien.

Öffne Excel-Arbeitsmappen unter Linux und erstelle Berichte mit [IronCalc](https://github.com/ironcalc/IronCalc) und dem kompakten Menüband der Helion-Suite.

![Helion Sheets — Funktionen](editor.png)

## Funktionen

- Bearbeite Zellen mit F2, fülle Bereiche aus und prüfe Formate, Fehler und Verknüpfungen. Alt+↓ öffnet Filter oder Auswahllisten.
- Gruppiere Datums- und Zeitwerte, ergänze berechnete Felder und verbinde Pivot-Tabellen über Datenschnitte und Zeitachsen. Quellbereiche können automatisch wachsen.
- Öffne XLSX, XLSM, CSV und TSV. Speichere eine XLSX-Kopie oder exportiere als CSV oder PDF. Alt+F8 zeigt VBA und VBScript an, ohne Code auszuführen. XLSX-Kopien enthalten keine Makros.
- Helion Core synchronisiert Dateien mit Nextcloud und verbindet Agenten über Chat oder MCP. Auch ausgefilterte Zeilen können übertragen werden.

**Beispieldateien** · [Ventas.xlsx](Ventas.xlsx) · [Pedidos.xlsx](Pedidos.xlsx) · [Resumen.xlsx](Resumen.xlsx) · [Presupuesto.xlsx](Presupuesto.xlsx)

Ändere in **Ventas.xlsx** D3 von 6 auf 10. F3 steigt von 450 auf 750 und beide Diagramme aktualisieren sich. Strg+Z macht die Änderung rückgängig.

**Handbuch auf Spanisch** · [Tastenkürzel](MANUAL.md#teclado) · [Automatische Wiederherstellung](MANUAL.md#apertura-y-recuperación) · [Drucken und PDF](MANUAL.md#impresión-y-pdf) · [Agenten und Nextcloud](MANUAL.md#helion-core)

<details>
<summary>Pivot-Tabellen, Diagramme, Druck und Makros anzeigen</summary>

![Gruppiere Datums- und Zeitwerte, ergänze berechnete Felder und verbinde Pivot-Tabellen über Datenschnitte und Zeitachsen](dinamica.png)
![Beispieldateien — Ventas](grafico.png)
![PDF](impresion.png)
![VBA](macros.png)

</details>

<a name="excel"></a>

## Excel-Kompatibilität

| Test | Ergebnis |
| --- | ---: |
| Lokal getestete Funktionen | 509 / 524 (97,14 %) |
| Übereinstimmungen · automatische Erkennung, 15 Dateien | 25 319 / 25 319 |
| Erzwungenes Dezimalkomma · 14 öffentliche Dateien | 8 659 / 8 670 |
| 33 ETS-Prognosen · mittlere absolute Abweichung in % / Maximum | 0,6925 % / 3,3458 % |

Verglichen wurden gespeicherte Ergebnisse beim Öffnen und nach erneutem Speichern und Öffnen. Die Katalogabdeckung misst keine vollständige Gleichwertigkeit. 15 Funktionen benötigen weitere Dienste. ETS liefert Näherungswerte. Excel im Web behielt sieben Zwischensummen und die Gesamtsumme von 4.520 bei.

[Excel · ETS · VBA (ES)](COMPATIBILITY.md) · [524 (EN / ES)](COMPATIBILITY.md#índice-de-funciones-del-motor)

<a name="bench"></a>

## Leistung

100.004 Zellen mit 25.000 Multiplikationen. Zehn Durchläufe nach einem Aufwärmlauf, ohne Oberfläche und Datenträgerzugriffe. Excel wurde nicht gemessen. F9 misst die Neuberechnung.

| Vorgang | Median (ms) | Min – Max (ms) |
| --- | ---: | ---: |
| CSV laden und berechnen | **346,71** | 339,30 – 359,61 |
| Unveränderte Daten neu berechnen | **10,90** | 10,85 – 11,34 |
| Speicherabbild erstellen | **12,94** | 12,29 – 14,67 |
| XLSX im Speicher erneut öffnen | **884,25** | 867,35 – 901,81 |

[RC23.2 · CSV · 10 Messungen](benchmarks/rc23.2.csv) · [files::tests::large_import](src/files.rs) · [Rust 1.101.0 · x86_64 · Xeon E5-2650 v2](BENCHMARKS.md)

<a name="start"></a>

## Installation

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Pango · Cairo · libsoup 3 · [Helion Core](vendor/helion-core/)

```sh
git clone https://github.com/exo273/helion-sheets.git
cd helion-sheets
export CARGO_NET_GIT_FETCH_WITH_CLI=true
cargo test --locked
cargo build --release --locked
./target/release/helion-sheets --install
```

Wähle unter **Ansicht → Sprache** eine von 14 Sprachen und starte Sheets neu. Englisch ist die Standardsprache. Einige Dialoge und Formeln bleiben auf Spanisch.

[Helion Core](vendor/helion-core/) · [Docs](https://github.com/exo273/helion-docs) · [Slides](https://github.com/exo273/helion-slides) · [Notes](https://github.com/exo273/helion-notes)

[Handbuch (ES)](MANUAL.md) · [Roadmap](ROADMAP.md) · [Git](CONTRIBUTING.md) · [SVG](helion-sheets.svg) · [Sticker](helion-sheets-sticker.svg)

## Signatur prüfen

Laden Sie das Paket und die zugehörige Datei .sigstore.json in denselben Ordner. Prüfen Sie es vor dem Öffnen mit Cosign 3 und dem genauen Paketnamen. Fahren Sie nur fort bei der Meldung `Verified OK`.

```sh
file='Helion-Sheets-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-sheets/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Lizenz

Helion Suite steht unter der **AGPL-3.0**, damit die Software auch in der Cloud frei bleibt. Wer eine geänderte Fassung verbreitet, muss die Lizenz beibehalten und den zugehörigen Quellcode bereitstellen. Bei einem Netzwerkdienst muss dieser Code allen, die mit der geänderten Fassung über das Netz interagieren, kostenlos angeboten werden. Ihre Dokumente (XLSX, DOCX, PDF usw.) bleiben Ihre eigenen und unterliegen durch die Nutzung der Apps nicht der AGPL.

*Drittkomponenten behalten ihre ursprünglichen Lizenzen. Helion Sheets verwendet IronCalc unter MIT oder Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
