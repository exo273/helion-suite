<div align="center">
  <img src="helion-sheets.svg" width="88" alt="">
  <h1>Helion Sheets</h1>
  <p><strong>Natywny arkusz kalkulacyjny dla Linuksa</strong><br>1.0 RC58 · Linux · Rust · GTK 4 · libadwaita</p>
  <p><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <strong>Polski</strong> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>
  <p><a href="#start">Instalacja</a> · <a href="#excel">Zgodność z programem Excel</a> · <a href="#bench">Wydajność</a> · <a href="MANUAL.md">Podręcznik (ES)</a></p>
</div>

**[Pobierz · 1.0.0-rc.58](https://github.com/exo273/helion-sheets/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Nowości](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-sheets/issues) · XLSX · ODS · CSV

Wersja kandydująca. Pracuj na kopiach plików.

Otwieraj skoroszyty programu Excel w Linuksie i twórz raporty za pomocą [IronCalc](https://github.com/ironcalc/IronCalc) i kompaktowej wstążki Helion.

![Helion Sheets — Funkcje](editor.png)

## Funkcje

- Edytuj komórki klawiszem F2, wypełniaj zakresy, zmieniaj formatowanie i sprawdzaj błędy oraz łącza. Alt+↓ otwiera filtry i listy wyboru.
- Grupuj daty i godziny, dodawaj pola obliczeniowe i łącz tabele przestawne za pomocą fragmentatorów i osi czasu. Zakresy źródłowe mogą się automatycznie rozszerzać.
- Otwieraj XLSX, XLSM, CSV i TSV. Zapisz kopię XLSX lub eksportuj do CSV i PDF. Alt+F8 pokazuje VBA i VBScript bez wykonywania kodu. Kopie XLSX nie zawierają makr.
- Helion Core synchronizuje pliki z Nextcloud i łączy agentów przez czat lub MCP. Udostępnione dane mogą zawierać odfiltrowane wiersze.

**Przykłady** · [Ventas.xlsx](Ventas.xlsx) · [Pedidos.xlsx](Pedidos.xlsx) · [Resumen.xlsx](Resumen.xlsx) · [Presupuesto.xlsx](Presupuesto.xlsx)

W **Ventas.xlsx** zmień D3 z 6 na 10. F3 zmieni się z 450 na 750, a oba wykresy zostaną zaktualizowane. Ctrl+Z cofa zmianę.

**Podręcznik po hiszpańsku** · [Skróty klawiaturowe](MANUAL.md#teclado) · [Automatyczne odzyskiwanie](MANUAL.md#apertura-y-recuperación) · [Druk i PDF](MANUAL.md#impresión-y-pdf) · [Agenci i Nextcloud](MANUAL.md#helion-core)

<details>
<summary>Tabele przestawne, wykresy, druk i makra</summary>

![Grupuj daty i godziny, dodawaj pola obliczeniowe i łącz tabele przestawne za pomocą fragmentatorów i osi czasu](dinamica.png)
![Przykłady — Ventas](grafico.png)
![PDF](impresion.png)
![VBA](macros.png)

</details>

<a name="excel"></a>

## Zgodność z programem Excel

| Test | Wynik |
| --- | ---: |
| Funkcje sprawdzone lokalnie | 509 / 524 (97,14 %) |
| Zgodne formuły · wykrywanie automatyczne, 15 plików | 25 319 / 25 319 |
| Wymuszony przecinek dziesiętny · 14 publicznych plików | 8 659 / 8 670 |
| 33 prognozy ETS · średnia bezwzględna różnica procentowa / maksimum | 0,6925 % / 3,3458 % |

Porównanie z zapisanymi wartościami przy otwarciu i po ponownym otwarciu. Pokrycie katalogu nie oznacza pełnej zgodności. 15 funkcji wymaga dodatkowych usług. ETS podaje wartości przybliżone. Excel w przeglądarce zachował siedem sum częściowych i łączną sumę 4520.

[Excel · ETS · VBA (ES)](COMPATIBILITY.md) · [524 (EN / ES)](COMPATIBILITY.md#índice-de-funciones-del-motor)

<a name="bench"></a>

## Wydajność

100 004 komórki i 25 000 mnożeń. Dziesięć pomiarów po rozgrzewce, bez interfejsu i dostępu do dysku. Czasu programu Excel nie mierzono. F9 mierzy czas przeliczenia.

| Operacja | Mediana (ms) | Min – Max (ms) |
| --- | ---: | ---: |
| Import CSV i obliczenia | **346,71** | 339,30 – 359,61 |
| Przeliczenie bez zmian | **10,90** | 10,85 – 11,34 |
| Migawka w pamięci | **12,94** | 12,29 – 14,67 |
| Ponowne otwarcie XLSX w pamięci | **884,25** | 867,35 – 901,81 |

[RC23.2 · CSV · 10 pomiarów](benchmarks/rc23.2.csv) · [files::tests::large_import](src/files.rs) · [Rust 1.101.0 · x86_64 · Xeon E5-2650 v2](BENCHMARKS.md)

<a name="start"></a>

## Instalacja

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Pango · Cairo · libsoup 3 · [Helion Core](vendor/helion-core/)

```sh
git clone https://github.com/exo273/helion-sheets.git
cd helion-sheets
export CARGO_NET_GIT_FETCH_WITH_CLI=true
cargo test --locked
cargo build --release --locked
./target/release/helion-sheets --install
```

Wybierz jeden z 14 języków w **Widok → Język** i uruchom Sheets ponownie. Domyślnym językiem jest angielski. Niektóre okna i formuły nadal go używają.

[Helion Core](vendor/helion-core/) · [Docs](https://github.com/exo273/helion-docs) · [Slides](https://github.com/exo273/helion-slides) · [Notes](https://github.com/exo273/helion-notes)

[Podręcznik (ES)](MANUAL.md) · [Roadmap](ROADMAP.md) · [Git](CONTRIBUTING.md) · [SVG](helion-sheets.svg) · [Sticker](helion-sheets-sticker.svg)

## Weryfikacja podpisu

Pobierz pakiet i odpowiadający mu plik .sigstore.json do tego samego folderu. Przed otwarciem użyj Cosign 3 z dokładną nazwą pakietu. Kontynuuj tylko po wyświetleniu komunikatu `Verified OK`.

```sh
file='Helion-Sheets-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-sheets/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licencja

Helion Suite korzysta z **AGPL-3.0**, aby pozostać wolnym oprogramowaniem także w chmurze. Przy rozpowszechnianiu zmienionej wersji zachowaj licencję i udostępnij odpowiedni kod źródłowy. Jeśli oferujesz ją jako usługę sieciową, zaoferuj ten kod bezpłatnie wszystkim korzystającym z niej zdalnie. Twoje dokumenty (XLSX, DOCX, PDF itd.) pozostają Twoje i samo użycie aplikacji nie obejmuje ich licencją AGPL.

*Komponenty zewnętrzne zachowują własne licencje. Helion Sheets używa IronCalc na licencji MIT lub Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
