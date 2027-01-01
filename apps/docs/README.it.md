<div align="center">
  <img src="helion-docs.svg" width="80" alt="">
  <h1>Helion Docs</h1>
  <p><strong>Documenti · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Scarica · 1.0.0-rc.58](https://github.com/exo273/helion-docs/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Novità](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-docs/issues) · DOCX · ODT · PDF

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <strong>Italiano</strong> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

Scrivi relazioni con stili, tabelle e interruzioni di pagina. Modifica i file DOCX ed esportali in PDF. È possibile creare e salvare i file offline. Sincronizzazione e servizi esterni richiedono l'accesso alla rete.

[Esempio modificabile · DOCX](showcase/it/report.docx) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.it.md) · [Guida completa (ES)](MANUAL.md) · [Installazione](#install) · [Compilazione e test](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/it/dark/docs.webp">
  <img src="showcase/it/light/docs.webp" width="100%" alt="Relazione annuale con tabella delle vendite per zona e grafico a colonne">
</picture>

## Esempio modificabile

Apri il rapporto e passa dal formato A4 a Letter e Legal. Controlla le interruzioni di pagina nelle miniature prima di salvare il PDF.

## Compatibilità · Microsoft Word

**DOCX · ODT · PDF** · DOC binario e documenti cifrati non supportati.

[DOCX](Tablas.docx) · [PDF](Tablas.pdf) · [Revision.docx](Revision.docx) · [Revision.pdf](Revision.pdf) (ES)

## Helion Core

Scegli un modello o apri un file recente. Le applicazioni condividono le impostazioni di avvio e stampa.

**Nextcloud** · WebDAV / HTTPS

**MCP** · Scegli cosa può leggere l’assistente e controlla le proposte prima di applicarle. Il fornitore di un agente remoto può ricevere testi e file condivisi. Verifica i permessi prima di connetterti.

<a name="install"></a>

## Installazione

Versione candidata. Lavora su copie dei tuoi file.

**AppImage** · Abilita l’esecuzione nelle proprietà del file e aprilo con un doppio clic.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 viene installato a parte se necessario. L’isolamento può limitare agenti locali e cartelle condivise. Se hai ricevuto un archivio TAR, estrailo prima di procedere.

<a name="build"></a>

## Compilazione e test

[Helion Core](vendor/helion-core/) · `vendor/helion-core`

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Cairo · Pango · Hunspell · libsoup 3

```sh
git clone https://github.com/exo273/helion-docs.git
cd helion-docs
cargo build --release --locked
cargo test --locked
```

[Guida completa (ES)](MANUAL.md) · [ATAJOS.md](ATAJOS.md) · [VALIDACION.md](VALIDACION.md) · [RENDIMIENTO.md](RENDIMIENTO.md) · [ROADMAP.md](ROADMAP.md)

## Repository

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.it.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.it.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.it.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.it.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.it.md) · [Helion Core](vendor/helion-core/)

Come si comporta Helion con i tuoi file? Inizia dagli esempi. Se noti differenze, indica la versione, la distribuzione e i passaggi per riprodurle con dati fittizi.

[GitHub Issues](https://github.com/exo273/helion-docs/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-docs.svg) · [Sticker](helion-docs-sticker.svg)

## Verifica della firma

Scarica il pacchetto e il relativo file .sigstore.json nella stessa cartella. Prima di aprirlo, usa Cosign 3 con il nome esatto del pacchetto. Procedi solo se compare `Verified OK`.

```sh
file='Helion-Docs-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-docs/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licenza

Helion Suite è distribuita con licenza **AGPL-3.0** per restare libera anche nel cloud. Se distribuisci una versione modificata, mantieni la licenza e fornisci il codice sorgente corrispondente. Se la offri come servizio in rete, offri gratuitamente quel codice a chi interagisce con essa a distanza. I tuoi documenti (XLSX, DOCX, PDF, ecc.) restano tuoi e l’uso delle app non li assoggetta alla AGPL.

*I componenti di terze parti mantengono le licenze originali.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
