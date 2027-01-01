<div align="center">
  <img src="helion-notes.svg" width="80" alt="">
  <h1>Helion Notes</h1>
  <p><strong>Note · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Scarica · 1.0.0-rc.58](https://github.com/exo273/helion-notes/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Novità](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-notes/issues) · Markdown · PDF

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <strong>Italiano</strong> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

<p><a href="#install">Installazione</a> · <a href="#language">Lingua e ortografia</a> · <a href="#start">Primi passi</a> · <a href="#study">Studio</a> · <a href="#sync">Nextcloud</a> · <a href="#chat">Chat e agenti</a> · <a href="#shortcuts">Scorciatoie da tastiera</a></p>

Scrivi in blocchi, collega le pagine e trasforma gli appunti in schede di studio. La biblioteca rimane sul tuo computer.

Anche senza account e senza connessione puoi scrivere, cercare, gestire attività, ripassare le schede ed esportare in PDF. La sincronizzazione e l’intelligenza artificiale sono facoltative.

[Esempio modificabile · MD](showcase/it/notes.md) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.it.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/it/dark/notes.webp">
  <img src="showcase/it/light/notes.webp" width="100%" alt="Quaderni con copertine illustrate">
</picture>

### AppImage · Flatpak

Versione candidata. Lavora su copie dei tuoi file.

**AppImage** · Abilita l’esecuzione nelle proprietà del file e aprilo con un doppio clic.

**Flatpak** · Helion Notes · GNOME 51

```sh
flatpak install --user ./Helion-Notes-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 viene installato a parte se necessario. L’isolamento può limitare agenti locali e cartelle condivise. Se hai ricevuto un archivio TAR, estrailo prima di procedere.

<a name="install"></a>

## Installazione

Chiudere l'applicazione e eseguire il backup della libreria prima di aggiornare. Non sovrascrivere mai una libreria esistente. Controlla i tuoi appunti prima di riconnetterti a Nextcloud.

<a name="build"></a>

### Compilazione dai sorgenti

Installare un compilatore C e i seguenti pacchetti di sviluppo. Graphviz è facoltativo per i diagrammi semplici.

Git · Rust 2024 + Cargo · `pkg-config` · GTK ≥ 4.12 · libadwaita ≥ 1.5 · GtkSourceView 5 · WebKitGTK 6 · Hunspell 1.7 · libsoup 3

Su Arch Linux o CachyOS, utilizzare il comando qui sotto. Salta il pacchetto Rust se si utilizza già il rustup.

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

Aprire l'applicazione dal menu desktop. Il programma di installazione aggiunge le risorse di avvio, icona e editor al tuo profilo utente. I componenti web sono già costruiti.

`~/.local/bin/helion-notes`

<a name="package"></a>

### Pacchetto precompilato

Installare le librerie runtime elencate sopra. Estrarre l'archivio ed eseguire l'installatore all'interno della cartella dell'applicazione. Solo il pacchetto precostruito contiene l'eseguibile.

CachyOS x86-64 · `cd HelionNotes` → `./instalar.sh`

Per eseguire l'aggiornamento da sorgente, chiudere l'applicazione, eseguire il backup dei dati ed eseguire i seguenti comandi.

```bash
git pull --ff-only
cargo build --release --locked
cp "${CARGO_TARGET_DIR:-target}/release/helion-notes" ./helion-notes
./instalar.sh
```

<a name="language"></a>

## Lingua e ortografia

La lingua predefinita è l’inglese. Utilizzare il pulsante nella barra superiore per scegliere tra le quattordici lingue elencate sopra. Applicare il cambiamento e riavviare l'applicazione. Le tue note rimangono invariate.

**Impostazioni → Generale** → Lingua dell’interfaccia → Applica

**Impostazioni → Generale** → Controlla ortografia → Lingua di scrittura

La lingua di scrittura cambia immediatamente ed è indipendente dall'interfaccia. Fare clic con il pulsante destro del mouse su una parola sottolineata per correggerla, ignorarla temporaneamente o aggiungerla al tuo dizionario.

L'ortografia offline checker skips codice, link e indirizzi e-mail. Controlla il corpo della nota solo per ortografia.

Installare i dizionari di cui hai bisogno. È possibile utilizzare dizionari di sistema o quelli inclusi con ONLYOFFICE. Per ulteriori lingue, mettere entrambi i file del dizionario UTF-8 nella cartella qui sotto e riavviare.

Hunspell 1.7 · Debian `libhunspell-dev` · `~/.local/share/helion-notes/dictionaries/` → `es_ES.aff` + `es_ES.dic`

<a name="start"></a>

## Primi passi

Eseguire questo comando dopo l'installazione per esplorare una libreria di campionario separata.

```bash
~/.local/bin/helion-ejemplos
```

Prova la tabella, la galleria e le viste Kanban nel primo esempio. Modificare un blocco nel secondo esempio per vedere la sua fonte. Avviare l'applicazione normalmente per tornare alle proprie note.

**Estudio de color** · **Taller de diagramas**

<a name="book"></a>

### Il tuo primo taccuino

1. Scegliere uno spazio o creare uno per separare il lavoro e lo studio.

2. Creare una pagina, inserire un titolo e premere Invio. Nel pannello informazioni, assegnare un nome di notebook. Pagine con lo stesso nome del quaderno appaiono insieme.

3. Digitare uno slash su una linea vuota per creare una sottopagina o una scheda con un'anteprima. Utilizzare la scorciatoia della pagina madre per tornare indietro.

4. Aprire il pannello di stile e scegliere un'illustrazione o un'immagine locale per la copertina del taccuino.

5. Tornate alla biblioteca e aprite i vostri taccuini. L'applicazione ricorda la scelta della griglia o la visualizzazione della lista.

**Ctrl+N** → Nuova pagina · `/` → Pagina o carta · **Alt+↑** → Pagina principale · **Ctrl+H** → Quaderni

**Modifica spazio**

Cerca icona… · Ufficio · Diritto · Bilancia · Medicina · Ingegneria · Arti e media · [Lucide](icons/LICENSE-Lucide)

Fai clic sulla matita accanto a uno spazio per modificarne il nome o l’icona. Prima di eliminarlo, Helion salva una copia locale della biblioteca. Il nome remoto non cambia.

`antes-eliminar-espacio-*.json`

![Il tuo primo taccuino](docs/cuadernos.png)

<a name="write"></a>

## Scrittura e organizzazione

Aprire pagine in schede, contrassegnare i preferiti e visualizzare le attività per lo spazio corrente. La barra laterale mostra sottopagine e intestazioni. La ricerca rapida copre titoli, notebook e contenuti di pagina.

`[[` → **Enter** · **Ctrl+🖱** · **Ctrl+K**

Digitare due parentesi quadre di apertura, scegliere una pagina e premere Invio. Tenere premuto Ctrl e fare clic sul link per aprirlo. I collegamenti sopravvivono ai cambiamenti del titolo. Solo le sottopagine e le carte appartengono alla gerarchia della pagina nel PDF.

Trascinare la maniglia nel margine per spostare un blocco. Fare clic su di esso per inserire, duplicare, riordinare o eliminare i blocchi. Opzioni di formattazione avanzate consentono di trasformare un paragrafo in una pagina o una carta.

`-` · `1.` · `[]` · `#` · `##` · `###` · `>`

Digitare un indicatore di elenco seguito da uno spazio. Premere Invio per continuare l'elenco o la scheda per cambiare il livello. Utilizzare uno o tre segni di hash per le voci o un segno più grande di una quotazione. Inserisci il testo e premi Invio.

Selezionare il testo per visualizzare la barra degli strumenti galleggiante. Utilizzare il pannello giusto per regolare l'allineamento, l'indentazione, il colore del testo e l'evidenziazione. Le decorazioni del paragrafo hanno i loro colori.

Focus · Blocco · Cornice · Linea

Scegliere un'interfaccia leggera o scura o seguire il tema del sistema. Ogni pagina ha il proprio carattere, spaziatura e sfondo. Scegliere tra dodici temi o salvare la propria combinazione di carta, bordo, testo e colori di sfondo.

Trascinare la copertura per regolare il raccolto. Gli zoom variano dal 100% al 250%.

![Scrittura e organizzazione](docs/decoraciones.png)

![Tabelle, raccolte e contenuti tecnici](docs/kanban.png)

<a name="tools"></a>

### Tabelle, raccolte e contenuti tecnici

- **Tabella · TSV** — Modificare le celle, ordinare le colonne, spostare le righe e incollare i dati tabulari da Calc. Le tabelle supportano fino a 200 righe e 24 colonne di testo normale senza formule di foglio di calcolo.

- **Raccolta · Kanban** — Passare tra tavolo, galleria e Kanban viste degli stessi record. Trascina le carte tra le colonne per cambiare il loro stato.

- **Codice · GtkSourceView** — Utilizzare i numeri di linea, l'indentazione automatica e l'evidenziazione della sintassi.

- **Graphviz · Mermaid** — Creare diagrammi semplici ed esportarli come SVG o modificare diagrammi di sirena.

- **Matematica · TeX / MathJax** — Anteprima espressioni matematiche. I documenti Full LaTeX non sono supportati.

- **Lavagna · Excalidraw** — Tenere il disegno modificabile accanto alla sua anteprima.

- **Immagini e file · PNG, JPEG, `.mmd`, `.mermaid`, `.tex`, `.excalidraw`** — Importa immagini o file sorgente modificabili fino a 32 MiB.

I web editor funzionano localmente. Salvare il blocco per aggiornare la sua anteprima. Le foto sono memorizzate come immagini PNG con una dimensione massima di 1600 × 1200 pixel. Tenere gli originali per la risoluzione completa.

<a name="study"></a>

## Studio

<a name="cards"></a>

### Schede e ripetizione dilazionata

Aprire una pagina e creare una domanda e rispondere. È possibile selezionare prima il testo per usarlo come risposta. Le carte sono collegate alla loro pagina di origine e raggruppate per spazio. È possibile modificarli o cancellarli più tardi.

Rivelare la risposta e valutare quanto fosse difficile ricordare. La prima recensione utilizza gli intervalli sottostanti. Gli intervalli successivi dipendono dalla tua valutazione precedente. Il progresso viene salvato localmente e la revisione funziona senza AI.

Ripeti | Difficile | Bene | Facile
--- | --- | --- | ---
10 min | 24 h | 48 h | 96 h

<a name="ai"></a>

### Assistente per lo studio e la scrittura

1. Aprire l'assistente dalla barra degli strumenti di selezione o dal pannello di studio.

2. Scegli una selezione, una pagina o un quaderno. Richiedete un riassunto, un profilo, domande, flashcard, un aiuto di scrittura o un compito personalizzato.

3. Verificare le fonti prima di inviare. Ridurre l'ambito se si superano 50.000 caratteri.

4. Controlla la risposta e le citazioni. Modificare il risultato prima di salvarlo.

Una nuova nota si collega alle fonti. La sostituzione di una selezione salva prima una versione e inserisce il testo normale. Per salvare flashcard, mettere una domanda e rispondere su ogni linea separata da una barra verticale.

> [!IMPORTANT]
> L'invio di fonti condivide il testo con il fornitore scelto anche se lo spazio non viene condiviso tramite MCP. Le immagini e le pagine cancellate sono escluse. Modificare l'attività, la portata o il fornitore cancella il progetto.

<a name="export"></a>

## Esportazione

- **PDF · Ctrl+P** — Esportare la pagina corrente con le sue sottopagine visibili e le carte in ordine. Il documento include la copertura facoltativa, testo selezionabile, decorazioni, immagini, tabelle e anteprime.

- **HTML** — Esportare solo la pagina corrente con formattazione di base, tabelle, decorazioni e anteprime statiche. La copertina e le pagine dei bambini sono escluse.

I file PDF vengono generati localmente su pagine A4 bianche. I documenti con sottopagine includono un indice cliccabile, segnalibri nidiati e link alla pagina indice o genitore. Aprire una sottopagina prima per esportare solo quel ramo.

<a name="sync"></a>

## Nextcloud

1. **Impostazioni → Generale** → **Nextcloud**

2. Scegliere una cartella sincronizzata dal client desktop o incollare l'indirizzo HTTPS di una cartella WebDAV esistente. GNOME gestisce l'autenticazione tramite GVfs. Tenere le credenziali fuori dall'indirizzo.

3. Sincronizza ora. Sul secondo computer, creare uno spazio vuoto con lo stesso nome, scegliere la stessa cartella e sincronizzare di nuovo.

4. Controllo automatico di sincronizzazione per le modifiche all'avvio, dopo le modifiche e ogni minuto mentre l'applicazione è aperta. Torna alla libreria per applicare i download.

`Helion-<espacio>.json`

Ogni spazio ha un file contenente pagine, cestino, immagini incorporate e blocchi modificabili. Sono escluse coperture esterne, flashcard, storia locale, impostazioni desktop e autorizzazioni MCP.

I conflitti interrompono la sincronizzazione automatica per quello spazio. Sincronizza manualmente per confrontare le pagine. Scarica una copia o scegli quale versione dell'intero spazio da tenere. L'altra versione entra in uno spazio locale separato. Le modifiche simultanee non vengono fuse.

<a name="chat"></a>

## Chat e agenti

Scegli un fornitore per chattare, allegare la pagina corrente come testo o query uno spazio condiviso. Gli ultimi 16.000 caratteri di conversazione forniscono un contesto anche quando si passano le modalità. Cancella la chat per ricominciare da capo.

- **Codex · `codex exec`** — Utilizza la sessione della riga di comando locale in modalità di sola lettura temporanea con accesso shell e ricerca web disabilitata.

- **Kiro Crew · `kirocrew chat -m -`** — Utilizza la sessione, gli strumenti e le autorizzazioni dell'agente installato.

- **Claude Desktop · Antigravity · Cursor** — Copia il messaggio e apri il client. Incollare e rivedere il messaggio prima di inviarlo. Incolla la risposta all'assistente per modificarla.

- **Hermes Agent · `http://127.0.0.1:8642/v1` · `hermes-agent`** — Avviare il server API e controllare l'indirizzo e il modello predefinito.

- **DeepSeek · `DEEPSEEK_API_KEY`** — Inserire una chiave API o utilizzare la variabile ambiente. Le spese possono essere applicate.

- **Personalizzato · Chat Completions** — Inserisci l'indirizzo di base, il modello e la chiave opzionale. Utilizzare HTTPS per le connessioni remote.

Le chiavi inserite nella finestra vengono scartate quando la chiudi o cambia i fornitori. Solo l'indirizzo e il modello vengono salvati. Il server deve supportare le chiamate degli strumenti o avere una propria connessione MCP per utilizzare gli strumenti.

<a name="mcp"></a>

### Server MCP di sola lettura

I due strumenti utilizzano input standard e output. Esse escludono pagine cancellate e restituiscono il testo senza dati di immagine.

`helion_search` · `helion_read` · **Impostazioni → Chat e agenti** → **Condividi questo spazio tramite MCP**

Verificare lo script prima di eseguirlo dopo l'installazione. Modifica la configurazione dei client rilevati. Riavviare i clienti dopo.

Python 3 · [`./conectar-agentes.py`](conectar-agentes.py) · Codex, Claude Desktop, Cursor, Antigravity, Kiro

Per la configurazione manuale, sostituisci il percorso di esempio con il tuo percorso eseguibile assoluto e adatta le impostazioni al tuo cliente.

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
> Abilita la condivisione solo per gli spazi che vuoi che gli agenti leggano. I client esterni possono interrogare tutti gli spazi abilitati. Disattivare la condivisione ferma le richieste future. I contenuti precedentemente condivisi possono rimanere nella storia dell'agente. Tali autorizzazioni si applicano solo agli strumenti forniti da questa applicazione.

<a name="data"></a>

## Dati e recupero

Tutti gli spazi condividono una biblioteca locale. Chiudi l'applicazione e copia l'intera cartella di dati in un altro dispositivo. Riavviare le immagini di copertura esterna separatamente perché sono richiamati dal percorso. L'applicazione non crittografa questi file. Conservare i backup in una posizione privata.

`${XDG_DATA_HOME:-$HOME/.local/share}/helion-notes/`

- **`documentos.json`** — Spazi, pagine, blocchi, immagini incorporate e anteprime.

- **`recuperacion.json`** — Copia di recupero locale offerto quando il file principale è mancante o danneggiato.

- **`versiones/`** — Fino a 30 versioni automatiche e manuali per pagina.

- **`fichas.json`** — Domande, risposte e date di recensione. Le carte da pagine cancellate possono rimanere.

- **`antes-nextcloud-*`** — Le copie locali fatte prima di importare da Nextcloud.

- **`words/`** — dizionari personali per ogni lingua di scrittura.

- **`~/.config/helion-notes/language.json`** — Interfaccia lingua e preferenze di ortografia.

Salvare una versione nel pannello informazioni. Nella storia della versione, scegliere una data per aprire una copia o ripristinare i contenuti e il design precedenti. La pagina rimane nella sua posizione attuale.

<a name="shortcuts"></a>

## Scorciatoie da tastiera

Azione | Tasti
--- | ---
Nuova pagina · Salva · Documenti | Ctrl+N · Ctrl+S · Ctrl+H
Cerca nelle note · Pagina iniziale | Ctrl+F · Ctrl+K
Documenti · Formato | Ctrl+L · Ctrl+R
Il prossimo · Precedente · Chiudi scheda | Ctrl+Tab · Ctrl+Shift+Tab · Ctrl+W
Pagina principale | Alt+↑
Inserisci | Ctrl+Space · `/`
Pagina iniziale · Pagina iniziale | `[[` · Ctrl+🖱
Grassetto · Corsivo · Sottolineo | Ctrl+B · Ctrl+I · Ctrl+U
Aumento dell'indentamento · Ridurre l'indentazione | Tab · Shift+Tab
Attività | Ctrl+Enter
Spostare il blocco · Spostare il blocco | Alt+Shift+↑ · Alt+Shift+↓
Annulla · Ripeti | Ctrl+Z · Ctrl+Y
Esportazione in PDF | Ctrl+P

<a name="dev"></a>

## Sviluppo

Eseguire i controlli di formattazione, i test e l'applicazione campione dalla radice del progetto.

```bash
cargo fmt --check
cargo test --locked
HELION_EJEMPLOS=1 cargo run --locked
```

Installare Node.js e npm solo se si desidera ricostruire i componenti web.

```bash
cd engines
npm ci
bash prepare.sh
```

[src/](src/) · [engines/](engines/) · [Manuale in spagnolo](LEEME.md) · [Licenze](engines/licenses/)

## Repository

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.it.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.it.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.it.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.it.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.it.md) · [Helion Core](vendor/helion-core/)

Come si comporta Helion con i tuoi file? Inizia dagli esempi. Se noti differenze, indica la versione, la distribuzione e i passaggi per riprodurle con dati fittizi.

[GitHub Issues](https://github.com/exo273/helion-notes/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-notes.svg) · [Sticker](helion-notes-sticker.svg)

## Verifica della firma

Scarica il pacchetto e il relativo file .sigstore.json nella stessa cartella. Prima di aprirlo, usa Cosign 3 con il nome esatto del pacchetto. Procedi solo se compare `Verified OK`.

```sh
file='Helion-Notes-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-notes/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licenza

Helion Suite è distribuita con licenza **AGPL-3.0** per restare libera anche nel cloud. Se distribuisci una versione modificata, mantieni la licenza e fornisci il codice sorgente corrispondente. Se la offri come servizio in rete, offri gratuitamente quel codice a chi interagisce con essa a distanza. I tuoi documenti (XLSX, DOCX, PDF, ecc.) restano tuoi e l’uso delle app non li assoggetta alla AGPL.

*I componenti di terze parti mantengono le licenze originali.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
