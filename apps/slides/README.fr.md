<div align="center">
  <img src="helion-slides.svg" width="80" alt="">
  <h1>Helion Slides</h1>
  <p><strong>Présentations · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Télécharger · 1.0.0-rc.58](https://github.com/exo273/helion-slides/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Nouveautés](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-slides/issues) · MSLIDE · PPTX · ODP

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <strong>Français</strong> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

Présentez vos résultats avec des graphiques en 3D, des transitions et des notes pour le présentateur. Vous pouvez créer et enregistrer des fichiers hors ligne. La synchronisation et les services externes nécessitent un accès réseau.

[Exemple modifiable · MSLIDE](showcase/fr/deck.mslide) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.fr.md) · [Guide détaillé (ES)](MANUAL.md) · [Installation](#install) · [Compilation et tests](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/fr/dark/slides.webp">
  <img src="showcase/fr/light/slides.webp" width="100%" alt="Résultats trimestriels avec histogramme et graphique en anneau">
</picture>

## Exemple modifiable

Partez d’un masque de diapositives, organisez les objets par calques et répétez avec les notes du présentateur. Enregistrez une copie au format PPTX ou ODP et vérifiez le résultat.

### Donnez du relief aux données

Réglez l’angle, les arrondis et la transparence. Visualisez le verre dépoli avant d’enregistrer.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/fr/dark/materials.webp">
  <img src="showcase/fr/light/materials.webp" width="100%" alt="Éditeur de graphiques 3D avec aperçu">
</picture>

## Compatibilité · Microsoft PowerPoint

**MSLIDE · PPTX · ODP** · Gardez le fichier MSLIDE pour préserver les matériaux et le masque.

[Cristal.mslide](assets/Cristal.mslide) · [Datos.mslide](assets/Datos.mslide) · [Ensayo.mslide](assets/Ensayo.mslide) (ES)

## Helion Core

Choisissez un modèle ou ouvrez un fichier récent. Les applications partagent les paramètres de démarrage et d'impression.

**Nextcloud** · WebDAV / HTTPS

**MCP** · Choisissez les données accessibles à l’assistant et vérifiez ses propositions avant de les appliquer. Le fournisseur distant peut recevoir les textes et fichiers partagés. Vérifiez les autorisations avant la connexion.

<a name="install"></a>

## Installation

Version candidate. Travaillez sur des copies de vos fichiers.

**AppImage** · Autorisez l’exécution dans les propriétés du fichier, puis ouvrez-le par un double clic.

**Flatpak** · Helion Slides · GNOME 51

```sh
flatpak install --user ./Helion-Slides-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 est installé séparément si nécessaire. Le bac à sable peut limiter les agents locaux et les dossiers partagés. Si vous avez reçu une archive TAR, décompressez-la d’abord.

<a name="build"></a>

## Compilation et tests

[Helion Core](vendor/helion-core/) · `vendor/helion-core`

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.12 · WebKitGTK 6.0 · GStreamer · libadwaita ≥ 1.5 · Cairo · Pango · Hunspell · libsoup 3

```sh
git clone https://github.com/exo273/helion-slides.git
cd helion-slides
cargo build --release --locked
cargo test --locked
```

[Guide détaillé (ES)](MANUAL.md) · [COMPATIBILIDAD.md](COMPATIBILIDAD.md) · [RESPALDO.md](RESPALDO.md) · [ROADMAP.md](ROADMAP.md)

## Dépôts

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.fr.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.fr.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.fr.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.fr.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.fr.md) · [Helion Core](vendor/helion-core/)

Comment Helion traite-t-il vos fichiers ? Essayez les exemples. En cas de différence, indiquez la version, votre distribution et les étapes à suivre pour la reproduire avec des données fictives.

[GitHub Issues](https://github.com/exo273/helion-slides/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-slides.svg) · [Sticker](helion-slides-sticker.svg)

## Vérifier la signature

Téléchargez le paquet et son fichier .sigstore.json dans le même dossier. Avant de l’ouvrir, utilisez Cosign 3 avec le nom exact du paquet. Continuez uniquement si vous voyez `Verified OK`.

```sh
file='Helion-Slides-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-slides/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licence

Helion Suite est publiée sous **AGPL-3.0** pour rester libre, y compris dans le cloud. Si vous distribuez une version modifiée, conservez la licence et fournissez le code source correspondant. Si vous la proposez en réseau, offrez gratuitement ce code aux personnes qui interagissent avec elle à distance. Vos documents (XLSX, DOCX, PDF, etc.) restent les vôtres et ne sont pas soumis à l’AGPL du fait de l’utilisation des applications.

*Les composants tiers conservent leurs licences d’origine.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
