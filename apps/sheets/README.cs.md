<div align="center">
  <img src="helion-sheets.svg" width="88" alt="">
  <h1>Helion Sheets</h1>
  <p><strong>Tabulkový procesor pro Linux</strong><br>1.0 RC58 · Linux · Rust · GTK 4 · libadwaita</p>
  <p><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <strong>Čeština</strong> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>
  <p><a href="#start">Instalace</a> · <a href="#excel">Kompatibilita s Excelem</a> · <a href="#bench">Výkon</a> · <a href="MANUAL.md">Příručka (ES)</a></p>
</div>

**[Stáhnout · 1.0.0-rc.58](https://github.com/exo273/helion-sheets/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Novinky](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-sheets/issues) · XLSX · ODS · CSV

Kandidát na vydání. Pracujte s kopiemi souborů.

Otevírejte sešity Excelu v Linuxu a vytvářejte sestavy pomocí [IronCalc](https://github.com/ironcalc/IronCalc) a kompaktního pásu karet Helion.

![Helion Sheets — Funkce](editor.png)

## Funkce

- Pomocí F2 upravujte buňky, vyplňujte oblasti, měňte formátování a kontrolujte chyby a odkazy. Alt+↓ otevře filtry a seznamy hodnot.
- Seskupujte data a časy, přidávejte počítaná pole a propojujte kontingenční tabulky pomocí průřezů a časových os. Zdrojové oblasti se mohou automaticky rozšiřovat.
- Otevřete XLSX, XLSM, CSV a TSV. Uložte kopii XLSX nebo exportujte do CSV a PDF. Alt+F8 zobrazí VBA a VBScript bez spuštění kódu. Kopie XLSX neobsahují makra.
- Helion Core synchronizuje soubory s Nextcloudem a připojuje agenty přes chat nebo MCP. Sdílená data mohou zahrnovat i odfiltrované řádky.

**Příklady** · [Ventas.xlsx](Ventas.xlsx) · [Pedidos.xlsx](Pedidos.xlsx) · [Resumen.xlsx](Resumen.xlsx) · [Presupuesto.xlsx](Presupuesto.xlsx)

V **Ventas.xlsx** změňte D3 z 6 na 10. F3 se změní ze 450 na 750 a oba grafy se aktualizují. Ctrl+Z vrátí změnu zpět.

**Příručka ve španělštině** · [Klávesové zkratky](MANUAL.md#teclado) · [Automatická obnova](MANUAL.md#apertura-y-recuperación) · [Tisk a PDF](MANUAL.md#impresión-y-pdf) · [Agenti a Nextcloud](MANUAL.md#helion-core)

<details>
<summary>Kontingenční tabulky, grafy, tisk a makra</summary>

![Seskupujte data a časy, přidávejte počítaná pole a propojujte kontingenční tabulky pomocí průřezů a časových os](dinamica.png)
![Příklady — Ventas](grafico.png)
![PDF](impresion.png)
![VBA](macros.png)

</details>

<a name="excel"></a>

## Kompatibilita s Excelem

| Test | Výsledek |
| --- | ---: |
| Místně ověřené funkce | 509 / 524 (97,14 %) |
| Shodné vzorce · automatická detekce, 15 souborů | 25 319 / 25 319 |
| Vynucená desetinná čárka · 14 veřejných souborů | 8 659 / 8 670 |
| 33 předpovědí ETS · průměrná absolutní procentní odchylka / maximum | 0,6925 % / 3,3458 % |

Srovnání s uloženými hodnotami při otevření a po opětovném otevření. Pokrytí katalogu nevyjadřuje celkovou shodu. 15 funkcí vyžaduje další služby. Výsledky ETS jsou přibližné. Excel pro web zachoval sedm mezisoučtů i součet 4 520.

[Excel · ETS · VBA (ES)](COMPATIBILITY.md) · [524 (EN / ES)](COMPATIBILITY.md#índice-de-funciones-del-motor)

<a name="bench"></a>

## Výkon

100 004 buněk a 25 000 násobení. Deset měření po zahřátí, bez rozhraní a přístupu k disku. Excel jsme neměřili. F9 změří dobu přepočtu.

| Operace | Medián (ms) | Min – Max (ms) |
| --- | ---: | ---: |
| Import CSV a výpočet | **346,71** | 339,30 – 359,61 |
| Přepočet beze změn | **10,90** | 10,85 – 11,34 |
| Snímek v paměti | **12,94** | 12,29 – 14,67 |
| Opětovné otevření XLSX v paměti | **884,25** | 867,35 – 901,81 |

[RC23.2 · CSV · 10 měření](benchmarks/rc23.2.csv) · [files::tests::large_import](src/files.rs) · [Rust 1.101.0 · x86_64 · Xeon E5-2650 v2](BENCHMARKS.md)

<a name="start"></a>

## Instalace

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Pango · Cairo · libsoup 3 · [Helion Core](vendor/helion-core/)

```sh
git clone https://github.com/exo273/helion-sheets.git
cd helion-sheets
export CARGO_NET_GIT_FETCH_WITH_CLI=true
cargo test --locked
cargo build --release --locked
./target/release/helion-sheets --install
```

V nabídce **Zobrazení → Jazyk** vyberte jeden ze 14 jazyků a restartujte Sheets. Výchozím jazykem je angličtina.

[Helion Core](vendor/helion-core/) · [Docs](https://github.com/exo273/helion-docs) · [Slides](https://github.com/exo273/helion-slides) · [Notes](https://github.com/exo273/helion-notes)

[Příručka (ES)](MANUAL.md) · [Roadmap](ROADMAP.md) · [Git](CONTRIBUTING.md) · [SVG](helion-sheets.svg) · [Sticker](helion-sheets-sticker.svg)

## Ověření podpisu

Stáhněte balíček a jeho soubor .sigstore.json do stejné složky. Před otevřením spusťte Cosign 3 s přesným názvem balíčku. Pokračujte pouze po zobrazení zprávy `Verified OK`.

```sh
file='Helion-Sheets-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-sheets/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licence

Helion Suite se šíří pod licencí **AGPL-3.0**, aby zůstala svobodná i v cloudu. Při šíření upravené verze zachovejte licenci a poskytněte odpovídající zdrojový kód. Pokud ji nabízíte jako síťovou službu, nabídněte tento kód zdarma všem, kdo s ní pracují na dálku. Vaše dokumenty (XLSX, DOCX, PDF atd.) zůstávají vaše a samotné používání aplikací na ně AGPL nepřenáší.

*Součásti třetích stran si zachovávají původní licence. Helion Sheets používá IronCalc pod licencí MIT nebo Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
