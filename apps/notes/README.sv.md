<div align="center">
  <img src="helion-notes.svg" width="80" alt="">
  <h1>Helion Notes</h1>
  <p><strong>Anteckningar · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Hämta · 1.0.0-rc.58](https://github.com/exo273/helion-notes/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Nyheter](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-notes/issues) · Markdown · PDF

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <strong>Svenska</strong> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

<p><a href="#install">Installation</a> · <a href="#language">Språk och stavning</a> · <a href="#start">Kom igång</a> · <a href="#study">Studier</a> · <a href="#sync">Nextcloud</a> · <a href="#chat">Chatt och agenter</a> · <a href="#shortcuts">Kortkommandon</a></p>

Skriv i block, länka ihop sidor och skapa övningskort av dina anteckningar. Biblioteket finns kvar på din dator.

Du kan skriva, söka, hantera uppgifter, repetera kort och exportera till PDF utan konto eller internetanslutning. Synkronisering och AI är valfria.

[Redigerbart exempel · MD](showcase/sv/notes.md) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.sv.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/sv/dark/notes.webp">
  <img src="showcase/sv/light/notes.webp" width="100%" alt="Anteckningsböcker med illustrerade covers">
</picture>

### AppImage · Flatpak

Förhandsversion. Arbeta med kopior av dina filer.

**AppImage** · Tillåt körning i filegenskaperna och dubbelklicka på filen.

**Flatpak** · Helion Notes · GNOME 51

```sh
flatpak install --user ./Helion-Notes-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 installeras separat vid behov. Sandlådan kan begränsa lokala agenter och delade mappar. Packa först upp TAR-arkivet om du fått ett sådant.

<a name="install"></a>

## Installation

Stäng ansökan och säkerhetskopiera ditt bibliotek innan du uppgraderar. Överskrid aldrig ett existerande bibliotek. Kontrollera dina anteckningar innan du återansluter till Nextcloud.

<a name="build"></a>

### Bygg från källkod

Installera en C-kompilator och följande utvecklingspaket. Graphviz är valfritt för enkla diagram.

Git · Rust 2024 + Cargo · `pkg-config` · GTK ≥ 4.12 · libadwaita ≥ 1.5 · GtkSourceView 5 · WebKitGTK 6 · Hunspell 1.7 · libsoup 3

På Arch Linux eller CachyOS, använd kommandot nedan. Hoppa över Rust-paketet om du redan använder rustup.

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

Öppna programmet från skrivbordsmenyn. Installationsprogrammet lägger till lanserings-, ikon- och redaktörsresurser till din användarprofil. Webbkomponenterna är redan byggda.

`~/.local/bin/helion-notes`

<a name="package"></a>

### Förkompilerat paket

Installera runtime bibliotek listade ovan. Extrahera arkivet och kör installationsprogrammet inuti applikationsmappen. Endast det färdigbyggda paketet innehåller det körbara.

CachyOS x86-64 · `cd HelionNotes` → `./instalar.sh`

För att uppgradera från källa, stänga ansökan, säkerhetskopiera dina data och köra följande kommandon.

```bash
git pull --ff-only
cargo build --release --locked
cp "${CARGO_TARGET_DIR:-target}/release/helion-notes" ./helion-notes
./instalar.sh
```

<a name="language"></a>

## Språk och stavning

Engelska är standardspråket. Använd knappen på den övre baren för att välja mellan de fjorton språk som anges ovan. Applicera ändringen och starta om programmet. Dina anteckningar förblir oförändrade.

**Inställningar → Allmänt** → Gränssnittsspråk → Tillämpa

**Inställningar → Allmänt** → Kontrollera stavning → Skrivspråk

Skrivspråket ändras omedelbart och är oberoende av gränssnittet. Högerklicka på ett understruket ord för att korrigera det, ignorera det tillfälligt eller lägga till det i din ordbok.

Offline stavning checker hoppar kod, länkar och e-postadresser. Den kontrollerar anteckningens kropp för stavning endast.

Installera ordböckerna du behöver. Du kan använda systemordböcker eller de som ingår i ONLYOFFICE. För ytterligare språk, lägg båda UTF-8 ordboksfiler i mappen nedan och starta om.

Hunspell 1.7 · Debian `libhunspell-dev` · `~/.local/share/helion-notes/dictionaries/` → `es_ES.aff` + `es_ES.dic`

<a name="start"></a>

## Kom igång

Kör detta kommando efter installationen för att utforska ett separat provbibliotek.

```bash
~/.local/bin/helion-ejemplos
```

Prova tabellen, galleriet och Kanban-vyn i det första exemplet. Redigera ett block i det andra exemplet för att se dess källa. Starta ansökan normalt för att återvända till dina egna anteckningar.

**Estudio de color** · **Taller de diagramas**

<a name="book"></a>

### Din första anteckningsbok

1. Välj ett utrymme eller skapa en för att separera arbete och studier.

2. Skapa en sida, ange en titel och tryck på Enter. I informationspanelen tilldelas ett anteckningsboksnamn. Sidor med samma anteckningsbok namn visas tillsammans.

3. Skriv en slash på en tom linje för att skapa en undersida eller ett kort med en förhandsvisning. Använd föräldrasidan genväg för att gå tillbaka.

4. Öppna stilpanelen och välj en illustration eller en lokal bild för anteckningsboken.

5. Återgå till biblioteket och öppna dina anteckningsböcker. Ansökan kommer ihåg ditt val av rutnät eller listvy.

**Ctrl+N** → Ny sida · `/` → Sidan eller kortet · **Alt+↑** → Föräldrasidan · **Ctrl+H** → Anteckningsböcker

**Redigera arbetsyta**

Sök ikon… · Kontor · Juridik · Våg · Medicin · Ingenjörsvetenskap · Konst och medier · [Lucide](icons/LICENSE-Lucide)

Klicka på pennan bredvid en arbetsyta för att ändra namn eller ikon. Innan en arbetsyta tas bort sparar Helion en lokal säkerhetskopia av biblioteket. Namnet på servern ändras inte.

`antes-eliminar-espacio-*.json`

![Din första anteckningsbok](docs/cuadernos.png)

<a name="write"></a>

## Skriva och organisera

Öppna sidor i flikar, markera favoriter och visa uppgifter för aktuellt utrymme. Sidofältet visar undersidor och rubriker. Snabbsökning täcker titlar, anteckningsböcker och sidinnehåll.

`[[` → **Enter** · **Ctrl+🖱** · **Ctrl+K**

Skriv två öppnings fyrkantiga fästen, välj en sida och tryck på Enter. Håll Ctrl och klicka på länken för att öppna den. Länkar överlever titelförändringar. Endast undersidor och kort hör till sidan hierarkin i PDF-filen.

Dra handtaget i marginalen för att flytta ett block. Klicka på den för att infoga, duplicera, ordna eller ta bort block. Avancerade formateringsalternativ låter dig förvandla ett stycke till en sida eller ett kort.

`-` · `1.` · `[]` · `#` · `##` · `###` · `>`

Skriv en lista markör följt av ett utrymme. Tryck på Enter för att fortsätta listan eller fliken för att ändra nivån. Använd en till tre hash-tecken för rubriker eller ett större än tecken för ett citat. Skriv in texten och tryck på Enter.

Välj text för att visa flytande verktygsfältet. Använd rätt panel för att justera inriktning, indragning, textfärg och markering. Punktdekorationer har sina egna färger.

Fokus · Block · Ram · Linje

Välj ett ljust eller mörkt gränssnitt eller följ systemtemat. Varje sida har sin egen typsnitt, avstånd och bakgrund. Välj mellan tolv teman eller spara din egen kombination av papper, gräns, text och bakgrundsfärger.

Dra omslaget för att justera grödan. Zoom varierar från 100% till 250%.

![Skriva och organisera](docs/decoraciones.png)

![Tabeller, samlingar och tekniskt innehåll](docs/kanban.png)

<a name="tools"></a>

### Tabeller, samlingar och tekniskt innehåll

- **Bord · TSV** — Redigera celler, sortera kolumner, flytta rader och klistra in tabelldata från Calc. Tabeller stöder upp till 200 rader och 24 kolumner av vanlig text utan kalkylbladsformler.

- **Samling · Kanban** — Byt mellan tabell, galleri och Kanban-vyer av samma poster. Dra kort mellan kolumner för att ändra deras status.

- **Kodkod · GtkSourceView** — Använd radnummer, automatisk indentation och syntax höjdpunkter.

- **Graphviz · Mermaid** — Skapa enkla diagram och exportera dem som SVG eller redigera sjöjungfrudiagram.

- **Matematik · TeX / MathJax** — Förhandsgranska matematiska uttryck. Full LaTeX-dokument stöds inte.

- **Ritbord · Excalidraw** — Håll den redigerbara ritningen tillsammans med sin förhandsgranskning.

- **Bilder och filer · PNG, JPEG, `.mmd`, `.mermaid`, `.tex`, `.excalidraw`** — Importera bilder eller redigerbara källfiler upp till 32 MiB.

Webbredaktörerna kör lokalt. Spara blocket för att uppdatera sin förhandsgranskning. Foton lagras som PNG-bilder med en maximal storlek på 1600 × 1200 pixlar. Håll originalen för full upplösning.

<a name="study"></a>

## Studier

<a name="cards"></a>

### Minneskort och intervallrepetition

Öppna en sida och skapa en fråga och svar. Du kan välja text först för att använda den som svaret. Kort är kopplade till deras källsida och grupperas efter utrymme. Du kan redigera eller ta bort dem senare.

Avslöja svaret och betygsätta hur svårt det var att komma ihåg. Den första översynen använder intervallen nedan. Senare intervall beror på din tidigare betyg. Framsteg sparas lokalt och granskar verk utan AI.

Igen | Svårt | Bra | Lätt
--- | --- | --- | ---
10 min | 24 h | 48 h | 96 h

<a name="ai"></a>

### Studie- och skrivassistent

1. Öppna assistenten från valverktygsfältet eller studiepanelen.

2. Välj ett urval, sida eller anteckningsbok. Begär en sammanfattning, skissera, frågor, flashcards, skriva hjälp eller en anpassad uppgift.

3. Granska källorna innan du skickar. Minska omfattningen om du överstiger 50 000 tecken.

4. Kontrollera svar och citat. Redigera resultatet innan du sparar det.

En ny anteckning länkar tillbaka till källorna. Byte av ett urval sparar en version först och infogar vanlig text. För att spara flashcards, ställa en fråga och svara på varje rad separerad av en vertikal bar.

> [!IMPORTANT]
> Skicka källor delar sin text med den valda leverantören även om utrymmet inte delas via MCP. Bilder och raderade sidor utesluts. Ändra uppgift, omfattning eller leverantör rensar utkastet.

<a name="export"></a>

## Export

- **PDF · Ctrl+P** — Exportera den aktuella sidan med dess synliga undersidor och kort i ordning. Dokumentet innehåller valfritt omslag, valbar text, dekorationer, bilder, tabeller och förhandsvisningar.

- **HTML** — Exportera bara den aktuella sidan med grundläggande formatering, tabeller, dekorationer och statiska förhandsvisningar. Omslaget och barnsidorna är uteslutna.

PDF-filer genereras lokalt på vita A4-sidor. Dokument med undersidor inkluderar ett klickbart index, nästlade bokmärken och länkar tillbaka till indexet eller föräldrasidan. Öppna en undersida först för att exportera just den grenen.

<a name="sync"></a>

## Nextcloud

1. **Inställningar → Allmänt** → **Nextcloud**

2. Välj en mapp som synkroniseras av skrivbordsklienten eller klistra in HTTPS-adressen för en befintlig WebDAV-mapp. GNOME hanterar autentisering genom GVfs. Håll referenser ur adressen.

3. Synkronisera nu. På den andra datorn, skapa ett tomt utrymme med samma namn, välj samma mapp och synkronisera igen.

4. Automatiska synkroniseringskontroller för ändringar i start, efter redigering och varje minut medan programmet är öppet. Återgå till biblioteket för att tillämpa nedladdningar.

`Helion-<espacio>.json`

Varje utrymme har en fil som innehåller sidor, skräp, inbäddade bilder och redigerbara block. Externa omslag, flashcards, lokal historia, stationära inställningar och MCP-behörigheter är uteslutna.

Konflikter pausa automatisk synkronisering för det utrymmet. Synkronisera manuellt för att jämföra sidor. Ladda ner en kopia eller välj vilken version av hela utrymmet för att behålla. Den andra versionen går in i ett separat lokalt utrymme. Samtidiga redigeringar är inte sammanslagna.

<a name="chat"></a>

## Chatt och agenter

Välj en leverantör att chatta, bifoga den aktuella sidan som text eller fråga ett delat utrymme. De sista 16 000 tecknen på konversation ger kontext även när du byter lägen. Rensa chatten att börja om.

- **Codex · `codex exec`** — Använder den lokala kommandoradssessionen i tillfälligt lättläst läge med skalåtkomst och webbsökning inaktiverad.

- **Kiro Crew · `kirocrew chat -m -`** — Använder sessionen, verktygen och behörigheterna för den installerade agenten.

- **Claude Desktop · Antigravity · Cursor** — Kopiera meddelandet och öppna klienten. Klistra och granska meddelandet innan du skickar det. Klistra tillbaka svaret till assistenten för att redigera det.

- **Hermes Agent · `http://127.0.0.1:8642/v1` · `hermes-agent`** — Starta API-servern och kontrollera standardadressen och modellen.

- **DeepSeek · `DEEPSEEK_API_KEY`** — Ange en API-nyckel eller använd miljövariabeln. Avgifter kan gälla.

- **Anpassad · Chat Completions** — Ange basadressen, modellen och valfri nyckel. Använd HTTPS för fjärranslutningar.

Nycklar som anges i fönstret kasseras när du stänger eller byter leverantörer. Endast adressen och modellen sparas. Servern måste stödja verktygssamtal eller ha en egen MCP-anslutning för att använda verktyg.

<a name="mcp"></a>

### MCP-server med endast läsbehörighet

De två verktygen använder standardinmatning och utgång. De utesluter raderade sidor och returnerar text utan bilddata.

`helion_search` · `helion_read` · **Inställningar → Chatt och agenter** → **Dela detta utrymme via MCP**

Granska manuset innan du kör det efter installationen. Den ändrar konfigurationen av upptäckta kunder. Starta om dessa kunder efteråt.

Python 3 · [`./conectar-agentes.py`](conectar-agentes.py) · Codex, Claude Desktop, Cursor, Antigravity, Kiro

För manuell konfiguration, ersätt exempletsvägen med din absolut körbara väg och anpassa inställningarna till din kund.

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
> Gör det möjligt att dela endast för utrymmen som du vill att agenter ska läsa. Externa klienter kan fråga alla aktiverade utrymmen. Att stänga av delning stoppar framtida förfrågningar. Tidigare delat innehåll kan finnas kvar i agentens historia. Dessa behörigheter gäller endast de verktyg som tillhandahålls av denna ansökan.

<a name="data"></a>

## Data och återställning

Alla utrymmen delar ett lokalt bibliotek. Stäng ansökan och kopiera hela datamappen till en annan enhet. Tillbaka upp externa bildskärmar separat eftersom de refereras på vägen. Ansökan krypterar inte dessa filer. Lagra dina säkerhetskopior på en privat plats.

`${XDG_DATA_HOME:-$HOME/.local/share}/helion-notes/`

- **`documentos.json`** — Arbetsytor, sidor, block, inbäddade bilder och förhandsvisningar.

- **`recuperacion.json`** — Lokal återställningskopia som erbjuds när huvudfilen saknas eller skadas.

- **`versiones/`** — Upp till 30 automatiska och manuella versioner per sida.

- **`fichas.json`** — Frågor, svar och granskningsdatum. Kort från raderade sidor kan förbli.

- **`antes-nextcloud-*`** — Lokala kopior gjorda innan du importerar från Nextcloud.

- **`words/`** — Personliga ordböcker för varje skrivspråk.

- **`~/.config/helion-notes/language.json`** — Gränssnittsspråk och stavningspreferenser.

Spara en version i informationspanelen. I versionshistoriken väljer du ett datum för att öppna en kopia eller återställa det tidigare innehållet och designen. Sidan stannar på sin nuvarande plats.

<a name="shortcuts"></a>

## Kortkommandon

Åtgärd | Tangenter
--- | ---
Ny sida · Spara · Dokument | Ctrl+N · Ctrl+S · Ctrl+H
Sök i anteckningar · Öppen sida | Ctrl+F · Ctrl+K
Dokument · Format | Ctrl+L · Ctrl+R
Nästa · Föregående · Stäng flik | Ctrl+Tab · Ctrl+Shift+Tab · Ctrl+W
Föräldrasidan | Alt+↑
Infoga | Ctrl+Space · `/`
Länk sida · Öppen sida | `[[` · Ctrl+🖱
Fetstil · Kursiv · Understruken | Ctrl+B · Ctrl+I · Ctrl+U
Öka indent · Minska indent | Tab · Shift+Tab
Uppgift | Ctrl+Enter
Flytta block upp · Flytta block ner | Alt+Shift+↑ · Alt+Shift+↓
Ångra · Gör om | Ctrl+Z · Ctrl+Y
Exportera till PDF | Ctrl+P

<a name="dev"></a>

## Utveckling

Kör formateringskontroller, tester och provprogram från projektröret.

```bash
cargo fmt --check
cargo test --locked
HELION_EJEMPLOS=1 cargo run --locked
```

Installera bara Node.js och npm om du vill bygga om webbkomponenterna.

```bash
cd engines
npm ci
bash prepare.sh
```

[src/](src/) · [engines/](engines/) · [Handbok på spanska](LEEME.md) · [Licenser](engines/licenses/)

## Kodförråd

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.sv.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.sv.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.sv.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.sv.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.sv.md) · [Helion Core](vendor/helion-core/)

Hur fungerar Helion med dina filer? Börja med exemplen. Ange version, distribution och stegen för att återskapa eventuella skillnader med påhittade data.

[GitHub Issues](https://github.com/exo273/helion-notes/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-notes.svg) · [Sticker](helion-notes-sticker.svg)

## Verifiera signaturen

Hämta paketet och dess .sigstore.json-fil till samma mapp. Kör Cosign 3 med paketets exakta namn innan du öppnar det. Fortsätt bara om du ser `Verified OK`.

```sh
file='Helion-Notes-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-notes/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licens

Helion Suite ges ut under **AGPL-3.0** för att förbli fri programvara även i molnet. Om du distribuerar en ändrad version ska du behålla licensen och tillhandahålla motsvarande källkod. Om du erbjuder den som nätverkstjänst ska du erbjuda koden kostnadsfritt till alla som använder den på distans. Dina dokument (XLSX, DOCX, PDF med mera) förblir dina och omfattas inte av AGPL genom att du använder apparna.

*Tredjepartskomponenter behåller sina ursprungliga licenser.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
