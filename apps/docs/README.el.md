<div align="center">
  <img src="helion-docs.svg" width="80" alt="">
  <h1>Helion Docs</h1>
  <p><strong>Έγγραφα · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Λήψη · 1.0.0-rc.58](https://github.com/exo273/helion-docs/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Τι νέο υπάρχει](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-docs/issues) · DOCX · ODT · PDF

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <strong>Ελληνικά</strong> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

Γράψτε αναφορές με στυλ, πίνακες και αλλαγές σελίδας. Επεξεργαστείτε αρχεία DOCX και εξαγάγετέ τα σε PDF. Μπορείτε να δημιουργήσετε και να αποθηκεύσετε αρχεία offline. Συγχρονισμός και εξωτερικές υπηρεσίες απαιτούν πρόσβαση στο δίκτυο.

[Επεξεργάσιμο δείγμα · DOCX](showcase/el/report.docx) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.el.md) · [Αναλυτικός οδηγός (ES)](MANUAL.md) · [Εγκατάσταση](#install) · [Μεταγλώττιση και δοκιμές](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/el/dark/docs.webp">
  <img src="showcase/el/light/docs.webp" width="100%" alt="Ετήσια έκθεση με πωλήσεις ανά περιοχή και γράφημα στηλών">
</picture>

## Επεξεργάσιμο δείγμα

Ανοίξτε την αναφορά και επιλέξτε διαδοχικά A4, Letter και Legal. Ελέγξτε τις αλλαγές σελίδας στις μικρογραφίες πριν αποθηκεύσετε το PDF.

## Συμβατότητα · Microsoft Word

**DOCX · ODT · PDF** · Δεν υποστηρίζονται δυαδικά DOC και κρυπτογραφημένα έγγραφα.

[DOCX](Tablas.docx) · [PDF](Tablas.pdf) · [Revision.docx](Revision.docx) · [Revision.pdf](Revision.pdf) (ES)

## Helion Core

Επιλέξτε ένα πρότυπο ή ανοίξτε ένα πρόσφατο αρχείο. Οι εφαρμογές μοιράζονται τις ρυθμίσεις εκκίνησης και εκτύπωσης.

**Nextcloud** · WebDAV / HTTPS

**MCP** · Επιλέξτε τι μπορεί να διαβάζει ο βοηθός και ελέγξτε τις προτάσεις του πριν τις εφαρμόσετε. Ο εξωτερικός πάροχος ενδέχεται να λάβει κοινόχρηστα κείμενα και αρχεία. Ελέγξτε πρώτα τα δικαιώματα.

<a name="install"></a>

## Εγκατάσταση

Υποψήφια έκδοση. Εργαστείτε με αντίγραφα των αρχείων σας.

**AppImage** · Επιτρέψτε την εκτέλεση στις ιδιότητες του αρχείου και ανοίξτε το με διπλό κλικ.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.58-x86_64.flatpak
```

Το GNOME 51 εγκαθίσταται χωριστά αν απαιτείται. Η απομόνωση μπορεί να περιορίσει τους τοπικούς βοηθούς και τους κοινόχρηστους φακέλους. Αν λάβατε αρχείο TAR, αποσυμπιέστε το πρώτα.

<a name="build"></a>

## Μεταγλώττιση και δοκιμές

[Helion Core](vendor/helion-core/) · `vendor/helion-core`

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Cairo · Pango · Hunspell · libsoup 3

```sh
git clone https://github.com/exo273/helion-docs.git
cd helion-docs
cargo build --release --locked
cargo test --locked
```

[Αναλυτικός οδηγός (ES)](MANUAL.md) · [ATAJOS.md](ATAJOS.md) · [VALIDACION.md](VALIDACION.md) · [RENDIMIENTO.md](RENDIMIENTO.md) · [ROADMAP.md](ROADMAP.md)

## Αποθετήρια

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.el.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.el.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.el.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.el.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.el.md) · [Helion Core](vendor/helion-core/)

Πώς χειρίζεται το Helion τα αρχεία σας; Δοκιμάστε πρώτα τα παραδείγματα. Αν δείτε διαφορές, αναφέρετε την έκδοση, τη διανομή και τα βήματα αναπαραγωγής με πλασματικά δεδομένα.

[GitHub Issues](https://github.com/exo273/helion-docs/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-docs.svg) · [Sticker](helion-docs-sticker.svg)

## Επαλήθευση υπογραφής

Αποθηκεύστε το πακέτο και το αντίστοιχο αρχείο .sigstore.json στον ίδιο φάκελο. Πριν το ανοίξετε, εκτελέστε το Cosign 3 με το ακριβές όνομα του πακέτου. Συνεχίστε μόνο αν εμφανιστεί `Verified OK`.

```sh
file='Helion-Docs-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-docs/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Άδεια χρήσης

Το Helion Suite διατίθεται με **AGPL-3.0** για να παραμείνει ελεύθερο και στο cloud. Αν διανέμετε τροποποιημένη έκδοση, διατηρήστε την άδεια και διαθέστε τον αντίστοιχο πηγαίο κώδικα. Αν την παρέχετε ως υπηρεσία δικτύου, προσφέρετε δωρεάν τον κώδικα σε όσους αλληλεπιδρούν μαζί της εξ αποστάσεως. Τα έγγραφά σας (XLSX, DOCX, PDF κ.λπ.) παραμένουν δικά σας και η χρήση των εφαρμογών δεν τα υπάγει στην AGPL.

*Τα στοιχεία τρίτων διατηρούν τις αρχικές τους άδειες.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
