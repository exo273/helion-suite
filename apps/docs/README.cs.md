<div align="center">
  <img src="helion-docs.svg" width="80" alt="">
  <h1>Helion Docs</h1>
  <p><strong>Dokumenty · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Stáhnout · 1.0.0-rc.58](https://github.com/exo273/helion-docs/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Novinky](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-docs/issues) · DOCX · ODT · PDF

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <strong>Čeština</strong> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

Pište zprávy se styly, tabulkami a konci stránek. Upravujte soubory DOCX a exportujte je do PDF. Můžete vytvářet a ukládat soubory offline. Synchronizace a externí služby vyžadují přístup do sítě.

[Upravitelný příklad · DOCX](showcase/cs/report.docx) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.cs.md) · [Příručka (ES)](MANUAL.md) · [Instalace](#install) · [Sestavení a testy](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/cs/dark/docs.webp">
  <img src="showcase/cs/light/docs.webp" width="100%" alt="Výroční zpráva s regionálním prodejem a sloupcovým grafem">
</picture>

## Upravitelný příklad

Otevřete zprávu a přepínejte mezi formáty A4, Letter a Legal. Před uložením PDF zkontrolujte konce stránek v náhledech.

## Kompatibilita · Microsoft Word

**DOCX · ODT · PDF** · Bez podpory binárního DOC a šifrovaných dokumentů.

[DOCX](Tablas.docx) · [PDF](Tablas.pdf) · [Revision.docx](Revision.docx) · [Revision.pdf](Revision.pdf) (ES)

## Helion Core

Vyberte šablonu nebo otevřete nedávný soubor. Aplikace sdílejí nastavení spuštění a tisku.

**Nextcloud** · WebDAV / HTTPS

**MCP** · Určete, co smí asistent číst, a před použitím zkontrolujte jeho návrhy. Externí poskytovatel může přijímat sdílené texty a soubory. Nejprve zkontrolujte oprávnění.

<a name="install"></a>

## Instalace

Kandidát na vydání. Pracujte s kopiemi souborů.

**AppImage** · Ve vlastnostech souboru povolte spuštění a otevřete jej dvojitým kliknutím.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 se v případě potřeby nainstaluje samostatně. Izolace může omezit místní agenty a sdílené složky. Pokud máte archiv TAR, nejprve jej rozbalte.

<a name="build"></a>

## Sestavení a testy

[Helion Core](vendor/helion-core/) · `vendor/helion-core`

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Cairo · Pango · Hunspell · libsoup 3

```sh
git clone https://github.com/exo273/helion-docs.git
cd helion-docs
cargo build --release --locked
cargo test --locked
```

[Příručka (ES)](MANUAL.md) · [ATAJOS.md](ATAJOS.md) · [VALIDACION.md](VALIDACION.md) · [RENDIMIENTO.md](RENDIMIENTO.md) · [ROADMAP.md](ROADMAP.md)

## Repozitáře

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.cs.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.cs.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.cs.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.cs.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.cs.md) · [Helion Core](vendor/helion-core/)

Jak Helion pracuje s vašimi soubory? Začněte ukázkami. Při nesrovnalostech uveďte verzi, distribuci a postup, jak problém zopakovat se smyšlenými daty.

[GitHub Issues](https://github.com/exo273/helion-docs/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-docs.svg) · [Sticker](helion-docs-sticker.svg)

## Ověření podpisu

Stáhněte balíček a jeho soubor .sigstore.json do stejné složky. Před otevřením spusťte Cosign 3 s přesným názvem balíčku. Pokračujte pouze po zobrazení zprávy `Verified OK`.

```sh
file='Helion-Docs-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-docs/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licence

Helion Suite se šíří pod licencí **AGPL-3.0**, aby zůstala svobodná i v cloudu. Při šíření upravené verze zachovejte licenci a poskytněte odpovídající zdrojový kód. Pokud ji nabízíte jako síťovou službu, nabídněte tento kód zdarma všem, kdo s ní pracují na dálku. Vaše dokumenty (XLSX, DOCX, PDF atd.) zůstávají vaše a samotné používání aplikací na ně AGPL nepřenáší.

*Součásti třetích stran si zachovávají původní licence.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
