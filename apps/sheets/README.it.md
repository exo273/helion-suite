<div align="center">
  <img src="helion-sheets.svg" width="88" alt="">
  <h1>Helion Sheets</h1>
  <p><strong>Foglio di calcolo nativo per Linux</strong><br>1.0 RC58 · Linux · Rust · GTK 4 · libadwaita</p>
  <p><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <strong>Italiano</strong> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>
  <p><a href="#start">Installazione</a> · <a href="#excel">Compatibilità con Excel</a> · <a href="#bench">Prestazioni</a> · <a href="MANUAL.md">Manuale (ES)</a></p>
</div>

**[Scarica · 1.0.0-rc.58](https://github.com/exo273/helion-sheets/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Novità](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-sheets/issues) · XLSX · ODS · CSV

Versione candidata. Lavora su copie dei tuoi file.

Apri cartelle di lavoro Excel su Linux e crea report con [IronCalc](https://github.com/ironcalc/IronCalc) e la barra multifunzione compatta di Helion.

![Helion Sheets — Funzioni](editor.png)

## Funzioni

- Modifica le celle con F2, riempi intervalli, applica formati e controlla errori e collegamenti. Alt+↓ apre filtri ed elenchi di convalida.
- Raggruppa date e ore, aggiungi campi calcolati e collega tabelle pivot con filtri dati e sequenze temporali. Gli intervalli di origine possono espandersi automaticamente.
- Apri XLSX, XLSM, CSV e TSV. Salva una copia XLSX o esporta in CSV e PDF. Alt+F8 mostra VBA e VBScript senza eseguirli. Le copie XLSX perdono le macro.
- Helion Core sincronizza i file con Nextcloud e collega gli agenti tramite chat o MCP. La condivisione può includere le righe filtrate.

**Esempi** · [Ventas.xlsx](Ventas.xlsx) · [Pedidos.xlsx](Pedidos.xlsx) · [Resumen.xlsx](Resumen.xlsx) · [Presupuesto.xlsx](Presupuesto.xlsx)

In **Ventas.xlsx** cambia D3 da 6 a 10. F3 passa da 450 a 750 ed entrambi i grafici si aggiornano. Ctrl+Z annulla la modifica.

**Guida in spagnolo** · [Scorciatoie da tastiera](MANUAL.md#teclado) · [Ripristino automatico](MANUAL.md#apertura-y-recuperación) · [Stampa e PDF](MANUAL.md#impresión-y-pdf) · [Agenti e Nextcloud](MANUAL.md#helion-core)

<details>
<summary>Tabelle pivot, grafici, stampa e macro</summary>

![Raggruppa date e ore, aggiungi campi calcolati e collega tabelle pivot con filtri dati e sequenze temporali](dinamica.png)
![Esempi — Ventas](grafico.png)
![PDF](impresion.png)
![VBA](macros.png)

</details>

<a name="excel"></a>

## Compatibilità con Excel

| Prova | Risultato |
| --- | ---: |
| Funzioni provate localmente | 509 / 524 (97,14 %) |
| Formule coincidenti · rilevamento automatico, 15 file | 25 319 / 25 319 |
| Virgola decimale forzata · 14 file pubblici | 8 659 / 8 670 |
| 33 previsioni ETS · scarto percentuale assoluto medio / massimo | 0,6925 % / 3,3458 % |

Confronto con i valori salvati all’apertura e alla riapertura. La copertura del catalogo non misura la parità complessiva. Quindici funzioni richiedono servizi aggiuntivi. ETS è approssimativo. Excel per il web ha conservato i sette subtotali e il totale di 4.520.

[Excel · ETS · VBA (ES)](COMPATIBILITY.md) · [524 (EN / ES)](COMPATIBILITY.md#índice-de-funciones-del-motor)

<a name="bench"></a>

## Prestazioni

100.004 celle e 25.000 moltiplicazioni. Dieci prove dopo il riscaldamento, senza interfaccia né accesso al disco. I tempi di Excel non sono stati misurati. F9 misura il ricalcolo.

| Operazione | Mediana (ms) | Min – Max (ms) |
| --- | ---: | ---: |
| Importazione CSV e calcolo | **346,71** | 339,30 – 359,61 |
| Ricalcolo senza modifiche | **10,90** | 10,85 – 11,34 |
| Istantanea in memoria | **12,94** | 12,29 – 14,67 |
| Riapertura XLSX in memoria | **884,25** | 867,35 – 901,81 |

[RC23.2 · CSV · 10 prove](benchmarks/rc23.2.csv) · [files::tests::large_import](src/files.rs) · [Rust 1.101.0 · x86_64 · Xeon E5-2650 v2](BENCHMARKS.md)

<a name="start"></a>

## Installazione

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Pango · Cairo · libsoup 3 · [Helion Core](vendor/helion-core/)

```sh
git clone https://github.com/exo273/helion-sheets.git
cd helion-sheets
export CARGO_NET_GIT_FETCH_WITH_CLI=true
cargo test --locked
cargo build --release --locked
./target/release/helion-sheets --install
```

Scegli tra 14 lingue in **Visualizza → Lingua** e riavvia Sheets. La lingua predefinita è l’inglese.

[Helion Core](vendor/helion-core/) · [Docs](https://github.com/exo273/helion-docs) · [Slides](https://github.com/exo273/helion-slides) · [Notes](https://github.com/exo273/helion-notes)

[Manuale (ES)](MANUAL.md) · [Roadmap](ROADMAP.md) · [Git](CONTRIBUTING.md) · [SVG](helion-sheets.svg) · [Sticker](helion-sheets-sticker.svg)

## Verifica della firma

Scarica il pacchetto e il relativo file .sigstore.json nella stessa cartella. Prima di aprirlo, usa Cosign 3 con il nome esatto del pacchetto. Procedi solo se compare `Verified OK`.

```sh
file='Helion-Sheets-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-sheets/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licenza

Helion Suite è distribuita con licenza **AGPL-3.0** per restare libera anche nel cloud. Se distribuisci una versione modificata, mantieni la licenza e fornisci il codice sorgente corrispondente. Se la offri come servizio in rete, offri gratuitamente quel codice a chi interagisce con essa a distanza. I tuoi documenti (XLSX, DOCX, PDF, ecc.) restano tuoi e l’uso delle app non li assoggetta alla AGPL.

*I componenti di terze parti mantengono le licenze originali. Helion Sheets usa IronCalc con licenza MIT o Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
