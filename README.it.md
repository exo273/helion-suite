<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <strong>Italiano</strong> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

![Helion Suite · Il tuo ufficio su Linux.](assets/it/cover.png)

# Helion Suite

**[Scarica · 1.0.0-rc.58](https://github.com/exo273/helion-suite/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Novità](docs/WHATS_NEW.md) · [OpenDocument · RC16 → RC58](docs/OPENDOCUMENT.md) · [CLI](docs/CLI.md) · [Issues](https://github.com/exo273/helion-suite/issues) · Linux x86_64 · ARM64 (QEMU) · OpenDocument (ODT, ODS, ODP)

Scrivi documenti, analizza i dati, crea presentazioni e prendi appunti. Quattro applicazioni native che funzionano offline.

**Linux x86_64 · Rust · GTK 4 · libadwaita · AppImage · Flatpak**

[Annuncio](docs/ANNOUNCEMENT.it.md) · [Installazione](#install) · [Prestazioni](#bench) · [Repository](#repos)

## Applicazioni

| Helion | Compatibilità | RC | Esempio modificabile |
| --- | --- | --- | --- |
| <img src="assets/icons/docs.svg" width="22" alt=""> [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.it.md) | DOCX · PDF | 1.0.0-rc.58 | [DOCX](examples/it/report.docx) |
| <img src="assets/icons/sheets.svg" width="22" alt=""> [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.it.md) | XLSX · CSV | 1.0.0-rc.58 | [XLSX](examples/it/sales.xlsx) |
| <img src="assets/icons/slides.svg" width="22" alt=""> [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.it.md) | MSLIDE · PPTX · ODP | 1.0.0-rc.58 | [MSLIDE](examples/it/deck.mslide) |
| <img src="assets/icons/notes.svg" width="22" alt=""> [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.it.md) | Markdown · PDF | 1.0.0-rc.58 | [MD](examples/it/notes.md) |

### Docs · Documenti

Scrivi relazioni con stili, tabelle e interruzioni di pagina. Modifica i file DOCX ed esportali in PDF. Apri il rapporto e passa dal formato A4 a Letter e Legal. Controlla le interruzioni di pagina nelle miniature prima di salvare il PDF.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/it/dark/docs.webp">
  <img src="assets/it/light/docs.webp" width="100%" alt="Relazione annuale con tabella delle vendite per zona e grafico a colonne">
</picture>


### Sheets · Fogli di calcolo

Confronta gli importi con le barre di dati all'interno delle celle. Analizzare gli ordini con filtri, formule e tabelle pivot. Con 16 trimestri di vendite di esempio, Sheets stima i quattro successivi con FORECAST.ETS.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/it/dark/sheets.webp">
  <img src="assets/it/light/sheets.webp" width="100%" alt="Ordini con grafici a colonne, a linee e ad anello per zona">
</picture>


### Slides · Presentazioni

Presenta i risultati con grafici 3D, transizioni e note del relatore. Regola colori e illuminazione nell’anteprima. Parti da uno schema diapositiva, disponi gli oggetti su più livelli e fai le prove con le note del relatore. Salva una copia in PPTX o ODP e verifica il risultato.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/it/dark/slides.webp">
  <img src="assets/it/light/slides.webp" width="100%" alt="Risultati trimestrali con grafici a colonne e ad anello">
</picture>

[Dai profondità ai dati](assets/it/light/materials.webp) · [3D](assets/it/dark/materials.webp)


### Notes · Note

Organizza note, link pagine e crea flashcards. Identificare ogni notebook dalla sua copertina. Scegliere una cartella quando si salva. I notebook vengono memorizzati localmente con la sincronizzazione opzionale tramite Nextcloud.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/it/dark/notes.webp">
  <img src="assets/it/light/notes.webp" width="100%" alt="Quaderni con copertine illustrate">
</picture>

## Helion Core

- **Docs · Sheets · Slides** — Scegli un modello o apri un file recente. Le applicazioni condividono le impostazioni di avvio e stampa.
- **Nextcloud** — Collegare una cartella sincronizzata o il server WebDAV. È inoltre possibile sincronizzare interi notebook.
- **MCP** — Scegli cosa può leggere l’assistente e controlla le proposte prima di applicarle. Il fornitore di un agente remoto può ricevere testi e file condivisi. Verifica i permessi prima di connetterti.

<a name="install"></a>

## Installazione

Versione candidata. Lavora su copie dei tuoi file.

**AppImage** · Abilita l’esecuzione nelle proprietà del file e aprilo con un doppio clic.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 viene installato a parte se necessario. L’isolamento può limitare agenti locali e cartelle condivise. Se hai ricevuto un archivio TAR, estrailo prima di procedere.

### Compatibilità

È possibile aprire file DOCX, XLSX e PPTX. La formattazione avanzata può variare. Controllare una copia prima della condivisione.

- **Docs** — DOC binario e documenti cifrati non supportati.
- **Sheets** — Verifica macro, connessioni esterne e previsioni ETS con i dati originali.
- **Slides** — Conserva l’originale MSLIDE per mantenere materiali e schema diapositiva.
- **Notes** — Il file Notes è una copia del testo in Markdown senza copertine.

<a name="bench"></a>

## Prestazioni

Mediana di 5 avvii con profilo nuovo e cache di sistema attiva. Finestra visibile in Xvfb e memoria del processo principale un secondo dopo. Binario nativo senza pacchetto.

Linux x86_64 · Xeon E5-2650 v2 · GTK Cairo

| Helion | Avvio | RSS | Esempio modificabile |
| --- | ---: | ---: | ---: |
| Docs | 318 ms | 174 MiB | DOCX · 390 ms |
| Sheets | 287 ms | 169 MiB | XLSX · 308 ms |
| Slides | 327 ms | 192 MiB | MSLIDE · 474 ms |
| Notes | 556 ms | 215 MiB | — |

[Avvio · CSV](docs/startup.csv) · [Sheets RC 23.2 · CSV](docs/helion-sheets-rc23.2.csv)

<a name="repos"></a>

## Repository

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.it.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.it.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.it.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.it.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.it.md) · [Helion Core](https://github.com/exo273/helion-docs/tree/main/vendor/helion-core) · [gethelion.app](https://gethelion.app)

Come si comporta Helion con i tuoi file? Inizia dagli esempi. Se noti differenze, indica la versione, la distribuzione e i passaggi per riprodurle con dati fittizi.

## Verifica della firma

Scarica il pacchetto e il relativo file .sigstore.json nella stessa cartella. Prima di aprirlo, usa Cosign 3 con il nome esatto del pacchetto. Procedi solo se compare `Verified OK`.

```sh
file='Helion-Docs-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-suite/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licenza

Helion Suite è distribuita con licenza **AGPL-3.0** per restare libera anche nel cloud. Se distribuisci una versione modificata, mantieni la licenza e fornisci il codice sorgente corrispondente. Se la offri come servizio in rete, offri gratuitamente quel codice a chi interagisce con essa a distanza. I tuoi documenti (XLSX, DOCX, PDF, ecc.) restano tuoi e l’uso delle app non li assoggetta alla AGPL.

*I componenti di terze parti mantengono le licenze originali. Helion Sheets usa IronCalc con licenza MIT o Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
