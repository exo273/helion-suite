<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <strong>Română</strong> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

![Helion Suite · Biroul tău de pe Linux.](assets/ro/cover.png)

# Helion Suite

**[Descarcă · 1.0.0-rc.58](https://github.com/exo273/helion-suite/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Noutăți](docs/WHATS_NEW.md) · [OpenDocument · RC16 → RC58](docs/OPENDOCUMENT.md) · [CLI](docs/CLI.md) · [Issues](https://github.com/exo273/helion-suite/issues) · Linux x86_64 · ARM64 (QEMU) · OpenDocument (ODT, ODS, ODP)

Scrie documente, analizează date, creează prezentări și ia notițe. Patru aplicaţii native care funcţionează offline.

**Linux x86_64 · Rust · GTK 4 · libadwaita · AppImage · Flatpak**

[Anunț](docs/ANNOUNCEMENT.ro.md) · [Instalare](#install) · [Performanță](#bench) · [Depozite de cod](#repos)

## Aplicații

| Helion | Compatibilitate | RC | Exemplu editabil |
| --- | --- | --- | --- |
| <img src="assets/icons/docs.svg" width="22" alt=""> [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.ro.md) | DOCX · PDF | 1.0.0-rc.58 | [DOCX](examples/ro/report.docx) |
| <img src="assets/icons/sheets.svg" width="22" alt=""> [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.ro.md) | XLSX · CSV | 1.0.0-rc.58 | [XLSX](examples/ro/sales.xlsx) |
| <img src="assets/icons/slides.svg" width="22" alt=""> [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.ro.md) | MSLIDE · PPTX · ODP | 1.0.0-rc.58 | [MSLIDE](examples/ro/deck.mslide) |
| <img src="assets/icons/notes.svg" width="22" alt=""> [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.ro.md) | Markdown · PDF | 1.0.0-rc.58 | [MD](examples/ro/notes.md) |

### Docs · Documente

Scrie rapoarte cu stiluri, tabele și sfârșituri de pagină. Editează fișiere DOCX și exportă-le în PDF. Deschide raportul și comută între A4, Letter și Legal. Verifică sfârșiturile de pagină în miniaturi înainte de a salva PDF-ul.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/ro/dark/docs.webp">
  <img src="assets/ro/light/docs.webp" width="100%" alt="Raport anual cu vânzări regionale și grafic cu coloane">
</picture>


### Sheets · Foi de calcul

Comparați sumele cu barele de date din interiorul celulelor. Analizați comenzile cu filtre, formule și tabele pivot. Pe baza a 16 trimestre de vânzări simulate, Sheets estimează următoarele patru cu FORECAST.ETS.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/ro/dark/sheets.webp">
  <img src="assets/ro/light/sheets.webp" width="100%" alt="Comenzi cu grafice pe coloane, linii și inele pe regiuni">
</picture>


### Slides · Prezentări

Prezintă rezultatele cu diagrame 3D, tranziții și note pentru prezentator. Ajustează culorile și iluminarea în previzualizare. Pornește de la un coordonator de diapozitive, aranjează obiectele în straturi și repetă cu notele prezentatorului. Salvează o copie în format PPTX sau ODP și verifică rezultatul.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/ro/dark/slides.webp">
  <img src="assets/ro/light/slides.webp" width="100%" alt="Rezultate trimestriale cu diagrame cu coloane și inele">
</picture>

[Dă profunzime datelor](assets/ro/light/materials.webp) · [3D](assets/ro/dark/materials.webp)


### Notes · Notițe

Organizaţi note, conectaţi pagini şi creaţi cărţi flash. Identificaţi fiecare carneţel după copertă. Alege un dosar atunci când salvezi. Notebook-urile sunt stocate local cu sincronizare opțională prin Nextcloud.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/ro/dark/notes.webp">
  <img src="assets/ro/light/notes.webp" width="100%" alt="Cărți de note cu coperți ilustrate">
</picture>

## Helion Core

- **Docs · Sheets · Slides** — Alegeți un șablon sau deschideți un fișier recent. Aplicațiile partajează pornirea și printează setările.
- **Nextcloud** — Conectați un dosar sincronizat sau serverul WebDAV. Puteți sincroniza, de asemenea, notebook-uri întregi.
- **MCP** — Alege ce poate citi asistentul și verifică sugestiile înainte de a le aplica. Furnizorul extern poate primi textele și fișierele partajate. Verifică permisiunile înainte de conectare.

<a name="install"></a>

## Instalare

Versiune candidată. Lucrează pe copii ale fișierelor.

**AppImage** · Permite executarea din proprietățile fișierului și deschide-l cu dublu clic.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 se instalează separat dacă este necesar. Izolarea poate limita agenții locali și folderele partajate. Dacă ai primit o arhivă TAR, extrage mai întâi conținutul.

### Compatibilitate

Puteți deschide fișiere DOCX, XLSX și PPTX. Formatarea avansată poate varia. Verificați o copie înainte de a partaja.

- **Docs** — Fără DOC binar sau documente criptate.
- **Sheets** — Verifică macrocomenzile, conexiunile externe și prognozele ETS cu datele originale.
- **Slides** — Păstrează MSLIDE pentru materiale și coordonatorul de diapozitive.
- **Notes** — Fișierul Notes conține textul în Markdown fără coperți.

<a name="bench"></a>

## Performanță

Mediana a 5 porniri cu profil nou și cache activ. Fereastră vizibilă în Xvfb și memoria procesului principal după o secundă. Binar nativ fără pachet.

Linux x86_64 · Xeon E5-2650 v2 · GTK Cairo

| Helion | Pornire | RSS | Exemplu editabil |
| --- | ---: | ---: | ---: |
| Docs | 318 ms | 174 MiB | DOCX · 390 ms |
| Sheets | 287 ms | 169 MiB | XLSX · 308 ms |
| Slides | 327 ms | 192 MiB | MSLIDE · 474 ms |
| Notes | 556 ms | 215 MiB | — |

[Pornire · CSV](docs/startup.csv) · [Sheets RC 23.2 · CSV](docs/helion-sheets-rc23.2.csv)

<a name="repos"></a>

## Depozite de cod

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.ro.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.ro.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.ro.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.ro.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.ro.md) · [Helion Core](https://github.com/exo273/helion-docs/tree/main/vendor/helion-core) · [gethelion.app](https://gethelion.app)

Cum se descurcă Helion cu fișierele tale? Începe cu exemplele. Dacă observi diferențe, indică versiunea, distribuția și pașii de reproducere cu date fictive.

## Verificarea semnăturii

Descarcă pachetul și fișierul .sigstore.json aferent în același dosar. Înainte de deschidere, rulează Cosign 3 cu numele exact al pachetului. Continuă doar dacă apare `Verified OK`.

```sh
file='Helion-Docs-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-suite/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licență

Helion Suite este distribuită sub **AGPL-3.0** pentru a rămâne liberă inclusiv în cloud. Dacă distribui o versiune modificată, păstrează licența și furnizează codul sursă corespunzător. Dacă o oferi ca serviciu în rețea, oferă gratuit codul tuturor celor care interacționează cu ea de la distanță. Documentele tale (XLSX, DOCX, PDF etc.) rămân ale tale și utilizarea aplicațiilor nu le supune licenței AGPL.

*Componentele terțe își păstrează licențele originale. Helion Sheets folosește IronCalc sub MIT sau Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
