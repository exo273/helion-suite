<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <strong>Polski</strong> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

![Helion Suite · Twoje biuro na Linuksie.](assets/pl/cover.png)

# Helion Suite

**[Pobierz · 1.0.0-rc.58](https://github.com/exo273/helion-suite/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Nowości](docs/WHATS_NEW.md) · [OpenDocument · RC16 → RC58](docs/OPENDOCUMENT.md) · [CLI](docs/CLI.md) · [Issues](https://github.com/exo273/helion-suite/issues) · Linux x86_64 · ARM64 (QEMU) · OpenDocument (ODT, ODS, ODP)

Pisz dokumenty, analizuj dane, twórz prezentacje i rób notatki. Cztery tubylcze aplikacje, które działają offline.

**Linux x86_64 · Rust · GTK 4 · libadwaita · AppImage · Flatpak**

[Ogłoszenie](docs/ANNOUNCEMENT.pl.md) · [Instalacja](#install) · [Wydajność](#bench) · [Repozytoria](#repos)

## Aplikacje

| Helion | Zgodność | RC | Edytowalny przykład |
| --- | --- | --- | --- |
| <img src="assets/icons/docs.svg" width="22" alt=""> [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.pl.md) | DOCX · PDF | 1.0.0-rc.58 | [DOCX](examples/pl/report.docx) |
| <img src="assets/icons/sheets.svg" width="22" alt=""> [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.pl.md) | XLSX · CSV | 1.0.0-rc.58 | [XLSX](examples/pl/sales.xlsx) |
| <img src="assets/icons/slides.svg" width="22" alt=""> [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.pl.md) | MSLIDE · PPTX · ODP | 1.0.0-rc.58 | [MSLIDE](examples/pl/deck.mslide) |
| <img src="assets/icons/notes.svg" width="22" alt=""> [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.pl.md) | Markdown · PDF | 1.0.0-rc.58 | [MD](examples/pl/notes.md) |

### Docs · Dokumenty

Twórz raporty ze stylami, tabelami i podziałami stron. Edytuj pliki DOCX i eksportuj je do PDF. Otwórz raport i przełączaj się między formatami A4, Letter i Legal. Przed zapisaniem PDF sprawdź podziały stron na miniaturach.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/pl/dark/docs.webp">
  <img src="assets/pl/light/docs.webp" width="100%" alt="Raport roczny z tabelą sprzedaży regionalnej i wykresem kolumnowym">
</picture>


### Sheets · Arkusze kalkulacyjne

Porównuj kwoty za pomocą pasków danych w komórkach. Analizuj zamówienia za pomocą filtrów, formuł i tabel przestawnych. Na podstawie 16 kwartałów przykładowej sprzedaży Sheets prognozuje kolejne cztery za pomocą FORECAST.ETS.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/pl/dark/sheets.webp">
  <img src="assets/pl/light/sheets.webp" width="100%" alt="Zamówienia z wykresami kolumnowym, liniowym i pierścieniowym według regionu">
</picture>


### Slides · Prezentacje

Prezentuj wyniki za pomocą wykresów 3D, przejść i notatek prelegenta. Dostosuj kolory i oświetlenie w podglądzie. Zacznij od wzorca slajdów, rozmieść obiekty na warstwach i przećwicz wystąpienie z notatkami prelegenta. Zapisz kopię w formacie PPTX lub ODP i sprawdź wynik.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/pl/dark/slides.webp">
  <img src="assets/pl/light/slides.webp" width="100%" alt="Wyniki kwartalne na wykresach kolumnowym i pierścieniowym">
</picture>

[Nadaj danym głębię](assets/pl/light/materials.webp) · [3D](assets/pl/dark/materials.webp)


### Notes · Notatki

Zorganizuj notatki, odnośniki i tworzyć karty flash. Identyfikacja każdego notesu po okładce. Wybierz folder podczas zapisywania. Notebooki są przechowywane lokalnie z opcjonalną synchronizacją przez Nextcloud.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/pl/dark/notes.webp">
  <img src="assets/pl/light/notes.webp" width="100%" alt="Notebooki z ilustrowanymi okładkami">
</picture>

## Helion Core

- **Docs · Sheets · Slides** — Wybierz szablon lub otwórz ostatni plik. Aplikacje udostępniają ustawienia startowe i drukują.
- **Nextcloud** — Podłącz zsynchronizowany folder lub serwer WebDAV. Możesz również zsynchronizować całe zeszyty.
- **MCP** — Określ, co asystent może odczytać, i sprawdź propozycje przed ich zastosowaniem. Zdalny dostawca może otrzymać udostępnione teksty i pliki. Sprawdź uprawnienia przed połączeniem.

<a name="install"></a>

## Instalacja

Wersja kandydująca. Pracuj na kopiach plików.

**AppImage** · Zezwól na uruchamianie we właściwościach pliku i otwórz go dwukrotnym kliknięciem.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.58-x86_64.flatpak
```

W razie potrzeby GNOME 51 jest instalowany oddzielnie. Izolacja może ograniczać lokalnych agentów i foldery udostępnione. Najpierw rozpakuj archiwum TAR, jeśli z niego korzystasz.

### Zgodność

Możesz otworzyć pliki DOCX, XLSX i PPTX. Zaawansowane formatowanie może się różnić. Sprawdź kopię przed udostępnieniem.

- **Docs** — Brak obsługi binarnego DOC i szyfrowanych dokumentów.
- **Sheets** — Sprawdź makra, połączenia zewnętrzne i prognozy ETS z danymi źródłowymi.
- **Slides** — Zachowaj plik MSLIDE dla materiałów i wzorca slajdów.
- **Notes** — Plik Notes zawiera tekst w Markdown bez okładek.

<a name="bench"></a>

## Wydajność

Mediana z 5 uruchomień z nowym profilem i aktywną pamięcią podręczną. Widoczne okno w Xvfb i pamięć głównego procesu sekundę później. Natywny plik bez pakietu.

Linux x86_64 · Xeon E5-2650 v2 · GTK Cairo

| Helion | Uruchamianie | RSS | Edytowalny przykład |
| --- | ---: | ---: | ---: |
| Docs | 318 ms | 174 MiB | DOCX · 390 ms |
| Sheets | 287 ms | 169 MiB | XLSX · 308 ms |
| Slides | 327 ms | 192 MiB | MSLIDE · 474 ms |
| Notes | 556 ms | 215 MiB | — |

[Uruchamianie · CSV](docs/startup.csv) · [Sheets RC 23.2 · CSV](docs/helion-sheets-rc23.2.csv)

<a name="repos"></a>

## Repozytoria

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.pl.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.pl.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.pl.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.pl.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.pl.md) · [Helion Core](https://github.com/exo273/helion-docs/tree/main/vendor/helion-core) · [gethelion.app](https://gethelion.app)

Jak Helion radzi sobie z Twoimi plikami? Zacznij od przykładów. Jeśli zauważysz różnice, podaj wersję, dystrybucję i sposób odtworzenia problemu na fikcyjnych danych.

## Weryfikacja podpisu

Pobierz pakiet i odpowiadający mu plik .sigstore.json do tego samego folderu. Przed otwarciem użyj Cosign 3 z dokładną nazwą pakietu. Kontynuuj tylko po wyświetleniu komunikatu `Verified OK`.

```sh
file='Helion-Docs-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-suite/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licencja

Helion Suite korzysta z **AGPL-3.0**, aby pozostać wolnym oprogramowaniem także w chmurze. Przy rozpowszechnianiu zmienionej wersji zachowaj licencję i udostępnij odpowiedni kod źródłowy. Jeśli oferujesz ją jako usługę sieciową, zaoferuj ten kod bezpłatnie wszystkim korzystającym z niej zdalnie. Twoje dokumenty (XLSX, DOCX, PDF itd.) pozostają Twoje i samo użycie aplikacji nie obejmuje ich licencją AGPL.

*Komponenty zewnętrzne zachowują własne licencje. Helion Sheets używa IronCalc na licencji MIT lub Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
