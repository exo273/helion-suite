<div align="center">
  <img src="helion-notes.svg" width="80" alt="">
  <h1>Helion Notes</h1>
  <p><strong>Notities · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Downloaden · 1.0.0-rc.58](https://github.com/exo273/helion-notes/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Wat is er nieuw?](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-notes/issues) · Markdown · PDF

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <strong>Nederlands</strong> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

<p><a href="#install">Installatie</a> · <a href="#language">Taal en spelling</a> · <a href="#start">Aan de slag</a> · <a href="#study">Studeren</a> · <a href="#sync">Nextcloud</a> · <a href="#chat">Chat en agents</a> · <a href="#shortcuts">Sneltoetsen</a></p>

Schrijf in blokken, koppel pagina’s en maak leerkaarten van je notities. Je bibliotheek blijft op je computer.

Je kunt zonder account offline schrijven, zoeken, taken beheren, leerkaarten oefenen en naar PDF exporteren. Synchronisatie en AI zijn optioneel.

[Bewerkbaar voorbeeld · MD](showcase/nl/notes.md) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.nl.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/nl/dark/notes.webp">
  <img src="showcase/nl/light/notes.webp" width="100%" alt="Notitieboeken met geïllustreerde omslag">
</picture>

### AppImage · Flatpak

Testversie. Werk met kopieën van je bestanden.

**AppImage** · Sta uitvoering toe in de bestandseigenschappen en dubbelklik op het bestand.

**Flatpak** · Helion Notes · GNOME 51

```sh
flatpak install --user ./Helion-Notes-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 wordt zo nodig apart geïnstalleerd. De sandbox kan lokale agents en gedeelde mappen beperken. Pak een eventueel TAR-archief eerst uit.

<a name="install"></a>

## Installatie

Sluit de applicatie en reserveer uw bibliotheek voordat u upgrade. Overschrijf nooit een bestaande bibliotheek. Controleer uw notities voordat u opnieuw verbinding maakt met Nextcloud.

<a name="build"></a>

### Bouwen vanuit de broncode

Installeer een C compiler en de volgende ontwikkelingspakketten. Graphviz is optioneel voor eenvoudige diagrammen.

Git · Rust 2024 + Cargo · `pkg-config` · GTK ≥ 4.12 · libadwaita ≥ 1.5 · GtkSourceView 5 · WebKitGTK 6 · Hunspell 1.7 · libsoup 3

Gebruik het commando hieronder op Arch Linux of CachyOS. Sla het Rust-pakket over als u al roestup gebruikt.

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

Open de toepassing vanuit het bureaubladmenu. Het installatieprogramma voegt de launcher, pictogram en editor resources toe aan uw gebruikersprofiel. De webcomponenten zijn al gebouwd.

`~/.local/bin/helion-notes`

<a name="package"></a>

### Vooraf gecompileerd pakket

Installeer de hierboven vermelde runtime bibliotheken. Uitpakken van het archief en voer het installatieprogramma in de toepassingsmap. Alleen het voorgebouwde pakket bevat het uitvoerbare bestand.

CachyOS x86-64 · `cd HelionNotes` → `./instalar.sh`

Om te upgraden van de broncode, sluit de toepassing, reserveer uw gegevens en voer de volgende commando's uit.

```bash
git pull --ff-only
cargo build --release --locked
cp "${CARGO_TARGET_DIR:-target}/release/helion-notes" ./helion-notes
./instalar.sh
```

<a name="language"></a>

## Taal en spelling

Engels is de standaardtaal. Gebruik de knop op de bovenste balk om te kiezen uit de veertien bovenstaande talen. Pas de wijziging toe en herstart de toepassing. Uw notities blijven ongewijzigd.

**Instellingen → Algemeen** → Interfacetaal → Toepassen

**Instellingen → Algemeen** → Spelling controleren → Schrijftaal

De schrijftaal verandert onmiddellijk en is onafhankelijk van de interface. Klik met de rechtermuisknop op een onderstreept woord om het te corrigeren, tijdelijk te negeren of toe te voegen aan uw woordenboek.

De offline spellingcontrole slaat code, links en e-mailadressen over. Het controleert het lichaam van het briefje alleen op spelling.

Installeer de woordenboeken die je nodig hebt. U kunt gebruik maken van systeemwoordenboeken of die opgenomen zijn met ALLESOFFICE. Voor extra talen, zet beide UTF-8 woordenboekbestanden in de onderstaande map en herstart.

Hunspell 1.7 · Debian `libhunspell-dev` · `~/.local/share/helion-notes/dictionaries/` → `es_ES.aff` + `es_ES.dic`

<a name="start"></a>

## Aan de slag

Voer dit commando uit na de installatie om een aparte samplebibliotheek te verkennen.

```bash
~/.local/bin/helion-ejemplos
```

Probeer de tabel, galerij en Kanban weergaven in het eerste voorbeeld. Bewerk een blok in het tweede voorbeeld om de bron te zien. Start de toepassing normaal gesproken om terug te keren naar uw eigen notities.

**Estudio de color** · **Taller de diagramas**

<a name="book"></a>

### Je eerste notitieboek

1. Kies een ruimte of maak er een om werk en studie te scheiden.

2. Maak een pagina, voer een titel in en druk op Enter. Geef in het informatiepaneel een notebooknaam. Pagina's met dezelfde notebooknaam verschijnen samen.

3. Typ een slash op een lege regel om een subpagina of een kaart met een voorbeeld te maken. Gebruik de snelkoppeling van de ouderpagina om terug te gaan.

4. Open de stijl paneel en kies een illustratie of een lokale afbeelding voor de notebook cover.

5. Keer terug naar de bibliotheek en open je notitieboekjes. De toepassing onthoudt uw keuze van raster of lijstweergave.

**Ctrl+N** → Nieuwe pagina · `/` → Pagina of kaart · **Alt+↑** → Hoofdpagina · **Ctrl+H** → Notitieboeken

**Ruimte bewerken**

Pictogram zoeken… · Kantoor · Rechten · Weegschaal · Geneeskunde · Techniek · Kunst en media · [Lucide](icons/LICENSE-Lucide)

Klik op het potlood naast een ruimte om de naam of het pictogram te wijzigen. Voordat je een ruimte verwijdert, maakt Helion een lokale reservekopie van de bibliotheek. De naam op de server blijft gelijk.

`antes-eliminar-espacio-*.json`

![Je eerste notitieboek](docs/cuadernos.png)

<a name="write"></a>

## Schrijven en ordenen

Pagina's openen in tabbladen, favorieten markeren en taken bekijken voor de huidige ruimte. De zijbalk toont subpagina's en rubrieken. Snel zoeken heeft betrekking op titels, notebooks en pagina-inhoud.

`[[` → **Enter** · **Ctrl+🖱** · **Ctrl+K**

Type twee openingshaakjes, kies een pagina en druk op Enter. Houd Ctrl ingedrukt en klik op de link om het te openen. Links overleven veranderingen in de titel. Alleen subpagina's en kaarten behoren tot de paginahiërarchie in de PDF.

Sleep het handvat in de marge om een blok te verplaatsen. Klik erop om blokken in te voegen, te dupliceren, te herschikken of te verwijderen. Geavanceerde formattering opties kunt u een paragraaf in een pagina of kaart.

`-` · `1.` · `[]` · `#` · `##` · `###` · `>`

Typ een lijstmarkering gevolgd door een spatie. Druk op Enter om de lijst of tab verder te zetten om het niveau te wijzigen. Gebruik een tot drie hash tekens voor rubrieken of een groter-dan teken voor een offerte. Voer de tekst in en druk op Enter.

Selecteer tekst om de drijvende werkbalk weer te geven. Gebruik het juiste paneel om uitlijning, inspringen, tekstkleur en accentuering aan te passen. Paragraafversieringen hebben hun eigen kleuren.

Focus · Blok · Kader · Lijn

Kies een lichte of donkere interface of volg het systeemthema. Elke pagina heeft zijn eigen lettertype, afstand en achtergrond. Kies uit twaalf thema's of sla uw eigen combinatie van papier, rand, tekst en achtergrondkleuren op.

Sleep de deksel om het gewas aan te passen. Zoom varieert van 100% tot 250%.

![Schrijven en ordenen](docs/decoraciones.png)

![Tabellen, verzamelingen en technische inhoud](docs/kanban.png)

<a name="tools"></a>

### Tabellen, verzamelingen en technische inhoud

- **Tabel · TSV** — Bewerk cellen, sorteer kolommen, verplaats rijen en plak tabelgegevens van Calc. Tabellen ondersteunen tot 200 rijen en 24 kolommen van platte tekst zonder spreadsheet formules.

- **Verzameling · Kanban** — Wisselen tussen tafel, galerie en Kanban weergaven van dezelfde records. Sleep kaarten tussen kolommen om hun status te wijzigen.

- **Rubriek · GtkSourceView** — Gebruik regelnummers, automatische inspringen en syntaxismarkering.

- **Graphviz · Mermaid** — Maak eenvoudige diagrammen en exporteer ze als SVG of bewerk Zeemeermin-diagrammen.

- **Wiskunde · TeX / MathJax** — Voorbeeld wiskundige expressies. Volledige LaTeX-documenten worden niet ondersteund.

- **Whiteboard · Excalidraw** — Houd de bewerkbare tekening naast de voorvertoning.

- **Afbeeldingen en bestanden · PNG, JPEG, `.mmd`, `.mermaid`, `.tex`, `.excalidraw`** — Importeer afbeeldingen of bewerkbare bronbestanden tot 32 MiB.

De web editors draaien lokaal. Sla het blok op om de voorvertoning te vernieuwen. Foto's worden opgeslagen als PNG-afbeeldingen met een maximale grootte van 1600 × 1200 pixels. Hou de originelen voor volledige resolutie.

<a name="study"></a>

## Studeren

<a name="cards"></a>

### Flitskaarten en gespreide herhaling

Open een pagina en maak een vraag en antwoord. U kunt eerst tekst selecteren om deze als antwoord te gebruiken. Kaarten zijn gekoppeld aan hun bronpagina en gegroepeerd door de ruimte. U kunt ze later bewerken of verwijderen.

Onthul het antwoord en beoordeel hoe moeilijk het was om het te onthouden. In het eerste overzicht wordt gebruik gemaakt van onderstaande intervallen. Latere intervallen zijn afhankelijk van uw vorige beoordeling. Vooruitgang wordt lokaal opgeslagen en review werkt zonder AI.

Opnieuw | Moeilijk | Goed | Makkelijk
--- | --- | --- | ---
10 min | 24 h | 48 h | 96 h

<a name="ai"></a>

### Studie- en schrijfassistent

1. Open de assistent van de selectiewerkbalk of het studiepaneel.

2. Kies een selectie, pagina of notebook. Vraag een samenvatting, overzicht, vragen, flashcards, het schrijven van hulp of een aangepaste taak.

3. Bekijk de bronnen voordat ze verzonden worden. Verminder de scope als je meer dan 50.000 tekens.

4. Controleer de reactie en citaten. Bewerk het resultaat voordat u het opslaat.

Een nieuwe noot verwijst terug naar de bronnen. Een selectie vervangen slaat eerst een versie op en voegt platte tekst toe. Om flashcards op te slaan, stel een vraag en antwoord op elke lijn gescheiden door een verticale balk.

> [!IMPORTANT]
> Het versturen van bronnen deelt hun tekst met de gekozen provider, ook al wordt de ruimte niet gedeeld via MCP. Afbeeldingen en verwijderde pagina's zijn uitgesloten. Het wijzigen van de taak, het toepassingsgebied of de provider keurt het ontwerp goed.

<a name="export"></a>

## Exporteren

- **PDF · Ctrl+P** — Exporteer de huidige pagina met zijn zichtbare subpagina's en kaarten in volgorde. Het document bevat de optionele hoes, selecteerbare tekst, decoraties, afbeeldingen, tabellen en previews.

- **HTML** — Exporteer alleen de huidige pagina met basisopmaak, tabellen, decoraties en statische previews. De omslag en kinderpagina's zijn uitgesloten.

PDF-bestanden worden lokaal gegenereerd op witte A4 pagina's. Documenten met subpagina's bevatten een klikbare index, geneste bladwijzers en links terug naar de index of ouder pagina. Open eerst een subpagina om alleen die tak te exporteren.

<a name="sync"></a>

## Nextcloud

1. **Instellingen → Algemeen** → **Nextcloud**

2. Kies een map gesynchroniseerd door de desktopclient of plak het HTTPS-adres van een bestaande WebDAV-map. GNOME behandelt authenticatie via GVfs. Hou referenties buiten het adres.

3. Synchroniseren nu. Op de tweede computer, maak een lege ruimte met dezelfde naam, kies dezelfde map en opnieuw synchroniseren.

4. Automatisch synchroniseren voor wijzigingen bij het opstarten, na bewerkingen en elke minuut terwijl de toepassing geopend is. Terug naar de bibliotheek om downloads toe te passen.

`Helion-<espacio>.json`

Elke ruimte heeft één bestand met pagina's, prullenbak, ingebedde afbeeldingen en bewerkbare blokken. Externe covers, flashcards, lokale geschiedenis, desktopinstellingen en MCP-rechten zijn uitgesloten.

Conflicten pauzeren automatische synchronisatie voor die ruimte. Handmatig synchroniseren om pagina's te vergelijken. Download een kopie of kies welke versie van de gehele ruimte moet worden bewaard. De andere versie gaat in een aparte lokale ruimte. Gelijktijdige bewerkingen worden niet samengevoegd.

<a name="chat"></a>

## Chat en agents

Kies een provider om te chatten, voeg de huidige pagina als tekst toe of vraag een gedeelde ruimte aan. De laatste 16.000 karakters van conversatie bieden context, zelfs als je van modi wisselt. Ontruim het gesprek om opnieuw te beginnen.

- **Codex · `codex exec`** — Gebruikt de lokale commandoregelsessie in tijdelijke alleen-lezen modus met shell toegang en webzoekopdracht uitgeschakeld.

- **Kiro Crew · `kirocrew chat -m -`** — Gebruikt de sessie, gereedschappen en machtigingen van de geïnstalleerde agent.

- **Claude Desktop · Antigravity · Cursor** — Kopieer het bericht en open de client. Plakken en bekijken van het bericht voordat het wordt verzonden. Plak het antwoord terug in de assistent om het te bewerken.

- **Hermes Agent · `http://127.0.0.1:8642/v1` · `hermes-agent`** — Start de API-server en controleer het standaard adres en model.

- **DeepSeek · `DEEPSEEK_API_KEY`** — Voer een API-sleutel in of gebruik de omgevingsvariabele. Er kunnen kosten van toepassing zijn.

- **Aangepast · Chat Completions** — Voer het basisadres, model en de optionele sleutel in. Gebruik HTTPS voor externe verbindingen.

Sleutels die in het venster zijn ingevoerd, worden weggegooid wanneer u deze sluit of van provider verandert. Alleen het adres en model worden opgeslagen. De server moet tool calls ondersteunen of een eigen MCP-verbinding hebben om tools te kunnen gebruiken.

<a name="mcp"></a>

### MCP-server met alleen leestoegang

De twee tools maken gebruik van standaard input en output. Ze sluiten verwijderde pagina's uit en retourneren tekst zonder beeldgegevens.

`helion_search` · `helion_read` · **Instellingen → Chat en agenten** → **Deel deze ruimte via MCP**

Bekijk het script voordat het wordt uitgevoerd na de installatie. Het wijzigt de configuratie van gedetecteerde klanten. Start die klanten daarna opnieuw op.

Python 3 · [`./conectar-agentes.py`](conectar-agentes.py) · Codex, Claude Desktop, Cursor, Antigravity, Kiro

Voor handmatige configuratie, vervang het voorbeeldpad door uw absolute uitvoerbare pad en pas de instellingen aan uw client.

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
> Schakel delen alleen in voor spaties die u wilt dat agenten lezen. Externe clients kunnen alle ingeschakelde spaties opvragen. Het uitschakelen van delen stopt toekomstige verzoeken. Eerder gedeelde inhoud kan in de agentgeschiedenis blijven. Deze machtigingen zijn alleen van toepassing op de hulpmiddelen die door deze toepassing worden verstrekt.

<a name="data"></a>

## Gegevens en herstel

Alle ruimtes delen één lokale bibliotheek. Sluit de toepassing en kopieer de volledige gegevensmap naar een ander apparaat. Een back-up van externe cover afbeeldingen afzonderlijk omdat ze worden verwezen door pad. De toepassing versleutelt deze bestanden niet. Bewaar uw back-ups op een privé locatie.

`${XDG_DATA_HOME:-$HOME/.local/share}/helion-notes/`

- **`documentos.json`** — Spaties, pagina's, blokken, ingebedde afbeeldingen en previews.

- **`recuperacion.json`** — Lokale herstelkopie aangeboden wanneer het hoofdbestand ontbreekt of beschadigd.

- **`versiones/`** — Tot 30 automatische en handmatige versies per pagina.

- **`fichas.json`** — Vragen, antwoorden en herzieningsdata. Kaarten van verwijderde pagina's mogen blijven.

- **`antes-nextcloud-*`** — Lokale kopieën gemaakt voor het importeren van Nextcloud.

- **`words/`** — Persoonlijke woordenboeken voor elke schrijftaal.

- **`~/.config/helion-notes/language.json`** — Interface taal en spelling voorkeuren.

Sla een versie op in het informatiepaneel. Kies in de versiegeschiedenis een datum om een kopie te openen of de vorige inhoud en ontwerp te herstellen. De pagina blijft op de huidige locatie.

<a name="shortcuts"></a>

## Sneltoetsen

Actie | Toetsen
--- | ---
Nieuwe pagina · Opslaan · Documenten | Ctrl+N · Ctrl+S · Ctrl+H
Zoek je notities · Pagina openen | Ctrl+F · Ctrl+K
Documenten · Opmaak | Ctrl+L · Ctrl+R
Volgende · Vorige · Tabblad sluiten | Ctrl+Tab · Ctrl+Shift+Tab · Ctrl+W
Hoofdpagina | Alt+↑
Invoegen | Ctrl+Space · `/`
Link pagina · Pagina openen | `[[` · Ctrl+🖱
Vet · Cursief · Onderstrepen | Ctrl+B · Ctrl+I · Ctrl+U
Inspringen vergroten · Inspringen verkleinen | Tab · Shift+Tab
Taak | Ctrl+Enter
Blok omhoog verplaatsen · Blok naar beneden verplaatsen | Alt+Shift+↑ · Alt+Shift+↓
Ongedaan maken · Opnieuw | Ctrl+Z · Ctrl+Y
Exporteren naar PDF | Ctrl+P

<a name="dev"></a>

## Ontwikkeling

Voer de opmaak controles, tests en steekproeftoepassing van de project root.

```bash
cargo fmt --check
cargo test --locked
HELION_EJEMPLOS=1 cargo run --locked
```

Installeer Node.js en npm alleen als u de webcomponenten wilt herbouwen.

```bash
cd engines
npm ci
bash prepare.sh
```

[src/](src/) · [engines/](engines/) · [Spaanse handleiding](LEEME.md) · [Licenties](engines/licenses/)

## Repositories

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.nl.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.nl.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.nl.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.nl.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.nl.md) · [Helion Core](vendor/helion-core/)

Hoe gaat Helion met je bestanden om? Probeer eerst de voorbeelden. Vermeld bij verschillen de versie, je distributie en de stappen om het probleem met fictieve gegevens te reproduceren.

[GitHub Issues](https://github.com/exo273/helion-notes/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-notes.svg) · [Sticker](helion-notes-sticker.svg)

## Handtekening controleren

Download het pakket en het bijbehorende .sigstore.json-bestand naar dezelfde map. Gebruik vóór het openen Cosign 3 met de exacte pakketnaam. Ga alleen verder bij de melding `Verified OK`.

```sh
file='Helion-Notes-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-notes/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licentie

Helion Suite valt onder de **AGPL-3.0** om ook in de cloud vrije software te blijven. Verspreid je een gewijzigde versie, behoud dan de licentie en lever de bijbehorende broncode. Bied je die versie als netwerkdienst aan, bied dan iedereen die er op afstand mee werkt gratis de broncode aan. Je documenten (XLSX, DOCX, PDF enz.) blijven van jou en vallen door het gebruik van de apps niet onder de AGPL.

*Onderdelen van derden behouden hun oorspronkelijke licenties.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
