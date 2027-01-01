<div align="center">
  <img src="helion-slides.svg" width="80" alt="">
  <h1>Helion Slides</h1>
  <p><strong>Prezentace · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Stáhnout · 1.0.0-rc.58](https://github.com/exo273/helion-slides/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Novinky](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-slides/issues) · MSLIDE · PPTX · ODP

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <strong>Čeština</strong> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

Prezentujte výsledky pomocí 3D grafů, přechodů a poznámek přednášejícího. Barvy a osvětlení upravíte přímo v náhledu. Můžete vytvářet a ukládat soubory offline. Synchronizace a externí služby vyžadují přístup do sítě.

[Upravitelný příklad · MSLIDE](showcase/cs/deck.mslide) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.cs.md) · [Příručka (ES)](MANUAL.md) · [Instalace](#install) · [Sestavení a testy](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/cs/dark/slides.webp">
  <img src="showcase/cs/light/slides.webp" width="100%" alt="Čtvrtletní výsledky se sloupcovým a prstencovým grafem">
</picture>

## Upravitelný příklad

Začněte předlohou snímků, uspořádejte objekty do vrstev a nacvičte si vystoupení s poznámkami přednášejícího. Uložte kopii jako PPTX nebo ODP a zkontrolujte výsledek.

### Dodejte datům hloubku

Upravte úhel, zaoblení a průhlednost. Před uložením si prohlédněte efekt matného skla.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/cs/dark/materials.webp">
  <img src="showcase/cs/light/materials.webp" width="100%" alt="Editor 3D grafů s náhledem">
</picture>

## Kompatibilita · Microsoft PowerPoint

**MSLIDE · PPTX · ODP** · Ponechte MSLIDE pro materiály a předlohu snímků.

[Cristal.mslide](assets/Cristal.mslide) · [Datos.mslide](assets/Datos.mslide) · [Ensayo.mslide](assets/Ensayo.mslide) (ES)

## Helion Core

Vyberte šablonu nebo otevřete nedávný soubor. Aplikace sdílejí nastavení spuštění a tisku.

**Nextcloud** · WebDAV / HTTPS

**MCP** · Určete, co smí asistent číst, a před použitím zkontrolujte jeho návrhy. Externí poskytovatel může přijímat sdílené texty a soubory. Nejprve zkontrolujte oprávnění.

<a name="install"></a>

## Instalace

Kandidát na vydání. Pracujte s kopiemi souborů.

**AppImage** · Ve vlastnostech souboru povolte spuštění a otevřete jej dvojitým kliknutím.

**Flatpak** · Helion Slides · GNOME 51

```sh
flatpak install --user ./Helion-Slides-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 se v případě potřeby nainstaluje samostatně. Izolace může omezit místní agenty a sdílené složky. Pokud máte archiv TAR, nejprve jej rozbalte.

<a name="build"></a>

## Sestavení a testy

[Helion Core](vendor/helion-core/) · `vendor/helion-core`

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.12 · WebKitGTK 6.0 · GStreamer · libadwaita ≥ 1.5 · Cairo · Pango · Hunspell · libsoup 3

```sh
git clone https://github.com/exo273/helion-slides.git
cd helion-slides
cargo build --release --locked
cargo test --locked
```

[Příručka (ES)](MANUAL.md) · [COMPATIBILIDAD.md](COMPATIBILIDAD.md) · [RESPALDO.md](RESPALDO.md) · [ROADMAP.md](ROADMAP.md)

## Repozitáře

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.cs.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.cs.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.cs.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.cs.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.cs.md) · [Helion Core](vendor/helion-core/)

Jak Helion pracuje s vašimi soubory? Začněte ukázkami. Při nesrovnalostech uveďte verzi, distribuci a postup, jak problém zopakovat se smyšlenými daty.

[GitHub Issues](https://github.com/exo273/helion-slides/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-slides.svg) · [Sticker](helion-slides-sticker.svg)

## Ověření podpisu

Stáhněte balíček a jeho soubor .sigstore.json do stejné složky. Před otevřením spusťte Cosign 3 s přesným názvem balíčku. Pokračujte pouze po zobrazení zprávy `Verified OK`.

```sh
file='Helion-Slides-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-slides/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licence

Helion Suite se šíří pod licencí **AGPL-3.0**, aby zůstala svobodná i v cloudu. Při šíření upravené verze zachovejte licenci a poskytněte odpovídající zdrojový kód. Pokud ji nabízíte jako síťovou službu, nabídněte tento kód zdarma všem, kdo s ní pracují na dálku. Vaše dokumenty (XLSX, DOCX, PDF atd.) zůstávají vaše a samotné používání aplikací na ně AGPL nepřenáší.

*Součásti třetích stran si zachovávají původní licence.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
