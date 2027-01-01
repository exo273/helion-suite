<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <strong>Ελληνικά</strong> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

![Helion Suite · Το γραφείο σου στο Linux.](assets/el/cover.png)

# Helion Suite

**[Λήψη · 1.0.0-rc.53](https://github.com/exo273/helion-suite/releases/tag/v1.0.0-rc.53)** · [Changelog](CHANGELOG.md) · [Τι νέο υπάρχει](docs/WHATS_NEW.md) · [OpenDocument · RC16 → RC58](docs/OPENDOCUMENT.md) · [CLI](docs/CLI.md) · [Issues](https://github.com/exo273/helion-suite/issues) · Linux x86_64 · ARM64 (QEMU) · OpenDocument (ODT, ODS, ODP)

Γράψτε έγγραφα, αναλύστε δεδομένα, δημιουργήστε παρουσιάσεις και κρατήστε σημειώσεις. Τέσσερις ιθαγενείς εφαρμογές που λειτουργούν εκτός σύνδεσης.

**Linux x86_64 · Rust · GTK 4 · libadwaita · AppImage · Flatpak**

[Ανακοίνωση](docs/ANNOUNCEMENT.el.md) · [Εγκατάσταση](#install) · [Επιδόσεις](#bench) · [Αποθετήρια](#repos)

## Εφαρμογές

| Helion | Συμβατότητα | RC | Επεξεργάσιμο δείγμα |
| --- | --- | --- | --- |
| <img src="assets/icons/docs.svg" width="22" alt=""> [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.el.md) | DOCX · PDF | 1.0.0-rc.53 | [DOCX](examples/el/report.docx) |
| <img src="assets/icons/sheets.svg" width="22" alt=""> [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.el.md) | XLSX · CSV | 1.0.0-rc.53 | [XLSX](examples/el/sales.xlsx) |
| <img src="assets/icons/slides.svg" width="22" alt=""> [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.el.md) | MSLIDE · PPTX · ODP | 1.0.0-rc.53 | [MSLIDE](examples/el/deck.mslide) |
| <img src="assets/icons/notes.svg" width="22" alt=""> [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.el.md) | Markdown · PDF | 1.0.0-rc.53 | [MD](examples/el/notes.md) |

### Docs · Έγγραφα

Γράψτε αναφορές με στυλ, πίνακες και αλλαγές σελίδας. Επεξεργαστείτε αρχεία DOCX και εξαγάγετέ τα σε PDF. Ανοίξτε την αναφορά και επιλέξτε διαδοχικά A4, Letter και Legal. Ελέγξτε τις αλλαγές σελίδας στις μικρογραφίες πριν αποθηκεύσετε το PDF.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/el/dark/docs.webp">
  <img src="assets/el/light/docs.webp" width="100%" alt="Ετήσια έκθεση με πωλήσεις ανά περιοχή και γράφημα στηλών">
</picture>


### Sheets · Λογιστικά φύλλα

Συγκρίνετε ποσά με ράβδους δεδομένων στα κελιά. Αναλύστε παραγγελίες με φίλτρα, τύπους και συγκεντρωτικούς πίνακες. Με δείγμα πωλήσεων από 16 τρίμηνα, το Sheets προβλέπει τα επόμενα τέσσερα με τη συνάρτηση FORECAST.ETS.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/el/dark/sheets.webp">
  <img src="assets/el/light/sheets.webp" width="100%" alt="Παραγγελίες με γραφήματα στηλών, γραμμής και δακτυλίου ανά περιοχή">
</picture>


### Slides · Παρουσιάσεις

Παρουσιάστε τα αποτελέσματά σας με τρισδιάστατα γραφήματα, μεταβάσεις και σημειώσεις ομιλητή. Ρυθμίστε τα χρώματα και τον φωτισμό στην προεπισκόπηση. Ξεκινήστε με ένα υπόδειγμα διαφανειών, οργανώστε τα αντικείμενα σε επίπεδα και κάντε πρόβα με τις σημειώσεις ομιλητή. Αποθηκεύστε ένα αντίγραφο σε PPTX ή ODP και ελέγξτε το αποτέλεσμα.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/el/dark/slides.webp">
  <img src="assets/el/light/slides.webp" width="100%" alt="Τριμηνιαία αποτελέσματα με γραφήματα στηλών και δακτυλίου">
</picture>

[Δώσε βάθος στα δεδομένα](assets/el/light/materials.webp) · [3D](assets/el/dark/materials.webp)


### Notes · Σημειώσεις

Οργανώστε σημειώσεις, συνδέστε σελίδες και δημιουργήστε κάρτες flash. Προσδιορίστε κάθε σημειωματάριο από το εξώφυλλο του. Επιλέξτε ένα φάκελο κατά την αποθήκευση. Τα σημειωματάρια αποθηκεύονται τοπικά με προαιρετικό συγχρονισμό μέσω Nextcloud.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/el/dark/notes.webp">
  <img src="assets/el/light/notes.webp" width="100%" alt="Σημειωματάρια με εικονογραφημένα καλύμματα">
</picture>

## Helion Core

- **Docs · Sheets · Slides** — Επιλέξτε ένα πρότυπο ή ανοίξτε ένα πρόσφατο αρχείο. Οι εφαρμογές μοιράζονται τις ρυθμίσεις εκκίνησης και εκτύπωσης.
- **Nextcloud** — Συνδέστε έναν συγχρονισμένο φάκελο ή τον εξυπηρετητή WebDAV σας. Μπορείτε επίσης να συγχρονίσετε ολόκληρα σημειωματάρια.
- **MCP** — Επιλέξτε τι μπορεί να διαβάζει ο βοηθός και ελέγξτε τις προτάσεις του πριν τις εφαρμόσετε. Ο εξωτερικός πάροχος ενδέχεται να λάβει κοινόχρηστα κείμενα και αρχεία. Ελέγξτε πρώτα τα δικαιώματα.

<a name="install"></a>

## Εγκατάσταση

Υποψήφια έκδοση. Εργαστείτε με αντίγραφα των αρχείων σας.

**AppImage** · Επιτρέψτε την εκτέλεση στις ιδιότητες του αρχείου και ανοίξτε το με διπλό κλικ.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.53-x86_64.flatpak
```

Το GNOME 51 εγκαθίσταται χωριστά αν απαιτείται. Η απομόνωση μπορεί να περιορίσει τους τοπικούς βοηθούς και τους κοινόχρηστους φακέλους. Αν λάβατε αρχείο TAR, αποσυμπιέστε το πρώτα.

### Συμβατότητα

Μπορείτε να ανοίξετε τα αρχεία DOCX, XLSX και PPTX. Η προηγμένη μορφοποίηση μπορεί να διαφέρει. Ελέγξτε ένα αντίγραφο πριν από την κοινή χρήση.

- **Docs** — Δεν υποστηρίζονται δυαδικά DOC και κρυπτογραφημένα έγγραφα.
- **Sheets** — Ελέγξτε μακροεντολές, εξωτερικές συνδέσεις και προβλέψεις ETS με τα αρχικά δεδομένα.
- **Slides** — Κρατήστε το MSLIDE για τα υλικά και το υπόδειγμα διαφανειών.
- **Notes** — Το αρχείο Notes περιέχει το κείμενο σε Markdown χωρίς εξώφυλλα.

<a name="bench"></a>

## Επιδόσεις

Διάμεσος 5 εκκινήσεων με νέο προφίλ και ενεργή κρυφή μνήμη. Ορατό παράθυρο στο Xvfb και μνήμη κύριας διεργασίας ένα δευτερόλεπτο μετά. Εγγενές εκτελέσιμο χωρίς πακέτο.

Linux x86_64 · Xeon E5-2650 v2 · GTK Cairo

| Helion | Εκκίνηση | RSS | Επεξεργάσιμο δείγμα |
| --- | ---: | ---: | ---: |
| Docs | 318 ms | 174 MiB | DOCX · 390 ms |
| Sheets | 287 ms | 169 MiB | XLSX · 308 ms |
| Slides | 327 ms | 192 MiB | MSLIDE · 474 ms |
| Notes | 556 ms | 215 MiB | — |

[Εκκίνηση · CSV](docs/startup.csv) · [Sheets RC 23.2 · CSV](docs/helion-sheets-rc23.2.csv)

<a name="repos"></a>

## Αποθετήρια

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.el.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.el.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.el.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.el.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.el.md) · [Helion Core](https://github.com/exo273/helion-docs/tree/main/vendor/helion-core) · [gethelion.app](https://gethelion.app)

Πώς χειρίζεται το Helion τα αρχεία σας; Δοκιμάστε πρώτα τα παραδείγματα. Αν δείτε διαφορές, αναφέρετε την έκδοση, τη διανομή και τα βήματα αναπαραγωγής με πλασματικά δεδομένα.

## Επαλήθευση υπογραφής

Αποθηκεύστε το πακέτο και το αντίστοιχο αρχείο .sigstore.json στον ίδιο φάκελο. Πριν το ανοίξετε, εκτελέστε το Cosign 3 με το ακριβές όνομα του πακέτου. Συνεχίστε μόνο αν εμφανιστεί `Verified OK`.

```sh
file='Helion-Docs-1.0.0-rc.53-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-suite/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Άδεια χρήσης

Το Helion Suite διατίθεται με **AGPL-3.0** για να παραμείνει ελεύθερο και στο cloud. Αν διανέμετε τροποποιημένη έκδοση, διατηρήστε την άδεια και διαθέστε τον αντίστοιχο πηγαίο κώδικα. Αν την παρέχετε ως υπηρεσία δικτύου, προσφέρετε δωρεάν τον κώδικα σε όσους αλληλεπιδρούν μαζί της εξ αποστάσεως. Τα έγγραφά σας (XLSX, DOCX, PDF κ.λπ.) παραμένουν δικά σας και η χρήση των εφαρμογών δεν τα υπάγει στην AGPL.

*Τα στοιχεία τρίτων διατηρούν τις αρχικές τους άδειες. Το Helion Sheets χρησιμοποιεί το IronCalc με MIT ή Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
