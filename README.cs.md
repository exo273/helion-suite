<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <strong>Čeština</strong> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

![Helion Suite · Vaše kancelář na Linuxu.](assets/cs/cover.png)

# Helion Suite

**[Stáhnout · 1.0.0-rc.58](https://github.com/exo273/helion-suite/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Novinky](docs/WHATS_NEW.md) · [OpenDocument · RC16 → RC58](docs/OPENDOCUMENT.md) · [CLI](docs/CLI.md) · [Issues](https://github.com/exo273/helion-suite/issues) · Linux x86_64 · ARM64 (QEMU) · OpenDocument (ODT, ODS, ODP)

Pište dokumenty, analyzujte data, vytvářejte prezentace a dělejte si poznámky. Čtyři domorodé aplikace, které fungují offline.

**Linux x86_64 · Rust · GTK 4 · libadwaita · AppImage · Flatpak**

[Oznámení](docs/ANNOUNCEMENT.cs.md) · [Instalace](#install) · [Výkon](#bench) · [Repozitáře](#repos)

## Aplikace

| Helion | Kompatibilita | RC | Upravitelný příklad |
| --- | --- | --- | --- |
| <img src="assets/icons/docs.svg" width="22" alt=""> [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.cs.md) | DOCX · PDF | 1.0.0-rc.58 | [DOCX](examples/cs/report.docx) |
| <img src="assets/icons/sheets.svg" width="22" alt=""> [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.cs.md) | XLSX · CSV | 1.0.0-rc.58 | [XLSX](examples/cs/sales.xlsx) |
| <img src="assets/icons/slides.svg" width="22" alt=""> [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.cs.md) | MSLIDE · PPTX · ODP | 1.0.0-rc.58 | [MSLIDE](examples/cs/deck.mslide) |
| <img src="assets/icons/notes.svg" width="22" alt=""> [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.cs.md) | Markdown · PDF | 1.0.0-rc.58 | [MD](examples/cs/notes.md) |

### Docs · Dokumenty

Pište zprávy se styly, tabulkami a konci stránek. Upravujte soubory DOCX a exportujte je do PDF. Otevřete zprávu a přepínejte mezi formáty A4, Letter a Legal. Před uložením PDF zkontrolujte konce stránek v náhledech.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/cs/dark/docs.webp">
  <img src="assets/cs/light/docs.webp" width="100%" alt="Výroční zpráva s regionálním prodejem a sloupcovým grafem">
</picture>


### Sheets · Tabulky

Porovnejte částky pomocí datových pruhů v buňkách. Analyzujte objednávky pomocí filtrů, vzorců a kontingenčních tabulek. Z ukázkových prodejů za 16 čtvrtletí odhadne Sheets pomocí FORECAST.ETS další čtyři.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/cs/dark/sheets.webp">
  <img src="assets/cs/light/sheets.webp" width="100%" alt="Objednávky se sloupcovým, spojnicovým a prstencovým grafem podle regionu">
</picture>


### Slides · Prezentace

Prezentujte výsledky pomocí 3D grafů, přechodů a poznámek přednášejícího. Barvy a osvětlení upravíte přímo v náhledu. Začněte předlohou snímků, uspořádejte objekty do vrstev a nacvičte si vystoupení s poznámkami přednášejícího. Uložte kopii jako PPTX nebo ODP a zkontrolujte výsledek.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/cs/dark/slides.webp">
  <img src="assets/cs/light/slides.webp" width="100%" alt="Čtvrtletní výsledky se sloupcovým a prstencovým grafem">
</picture>

[Dodejte datům hloubku](assets/cs/light/materials.webp) · [3D](assets/cs/dark/materials.webp)


### Notes · Poznámky

Organizovat poznámky, odkazy stránky a vytvářet paměťové karty. Identifikujte každý notebook podle jeho obalu. Při ukládání vyberte složku. Zápisníky jsou uloženy lokálně s volitelnou synchronizací přes Nextcloud.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/cs/dark/notes.webp">
  <img src="assets/cs/light/notes.webp" width="100%" alt="Zápisníky s ilustrovanými kryty">
</picture>

## Helion Core

- **Docs · Sheets · Slides** — Vyberte šablonu nebo otevřete nedávný soubor. Aplikace sdílejí nastavení spuštění a tisku.
- **Nextcloud** — Připojte synchronizovanou složku nebo váš WebDAV server. Můžete také synchronizovat celé notebooky.
- **MCP** — Určete, co smí asistent číst, a před použitím zkontrolujte jeho návrhy. Externí poskytovatel může přijímat sdílené texty a soubory. Nejprve zkontrolujte oprávnění.

<a name="install"></a>

## Instalace

Kandidát na vydání. Pracujte s kopiemi souborů.

**AppImage** · Ve vlastnostech souboru povolte spuštění a otevřete jej dvojitým kliknutím.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 se v případě potřeby nainstaluje samostatně. Izolace může omezit místní agenty a sdílené složky. Pokud máte archiv TAR, nejprve jej rozbalte.

### Kompatibilita

Můžete otevřít soubory DOCX, XLSX a PPTX. Pokročilé formátování se může lišit. Před sdílením si projděte kopii.

- **Docs** — Bez podpory binárního DOC a šifrovaných dokumentů.
- **Sheets** — Ověřte makra, externí připojení a prognózy ETS podle původních dat.
- **Slides** — Ponechte MSLIDE pro materiály a předlohu snímků.
- **Notes** — Soubor Notes obsahuje text ve formátu Markdown bez obálek.

<a name="bench"></a>

## Výkon

Medián 5 spuštění s novým profilem a aktivní systémovou mezipamětí. Viditelné okno v Xvfb a paměť hlavního procesu o sekundu později. Nativní soubor bez balíčku.

Linux x86_64 · Xeon E5-2650 v2 · GTK Cairo

| Helion | Spuštění | RSS | Upravitelný příklad |
| --- | ---: | ---: | ---: |
| Docs | 318 ms | 174 MiB | DOCX · 390 ms |
| Sheets | 287 ms | 169 MiB | XLSX · 308 ms |
| Slides | 327 ms | 192 MiB | MSLIDE · 474 ms |
| Notes | 556 ms | 215 MiB | — |

[Spuštění · CSV](docs/startup.csv) · [Sheets RC 23.2 · CSV](docs/helion-sheets-rc23.2.csv)

<a name="repos"></a>

## Repozitáře

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.cs.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.cs.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.cs.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.cs.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.cs.md) · [Helion Core](https://github.com/exo273/helion-docs/tree/main/vendor/helion-core) · [gethelion.app](https://gethelion.app)

Jak Helion pracuje s vašimi soubory? Začněte ukázkami. Při nesrovnalostech uveďte verzi, distribuci a postup, jak problém zopakovat se smyšlenými daty.

## Ověření podpisu

Stáhněte balíček a jeho soubor .sigstore.json do stejné složky. Před otevřením spusťte Cosign 3 s přesným názvem balíčku. Pokračujte pouze po zobrazení zprávy `Verified OK`.

```sh
file='Helion-Docs-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-suite/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licence

Helion Suite se šíří pod licencí **AGPL-3.0**, aby zůstala svobodná i v cloudu. Při šíření upravené verze zachovejte licenci a poskytněte odpovídající zdrojový kód. Pokud ji nabízíte jako síťovou službu, nabídněte tento kód zdarma všem, kdo s ní pracují na dálku. Vaše dokumenty (XLSX, DOCX, PDF atd.) zůstávají vaše a samotné používání aplikací na ně AGPL nepřenáší.

*Součásti třetích stran si zachovávají původní licence. Helion Sheets používá IronCalc pod licencí MIT nebo Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
