<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <strong>Français</strong> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

![Helion Suite · Votre suite bureautique sous Linux.](assets/fr/cover.png)

# Helion Suite

**[Télécharger · 1.0.0-rc.58](https://github.com/exo273/helion-suite/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Nouveautés](docs/WHATS_NEW.md) · [OpenDocument · RC16 → RC58](docs/OPENDOCUMENT.md) · [CLI](docs/CLI.md) · [Issues](https://github.com/exo273/helion-suite/issues) · Linux x86_64 · ARM64 (QEMU) · OpenDocument (ODT, ODS, ODP)

Rédigez vos documents, analysez vos données, préparez vos présentations et prenez des notes. Quatre applications natives qui fonctionnent hors ligne.

**Linux x86_64 · Rust · GTK 4 · libadwaita · AppImage · Flatpak**

[Annonce](docs/ANNOUNCEMENT.fr.md) · [Installation](#install) · [Performances](#bench) · [Dépôts](#repos)

## Applications

| Helion | Compatibilité | RC | Exemple modifiable |
| --- | --- | --- | --- |
| <img src="assets/icons/docs.svg" width="22" alt=""> [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.fr.md) | DOCX · PDF | 1.0.0-rc.58 | [DOCX](examples/fr/report.docx) |
| <img src="assets/icons/sheets.svg" width="22" alt=""> [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.fr.md) | XLSX · CSV | 1.0.0-rc.58 | [XLSX](examples/fr/sales.xlsx) |
| <img src="assets/icons/slides.svg" width="22" alt=""> [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.fr.md) | MSLIDE · PPTX · ODP | 1.0.0-rc.58 | [MSLIDE](examples/fr/deck.mslide) |
| <img src="assets/icons/notes.svg" width="22" alt=""> [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.fr.md) | Markdown · PDF | 1.0.0-rc.58 | [MD](examples/fr/notes.md) |

### Docs · Documents

Rédigez des rapports avec des styles, des tableaux et des sauts de page. Modifiez vos fichiers DOCX et exportez-les en PDF. Ouvrez le rapport et passez du format A4 aux formats Lettre et Légal. Vérifiez les sauts de page dans les vignettes avant d’enregistrer le PDF.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/fr/dark/docs.webp">
  <img src="assets/fr/light/docs.webp" width="100%" alt="Rapport annuel avec tableau des ventes régionales et graphique en colonnes">
</picture>


### Sheets · Feuilles de calcul

Comparez les montants grâce aux barres de données dans les cellules. Analysez les commandes avec des filtres, des formules et des tableaux croisés dynamiques. À partir de 16 trimestres de ventes fictives, Sheets estime les quatre suivants avec FORECAST.ETS.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/fr/dark/sheets.webp">
  <img src="assets/fr/light/sheets.webp" width="100%" alt="Commandes avec graphiques en colonnes, en courbe et en anneau par région">
</picture>


### Slides · Présentations

Présentez vos résultats avec des graphiques en 3D, des transitions et des notes pour le présentateur. Partez d’un masque de diapositives, organisez les objets par calques et répétez avec les notes du présentateur. Enregistrez une copie au format PPTX ou ODP et vérifiez le résultat.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/fr/dark/slides.webp">
  <img src="assets/fr/light/slides.webp" width="100%" alt="Résultats trimestriels avec histogramme et graphique en anneau">
</picture>

[Donnez du relief aux données](assets/fr/light/materials.webp) · [3D](assets/fr/dark/materials.webp)


### Notes · Notes

Organisez des notes, liez des pages et créez des cartes flash. Identifiez chaque carnet par sa couverture. Choisissez un dossier lors de l'enregistrement. Les carnets sont stockés localement avec une synchronisation optionnelle via Nextcloud.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/fr/dark/notes.webp">
  <img src="assets/fr/light/notes.webp" width="100%" alt="Carnets avec couvertures illustrées">
</picture>

## Helion Core

- **Docs · Sheets · Slides** — Choisissez un modèle ou ouvrez un fichier récent. Les applications partagent les paramètres de démarrage et d'impression.
- **Nextcloud** — Connectez un dossier synchronisé ou votre serveur WebDAV. Vous pouvez également synchroniser des carnets entiers.
- **MCP** — Choisissez les données accessibles à l’assistant et vérifiez ses propositions avant de les appliquer. Le fournisseur distant peut recevoir les textes et fichiers partagés. Vérifiez les autorisations avant la connexion.

<a name="install"></a>

## Installation

Version candidate. Travaillez sur des copies de vos fichiers.

**AppImage** · Autorisez l’exécution dans les propriétés du fichier, puis ouvrez-le par un double clic.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 est installé séparément si nécessaire. Le bac à sable peut limiter les agents locaux et les dossiers partagés. Si vous avez reçu une archive TAR, décompressez-la d’abord.

### Compatibilité

Vous pouvez ouvrir les fichiers DOCX, XLSX et PPTX. Le formatage avancé peut varier. Vérifiez une copie avant de partager.

- **Docs** — DOC binaire et documents chiffrés non pris en charge.
- **Sheets** — Vérifiez les macros, connexions externes et prévisions ETS avec les données d’origine.
- **Slides** — Gardez le fichier MSLIDE pour préserver les matériaux et le masque.
- **Notes** — Le fichier Notes contient le texte en Markdown sans les couvertures.

<a name="bench"></a>

## Performances

Médiane de 5 lancements avec un nouveau profil et le cache système actif. Fenêtre visible dans Xvfb et mémoire du processus principal une seconde après. Binaire natif hors paquet.

Linux x86_64 · Xeon E5-2650 v2 · GTK Cairo

| Helion | Démarrage | RSS | Exemple modifiable |
| --- | ---: | ---: | ---: |
| Docs | 318 ms | 174 MiB | DOCX · 390 ms |
| Sheets | 287 ms | 169 MiB | XLSX · 308 ms |
| Slides | 327 ms | 192 MiB | MSLIDE · 474 ms |
| Notes | 556 ms | 215 MiB | — |

[Démarrage · CSV](docs/startup.csv) · [Sheets RC 23.2 · CSV](docs/helion-sheets-rc23.2.csv)

<a name="repos"></a>

## Dépôts

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.fr.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.fr.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.fr.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.fr.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.fr.md) · [Helion Core](https://github.com/exo273/helion-docs/tree/main/vendor/helion-core) · [gethelion.app](https://gethelion.app)

Comment Helion traite-t-il vos fichiers ? Essayez les exemples. En cas de différence, indiquez la version, votre distribution et les étapes à suivre pour la reproduire avec des données fictives.

## Vérifier la signature

Téléchargez le paquet et son fichier .sigstore.json dans le même dossier. Avant de l’ouvrir, utilisez Cosign 3 avec le nom exact du paquet. Continuez uniquement si vous voyez `Verified OK`.

```sh
file='Helion-Docs-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-suite/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licence

Helion Suite est publiée sous **AGPL-3.0** pour rester libre, y compris dans le cloud. Si vous distribuez une version modifiée, conservez la licence et fournissez le code source correspondant. Si vous la proposez en réseau, offrez gratuitement ce code aux personnes qui interagissent avec elle à distance. Vos documents (XLSX, DOCX, PDF, etc.) restent les vôtres et ne sont pas soumis à l’AGPL du fait de l’utilisation des applications.

*Les composants tiers conservent leurs licences d’origine. Helion Sheets utilise IronCalc sous MIT ou Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
