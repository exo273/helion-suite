<div align="center">
  <img src="helion-notes.svg" width="80" alt="">
  <h1>Helion Notes</h1>
  <p><strong>Notițe · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Descarcă · 1.0.0-rc.58](https://github.com/exo273/helion-notes/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Noutăți](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-notes/issues) · Markdown · PDF

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <strong>Română</strong> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

<p><a href="#install">Instalare</a> · <a href="#language">Limbă și ortografie</a> · <a href="#start">Primii pași</a> · <a href="#study">Studiu</a> · <a href="#sync">Nextcloud</a> · <a href="#chat">Chat și agenți</a> · <a href="#shortcuts">Comenzi rapide</a></p>

Scrie în blocuri, leagă paginile între ele și transformă notițele în fișe de studiu. Biblioteca rămâne pe computerul tău.

Poți scrie, căuta, gestiona sarcini, recapitula fișe și exporta în PDF fără cont sau conexiune la internet. Sincronizarea și funcțiile de inteligență artificială sunt opționale.

[Exemplu editabil · MD](showcase/ro/notes.md) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.ro.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/ro/dark/notes.webp">
  <img src="showcase/ro/light/notes.webp" width="100%" alt="Cărți de note cu coperți ilustrate">
</picture>

### AppImage · Flatpak

Versiune candidată. Lucrează pe copii ale fișierelor.

**AppImage** · Permite executarea din proprietățile fișierului și deschide-l cu dublu clic.

**Flatpak** · Helion Notes · GNOME 51

```sh
flatpak install --user ./Helion-Notes-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 se instalează separat dacă este necesar. Izolarea poate limita agenții locali și folderele partajate. Dacă ai primit o arhivă TAR, extrage mai întâi conținutul.

<a name="install"></a>

## Instalare

Închideţi aplicaţia şi susţineţi biblioteca înainte de modernizare. Niciodată să nu suprascrieţi o bibliotecă existentă. Verifică-ţi notiţele înainte să te reconectezi la Nextcloud.

<a name="build"></a>

### Compilare din codul sursă

Instalați un compilator C și următoarele pachete de dezvoltare. Grafviz este opţional pentru diagrame simple.

Git · Rust 2024 + Cargo · `pkg-config` · GTK ≥ 4.12 · libadwaita ≥ 1.5 · GtkSourceView 5 · WebKitGTK 6 · Hunspell 1.7 · libsoup 3

Pe Arch Linux sau CachyOS, folosiţi comanda de mai jos. Săriți pachetul Rust dacă utilizați deja Rustup.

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

Deschideți aplicația din meniul desktop. Instalatorul adaugă la profilul utilizatorului resursele lansatorului, pictogramei și editorului. Componentele web sunt deja construite.

`~/.local/bin/helion-notes`

<a name="package"></a>

### Pachet precompilat

Instalați bibliotecile runtime enumerate mai sus. Extrageți arhiva și executați instalatorul în interiorul dosarului aplicației. Numai pachetul prebuilt conţine executabilul.

CachyOS x86-64 · `cd HelionNotes` → `./instalar.sh`

Pentru a face upgrade din sursa, inchide aplicatia, back update-ul si executa urmatoarele comenzi.

```bash
git pull --ff-only
cargo build --release --locked
cp "${CARGO_TARGET_DIR:-target}/release/helion-notes" ./helion-notes
./instalar.sh
```

<a name="language"></a>

## Limbă și ortografie

Limba implicită este engleza. Utilizaţi butonul de pe bara de sus pentru a alege din cele paisprezece limbi enumerate mai sus. Aplicați modificarea și reporniți aplicația. Notele tale rămân neschimbate.

**Setări → General** → Limba interfeței → Aplică

**Setări → General** → Verifică ortografia → Limba de scriere

Limbajul scris se schimbă imediat și este independent de interfață. Faceți clic dreapta pe un cuvânt subliniat pentru a-l corecta, ignora temporar sau adăugați-l în dicționar.

Verificatorul de ortografie offline sare peste cod, link-uri și adrese de e-mail. Verifică doar corpul biletului pentru ortografie.

Instalează dicţionarele de care ai nevoie. Puteți utiliza dicționarele de sistem sau cele incluse cu DOAROFICE. Pentru limbi suplimentare, introduceţi ambele fişiere de dicţionar UTF-8 în dosarul de mai jos şi reporniţi.

Hunspell 1.7 · Debian `libhunspell-dev` · `~/.local/share/helion-notes/dictionaries/` → `es_ES.aff` + `es_ES.dic`

<a name="start"></a>

## Primii pași

Rulați această comandă după instalare pentru a explora o bibliotecă separată de eșantioane.

```bash
~/.local/bin/helion-ejemplos
```

Încercați tabelul, galeria și Kanban vederi în primul exemplu. Editați un bloc în al doilea exemplu pentru a vedea sursa sa. Lansați aplicația în mod normal pentru a reveni la propriile note.

**Estudio de color** · **Taller de diagramas**

<a name="book"></a>

### Primul tău caiet

1. Alegeţi un spaţiu sau creaţi unul pentru a separa munca şi studiul.

2. Creați o pagină, introduceți un titlu și apăsați Enter. În panoul de informații, atribuie un nume notebook. Paginile cu acelaşi nume apar împreună.

3. Tastați o tăietură pe o linie albă pentru a crea o subpagină sau o carte cu o previzualizare. Utilizați pagina scurtă pentru a merge înapoi.

4. Deschide panoul de stil și alege o ilustrație sau o imagine locală pentru coperta notebook.

5. Întoarceţi-vă la bibliotecă şi deschideţi caietele. Aplicația își amintește alegerea ta de grilă sau de vizualizare a listei.

**Ctrl+N** → Pagină nouă · `/` → Pagina sau cardul · **Alt+↑** → Pagina părintelui · **Ctrl+H** → Caiete

**Editează spațiul**

Caută o pictogramă… · Birou · Drept · Balanță · Medicină · Inginerie · Arte și media · [Lucide](icons/LICENSE-Lucide)

Apasă pe creionul de lângă un spațiu pentru a-i schimba numele sau pictograma. Înainte de a șterge un spațiu, Helion salvează o copie locală a bibliotecii. Numele de pe server nu se schimbă.

`antes-eliminar-espacio-*.json`

![Primul tău caiet](docs/cuadernos.png)

<a name="write"></a>

## Scriere și organizare

Deschideți pagini în file, marcați favorite și vizualizați sarcinile pentru spațiul curent. Bara laterală prezintă subpagini și rubrici. Căutare rapidă acoperă titluri, notebook-uri și conținutul paginii.

`[[` → **Enter** · **Ctrl+🖱** · **Ctrl+K**

Tip 2 de deschidere paranteze pătrate, alege o pagină și apăsați Enter. Țineți Ctrl și faceți clic pe link-ul pentru a-l deschide. Legăturile supravieţuiesc schimbărilor de titlu. Numai subpaginile și cărțile aparțin ierarhiei paginilor din PDF.

Trageți mânerul în marja pentru a muta un bloc. Faceți clic pe el pentru a introduce, duplicat, reordona sau șterge blocurile. Opțiunile avansate de formatare vă permit să transformați un paragraf într-o pagină sau o carte.

`-` · `1.` · `[]` · `#` · `##` · `###` · `>`

Tastaţi un marker de listă urmat de un spaţiu. Apăsați Enter pentru a continua lista sau fila pentru a modifica nivelul. Utilizați unul până la trei semne hash pentru rubrici sau un semn mai mare decât pentru un citat. Introduceți textul și apăsați Enter.

Alegeți textul pentru a afișa bara de unelte plutitoare. Utilizați panoul din dreapta pentru a ajusta alinierea, indentarea, culoarea textului și evidențierea. Decoraţiile de paragraf au propriile lor culori.

Accent · Bloc · Cadru · Linie

Alegeți o interfață luminoasă sau întunecată sau urmați tema sistemului. Fiecare pagină are propriul font, spațiere și fundal. Alegeţi din 12 teme sau salvaţi-vă propria combinaţie de hârtie, frontieră, text şi fundal culori.

Trageți capacul pentru a ajusta cultura. Zoom variază de la 100% la 250%.

![Scriere și organizare](docs/decoraciones.png)

![Tabele, colecții și conținut tehnic](docs/kanban.png)

<a name="tools"></a>

### Tabele, colecții și conținut tehnic

- **Tabel · TSV** — Editează celule, sortează coloane, mută rândurile și lipește date tabulare de la Calc. Tabelele suportă până la 200 de rânduri și 24 de coloane de text simplu fără formule de foaie de calcul.

- **Colecție · Kanban** — Schimbaţi între masă, galerie şi Kanban vizualizări ale aceloraşi înregistrări. Glisați cărți între coloane pentru a schimba statutul lor.

- **Cod · GtkSourceView** — Utilizați numerele de linie, indentare automată și evidențierea sintaxei.

- **Graphviz · Mermaid** — Creați diagrame simple și le exportați ca diagrame SVG sau editați Sirena.

- **Matematică · TeX / MathJax** — Previzualizează expresii matematice. Documentele complete LaTeX nu sunt acceptate.

- **Tablă · Excalidraw** — Păstrați desenul editabil alături de previzualizare.

- **Imagini și fișiere · PNG, JPEG, `.mmd`, `.mermaid`, `.tex`, `.excalidraw`** — Importă imagini sau fișiere sursă editabile până la 32 MiB.

Editorii de web rulează la nivel local. Salvează blocul pentru a-i reîmprospăta previzualizarea. Fotografiile sunt stocate ca imagini PNG cu o dimensiune maximă de 1600 × 1200 pixeli. Păstrează originalele pentru rezolvare completă.

<a name="study"></a>

## Studiu

<a name="cards"></a>

### Fișe și repetare la intervale

Deschide o pagină și creează o întrebare și răspunde. Puteți selecta textul mai întâi pentru a-l utiliza ca răspuns. Cardurile sunt legate de pagina lor sursă și grupate în funcție de spațiu. Le puteți edita sau șterge mai târziu.

Dezvăluie răspunsul şi arată cât de greu a fost să-ţi aminteşti. Prima revizuire utilizează intervalele de mai jos. Intervalele ulterioare depind de ratingul anterior. Progresul este salvat la nivel local și lucrări de revizuire fără AI.

Din nou | Greu | Bine | Ușor
--- | --- | --- | ---
10 min | 24 h | 48 h | 96 h

<a name="ai"></a>

### Asistent pentru studiu și scriere

1. Deschide asistentul din bara de instrumente de selecție sau panoul de studiu.

2. Alege o selecție, pagină sau notebook. Solicitați un rezumat, contur, întrebări, flashcard-uri, ajutor de scris sau o sarcină personalizată.

3. Revizuiți sursele înainte de a trimite. Reduceți domeniul de aplicare dacă depășiți 50.000 de caractere.

4. Verifică răspunsul şi citaţiile. Editează rezultatul înainte de a-l salva.

O nouă notă se leagă de surse. Înlocuirea unei selecţii salvează prima versiune şi introduce text simplu. Pentru a salva flashcard-uri, puneți o întrebare și răspundeți pe fiecare linie separată de o bară verticală.

> [!IMPORTANT]
> Trimiterea surselor îşi împărtăşeşte textul cu furnizorul ales chiar dacă spaţiul nu este împărţit prin intermediul MCP. Imaginile și paginile șterse sunt excluse. Schimbarea sarcinii, a domeniului de aplicare sau a furnizorului clarifică proiectul.

<a name="export"></a>

## Export

- **PDF · Ctrl+P** — Exportă pagina curentă cu subpagini vizibile și cărți în ordine. Documentul include coperta opţională, textul selectabil, decoraţiuni, imagini, tabele şi previzualizări.

- **HTML** — Export doar pagina curenta cu formatare de baza, tabele, decoratiuni si previzualitati statice. Coperta și paginile pentru copii sunt excluse.

Fişierele PDF sunt generate local pe pagini albe A4. Documentele cu subpagini includ un index clickable, semne de carte cuibărite și link-uri înapoi la index sau pagina părinte. Deschide o subpagină mai întâi pentru a exporta doar acea ramură.

<a name="sync"></a>

## Nextcloud

1. **Setări → General** → **Nextcloud**

2. Alegeți un dosar sincronizat de clientul desktop sau lipiți adresa HTTPS a unui dosar WebDAV existent. GNOME se ocupă de autentificare prin GVfs. Păstrați acreditările în afara adresei.

3. Sincronizare acum. Pe al doilea calculator, creați un spațiu gol cu același nume, alegeți același folder și sincronizați din nou.

4. Sincronizarea automată a controalelor pentru modificări la pornire, după editare și în fiecare minut în timp ce aplicația este deschisă. Întoarce-te la bibliotecă pentru a aplica descărcările.

`Helion-<espacio>.json`

Fiecare spațiu are un fișier care conține pagini, gunoi, imagini încorporate și blocuri editabile. Sunt excluse capacele externe, flashcardurile, istoricul local, setările desktop și permisiunile MCP.

Conflictele opresc sincronizarea automată pentru acel spaţiu. Sincronizează manual pentru a compara paginile. Descărcaţi o copie sau alegeţi care versiune a întregului spaţiu pentru a păstra. Cealaltă versiune intră într-un spaţiu local separat. Editări simultane nu sunt fuzionate.

<a name="chat"></a>

## Chat și agenți

Alegeți un furnizor de chat, atașați pagina curentă ca text sau interogați un spațiu comun. Ultimele 16.000 de caractere de conversație oferă context chiar și atunci când comuta modurile. Eliberează discuţia pentru a o lua de la capăt.

- **Codex · `codex exec`** — Folosește sesiunea locală a liniei de comandă în modul temporar de citire-doar cu acces shell și căutare web dezactivat.

- **Kiro Crew · `kirocrew chat -m -`** — Folosește sesiunea, instrumentele și permisiunile agentului instalat.

- **Claude Desktop · Antigravity · Cursor** — Copiaţi mesajul şi deschideţi clientul. Lipește și revizuiește mesajul înainte de a-l trimite. Lipește răspunsul înapoi în asistent pentru a-l edita.

- **Hermes Agent · `http://127.0.0.1:8642/v1` · `hermes-agent`** — Începeți serverul API și verificați adresa și modelul implicit.

- **DeepSeek · `DEEPSEEK_API_KEY`** — Introduceți o cheie API sau utilizați variabila de mediu. Se pot aplica taxe.

- **Personalizat · Chat Completions** — Introduceți adresa de bază, modelul și cheia opțională. Utilizați HTTPS pentru conexiuni la distanță.

Cheile introduse în fereastră sunt aruncate atunci când închideți sau modificați furnizorii. Doar adresa şi modelul sunt salvate. Serverul trebuie să suporte apelurile de instrumente sau să aibă propria conexiune MCP pentru a utiliza instrumente.

<a name="mcp"></a>

### Server MCP doar pentru citire

Cele două instrumente folosesc intrare standard și de ieșire. Ele exclud paginile șterse și returnează textul fără date de imagine.

`helion_search` · `helion_read` · **Setări → Chat și agenți** → **Împărtășiți acest spațiu prin intermediul MCP**

Revizuiți script-ul înainte de a-l rula după instalare. Modifica configuratia clientilor detectati. Reporneşte clienţii după aceea.

Python 3 · [`./conectar-agentes.py`](conectar-agentes.py) · Codex, Claude Desktop, Cursor, Antigravity, Kiro

Pentru configurarea manuală, înlocuiți calea de exemplu cu calea dumneavoastră executabilă absolută și adaptați setările la clientul dumneavoastră.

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
> Activează partajarea numai pentru spațiile pe care doriți ca agenții să le citească. Clienţii externi pot interoga toate spaţiile activate. Oprirea partajării se oprește cererile viitoare. În trecut, conținutul partajat poate rămâne în istoricul agentului. Aceste permisiuni se aplică numai instrumentelor furnizate de această aplicație.

<a name="data"></a>

## Date și recuperare

Toate spaţiile au o bibliotecă locală. Închideți aplicația și copiați întregul dosar de date pe un alt dispozitiv. Înapoi imagini de acoperire externă separat, deoarece acestea sunt menționate pe cale. Aplicația nu criptează aceste fișiere. Păstraţi-vă rezervările într-o locaţie privată.

`${XDG_DATA_HOME:-$HOME/.local/share}/helion-notes/`

- **`documentos.json`** — Spații, pagini, blocuri, imagini încorporate și previzualizări.

- **`recuperacion.json`** — Copie de recuperare locală oferită atunci când fișierul principal lipsește sau este deteriorat.

- **`versiones/`** — Până la 30 de versiuni automate și manuale pe pagină.

- **`fichas.json`** — Întrebări, răspunsuri și date de revizuire. Pot să rămână cărți din paginile șterse.

- **`antes-nextcloud-*`** — Copii locale făcute înainte de importul din Nextcloud.

- **`words/`** — Dictionare personale pentru fiecare limbă scrisă.

- **`~/.config/helion-notes/language.json`** — Interfață limbă și preferințe de ortografie.

Salvează o versiune în panoul de informații. În istoria versiunii, alegeți o dată pentru a deschide o copie sau pentru a restabili conținutul și designul anterior. Pagina rămâne în locația sa actuală.

<a name="shortcuts"></a>

## Comenzi rapide

Acțiune | Taste
--- | ---
Pagină nouă · Salvează · Documente | Ctrl+N · Ctrl+S · Ctrl+H
Caută în notițe · Deschide pagina | Ctrl+F · Ctrl+K
Documente · Format | Ctrl+L · Ctrl+R
Înainte · Precedent · Închide fila | Ctrl+Tab · Ctrl+Shift+Tab · Ctrl+W
Pagina părintelui | Alt+↑
Inserare | Ctrl+Space · `/`
Pagina de legătură · Deschide pagina | `[[` · Ctrl+🖱
Aldin · Cursiv · Subliniat | Ctrl+B · Ctrl+I · Ctrl+U
Creștere a liniuță · Scăderea liniuței | Tab · Shift+Tab
Sarcină | Ctrl+Enter
Mută blocul în sus · Mută blocul în jos | Alt+Shift+↑ · Alt+Shift+↓
Desfă · Refă | Ctrl+Z · Ctrl+Y
Exportă în PDF | Ctrl+P

<a name="dev"></a>

## Dezvoltare

Rulați verificările de formatare, testele și aplicația de eșantionare de la rădăcina proiectului.

```bash
cargo fmt --check
cargo test --locked
HELION_EJEMPLOS=1 cargo run --locked
```

Instalați Node.js și npm numai dacă doriți să reconstruiți componentele web.

```bash
cd engines
npm ci
bash prepare.sh
```

[src/](src/) · [engines/](engines/) · [Manual în spaniolă](LEEME.md) · [Licențe](engines/licenses/)

## Depozite de cod

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.ro.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.ro.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.ro.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.ro.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.ro.md) · [Helion Core](vendor/helion-core/)

Cum se descurcă Helion cu fișierele tale? Începe cu exemplele. Dacă observi diferențe, indică versiunea, distribuția și pașii de reproducere cu date fictive.

[GitHub Issues](https://github.com/exo273/helion-notes/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-notes.svg) · [Sticker](helion-notes-sticker.svg)

## Verificarea semnăturii

Descarcă pachetul și fișierul .sigstore.json aferent în același dosar. Înainte de deschidere, rulează Cosign 3 cu numele exact al pachetului. Continuă doar dacă apare `Verified OK`.

```sh
file='Helion-Notes-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-notes/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licență

Helion Suite este distribuită sub **AGPL-3.0** pentru a rămâne liberă inclusiv în cloud. Dacă distribui o versiune modificată, păstrează licența și furnizează codul sursă corespunzător. Dacă o oferi ca serviciu în rețea, oferă gratuit codul tuturor celor care interacționează cu ea de la distanță. Documentele tale (XLSX, DOCX, PDF etc.) rămân ale tale și utilizarea aplicațiilor nu le supune licenței AGPL.

*Componentele terțe își păstrează licențele originale.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
