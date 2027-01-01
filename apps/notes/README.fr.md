<div align="center">
  <img src="helion-notes.svg" width="80" alt="">
  <h1>Helion Notes</h1>
  <p><strong>Notes · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Télécharger · 1.0.0-rc.58](https://github.com/exo273/helion-notes/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Nouveautés](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-notes/issues) · Markdown · PDF

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <strong>Français</strong> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

<p><a href="#install">Installation</a> · <a href="#language">Langue et orthographe</a> · <a href="#start">Premiers pas</a> · <a href="#study">Étude</a> · <a href="#sync">Nextcloud</a> · <a href="#chat">Discussion et agents</a> · <a href="#shortcuts">Raccourcis clavier</a></p>

Rédigez vos notes par blocs, reliez vos pages et créez des fiches de révision. Votre bibliothèque reste sur votre ordinateur.

Même hors ligne et sans compte, vous pouvez écrire, effectuer des recherches, gérer vos tâches, réviser et exporter vos notes en PDF. La synchronisation et les fonctions d’IA sont facultatives.

[Exemple modifiable · MD](showcase/fr/notes.md) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.fr.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/fr/dark/notes.webp">
  <img src="showcase/fr/light/notes.webp" width="100%" alt="Carnets avec couvertures illustrées">
</picture>

### AppImage · Flatpak

Version candidate. Travaillez sur des copies de vos fichiers.

**AppImage** · Autorisez l’exécution dans les propriétés du fichier, puis ouvrez-le par un double clic.

**Flatpak** · Helion Notes · GNOME 51

```sh
flatpak install --user ./Helion-Notes-1.0.0-rc.58-x86_64.flatpak
```

GNOME 51 est installé séparément si nécessaire. Le bac à sable peut limiter les agents locaux et les dossiers partagés. Si vous avez reçu une archive TAR, décompressez-la d’abord.

<a name="install"></a>

## Installation

Fermez l'application et sauvegardez votre bibliothèque avant de la mettre à niveau. Ne jamais écraser une bibliothèque existante. Vérifiez vos notes avant de vous connecter à Nextcloud.

<a name="build"></a>

### Compiler à partir des sources

Installez un compilateur C et les paquets de développement suivants. Graphviz est optionnel pour les diagrammes simples.

Git · Rust 2024 + Cargo · `pkg-config` · GTK ≥ 4.12 · libadwaita ≥ 1.5 · GtkSourceView 5 · WebKitGTK 6 · Hunspell 1.7 · libsoup 3

Sur Arch Linux ou CachyOS, utilisez la commande ci-dessous. Passez le paquet Rust si vous utilisez déjà rustup.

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

Ouvrez l'application depuis le menu de bureau. L'installateur ajoute les ressources de lancement, d'icône et d'éditeur à votre profil utilisateur. Les composants web sont déjà construits.

`~/.local/bin/helion-notes`

<a name="package"></a>

### Paquet précompilé

Installez les bibliothèques d'exécution énumérées ci-dessus. Extraire l'archive et lancer l'installateur dans le dossier d'application. Seul le paquet préconstruit contient l'exécutable.

CachyOS x86-64 · `cd HelionNotes` → `./instalar.sh`

Pour mettre à jour depuis la source, fermez l'application, sauvegardez vos données et exécutez les commandes suivantes.

```bash
git pull --ff-only
cargo build --release --locked
cp "${CARGO_TARGET_DIR:-target}/release/helion-notes" ./helion-notes
./instalar.sh
```

<a name="language"></a>

## Langue et orthographe

L’anglais est la langue par défaut. Utilisez le bouton de la barre supérieure pour choisir parmi les quatorze langues énumérées ci-dessus. Appliquer la modification et redémarrer l'application. Vos notes restent inchangées.

**Paramètres → Général** → Langue de l’interface → Appliquer

**Paramètres → Général** → Vérifier l’orthographe → Langue de rédaction

La langue d'écriture change immédiatement et est indépendante de l'interface. Faites un clic droit sur un mot souligné pour le corriger, ignorez-le temporairement ou ajoutez-le à votre dictionnaire.

Le vérificateur d'orthographe hors ligne saute le code, les liens et les adresses e-mail. Il vérifie le corps de la note pour l'orthographe.

Installez les dictionnaires dont vous avez besoin. Vous pouvez utiliser des dictionnaires système ou ceux inclus avec SEULEMENTOFFICE. Pour d'autres langues, mettez les deux fichiers de dictionnaire UTF-8 dans le dossier ci-dessous et redémarrez.

Hunspell 1.7 · Debian `libhunspell-dev` · `~/.local/share/helion-notes/dictionaries/` → `es_ES.aff` + `es_ES.dic`

<a name="start"></a>

## Premiers pas

Exécutez cette commande après l'installation pour explorer une bibliothèque d'échantillons séparée.

```bash
~/.local/bin/helion-ejemplos
```

Essayez la table, la galerie et les vues Kanban dans le premier exemple. Modifier un bloc dans le deuxième exemple pour voir sa source. Lancez l'application normalement pour revenir à vos propres notes.

**Estudio de color** · **Taller de diagramas**

<a name="book"></a>

### Votre premier carnet

1. Choisissez un espace ou créez un espace pour séparer le travail et l'étude.

2. Créez une page, entrez un titre et appuyez sur Entrée. Dans le panneau d'information, assignez un nom de cahier. Les pages avec le même nom de carnet apparaissent ensemble.

3. Saisissez une barre oblique sur une ligne vide pour créer une sous-page ou une carte avec un aperçu. Utilisez le raccourci de page parent pour revenir en arrière.

4. Ouvrez le panneau de style et choisissez une illustration ou une image locale pour la couverture du cahier.

5. Retournez à la bibliothèque et ouvrez vos cahiers. L'application se souvient de votre choix de grille ou de vue de liste.

**Ctrl+N** → Nouvelle page · `/` → Page ou carte · **Alt+↑** → Page mère · **Ctrl+H** → Carnets

**Modifier l’espace**

Rechercher une icône… · Bureau · Droit · Balance · Médecine · Ingénierie · Arts et médias · [Lucide](icons/LICENSE-Lucide)

Cliquez sur le crayon à côté d’un espace pour modifier son nom ou son icône. Avant de supprimer un espace, Helion sauvegarde la bibliothèque localement. Le nom distant reste inchangé.

`antes-eliminar-espacio-*.json`

![Votre premier carnet](docs/cuadernos.png)

<a name="write"></a>

## Rédaction et organisation

Ouvrir les pages dans les onglets, marquer les favoris et afficher les tâches pour l'espace actuel. La barre latérale indique les sous-pages et les titres. La recherche rapide couvre les titres, les cahiers et le contenu de la page.

`[[` → **Enter** · **Ctrl+🖱** · **Ctrl+K**

Tapez deux crochets d'ouverture, choisissez une page et appuyez sur Entrée. Tenez Ctrl et cliquez sur le lien pour l'ouvrir. Les liens survivent aux changements de titre. Seules les sous-pages et les cartes appartiennent à la hiérarchie des pages dans le PDF.

Faites glisser la poignée dans la marge pour déplacer un bloc. Cliquez dessus pour insérer, dupliquer, réorganiser ou supprimer des blocs. Options de formatage avancées vous permettent de transformer un paragraphe en une page ou une carte.

`-` · `1.` · `[]` · `#` · `##` · `###` · `>`

Saisissez un marqueur de liste suivi d'un espace. Appuyez sur Entrée pour continuer la liste ou l'onglet pour changer le niveau. Utilisez un à trois signes de hachage pour les rubriques ou un signe plus grand que pour une citation. Entrez le texte et appuyez sur Entrée.

Sélectionnez le texte pour afficher la barre d'outils flottante. Utilisez le panneau de droite pour ajuster l'alignement, l'indentation, la couleur du texte et la mise en valeur. Les décorations de paragraphe ont leurs propres couleurs.

Focus · Bloc · Cadre · Ligne

Choisissez une interface claire ou sombre ou suivez le thème système. Chaque page a sa propre police, espacement et arrière-plan. Choisissez parmi douze thèmes ou enregistrez votre propre combinaison de papier, bordure, texte et couleurs de fond.

Faites glisser la couverture pour ajuster la récolte. Zoom va de 100% à 250%.

![Rédaction et organisation](docs/decoraciones.png)

![Tableaux, collections et contenu technique](docs/kanban.png)

<a name="tools"></a>

### Tableaux, collections et contenu technique

- **Tableau · TSV** — Modifier les cellules, trier les colonnes, déplacer les lignes et coller les données tabulaires de Calc. Les tableaux supportent jusqu'à 200 lignes et 24 colonnes de texte sans tableur.

- **Collection · Kanban** — Changez entre table, galerie et vues Kanban des mêmes enregistrements. Faites glisser les cartes entre les colonnes pour changer leur statut.

- **Code · GtkSourceView** — Utilisez les numéros de ligne, l'indentation automatique et la mise en surbrillance syntaxique.

- **Graphviz · Mermaid** — Créez des diagrammes simples et exportez-les en SVG ou modifiez les diagrammes de Sirène.

- **Mathématiques · TeX / MathJax** — Aperçu des expressions mathématiques. Les documents LaTeX complets ne sont pas pris en charge.

- **Tableau blanc · Excalidraw** — Gardez le dessin modifiable à côté de son aperçu.

- **Images et fichiers · PNG, JPEG, `.mmd`, `.mermaid`, `.tex`, `.excalidraw`** — Importer des images ou des fichiers sources modifiables jusqu'à 32 Mio.

Les éditeurs web fonctionnent localement. Enregistrer le bloc pour rafraîchir son aperçu. Les photos sont stockées en images PNG d'une taille maximale de 1600 × 1200 pixels. Gardez les originaux pour une résolution complète.

<a name="study"></a>

## Étude

<a name="cards"></a>

### Fiches et répétition espacée

Ouvrez une page et créez une question et une réponse. Vous pouvez d'abord sélectionner le texte pour l'utiliser comme réponse. Les cartes sont liées à leur page source et regroupées par espace. Vous pouvez les modifier ou les supprimer plus tard.

Révélez la réponse et notez à quel point il était difficile de se souvenir. Le premier examen utilise les intervalles ci-dessous. Les intervalles ultérieurs dépendent de votre cote précédente. Les progrès sont enregistrés localement et l'examen fonctionne sans AI.

Encore | Difficile | Bien | Facile
--- | --- | --- | ---
10 min | 24 h | 48 h | 96 h

<a name="ai"></a>

### Assistant d’étude et de rédaction

1. Ouvrez l'assistant à partir de la barre d'outils de sélection ou du panneau d'étude.

2. Choisissez une sélection, une page ou un cahier. Demander un résumé, un aperçu, des questions, des cartes flash, de l'aide écrite ou une tâche personnalisée.

3. Examiner les sources avant d'envoyer. Réduire la portée si vous dépassez 50 000 caractères.

4. Vérifiez la réponse et les citations. Modifier le résultat avant de le sauvegarder.

Une nouvelle note renvoie aux sources. Remplacer une sélection enregistre d'abord une version et insère un texte clair. Pour enregistrer des cartes flash, posez une question et répondez à chaque ligne séparée par une barre verticale.

> [!IMPORTANT]
> L'envoi de sources partage leur texte avec le fournisseur choisi même si l'espace n'est pas partagé via MCP. Les images et les pages supprimées sont exclues. Modifier la tâche, la portée ou le fournisseur efface l'ébauche.

<a name="export"></a>

## Exportation

- **PDF · Ctrl+P** — Exportez la page actuelle avec ses sous-pages et ses cartes visibles dans l'ordre. Le document comprend la couverture optionnelle, texte sélectionnable, décorations, images, tableaux et prévisualisations.

- **HTML** — Exportez juste la page actuelle avec formatage de base, tables, décorations et prévisualisations statiques. Les pages de couverture et les pages pour enfants sont exclues.

Les fichiers PDF sont générés localement sur les pages blanches A4. Les documents contenant des sous-pages comprennent un index cliquable, des signets imbriqués et des liens vers l'index ou la page parent. Ouvrez une sous-page pour exporter juste cette branche.

<a name="sync"></a>

## Nextcloud

1. **Paramètres → Général** → **Nextcloud**

2. Choisissez un dossier synchronisé par le client du bureau ou collez l'adresse HTTPS d'un dossier WebDAV existant. GNOME gère l'authentification via GVfs. Gardez les lettres de créances hors de l'adresse.

3. Synchronisez maintenant. Sur le deuxième ordinateur, créez un espace vide avec le même nom, choisissez le même dossier et synchronisez à nouveau.

4. La synchronisation automatique vérifie les modifications au démarrage, après les modifications et chaque minute pendant que l'application est ouverte. Retournez à la bibliothèque pour appliquer les téléchargements.

`Helion-<espacio>.json`

Chaque espace contient un fichier contenant des pages, des poubelles, des images intégrées et des blocs modifiables. Les couvertures externes, les cartes flash, l'historique local, les paramètres de bureau et les permissions MCP sont exclus.

Les conflits s'arrêtent automatiquement pour cet espace. Synchronisez manuellement pour comparer les pages. Téléchargez une copie ou choisissez la version de l'espace entier à conserver. L'autre version va dans un espace local séparé. Les modifications simultanées ne sont pas fusionnées.

<a name="chat"></a>

## Discussion et agents

Choisissez un fournisseur pour discuter, joindre la page actuelle en texte ou demander un espace partagé. Les 16 000 derniers caractères de conversation fournissent un contexte même lorsque vous changez de mode. Effacer la conversation pour recommencer.

- **Codex · `codex exec`** — Utilise la session de ligne de commande locale en mode lecture seule temporaire avec accès shell et recherche web désactivée.

- **Kiro Crew · `kirocrew chat -m -`** — Utilise la session, les outils et les permissions de l'agent installé.

- **Claude Desktop · Antigravity · Cursor** — Copiez le message et ouvrez le client. Coller et revoir le message avant de l'envoyer. Recollez la réponse dans l'assistant pour la modifier.

- **Hermes Agent · `http://127.0.0.1:8642/v1` · `hermes-agent`** — Démarrez le serveur API et vérifiez l'adresse et le modèle par défaut.

- **DeepSeek · `DEEPSEEK_API_KEY`** — Saisissez une clé API ou utilisez la variable d'environnement. Des frais peuvent s'appliquer.

- **Personnalisé · Chat Completions** — Saisissez l'adresse de base, le modèle et la clé optionnelle. Utilisez HTTPS pour les connexions à distance.

Les clés entrées dans la fenêtre sont rejetées lorsque vous fermez ou changez de fournisseur. Seule l'adresse et le modèle sont enregistrés. Le serveur doit prendre en charge les appels d'outils ou avoir sa propre connexion MCP pour utiliser des outils.

<a name="mcp"></a>

### Serveur MCP en lecture seule

Les deux outils utilisent l'entrée et la sortie standard. Ils excluent les pages supprimées et renvoient le texte sans données d'image.

`helion_search` · `helion_read` · **Paramètres → Chat et agents** → **Partagez cet espace via MCP**

Passez en revue le script avant de l'exécuter après l'installation. Il modifie la configuration des clients détectés. Redémarrez ces clients après.

Python 3 · [`./conectar-agentes.py`](conectar-agentes.py) · Codex, Claude Desktop, Cursor, Antigravity, Kiro

Pour la configuration manuelle, remplacez le chemin d'exemple par votre chemin absolu exécutable et adaptez les paramètres à votre client.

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
> Activer le partage uniquement pour les espaces que vous voulez lire aux agents. Les clients externes peuvent interroger tous les espaces activés. L'arrêt du partage empêche les demandes futures. Le contenu précédemment partagé peut demeurer dans l'historique de l'agent. Ces autorisations ne s'appliquent qu'aux outils fournis par cette application.

<a name="data"></a>

## Données et récupération

Tous les espaces partagent une bibliothèque locale. Fermez l'application et copiez le dossier de données entier sur un autre appareil. Sauvegarder les images de couverture externe séparément parce qu'elles sont référencées par chemin. L'application ne chiffre pas ces fichiers. Entreposez vos sauvegardes dans un endroit privé.

`${XDG_DATA_HOME:-$HOME/.local/share}/helion-notes/`

- **`documentos.json`** — Espaces, pages, blocs, images intégrées et prévisualisations.

- **`recuperacion.json`** — Copie de récupération locale offerte lorsque le fichier principal est manquant ou endommagé.

- **`versiones/`** — Jusqu'à 30 versions automatiques et manuelles par page.

- **`fichas.json`** — Questions, réponses et dates d'examen. Les cartes des pages supprimées peuvent rester.

- **`antes-nextcloud-*`** — Copies locales faites avant l'importation de Nextcloud.

- **`words/`** — Dictionnaires personnels pour chaque langue d'écriture.

- **`~/.config/helion-notes/language.json`** — Langue d'interface et préférences orthographiques.

Enregistrer une version dans le panneau d'information. Dans l'historique de la version, choisissez une date pour ouvrir une copie ou restaurer le contenu et le design précédents. La page reste dans son emplacement actuel.

<a name="shortcuts"></a>

## Raccourcis clavier

Action | Touches
--- | ---
Nouvelle page · Enregistrer · Documents | Ctrl+N · Ctrl+S · Ctrl+H
Rechercher une note · Ouvrir la page | Ctrl+F · Ctrl+K
Documents · Format | Ctrl+L · Ctrl+R
Suivant · Précédent · Fermer l’onglet | Ctrl+Tab · Ctrl+Shift+Tab · Ctrl+W
Page mère | Alt+↑
Insérer | Ctrl+Space · `/`
Page de lien · Ouvrir la page | `[[` · Ctrl+🖱
Gras · Italique · Sous-titre | Ctrl+B · Ctrl+I · Ctrl+U
Augmenter le tiret · Diminution du tiret | Tab · Shift+Tab
Tâche | Ctrl+Enter
Déplacer le bloc vers le haut · Déplacer le bloc vers le bas | Alt+Shift+↑ · Alt+Shift+↓
Annuler · Refaire | Ctrl+Z · Ctrl+Y
Exporter vers le PDF | Ctrl+P

<a name="dev"></a>

## Développement

Exécutez les vérifications de formatage, les tests et l'application d'échantillon à partir de la racine du projet.

```bash
cargo fmt --check
cargo test --locked
HELION_EJEMPLOS=1 cargo run --locked
```

Installez uniquement Node.js et npm si vous voulez reconstruire les composants web.

```bash
cd engines
npm ci
bash prepare.sh
```

[src/](src/) · [engines/](engines/) · [Manuel en espagnol](LEEME.md) · [Licences](engines/licenses/)

## Dépôts

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.fr.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.fr.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.fr.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.fr.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.fr.md) · [Helion Core](vendor/helion-core/)

Comment Helion traite-t-il vos fichiers ? Essayez les exemples. En cas de différence, indiquez la version, votre distribution et les étapes à suivre pour la reproduire avec des données fictives.

[GitHub Issues](https://github.com/exo273/helion-notes/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-notes.svg) · [Sticker](helion-notes-sticker.svg)

## Vérifier la signature

Téléchargez le paquet et son fichier .sigstore.json dans le même dossier. Avant de l’ouvrir, utilisez Cosign 3 avec le nom exact du paquet. Continuez uniquement si vous voyez `Verified OK`.

```sh
file='Helion-Notes-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-notes/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licence

Helion Suite est publiée sous **AGPL-3.0** pour rester libre, y compris dans le cloud. Si vous distribuez une version modifiée, conservez la licence et fournissez le code source correspondant. Si vous la proposez en réseau, offrez gratuitement ce code aux personnes qui interagissent avec elle à distance. Vos documents (XLSX, DOCX, PDF, etc.) restent les vôtres et ne sont pas soumis à l’AGPL du fait de l’utilisation des applications.

*Les composants tiers conservent leurs licences d’origine.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
