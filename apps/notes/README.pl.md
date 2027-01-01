<div align="center">
  <img src="helion-notes.svg" width="80" alt="">
  <h1>Helion Notes</h1>
  <p><strong>Notatki · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Pobierz · 1.0.0-rc.58](https://github.com/exo273/helion-notes/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Nowości](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-notes/issues) · Markdown · PDF

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <strong>Polski</strong> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

<p><a href="#install">Instalacja</a> · <a href="#language">Język i pisownia</a> · <a href="#start">Pierwsze kroki</a> · <a href="#study">Nauka</a> · <a href="#sync">Nextcloud</a> · <a href="#chat">Czat i agenci</a> · <a href="#shortcuts">Skróty klawiszowe</a></p>

Pisz w blokach, łącz strony i twórz fiszki z notatek. Biblioteka pozostaje na Twoim komputerze.

Bez konta i dostępu do internetu możesz pisać, wyszukiwać, zarządzać zadaniami, powtarzać fiszki i eksportować do PDF. Synchronizacja i funkcje AI są opcjonalne.

[Edytowalny przykład · MD](showcase/pl/notes.md) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.pl.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/pl/dark/notes.webp">
  <img src="showcase/pl/light/notes.webp" width="100%" alt="Notebooki z ilustrowanymi okładkami">
</picture>

### AppImage · Flatpak

Wersja kandydująca. Pracuj na kopiach plików.

**AppImage** · Zezwól na uruchamianie we właściwościach pliku i otwórz go dwukrotnym kliknięciem.

**Flatpak** · Helion Notes · GNOME 51

```sh
flatpak install --user ./Helion-Notes-1.0.0-rc.58-x86_64.flatpak
```

W razie potrzeby GNOME 51 jest instalowany oddzielnie. Izolacja może ograniczać lokalnych agentów i foldery udostępnione. Najpierw rozpakuj archiwum TAR, jeśli z niego korzystasz.

<a name="install"></a>

## Instalacja

Zamknij aplikację i wykonaj kopię zapasową swojej biblioteki przed aktualizacją. Nigdy nie nadpisz istniejącej biblioteki. Sprawdź notatki przed ponownym połączeniem z Nextcloud.

<a name="build"></a>

### Kompilacja ze źródeł

Zainstaluj kompilator C i następujące pakiety deweloperskie. Graphviz jest opcjonalny dla prostych diagramów.

Git · Rust 2024 + Cargo · `pkg-config` · GTK ≥ 4.12 · libadwaita ≥ 1.5 · GtkSourceView 5 · WebKitGTK 6 · Hunspell 1.7 · libsoup 3

Na Arch Linux lub CachyOS użyj poniższej komendy. Pomiń pakiet Rust, jeśli już używasz zardzewienia.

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

Otwórz aplikację z menu pulpitu. Instalator dodaje zasoby wyrzutni, ikon i edytora do profilu użytkownika. Komponenty internetowe są już zbudowane.

`~/.local/bin/helion-notes`

<a name="package"></a>

### Gotowy pakiet

Zainstaluj wyżej wymienione biblioteki runtime. Wyciągnij archiwum i uruchom instalatora w folderze aplikacji. Tylko wstępnie zbudowany pakiet zawiera wykonywalny.

CachyOS x86-64 · `cd HelionNotes` → `./instalar.sh`

Aby uaktualnić program ze źródła, zamknij aplikację, backup swoje dane i uruchom następujące polecenia.

```bash
git pull --ff-only
cargo build --release --locked
cp "${CARGO_TARGET_DIR:-target}/release/helion-notes" ./helion-notes
./instalar.sh
```

<a name="language"></a>

## Język i pisownia

Domyślnym językiem jest angielski. Użyj przycisku na górnym pasku, aby wybrać spośród czternastu języków wymienionych powyżej. Zastosuj zmianę i ponownie uruchom aplikację. Twoje notatki pozostają bez zmian.

**Ustawienia → Ogólne** → Język interfejsu → Zastosuj

**Ustawienia → Ogólne** → Sprawdź pisownię → Język pisania

Język pisania zmienia się natychmiast i jest niezależny od interfejsu. Right- click podkreślone słowo, aby go poprawić, zignorować go tymczasowo lub dodać go do słownika.

Offline sprawdzacz pisowni pomija kod, linki i adresy e @-@ mail. Sprawdza tylko literę.

Zainstaluj słowniki, których potrzebujesz. Można używać słowników systemowych lub tych zawartych w ONLIOFFICE. Dla dodatkowych języków, umieścić zarówno pliki słownika UTF- 8 w folderze poniżej i ponownie uruchomić.

Hunspell 1.7 · Debian `libhunspell-dev` · `~/.local/share/helion-notes/dictionaries/` → `es_ES.aff` + `es_ES.dic`

<a name="start"></a>

## Pierwsze kroki

Uruchom to polecenie po instalacji, aby zbadać osobną bibliotekę próbek.

```bash
~/.local/bin/helion-ejemplos
```

Spróbuj tabeli, galerii i widoków Kanban w pierwszym przykładzie. Edytuj blok w drugim przykładzie, aby zobaczyć jego źródło. Uruchom aplikację normalnie, aby powrócić do własnych notatek.

**Estudio de color** · **Taller de diagramas**

<a name="book"></a>

### Twój pierwszy notatnik

1. Wybierz przestrzeń lub utworzyć jeden do oddzielenia pracy i nauki.

2. Utwórz stronę, wprowadź tytuł i naciśnij Enter. W panelu informacyjnym należy nadać nazwę notebooka. Strony z tym samym notebookiem pojawiają się razem.

3. Wpisz ukośnik na pustej linii, aby utworzyć podstronę lub kartę z podglądem. Użyj skrótu strony rodzica, aby wrócić.

4. Otwórz panel stylu i wybierz ilustrację lub lokalny obraz dla okładki notebooka.

5. Wróćcie do biblioteki i otwórzcie zeszyty. Aplikacja pamięta wybór siatki lub widoku listy.

**Ctrl+N** → Nowa strona · `/` → Strona lub karta · **Alt+↑** → Strona rodzica · **Ctrl+H** → Notatniki

**Edytuj przestrzeń**

Szukaj ikony… · Biuro · Prawo · Waga · Medycyna · Inżynieria · Sztuka i media · [Lucide](icons/LICENSE-Lucide)

Kliknij ołówek obok przestrzeni, aby zmienić jej nazwę lub ikonę. Przed usunięciem przestrzeni Helion tworzy lokalną kopię zapasową biblioteki. Nazwa na serwerze się nie zmieni.

`antes-eliminar-espacio-*.json`

![Twój pierwszy notatnik](docs/cuadernos.png)

<a name="write"></a>

## Pisanie i organizacja

Otwórz strony w zakładkach, zaznacz ulubione i wyświetl zadania dla bieżącej przestrzeni. Pasek boczny pokazuje podstrony i nagłówki. Szybkie wyszukiwanie obejmuje tytuły, notebooki i zawartość strony.

`[[` → **Enter** · **Ctrl+🖱** · **Ctrl+K**

Wpisz dwa nawiasy kwadratowe otwarcia, wybierz stronę i naciśnij Enter. Przytrzymaj Ctrl i kliknij link, aby go otworzyć. Linki przetrwają zmiany tytułu. Tylko podstrony i karty należą do hierarchii stron w formacie PDF.

Przeciągnij uchwyt na marginesie, aby przesunąć blok. Kliknij, aby wprowadzić, duplikować, ponownie zamówić lub usunąć bloki. Zaawansowane opcje formatowania pozwalają na przekształcenie paragrafu w stronę lub kartę.

`-` · `1.` · `[]` · `#` · `##` · `###` · `>`

Wpisz znacznik listy, po którym następuje miejsce. Naciśnij Enter, aby kontynuować listę lub Tab, aby zmienić poziom. Użyj od jednego do trzech znaków haszowych dla nagłówków lub znak wielki - niż dla cytatu. Wprowadź tekst i naciśnij Enter.

Wybierz tekst, aby wyświetlić pływający pasek narzędzi. Użyj prawego panelu, aby dostosować ustawienie, wcięcie, kolor tekstu i podświetlanie. Dekoracje mają swoje własne kolory.

Wyróżnienie · Blok · Ramka · Linia

Wybierz jasny lub ciemny interfejs lub postępuj zgodnie z motywem systemowym. Każda strona ma własną czcionkę, odstępy i tło. Wybierz spośród dwunastu tematów lub zapisać własną kombinację kolorów papieru, granicy, tekstu i tła.

Przeciągnij pokrywę, aby dostosować plon. Zoom waha się od 100 % do 250 %.

![Pisanie i organizacja](docs/decoraciones.png)

![Tabele, kolekcje i treści techniczne](docs/kanban.png)

<a name="tools"></a>

### Tabele, kolekcje i treści techniczne

- **Tabela · TSV** — Edytuj komórki, sortuj kolumny, przesuwaj wiersze i wklej dane tabelaryczne z Calc. Tabele obsługują do 200 wierszy i 24 kolumn zwykłego tekstu bez wzorów arkusza kalkulacyjnego.

- **Kolekcja · Kanban** — Przełącz między stołem, galerią i Kanban widoki na te same rekordy. Przeciągnij karty między kolumnami, aby zmienić ich status.

- **Kod · GtkSourceView** — Użyj numerów linii, automatycznych wcięć i podświetlania składni.

- **Graphviz · Mermaid** — Stwórz proste diagramy i eksportuj je jako SVG lub edytuj diagramy Syrenki.

- **Matematyka · TeX / MathJax** — Podgląd wyrażeń matematycznych. Pełne dokumenty LaTeX nie są obsługiwane.

- **Tablica · Excalidraw** — Zachować edytowalny rysunek obok jego podglądu.

- **Obrazy i pliki · PNG, JPEG, `.mmd`, `.mermaid`, `.tex`, `.excalidraw`** — Importuj obrazy lub edytuj pliki źródłowe do 32 MiB.

Edytorzy sieci działają lokalnie. Zapisz blok, aby odświeżyć podgląd. Zdjęcia przechowywane są jako obrazy PNG o maksymalnym rozmiarze 1600 × 1200 pikseli. Zachowaj oryginały do pełnej rozdzielczości.

<a name="study"></a>

## Nauka

<a name="cards"></a>

### Fiszki i powtórki rozłożone w czasie

Otwórz stronę i utwórz pytanie i odpowiedz. Możesz najpierw wybrać tekst, aby użyć go jako odpowiedzi. Karty są połączone ze swoją stroną źródłową i pogrupowane według przestrzeni. Możesz je edytować lub usuwać później.

Ujawnij odpowiedź i oceń, jak trudno było zapamiętać. W pierwszym przeglądzie wykorzystuje się następujące odstępy czasu. Późniejsze interwały zależą od poprzedniej oceny. Postęp jest zapisywany lokalnie i przegląda prace bez SI.

Powtórz | Trudne | Dobrze | Łatwe
--- | --- | --- | ---
10 min | 24 h | 48 h | 96 h

<a name="ai"></a>

### Asystent nauki i pisania

1. Otwórz asystenta z paska narzędzi wyboru lub panelu badawczego.

2. Wybierz wybór, stronę lub notatnik. Poproś o podsumowanie, szkic, pytania, karty graficzne, pomoc w pisaniu lub niestandardowe zadanie.

3. Sprawdź źródła przed wysłaniem. Zmniejsz zakres, jeśli przekroczysz 50 000 znaków.

4. Sprawdź odpowiedź i cytaty. Edytuj wynik przed jego zapisem.

Nowa notatka łączy się ze źródłami. Zastąpienie zaznaczenia zapisuje najpierw wersję i wprowadza zwykły tekst. Aby zapisać karty, umieścić jedno pytanie i odpowiedzieć na każdej linii oddzielonej pionowym paskiem.

> [!IMPORTANT]
> Wysyłanie źródeł dzieli się tekstem z wybranym dostawcą, nawet jeśli przestrzeń nie jest udostępniana za pośrednictwem MCP. Obrazy i usunięte strony są wykluczone. Zmiana zadania, zakresu lub dostawcy oczyszcza projekt.

<a name="export"></a>

## Eksport

- **PDF · Ctrl+P** — Eksportuj bieżącą stronę z widocznymi podstronami i kartami w kolejności. Dokument zawiera opcjonalne pokrycie, tekst do wyboru, dekoracje, obrazy, tabele i podglądy.

- **HTML** — Eksportuj tylko bieżącą stronę z podstawowymi formatowaniem, tabelami, dekoracjami i podglądami statycznymi. Okładka i strony dla dzieci są wyłączone.

Pliki PDF są generowane lokalnie na białych stronach A4. Dokumenty z podstronami zawierają klikalny indeks, zagnieżdżone zakładki i linki z powrotem do indeksu lub strony rodzica. Najpierw otwórz podstronę, żeby wyeksportować tylko tę gałąź.

<a name="sync"></a>

## Nextcloud

1. **Ustawienia → Ogólne** → **Nextcloud**

2. Wybierz folder synchronizowany przez klienta pulpitu lub wklej adres HTTPS istniejącego folderu WebDAV. GNOME obsługuje uwierzytelnianie przez GVfs. Nie wpuszczaj referencji do adresu.

3. Synchronizacja. Na drugim komputerze, utworzyć puste miejsce o tej samej nazwie, wybrać ten sam folder i synchronizacji ponownie.

4. Automatyczna synchronizacja sprawdza zmiany podczas uruchamiania, po edycji i co minutę, gdy aplikacja jest otwarta. Wróć do biblioteki, aby pobierać pliki.

`Helion-<espacio>.json`

Każda przestrzeń ma jeden plik zawierający strony, śmieci, wbudowane obrazy i edytowalne bloki. Wyklucza się zewnętrzne okładki, karty flash, historię lokalną, ustawienia pulpitu i uprawnienia MCP.

Konflikty wstrzymują automatyczną synchronizację tej przestrzeni. Synchronizuj ręcznie, aby porównać strony. Pobierz kopię lub wybierz, która wersja całego miejsca do przechowywania. Druga wersja przechodzi w oddzielną lokalną przestrzeń. Jednoczesna edycja nie jest połączona.

<a name="chat"></a>

## Czat i agenci

Wybierz dostawcę do czatu, dołączyć bieżącą stronę jako tekst lub zapytanie wspólnej przestrzeni. Ostatnie 16 000 znaków konwersacji zapewnia kontekst nawet po zmianie trybu. Oczyść czat, żeby zacząć od nowa.

- **Codex · `codex exec`** — Wykorzystuje lokalną sesję wiersza poleceń w trybie czasowym tylko do odczytu z dostępem do powłoki i wyłączonym wyszukiwaniem stron internetowych.

- **Kiro Crew · `kirocrew chat -m -`** — Wykorzystuje sesję, narzędzia i uprawnienia zainstalowanego agenta.

- **Claude Desktop · Antigravity · Cursor** — Skopiuj wiadomość i otwórz klienta. Wklej i przejrzyj wiadomość przed jej wysłaniem. Wklej odpowiedź z powrotem do asystenta, aby ją edytować.

- **Hermes Agent · `http://127.0.0.1:8642/v1` · `hermes-agent`** — Uruchom serwer API i sprawdź domyślny adres i model.

- **DeepSeek · `DEEPSEEK_API_KEY`** — Wprowadź klucz API lub użyj zmiennej środowiskowej. Opłaty mogą mieć zastosowanie.

- **Niestandardowy · Chat Completions** — Wprowadź podstawowy adres, model i klucz opcjonalny. Użyj HTTPS do zdalnych połączeń.

Klucze wprowadzone do okna są wyrzucane po zamknięciu lub zmianie dostawcy. Tylko adres i model są zapisywane. Serwer musi obsługiwać wywołania narzędzi lub mieć własne połączenie MCP do korzystania z narzędzi.

<a name="mcp"></a>

### Serwer MCP tylko do odczytu

Dwa narzędzia wykorzystują standardowe wejście i wyjście. Wyłączają one usunięte strony i zwracają tekst bez danych obrazkowych.

`helion_search` · `helion_read` · **Ustawienia → Czat i agenci** → **Podziel się tą przestrzenią przez MCP**

Przegląd skryptu przed uruchomieniem go po instalacji. Zmienia konfigurację wykrytych klientów. Po wszystkim przywróć klientów.

Python 3 · [`./conectar-agentes.py`](conectar-agentes.py) · Codex, Claude Desktop, Cursor, Antigravity, Kiro

Dla ręcznej konfiguracji, zastąp ścieżkę przykładową ścieżką wykonywalną i przystosuj ustawienia do klienta.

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
> Włącz udostępnianie tylko dla spacji, które chcesz, aby przeczytali agenci. Klienci zewnętrzni mogą zapytania wszystkich włączonych spacji. Wyłączenie dzielenia się powstrzymuje przyszłe wnioski. Poprzednie wspólne treści mogą pozostać w historii agenta. Pozwolenia te mają zastosowanie wyłącznie do narzędzi przewidzianych w niniejszym wniosku.

<a name="data"></a>

## Dane i odzyskiwanie

Wszystkie przestrzenie dzielą jedną lokalną bibliotekę. Zamknij aplikację i skopiuj cały folder danych do innego urządzenia. Kopia zapasowa zewnętrznych okładek oddzielnie, ponieważ są one odwzorowane ścieżką. Aplikacja nie szyfruje tych plików. Przechowuj kopie zapasowe w prywatnym miejscu.

`${XDG_DATA_HOME:-$HOME/.local/share}/helion-notes/`

- **`documentos.json`** — Przestrzenie, strony, bloki, wbudowane obrazy i podglądy.

- **`recuperacion.json`** — Lokalna kopia odzyskiwania oferowana w przypadku braku lub uszkodzenia głównego pliku.

- **`versiones/`** — Do 30 wersji automatycznych i manualnych na stronę.

- **`fichas.json`** — Pytania, odpowiedzi i daty przeglądu. Karty z usuniętych stron mogą pozostać.

- **`antes-nextcloud-*`** — Lokalne kopie wykonane przed importem z Nextcloud.

- **`words/`** — Słowniki osobiste dla każdego języka pisarskiego.

- **`~/.config/helion-notes/language.json`** — Interfejs językowy i preferencje pisowni.

Zapisz wersję w panelu informacyjnym. W historii wersji wybierz datę otwarcia kopii lub przywracania poprzedniej treści i projektu. Strona pozostaje w aktualnym miejscu.

<a name="shortcuts"></a>

## Skróty klawiszowe

Działanie | Klawisze
--- | ---
Nowa strona · Zapisz · Dokumenty | Ctrl+N · Ctrl+S · Ctrl+H
Szukaj notatek · Otwórz stronę | Ctrl+F · Ctrl+K
Dokumenty · Format | Ctrl+L · Ctrl+R
Następny · Poprzedni · Zamknij kartę | Ctrl+Tab · Ctrl+Shift+Tab · Ctrl+W
Strona rodzica | Alt+↑
Wstaw | Ctrl+Space · `/`
Strona odnośnika · Otwórz stronę | `[[` · Ctrl+🖱
Pogrubienie · Kursywa · Podkreślenie | Ctrl+B · Ctrl+I · Ctrl+U
Zwiększ tiret · Obniżenie | Tab · Shift+Tab
Zadanie | Ctrl+Enter
Przesuń blok do góry · Przesuń blok w dół | Alt+Shift+↑ · Alt+Shift+↓
Cofnij · Przywróć | Ctrl+Z · Ctrl+Y
Eksportuj do PDF | Ctrl+P

<a name="dev"></a>

## Rozwój projektu

Uruchom formatowanie kontroli, testów i aplikacji próbnej z korzenia projektu.

```bash
cargo fmt --check
cargo test --locked
HELION_EJEMPLOS=1 cargo run --locked
```

Zainstaluj tylko węzeł. Js i npm, jeśli chcesz odbudować komponenty sieciowe.

```bash
cd engines
npm ci
bash prepare.sh
```

[src/](src/) · [engines/](engines/) · [Instrukcja po hiszpańsku](LEEME.md) · [Licencje](engines/licenses/)

## Repozytoria

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.pl.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.pl.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.pl.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.pl.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.pl.md) · [Helion Core](vendor/helion-core/)

