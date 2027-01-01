<div align="center">
  <img src="helion-slides.svg" width="80" alt="">
  <h1>Helion Slides</h1>
  <p><strong>Παρουσιάσεις · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Λήψη · 1.0.0-rc.58](https://github.com/exo273/helion-slides/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Τι νέο υπάρχει](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-slides/issues) · MSLIDE · PPTX · ODP

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <strong>Ελληνικά</strong> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

Παρουσιάστε τα αποτελέσματά σας με τρισδιάστατα γραφήματα, μεταβάσεις και σημειώσεις ομιλητή. Ρυθμίστε τα χρώματα και τον φωτισμό στην προεπισκόπηση. Μπορείτε να δημιουργήσετε και να αποθηκεύσετε αρχεία offline. Συγχρονισμός και εξωτερικές υπηρεσίες απαιτούν πρόσβαση στο δίκτυο.

[Επεξεργάσιμο δείγμα · MSLIDE](showcase/el/deck.mslide) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.el.md) · [Αναλυτικός οδηγός (ES)](MANUAL.md) · [Εγκατάσταση](#install) · [Μεταγλώττιση και δοκιμές](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/el/dark/slides.webp">
  <img src="showcase/el/light/slides.webp" width="100%" alt="Τριμηνιαία αποτελέσματα με γραφήματα στηλών και δακτυλίου">
</picture>

## Επεξεργάσιμο δείγμα

Ξεκινήστε με ένα υπόδειγμα διαφανειών, οργανώστε τα αντικείμενα σε επίπεδα και κάντε πρόβα με τις σημειώσεις ομιλητή. Αποθηκεύστε ένα αντίγραφο σε PPTX ή ODP και ελέγξτε το αποτέλεσμα.

### Δώσε βάθος στα δεδομένα

Ρύθμισε τη γωνία, τη στρογγύλευση και τη διαφάνεια. Δες το εφέ του θαμπού γυαλιού πριν αποθηκεύσεις.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/el/dark/materials.webp">
  <img src="showcase/el/light/materials.webp" width="100%" alt="Επεξεργασία γραφημάτων 3D με προεπισκόπηση">
</picture>

## Συμβατότητα · Microsoft PowerPoint

**MSLIDE · PPTX · ODP** · Κρατήστε το MSLIDE για τα υλικά και το υπόδειγμα διαφανειών.

[Cristal.mslide](assets/Cristal.mslide) · [Datos.mslide](assets/Datos.mslide) · [Ensayo.mslide](assets/Ensayo.mslide) (ES)

## Helion Core

Επιλέξτε ένα πρότυπο ή ανοίξτε ένα πρόσφατο αρχείο. Οι εφαρμογές μοιράζονται τις ρυθμίσεις εκκίνησης και εκτύπωσης.

**Nextcloud** · WebDAV / HTTPS

**MCP** · Επιλέξτε τι μπορεί να διαβάζει ο βοηθός και ελέγξτε τις προτάσεις του πριν τις εφαρμόσετε. Ο εξωτερικός πάροχος ενδέχεται να λάβει κοινόχρηστα κείμενα και αρχεία. Ελέγξτε πρώτα τα δικαιώματα.

<a name="install"></a>

## Εγκατάσταση

Υποψήφια έκδοση. Εργαστείτε με αντίγραφα των αρχείων σας.

**AppImage** · Επιτρέψτε την εκτέλεση στις ιδιότητες του αρχείου και ανοίξτε το με διπλό κλικ.

**Flatpak** · Helion Slides · GNOME 51

```sh
flatpak install --user ./Helion-Slides-1.0.0-rc.58-x86_64.flatpak
```

Το GNOME 51 εγκαθίσταται χωριστά αν απαιτείται. Η απομόνωση μπορεί να περιορίσει τους τοπικούς βοηθούς και τους κοινόχρηστους φακέλους. Αν λάβατε αρχείο TAR, αποσυμπιέστε το πρώτα.

<a name="build"></a>

## Μεταγλώττιση και δοκιμές

[Helion Core](vendor/helion-core/) · `vendor/helion-core`

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.12 · WebKitGTK 6.0 · GStreamer · libadwaita ≥ 1.5 · Cairo · Pango · Hunspell · libsoup 3

```sh
git clone https://github.com/exo273/helion-slides.git
cd helion-slides
cargo build --release --locked
cargo test --locked
```

[Αναλυτικός οδηγός (ES)](MANUAL.md) · [COMPATIBILIDAD.md](COMPATIBILIDAD.md) · [RESPALDO.md](RESPALDO.md) · [ROADMAP.md](ROADMAP.md)

## Αποθετήρια

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.el.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.el.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.el.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.el.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.el.md) · [Helion Core](vendor/helion-core/)

Πώς χειρίζεται το Helion τα αρχεία σας; Δοκιμάστε πρώτα τα παραδείγματα. Αν δείτε διαφορές, αναφέρετε την έκδοση, τη διανομή και τα βήματα αναπαραγωγής με πλασματικά δεδομένα.

[GitHub Issues](https://github.com/exo273/helion-slides/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-slides.svg) · [Sticker](helion-slides-sticker.svg)

## Επαλήθευση υπογραφής

Αποθηκεύστε το πακέτο και το αντίστοιχο αρχείο .sigstore.json στον ίδιο φάκελο. Πριν το ανοίξετε, εκτελέστε το Cosign 3 με το ακριβές όνομα του πακέτου. Συνεχίστε μόνο αν εμφανιστεί `Verified OK`.

```sh
file='Helion-Slides-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-slides/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Άδεια χρήσης

Το Helion Suite διατίθεται με **AGPL-3.0** για να παραμείνει ελεύθερο και στο cloud. Αν διανέμετε τροποποιημένη έκδοση, διατηρήστε την άδεια και διαθέστε τον αντίστοιχο πηγαίο κώδικα. Αν την παρέχετε ως υπηρεσία δικτύου, προσφέρετε δωρεάν τον κώδικα σε όσους αλληλεπιδρούν μαζί της εξ αποστάσεως. Τα έγγραφά σας (XLSX, DOCX, PDF κ.λπ.) παραμένουν δικά σας και η χρήση των εφαρμογών δεν τα υπάγει στην AGPL.

*Τα στοιχεία τρίτων διατηρούν τις αρχικές τους άδειες.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
