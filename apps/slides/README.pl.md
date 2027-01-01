<div align="center">
  <img src="helion-slides.svg" width="80" alt="">
  <h1>Helion Slides</h1>
  <p><strong>Prezentacje · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Pobierz · 1.0.0-rc.58](https://github.com/exo273/helion-slides/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Nowości](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-slides/issues) · MSLIDE · PPTX · ODP

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <strong>Polski</strong> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

Prezentuj wyniki za pomocą wykresów 3D, przejść i notatek prelegenta. Dostosuj kolory i oświetlenie w podglądzie. Możesz tworzyć i zapisywać pliki offline. Synchronizacja i usługi zewnętrzne wymagają dostępu do sieci.

[Edytowalny przykład · MSLIDE](showcase/pl/deck.mslide) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.pl.md) · [Podręcznik (ES)](MANUAL.md) · [Instalacja](#install) · [Kompilacja i testy](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/pl/dark/slides.webp">
  <img src="showcase/pl/light/slides.webp" width="100%" alt="Wyniki kwartalne na wykresach kolumnowym i pierścieniowym">
</picture>

## Edytowalny przykład

Zacznij od wzorca slajdów, rozmieść obiekty na warstwach i przećwicz wystąpienie z notatkami prelegenta. Zapisz kopię w formacie PPTX lub ODP i sprawdź wynik.

### Nadaj danym głębię

Dostosuj kąt, zaokrąglenie i przezroczystość. Sprawdź efekt matowego szkła przed zapisaniem.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/pl/dark/materials.webp">
  <img src="showcase/pl/light/materials.webp" width="100%" alt="Edytor wykresów 3D z podglądem">
</picture>

## Zgodność · Microsoft PowerPoint

**MSLIDE · PPTX · ODP** · Zachowaj plik MSLIDE dla materiałów i wzorca slajdów.

[Cristal.mslide](assets/Cristal.mslide) · [Datos.mslide](assets/Datos.mslide) · [Ensayo.mslide](assets/Ensayo.mslide) (ES)

## Helion Core

Wybierz szablon lub otwórz ostatni plik. Aplikacje udostępniają ustawienia startowe i drukują.

**Nextcloud** · WebDAV / HTTPS

**MCP** · Określ, co asystent może odczytać, i sprawdź propozycje przed ich zastosowaniem. Zdalny dostawca może otrzymać udostępnione teksty i pliki. Sprawdź uprawnienia przed połączeniem.

<a name="install"></a>

## Instalacja

Wersja kandydująca. Pracuj na kopiach plików.

**AppImage** · Zezwól na uruchamianie we właściwościach pliku i otwórz go dwukrotnym kliknięciem.

**Flatpak** · Helion Slides · GNOME 51

```sh
flatpak install --user ./Helion-Slides-1.0.0-rc.58-x86_64.flatpak
```

W razie potrzeby GNOME 51 jest instalowany oddzielnie. Izolacja może ograniczać lokalnych agentów i foldery udostępnione. Najpierw rozpakuj archiwum TAR, jeśli z niego korzystasz.

<a name="build"></a>

## Kompilacja i testy

[Helion Core](vendor/helion-core/) · `vendor/helion-core`

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.12 · WebKitGTK 6.0 · GStreamer · libadwaita ≥ 1.5 · Cairo · Pango · Hunspell · libsoup 3

```sh
git clone https://github.com/exo273/helion-slides.git
cd helion-slides
cargo build --release --locked
cargo test --locked
```

[Podręcznik (ES)](MANUAL.md) · [COMPATIBILIDAD.md](COMPATIBILIDAD.md) · [RESPALDO.md](RESPALDO.md) · [ROADMAP.md](ROADMAP.md)

## Repozytoria

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.pl.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.pl.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.pl.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.pl.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.pl.md) · [Helion Core](vendor/helion-core/)

Jak Helion radzi sobie z Twoimi plikami? Zacznij od przykładów. Jeśli zauważysz różnice, podaj wersję, dystrybucję i sposób odtworzenia problemu na fikcyjnych danych.

[GitHub Issues](https://github.com/exo273/helion-slides/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-slides.svg) · [Sticker](helion-slides-sticker.svg)

## Weryfikacja podpisu

Pobierz pakiet i odpowiadający mu plik .sigstore.json do tego samego folderu. Przed otwarciem użyj Cosign 3 z dokładną nazwą pakietu. Kontynuuj tylko po wyświetleniu komunikatu `Verified OK`.

```sh
file='Helion-Slides-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-slides/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licencja

Helion Suite korzysta z **AGPL-3.0**, aby pozostać wolnym oprogramowaniem także w chmurze. Przy rozpowszechnianiu zmienionej wersji zachowaj licencję i udostępnij odpowiedni kod źródłowy. Jeśli oferujesz ją jako usługę sieciową, zaoferuj ten kod bezpłatnie wszystkim korzystającym z niej zdalnie. Twoje dokumenty (XLSX, DOCX, PDF itd.) pozostają Twoje i samo użycie aplikacji nie obejmuje ich licencją AGPL.

*Komponenty zewnętrzne zachowują własne licencje.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
