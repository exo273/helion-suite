<div align="center">
  <img src="helion-notes.svg" width="80" alt="">
  <h1>Helion Notes</h1>
  <p><strong>Poznámky · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Stáhnout · 1.0.0-rc.58](https://github.com/exo273/helion-notes/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Novinky](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-notes/issues) · Markdown · PDF

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <strong>Čeština</strong> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

<p><a href="#install">Instalace</a> · <a href="#language">Jazyk a pravopis</a> · <a href="#start">Začínáme</a> · <a href="#study">Studium</a> · <a href="#sync">Nextcloud</a> · <a href="#chat">Chat a agenti</a> · <a href="#shortcuts">Klávesové zkratky</a></p>

Pište v blocích, propojujte stránky a vytvářejte z poznámek studijní kartičky. Knihovna zůstává ve vašem počítači.

I bez účtu a připojení k internetu můžete psát, vyhledávat, spravovat úkoly, procvičovat kartičky a exportovat do PDF. Synchronizace i umělá inteligence jsou volitelné.

[Upravitelný příklad · MD](showcase/cs/notes.md) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.cs.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/cs/dark/notes.webp">
  <img src="showcase/cs/light/notes.webp" width="100%" alt="Zápisníky s ilustrovanými kryty">
</picture>

### AppImage · Flatpak

Kandidát na vydání. Pracujte s kopiemi souborů.

**AppImage** · Ve vlastnostech souboru povolte spuštění a otevřete jej dvojitým kliknutím.

**Flatpak** · Helion Notes · GNOME 51

```sh
flatpak install --user ./Helion-Notes-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 se v případě potřeby nainstaluje samostatně. Izolace může omezit místní agenty a sdílené složky. Pokud máte archiv TAR, nejprve jej rozbalte.

<a name="install"></a>

## Instalace

Uzavřete aplikaci a zálohujte knihovnu před upgradem. Nikdy nepřepisuj existující knihovnu. Zkontrolujte si poznámky, než se znovu připojíte k Nextcloudu.

<a name="build"></a>

### Sestavení ze zdrojového kódu

Nainstalujte C kompilátor a následující vývojové balíčky. Graphviz je volitelný pro jednoduché diagramy.

Git · Rust 2024 + Cargo · `pkg-config` · GTK ≥ 4.12 · libadwaita ≥ 1.5 · GtkSourceView 5 · WebKitGTK 6 · Hunspell 1.7 · libsoup 3

Na Arch Linux nebo CachyOS použijte níže uvedený příkaz. Přeskočte Rust balíček, pokud již použít rustup.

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

Otevřete aplikaci z nabídky na plochu. Instalátor přidá do Vašeho uživatelského profilu spouštěč, ikonu a editor. Webové komponenty jsou již postaveny.

`~/.local/bin/helion-notes`

<a name="package"></a>

### Předkompilovaný balíček

Nainstalujte knihovny runtime uvedené výše. Extrahovat archiv a spustit instalátor uvnitř složky aplikace. Pouze předkonstruovaný balíček obsahuje spustitelný.

CachyOS x86-64 · `cd HelionNotes` → `./instalar.sh`

Chcete @-@ li upgradovat ze zdroje, zavřete aplikaci, zálohujte svá data a spusťte následující příkazy.

```bash
git pull --ff-only
cargo build --release --locked
cp "${CARGO_TARGET_DIR:-target}/release/helion-notes" ./helion-notes
./instalar.sh
```

<a name="language"></a>

## Jazyk a pravopis

Výchozím jazykem je angličtina. Pomocí tlačítka na horním panelu si můžete vybrat ze čtrnácti jazyků uvedených výše. Aplikujte změnu a restartujte aplikaci. Vaše poznámky zůstávají nezměněny.

**Nastavení → Obecné** → Jazyk rozhraní → Použít

**Nastavení → Obecné** → Kontrola pravopisu → Jazyk psaní

Jazyk psaní se okamžitě mění a je nezávislý na rozhraní. Pravým tlačítkem myši na podtržené slovo opravit, ignorovat dočasně nebo přidat do slovníku.

Offline kontrola pravopisu přeskočí kód, odkazy a e @-@ mailové adresy. Kontroluje to tělo poznámky pouze pro pravopis.

Nainstalujte slovníky, které potřebujete. Můžete použít systémové slovníky nebo ty, které jsou součástí ONLYOFFICE. Pro další jazyky zadejte oba soubory ve slovníku UTF-8 do níže uvedené složky a restartujte.

Hunspell 1.7 · Debian `libhunspell-dev` · `~/.local/share/helion-notes/dictionaries/` → `es_ES.aff` + `es_ES.dic`

<a name="start"></a>

## Začínáme

Spusťte tento příkaz po instalaci a prozkoumejte oddělenou knihovnu vzorků.

```bash
~/.local/bin/helion-ejemplos
```

Zkuste stůl, galerii a Kanban názory v prvním příkladu. Upravit blok ve druhém příkladu vidět jeho zdroj. Spusťte aplikaci normálně vrátit do svých vlastních poznámek.

**Estudio de color** · **Taller de diagramas**

<a name="book"></a>

### První poznámkový blok

1. Vyberte si místo nebo vytvořte místo pro oddělení práce a studia.

2. Vytvořte stránku, zadejte název a stiskněte Enter. V informačním panelu přiřaďte název notebooku. Stránky se stejným názvem zápisníku se objevují společně.

3. Napište lomítko na prázdný řádek pro vytvoření podstránky nebo karty s náhledem. Pomocí zkratky rodičovské stránky se vrátit.

4. Otevřete panel stylu a vyberte obrázek nebo místní obrázek pro notebook kryt.

5. Vraťte se do knihovny a otevřete si zápisníky. Aplikace si pamatuje váš výběr mřížky nebo seznamu.

**Ctrl+N** → Nová stránka · `/` → Strana nebo karta · **Alt+↑** → Strana rodičovství · **Ctrl+H** → Zápisníky

**Upravit prostor**

Hledat ikonu… · Kancelář · Právo · Váhy · Medicína · Inženýrství · Umění a média · [Lucide](icons/LICENSE-Lucide)

Kliknutím na tužku vedle prostoru změníte jeho název nebo ikonu. Před odstraněním prostoru vytvoří Helion místní zálohu knihovny. Název na serveru se nezmění.

`antes-eliminar-espacio-*.json`

![První poznámkový blok](docs/cuadernos.png)

<a name="write"></a>

## Psaní a organizace

Otevřené stránky v záložkách, označte oblíbené a zobrazit úkoly pro aktuální prostor. Na postranním panelu jsou titulky a titulky. Rychlé vyhledávání zahrnuje tituly, zápisníky a obsah stránky.

`[[` → **Enter** · **Ctrl+🖱** · **Ctrl+K**

Typ dvě otevírací hranaté závorky, vyberte stránku a stiskněte Enter. Držet Ctrl a klepněte na odkaz otevřít. Odkazy přežijí změny názvu. Pouze podstránky a karty patří do hierarchie stránek ve formátu PDF.

Přetáhněte rukojeť v okraji přesunout blok. Klikněte na něj pro vložení, duplikát, přeobjednat nebo smazat bloky. Pokročilé možnosti formátování vám umožní změnit odstavec na stránku nebo kartu.

`-` · `1.` · `[]` · `#` · `##` · `###` · `>`

Napište značku seznamu následovanou prostorem. Stiskněte Enter pro pokračování seznamu nebo Tab pro změnu úrovně. Použijte jeden až tři značky hash pro položky nebo greater- než znamení pro citaci. Zadejte text a stiskněte Enter.

Zvolte text pro zobrazení pohyblivé nástrojové lišty. Použijte správný panel pro nastavení zarovnání, odsazení, barvy textu a zvýraznění. Dekorace odstavce mají své vlastní barvy.

Zvýraznění · Blok · Rámeček · Čára

Vyberte si lehké nebo tmavé rozhraní nebo postupujte podle tématu systému. Každá stránka má své vlastní písmo, rozteč a pozadí. Vyberte si z dvanácti témat nebo uložit vlastní kombinaci papíru, hranice, textu a barvy pozadí.

Přetáhněte kryt pro úpravu úrody. Zvětšení se pohybuje od 100% do 250%.

![Psaní a organizace](docs/decoraciones.png)

![Tabulky, kolekce a technický obsah](docs/kanban.png)

<a name="tools"></a>

### Tabulky, kolekce a technický obsah

- **Tabulka · TSV** — Upravit buňky, třídit sloupce, přesunout řádky a vložit tabulky data z Calc. Tabulky podporují až 200 řádků a 24 sloupců prostého textu bez tabulkových vzorců.

- **Kolekce · Kanban** — Přepnout mezi tabulky, galerie a Kanban zobrazení stejných záznamů. Přetáhněte karty mezi sloupy pro změnu jejich stavu.

- **Kód · GtkSourceView** — Používejte čísla řádků, automatické odsazení a zvýraznění syntaxe.

- **Graphviz · Mermaid** — Vytvořte jednoduché diagramy a exportujte je jako SVG nebo editujte diagramy mořské panny.

- **Matematika · TeX / MathJax** — Náhled na matematické výrazy. Úplné dokumenty LaTeX nejsou podporovány.

- **Tabule · Excalidraw** — Uchovejte upravený nákres vedle náhledu.

- **Obrázky a soubory · PNG, JPEG, `.mmd`, `.mermaid`, `.tex`, `.excalidraw`** — Importovat obrázky nebo editovatelné zdrojové soubory až do 32 MiB.

Webové editory běží lokálně. Uložit blok pro obnovení jeho náhled. Fotografie jsou uloženy jako PNG obrázky s maximální velikostí 1600 × 1200 pixelů. Nechte si originály pro úplné rozlišení.

<a name="study"></a>

## Studium

<a name="cards"></a>

### Kartičky a intervalové opakování

Otevřete stránku a vytvořte otázku a odpověď. Nejprve si můžete vybrat text, který ji použijete jako odpověď. Karty jsou propojeny se svou zdrojovou stránkou a seskupeny podle místa. Můžete je upravit nebo smazat později.

Odhalte odpověď a ohodnoťte, jak těžké bylo si ji zapamatovat. První přezkum používá níže uvedené intervaly. Pozdní intervaly závisí na Vašem předchozím hodnocení. Pokrok je uložen lokálně a přezkum funguje bez AI.

Znovu | Těžké | Dobré | Snadné
--- | --- | --- | ---
10 min | 24 h | 48 h | 96 h

<a name="ai"></a>

### Asistent pro studium a psaní

1. Otevřete asistenta z výběrového panelu nástrojů nebo studijního panelu.

2. Vyberte si výběr, stránku nebo notebook. Vyžádat si shrnutí, obrys, otázky, kartičky, psaní pomoc nebo vlastní úkol.

3. Před odesláním zkontrolujte zdroje. Snižte rozsah, pokud překročíte 50 000 znaků.

4. Zkontrolujte odpověď a citace. Upravit výsledek před uložením.

Nová poznámka odkazuje zpět na zdroje. Nahrazení výběru nejprve uloží verzi a vloží prostý text. Chcete @-@ li uložit kartičky, dejte jednu otázku a odpověď na každé řádek oddělené svislým pruhem.

> [!IMPORTANT]
> Odesílání zdrojů sdílí svůj text s vybraným poskytovatelem, i když prostor není sdílen prostřednictvím MCP. Obrázky a vymazány stránky jsou vyloučeny. Změna úkolu, rozsahu nebo poskytovatele návrh vymaže.

<a name="export"></a>

## Export

- **PDF · Ctrl+P** — Exportovat aktuální stránku s viditelnými podstránkami a kartami v pořadí. Dokument obsahuje volitelný obal, volitelný text, dekorace, obrázky, tabulky a náhledy.

- **HTML** — Exportovat jen aktuální stránku se základním formátováním, tabulkami, dekoracemi a statickými náhledy. Obálky a dětské stránky jsou vyloučeny.

Soubory PDF jsou generovány lokálně na bílých stránkách A4. Dokumenty s podstránkami zahrnují klikatelný index, vnořené záložky a odkazy zpět na index nebo rodičovskou stránku. Nejprve otevřete podstránku pro export této větve.

<a name="sync"></a>

## Nextcloud

1. **Nastavení → Obecné** → **Nextcloud**

2. Zvolte složku synchronizovanou se stolním klientem nebo vložte adresu HTTPS existující složky WebDAV. GNOME zpracovává autentizaci přes GVfs. Udržet doklady mimo adresu.

3. Synchronizujte teď. Na druhém počítači vytvořte prázdný prostor se stejným názvem, zvolte stejnou složku a synchronizujte znovu.

4. Automatické kontroly synchronizace pro změny při spuštění, po úpravách a každou minutu při otevření aplikace. Vraťte se do knihovny a aplikujte stahování.

`Helion-<espacio>.json`

Každý prostor má jeden soubor obsahující stránky, odpadky, vložené obrázky a upravitelné bloky. Externí kryty, paměťové karty, místní historie, nastavení plochy a MCP oprávnění jsou vyloučeny.

Konflikty přeruší automatickou synchronizaci tohoto prostoru. Synchronizovat ručně pro porovnání stránek. Stáhněte si kopii nebo vyberte, kterou verzi celého prostoru si udržíte. Druhá verze jde do samostatného místního prostoru. Současné úpravy se neslučují.

<a name="chat"></a>

## Chat a agenti

Vyberte poskytovatele chatovat, připojit aktuální stránku jako text nebo dotaz sdílený prostor. Posledních 16 000 znaků konverzace poskytuje kontext i při přepínání režimů. Vyčistěte chat a začněte znovu.

- **Codex · `codex exec`** — Používá lokální relaci příkazové řádky v režimu dočasné read- only s přístupem shell a webovým vyhledáváním zakázán.

- **Kiro Crew · `kirocrew chat -m -`** — Používá relaci, nástroje a oprávnění nainstalovaného agenta.

- **Claude Desktop · Antigravity · Cursor** — Zkopírujte zprávu a otevřete klienta. Vložit a zkontrolovat zprávu před odesláním. Vložte odpověď zpět do asistenta upravit.

- **Hermes Agent · `http://127.0.0.1:8642/v1` · `hermes-agent`** — Spusťte API server a zkontrolujte výchozí adresu a model.

- **DeepSeek · `DEEPSEEK_API_KEY`** — Zadejte API klíč nebo použijte proměnnou prostředí. Poplatky mohou být uplatněny.

- **Vlastní · Chat Completions** — Zadejte základní adresu, model a volitelný klíč. Použijte HTTPS pro vzdálená spojení.

Klíče zadané v okně jsou vyřazeny, když je zavřete nebo změníte poskytovatele. Pouze adresa a model jsou uloženy. Server musí podporovat volání nástrojů nebo mít vlastní MCP připojení k použití nástrojů.

<a name="mcp"></a>

### Server MCP pouze pro čtení

Oba nástroje používají standardní vstup a výstup. Vylučují smazány stránky a vrací text bez údajů o snímcích.

`helion_search` · `helion_read` · **Nastavení → Chat a agenti** → **Sdílet tento prostor přes MCP**

Před spuštěním scriptu po instalaci. Upravuje konfiguraci detekovaných klientů. Obnovit ty klienty potom.

Python 3 · [`./conectar-agentes.py`](conectar-agentes.py) · Codex, Claude Desktop, Cursor, Antigravity, Kiro

Pro ruční konfiguraci nahraďte ukázkovou cestu vaší absolutní spustitelnou cestou a přizpůsobte nastavení klientovi.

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
> Povolit sdílení pouze pro prostory, které chcete, aby agenti četli. Externí klienti se mohou dotazovat na všechny povolené prostory. Vypnout sdílení zastaví budoucí požadavky. Dříve sdílený obsah může zůstat v historii agenta. Tato oprávnění se vztahují pouze na nástroje poskytované touto aplikací.

<a name="data"></a>

## Data a obnova

Všechny prostory sdílejí jednu místní knihovnu. Uzavřete aplikaci a zkopírujte celou složku dat do jiného zařízení. Zálohovat externí obrázky obálky odděleně, protože jsou odkazovány na cestu. Aplikace tyto soubory nezašifruje. Ukládejte své zálohy na soukromé místo.

`${XDG_DATA_HOME:-$HOME/.local/share}/helion-notes/`

- **`documentos.json`** — Prostory, stránky, bloky, vložené obrázky a náhledy.

- **`recuperacion.json`** — Lokální recovery kopie nabízená v případě, že hlavní soubor chybí nebo je poškozen.

- **`versiones/`** — Až 30 automatických a manuálních verzí na stránku.

- **`fichas.json`** — Otázky, odpovědi a data přezkumu. Karty ze zrušených stránek mohou zůstat.

- **`antes-nextcloud-*`** — Místní kopie pořízené před importem z Nextcloudu.

- **`words/`** — Osobní slovníky pro každý jazyk psaní.

- **`~/.config/helion-notes/language.json`** — Jazyk rozhraní a preference pravopisu.

Uložit verzi do informačního panelu. V historii verzí zvolte datum pro otevření kopie nebo obnovení předchozího obsahu a designu. Stránka zůstává ve své aktuální poloze.

<a name="shortcuts"></a>

## Klávesové zkratky

Akce | Klávesy
--- | ---
Nová stránka · Uložit · Dokumenty | Ctrl+N · Ctrl+S · Ctrl+H
Hledejte si poznámky · Otevřít stránku | Ctrl+F · Ctrl+K
Dokumenty · Formát | Ctrl+L · Ctrl+R
Další · Předchozí · Zavřít kartu | Ctrl+Tab · Ctrl+Shift+Tab · Ctrl+W
Strana rodičovství | Alt+↑
Vložit | Ctrl+Space · `/`
Odkaz · Otevřít stránku | `[[` · Ctrl+🖱
Tučné · Kurzíva · Podtrženo | Ctrl+B · Ctrl+I · Ctrl+U
Zvyšovací odrážka · Snížená odrážka | Tab · Shift+Tab
Úkol | Ctrl+Enter
Přesunout blok nahoru · Přesunout blok dolů | Alt+Shift+↑ · Alt+Shift+↓
Zpět · Znovu | Ctrl+Z · Ctrl+Y
Exportovat do PDF | Ctrl+P

<a name="dev"></a>

## Vývoj

Proveďte kontroly formátování, testy a ukázkové aplikace z kořene projektu.

```bash
cargo fmt --check
cargo test --locked
HELION_EJEMPLOS=1 cargo run --locked
```

Pouze nainstalujte Node. js a npm, pokud chcete obnovit webové komponenty.

```bash
cd engines
npm ci
bash prepare.sh
```

[src/](src/) · [engines/](engines/) · [Příručka ve španělštině](LEEME.md) · [Licence](engines/licenses/)

## Repozitáře

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.cs.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.cs.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.cs.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.cs.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.cs.md) · [Helion Core](vendor/helion-core/)

Jak Helion pracuje s vašimi soubory? Začněte ukázkami. Při nesrovnalostech uveďte verzi, distribuci a postup, jak problém zopakovat se smyšlenými daty.

[GitHub Issues](https://github.com/exo273/helion-notes/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-notes.svg) · [Sticker](helion-notes-sticker.svg)

## Ověření podpisu

Stáhněte balíček a jeho soubor .sigstore.json do stejné složky. Před otevřením spusťte Cosign 3 s přesným názvem balíčku. Pokračujte pouze po zobrazení zprávy `Verified OK`.

```sh
file='Helion-Notes-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-notes/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licence

Helion Suite se šíří pod licencí **AGPL-3.0**, aby zůstala svobodná i v cloudu. Při šíření upravené verze zachovejte licenci a poskytněte odpovídající zdrojový kód. Pokud ji nabízíte jako síťovou službu, nabídněte tento kód zdarma všem, kdo s ní pracují na dálku. Vaše dokumenty (XLSX, DOCX, PDF atd.) zůstávají vaše a samotné používání aplikací na ně AGPL nepřenáší.

*Součásti třetích stran si zachovávají původní licence.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
