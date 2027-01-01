<div align="center">
  <img src="helion-sheets.svg" width="88" alt="">
  <h1>Helion Sheets</h1>
  <p><strong>Un tableur natif pour Linux</strong><br>1.0 RC58 · Linux · Rust · GTK 4 · libadwaita</p>
  <p><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <strong>Français</strong> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>
  <p><a href="#start">Installation</a> · <a href="#excel">Compatibilité avec Excel</a> · <a href="#bench">Performances</a> · <a href="MANUAL.md">Guide (ES)</a></p>
</div>

**[Télécharger · 1.0.0-rc.58](https://github.com/exo273/helion-sheets/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Nouveautés](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-sheets/issues) · XLSX · ODS · CSV

Version candidate. Travaillez sur des copies de vos fichiers.

Ouvrez vos classeurs Excel sous Linux et créez des rapports avec le moteur [IronCalc](https://github.com/ironcalc/IronCalc) et le ruban compact de la suite Helion.

![Helion Sheets — Fonctionnalités](editor.png)

## Fonctionnalités

- Modifiez une cellule avec F2, recopiez des plages, appliquez des formats et vérifiez les erreurs et les liens. Alt+↓ ouvre les filtres et les listes de validation.
- Regroupez les dates et les heures, ajoutez des champs calculés et reliez plusieurs tableaux croisés dynamiques par des segments et des chronologies. Les plages sources peuvent s’étendre avec les données.
- Ouvrez les fichiers XLSX, XLSM, CSV et TSV. Enregistrez une copie XLSX ou exportez en CSV ou PDF. Alt+F8 affiche le code VBA et VBScript sans l’exécuter. Les copies XLSX perdent les macros.
- Helion Core synchronise les fichiers avec Nextcloud et relie les agents par chat ou MCP. Les données partagées peuvent inclure les lignes filtrées.

**Exemples** · [Ventas.xlsx](Ventas.xlsx) · [Pedidos.xlsx](Pedidos.xlsx) · [Resumen.xlsx](Resumen.xlsx) · [Presupuesto.xlsx](Presupuesto.xlsx)

Dans **Ventas.xlsx**, passez D3 de 6 à 10. F3 passe de 450 à 750 et les deux graphiques se mettent à jour. Ctrl+Z annule la modification.

**Guide en espagnol** · [Raccourcis clavier](MANUAL.md#teclado) · [Récupération automatique](MANUAL.md#apertura-y-recuperación) · [Impression et PDF](MANUAL.md#impresión-y-pdf) · [Agents et Nextcloud](MANUAL.md#helion-core)

<details>
<summary>Voir les tableaux croisés, les graphiques, l’impression et les macros</summary>

![Regroupez les dates et les heures, ajoutez des champs calculés et reliez plusieurs tableaux croisés dynamiques par des segments et des chronologies](dinamica.png)
![Exemples — Ventas](grafico.png)
![PDF](impresion.png)
![VBA](macros.png)

</details>

<a name="excel"></a>

## Compatibilité avec Excel

| Test | Résultat |
| --- | ---: |
| Fonctions testées localement | 509 / 524 (97,14 %) |
| Formules concordantes · détection automatique, 15 classeurs | 25 319 / 25 319 |
| Virgule imposée · 14 classeurs publics | 8 659 / 8 670 |
| 33 prévisions ETS · écart absolu moyen en % / maximum | 0,6925 % / 3,3458 % |

Comparaison avec les valeurs enregistrées à l’ouverture et après réouverture. La couverture du catalogue ne mesure pas la parité globale. Quinze fonctions nécessitent des services supplémentaires. ETS reste approximatif. Excel pour le web a conservé les sept sous-totaux et le total de 4 520.

[Excel · ETS · VBA (ES)](COMPATIBILITY.md) · [524 (EN / ES)](COMPATIBILITY.md#índice-de-funciones-del-motor)

<a name="bench"></a>

## Performances

100 004 cellules et 25 000 multiplications. Dix essais après préchauffage, hors interface et accès disque. Excel n’a pas été chronométré. F9 mesure le recalcul.

| Opération | Médiane (ms) | Min – Max (ms) |
| --- | ---: | ---: |
| Import CSV et calcul | **346,71** | 339,30 – 359,61 |
| Nouveau calcul sans modification | **10,90** | 10,85 – 11,34 |
| Instantané en mémoire | **12,94** | 12,29 – 14,67 |
| Réouverture XLSX en mémoire | **884,25** | 867,35 – 901,81 |

[RC23.2 · CSV · 10 essais](benchmarks/rc23.2.csv) · [files::tests::large_import](src/files.rs) · [Rust 1.101.0 · x86_64 · Xeon E5-2650 v2](BENCHMARKS.md)

<a name="start"></a>

## Installation

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Pango · Cairo · libsoup 3 · [Helion Core](vendor/helion-core/)

```sh
git clone https://github.com/exo273/helion-sheets.git
cd helion-sheets
export CARGO_NET_GIT_FETCH_WITH_CLI=true
cargo test --locked
cargo build --release --locked
./target/release/helion-sheets --install
```

Choisissez parmi 14 langues dans **Affichage → Langue**, puis redémarrez Sheets. L’anglais est la langue par défaut.

[Helion Core](vendor/helion-core/) · [Docs](https://github.com/exo273/helion-docs) · [Slides](https://github.com/exo273/helion-slides) · [Notes](https://github.com/exo273/helion-notes)

[Guide (ES)](MANUAL.md) · [Roadmap](ROADMAP.md) · [Git](CONTRIBUTING.md) · [SVG](helion-sheets.svg) · [Sticker](helion-sheets-sticker.svg)

## Vérifier la signature

Téléchargez le paquet et son fichier .sigstore.json dans le même dossier. Avant de l’ouvrir, utilisez Cosign 3 avec le nom exact du paquet. Continuez uniquement si vous voyez `Verified OK`.

```sh
file='Helion-Sheets-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-sheets/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licence

Helion Suite est publiée sous **AGPL-3.0** pour rester libre, y compris dans le cloud. Si vous distribuez une version modifiée, conservez la licence et fournissez le code source correspondant. Si vous la proposez en réseau, offrez gratuitement ce code aux personnes qui interagissent avec elle à distance. Vos documents (XLSX, DOCX, PDF, etc.) restent les vôtres et ne sont pas soumis à l’AGPL du fait de l’utilisation des applications.

*Les composants tiers conservent leurs licences d’origine. Helion Sheets utilise IronCalc sous MIT ou Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