Jak Helion radzi sobie z Twoimi plikami? Zacznij od przykładów. Jeśli zauważysz różnice, podaj wersję, dystrybucję i sposób odtworzenia problemu na fikcyjnych danych.

[GitHub Issues](https://github.com/exo273/helion-notes/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-notes.svg) · [Sticker](helion-notes-sticker.svg)

## Weryfikacja podpisu

Pobierz pakiet i odpowiadający mu plik .sigstore.json do tego samego folderu. Przed otwarciem użyj Cosign 3 z dokładną nazwą pakietu. Kontynuuj tylko po wyświetleniu komunikatu `Verified OK`.

```sh
file='Helion-Notes-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-notes/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licencja

Helion Suite korzysta z **AGPL-3.0**, aby pozostać wolnym oprogramowaniem także w chmurze. Przy rozpowszechnianiu zmienionej wersji zachowaj licencję i udostępnij odpowiedni kod źródłowy. Jeśli oferujesz ją jako usługę sieciową, zaoferuj ten kod bezpłatnie wszystkim korzystającym z niej zdalnie. Twoje dokumenty (XLSX, DOCX, PDF itd.) pozostają Twoje i samo użycie aplikacji nie obejmuje ich licencją AGPL.

*Komponenty zewnętrzne zachowują własne licencje.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
