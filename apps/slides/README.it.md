<div align="center">
  <img src="helion-slides.svg" width="80" alt="">
  <h1>Helion Slides</h1>
  <p><strong>Presentazioni · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Scarica · 1.0.0-rc.58](https://github.com/exo273/helion-slides/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Novità](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-slides/issues) · MSLIDE · PPTX · ODP

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <strong>Italiano</strong> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

Presenta i risultati con grafici 3D, transizioni e note del relatore. Regola colori e illuminazione nell’anteprima. È possibile creare e salvare i file offline. Sincronizzazione e servizi esterni richiedono l'accesso alla rete.

[Esempio modificabile · MSLIDE](showcase/it/deck.mslide) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.it.md) · [Guida completa (ES)](MANUAL.md) · [Installazione](#install) · [Compilazione e test](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/it/dark/slides.webp">
  <img src="showcase/it/light/slides.webp" width="100%" alt="Risultati trimestrali con grafici a colonne e ad anello">
</picture>

## Esempio modificabile

Parti da uno schema diapositiva, disponi gli oggetti su più livelli e fai le prove con le note del relatore. Salva una copia in PPTX o ODP e verifica il risultato.

### Dai profondità ai dati

Regola angolo, arrotondamento e trasparenza. Prova il vetro satinato in anteprima prima di salvare.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/it/dark/materials.webp">
  <img src="showcase/it/light/materials.webp" width="100%" alt="Editor di grafici 3D con anteprima">
</picture>

## Compatibilità · Microsoft PowerPoint

**MSLIDE · PPTX · ODP** · Conserva l’originale MSLIDE per mantenere materiali e schema diapositiva.

[Cristal.mslide](assets/Cristal.mslide) · [Datos.mslide](assets/Datos.mslide) · [Ensayo.mslide](assets/Ensayo.mslide) (ES)

## Helion Core

Scegli un modello o apri un file recente. Le applicazioni condividono le impostazioni di avvio e stampa.

**Nextcloud** · WebDAV / HTTPS

**MCP** · Scegli cosa può leggere l’assistente e controlla le proposte prima di applicarle. Il fornitore di un agente remoto può ricevere testi e file condivisi. Verifica i permessi prima di connetterti.

<a name="install"></a>

## Installazione

Versione candidata. Lavora su copie dei tuoi file.

**AppImage** · Abilita l’esecuzione nelle proprietà del file e aprilo con un doppio clic.

**Flatpak** · Helion Slides · GNOME 51

```sh
flatpak install --user ./Helion-Slides-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 viene installato a parte se necessario. L’isolamento può limitare agenti locali e cartelle condivise. Se hai ricevuto un archivio TAR, estrailo prima di procedere.

<a name="build"></a>

## Compilazione e test

[Helion Core](vendor/helion-core/) · `vendor/helion-core`

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.12 · WebKitGTK 6.0 · GStreamer · libadwaita ≥ 1.5 · Cairo · Pango · Hunspell · libsoup 3

```sh
git clone https://github.com/exo273/helion-slides.git
cd helion-slides
cargo build --release --locked
cargo test --locked
```

[Guida completa (ES)](MANUAL.md) · [COMPATIBILIDAD.md](COMPATIBILIDAD.md) · [RESPALDO.md](RESPALDO.md) · [ROADMAP.md](ROADMAP.md)

## Repository

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.it.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.it.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.it.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.it.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.it.md) · [Helion Core](vendor/helion-core/)

Come si comporta Helion con i tuoi file? Inizia dagli esempi. Se noti differenze, indica la versione, la distribuzione e i passaggi per riprodurle con dati fittizi.

[GitHub Issues](https://github.com/exo273/helion-slides/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-slides.svg) · [Sticker](helion-slides-sticker.svg)

## Verifica della firma

Scarica il pacchetto e il relativo file .sigstore.json nella stessa cartella. Prima di aprirlo, usa Cosign 3 con il nome esatto del pacchetto. Procedi solo se compare `Verified OK`.

```sh
file='Helion-Slides-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-slides/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licenza

Helion Suite è distribuita con licenza **AGPL-3.0** per restare libera anche nel cloud. Se distribuisci una versione modificata, mantieni la licenza e fornisci il codice sorgente corrispondente. Se la offri come servizio in rete, offri gratuitamente quel codice a chi interagisce con essa a distanza. I tuoi documenti (XLSX, DOCX, PDF, ecc.) restano tuoi e l’uso delle app non li assoggetta alla AGPL.

*I componenti di terze parti mantengono le licenze originali.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
