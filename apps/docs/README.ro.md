<div align="center">
  <img src="helion-docs.svg" width="80" alt="">
  <h1>Helion Docs</h1>
  <p><strong>Documente · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Descarcă · 1.0.0-rc.58](https://github.com/exo273/helion-docs/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Noutăți](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-docs/issues) · DOCX · ODT · PDF

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <strong>Română</strong> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

Scrie rapoarte cu stiluri, tabele și sfârșituri de pagină. Editează fișiere DOCX și exportă-le în PDF. Puteți crea și salva fișiere offline. Sincronizarea și serviciile externe necesită acces la rețea.

[Exemplu editabil · DOCX](showcase/ro/report.docx) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.ro.md) · [Ghid detaliat (ES)](MANUAL.md) · [Instalare](#install) · [Compilare și testare](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/ro/dark/docs.webp">
  <img src="showcase/ro/light/docs.webp" width="100%" alt="Raport anual cu vânzări regionale și grafic cu coloane">
</picture>

## Exemplu editabil

Deschide raportul și comută între A4, Letter și Legal. Verifică sfârșiturile de pagină în miniaturi înainte de a salva PDF-ul.

## Compatibilitate · Microsoft Word

**DOCX · ODT · PDF** · Fără DOC binar sau documente criptate.

[DOCX](Tablas.docx) · [PDF](Tablas.pdf) · [Revision.docx](Revision.docx) · [Revision.pdf](Revision.pdf) (ES)

## Helion Core

Alegeți un șablon sau deschideți un fișier recent. Aplicațiile partajează pornirea și printează setările.

**Nextcloud** · WebDAV / HTTPS

**MCP** · Alege ce poate citi asistentul și verifică sugestiile înainte de a le aplica. Furnizorul extern poate primi textele și fișierele partajate. Verifică permisiunile înainte de conectare.

<a name="install"></a>

## Instalare

Versiune candidată. Lucrează pe copii ale fișierelor.

**AppImage** · Permite executarea din proprietățile fișierului și deschide-l cu dublu clic.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 se instalează separat dacă este necesar. Izolarea poate limita agenții locali și folderele partajate. Dacă ai primit o arhivă TAR, extrage mai întâi conținutul.

<a name="build"></a>

## Compilare și testare

[Helion Core](vendor/helion-core/) · `vendor/helion-core`

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Cairo · Pango · Hunspell · libsoup 3

```sh
git clone https://github.com/exo273/helion-docs.git
cd helion-docs
cargo build --release --locked
cargo test --locked
```

[Ghid detaliat (ES)](MANUAL.md) · [ATAJOS.md](ATAJOS.md) · [VALIDACION.md](VALIDACION.md) · [RENDIMIENTO.md](RENDIMIENTO.md) · [ROADMAP.md](ROADMAP.md)

## Depozite de cod

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.ro.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.ro.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.ro.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.ro.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.ro.md) · [Helion Core](vendor/helion-core/)

Cum se descurcă Helion cu fișierele tale? Începe cu exemplele. Dacă observi diferențe, indică versiunea, distribuția și pașii de reproducere cu date fictive.

[GitHub Issues](https://github.com/exo273/helion-docs/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-docs.svg) · [Sticker](helion-docs-sticker.svg)

## Verificarea semnăturii

Descarcă pachetul și fișierul .sigstore.json aferent în același dosar. Înainte de deschidere, rulează Cosign 3 cu numele exact al pachetului. Continuă doar dacă apare `Verified OK`.

```sh
file='Helion-Docs-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-docs/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licență

Helion Suite este distribuită sub **AGPL-3.0** pentru a rămâne liberă inclusiv în cloud. Dacă distribui o versiune modificată, păstrează licența și furnizează codul sursă corespunzător. Dacă o oferi ca serviciu în rețea, oferă gratuit codul tuturor celor care interacționează cu ea de la distanță. Documentele tale (XLSX, DOCX, PDF etc.) rămân ale tale și utilizarea aplicațiilor nu le supune licenței AGPL.

*Componentele terțe își păstrează licențele originale.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
