<div align="center">
  <img src="helion-sheets.svg" width="88" alt="">
  <h1>Helion Sheets</h1>
  <p><strong>Εφαρμογή υπολογιστικών φύλλων για Linux</strong><br>1.0 RC58 · Linux · Rust · GTK 4 · libadwaita</p>
  <p><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <strong>Ελληνικά</strong> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>
  <p><a href="#start">Εγκατάσταση</a> · <a href="#excel">Συμβατότητα με το Excel</a> · <a href="#bench">Επιδόσεις</a> · <a href="MANUAL.md">Οδηγός (ES)</a></p>
</div>

**[Λήψη · 1.0.0-rc.58](https://github.com/exo273/helion-sheets/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Τι νέο υπάρχει](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-sheets/issues) · XLSX · ODS · CSV

Υποψήφια έκδοση. Εργαστείτε με αντίγραφα των αρχείων σας.

Ανοίξτε βιβλία Excel στο Linux και δημιουργήστε αναφορές με το [IronCalc](https://github.com/ironcalc/IronCalc) και τη συμπαγή κορδέλα του Helion.

![Helion Sheets — Δυνατότητες](editor.png)

## Δυνατότητες

- Επεξεργαστείτε κελιά με F2, συμπληρώστε περιοχές, αλλάξτε τη μορφοποίηση και ελέγξτε σφάλματα και συνδέσεις. Το Alt+↓ ανοίγει φίλτρα και λίστες επικύρωσης.
- Ομαδοποιήστε ημερομηνίες και ώρες, προσθέστε υπολογιζόμενα πεδία και συνδέστε συγκεντρωτικούς πίνακες με αναλυτές και λωρίδες χρόνου. Οι περιοχές προέλευσης μπορούν να επεκτείνονται αυτόματα.
- Ανοίξτε XLSX, XLSM, CSV και TSV. Αποθηκεύστε αντίγραφο XLSX ή εξαγάγετε σε CSV και PDF. Το Alt+F8 εμφανίζει VBA και VBScript χωρίς εκτέλεση κώδικα. Τα αντίγραφα XLSX δεν περιέχουν μακροεντολές.
- Το Helion Core συγχρονίζει αρχεία με το Nextcloud και συνδέει βοηθούς μέσω συνομιλίας ή MCP. Τα κοινόχρηστα δεδομένα μπορεί να περιέχουν φιλτραρισμένες γραμμές.

**Παραδείγματα** · [Ventas.xlsx](Ventas.xlsx) · [Pedidos.xlsx](Pedidos.xlsx) · [Resumen.xlsx](Resumen.xlsx) · [Presupuesto.xlsx](Presupuesto.xlsx)

Στο **Ventas.xlsx** αλλάξτε το D3 από 6 σε 10. Το F3 αλλάζει από 450 σε 750 και ενημερώνονται και τα δύο γραφήματα. Το Ctrl+Z αναιρεί την αλλαγή.

**Οδηγός στα ισπανικά** · [Συντομεύσεις πληκτρολογίου](MANUAL.md#teclado) · [Αυτόματη ανάκτηση](MANUAL.md#apertura-y-recuperación) · [Εκτύπωση και PDF](MANUAL.md#impresión-y-pdf) · [Βοηθοί και Nextcloud](MANUAL.md#helion-core)

<details>
<summary>Συγκεντρωτικοί πίνακες, γραφήματα, εκτύπωση και μακροεντολές</summary>

![Ομαδοποιήστε ημερομηνίες και ώρες, προσθέστε υπολογιζόμενα πεδία και συνδέστε συγκεντρωτικούς πίνακες με αναλυτές και λωρίδες χρόνου](dinamica.png)
![Παραδείγματα — Ventas](grafico.png)
![PDF](impresion.png)
![VBA](macros.png)

</details>

<a name="excel"></a>

## Συμβατότητα με το Excel

| Δοκιμή | Αποτέλεσμα |
| --- | ---: |
| Συναρτήσεις με τοπικές δοκιμές | 509 / 524 (97,14 %) |
| Τύποι με ίδια αποτελέσματα · αυτόματη ανίχνευση, 15 αρχεία | 25 319 / 25 319 |
| Υποχρεωτική υποδιαστολή · 14 δημόσια αρχεία | 8 659 / 8 670 |
| 33 προβλέψεις ETS · μέση απόλυτη ποσοστιαία απόκλιση / μέγιστη | 0,6925 % / 3,3458 % |

Σύγκριση με αποθηκευμένες τιμές στο πρώτο και στο επόμενο άνοιγμα. Η κάλυψη του καταλόγου δεν δείχνει συνολική ισοδυναμία. 15 συναρτήσεις απαιτούν επιπλέον υπηρεσίες. Οι προβλέψεις ETS είναι προσεγγιστικές. Το Excel στο web διατήρησε τα επτά μερικά αθροίσματα και το σύνολο 4.520.

[Excel · ETS · VBA (ES)](COMPATIBILITY.md) · [524 (EN / ES)](COMPATIBILITY.md#índice-de-funciones-del-motor)

<a name="bench"></a>

## Επιδόσεις

100.004 κελιά και 25.000 πολλαπλασιασμοί. Δέκα μετρήσεις μετά την προθέρμανση, χωρίς γραφικό περιβάλλον και πρόσβαση στον δίσκο. Δεν χρονομετρήθηκε το Excel. Το F9 μετρά τον επανυπολογισμό.

| Εργασία | Διάμεσος (ms) | Min – Max (ms) |
| --- | ---: | ---: |
| Εισαγωγή CSV και υπολογισμός | **346,71** | 339,30 – 359,61 |
| Επανυπολογισμός χωρίς αλλαγές | **10,90** | 10,85 – 11,34 |
| Στιγμιότυπο στη μνήμη | **12,94** | 12,29 – 14,67 |
| Εκ νέου άνοιγμα XLSX στη μνήμη | **884,25** | 867,35 – 901,81 |

[RC23.2 · CSV · 10 μετρήσεις](benchmarks/rc23.2.csv) · [files::tests::large_import](src/files.rs) · [Rust 1.101.0 · x86_64 · Xeon E5-2650 v2](BENCHMARKS.md)

<a name="start"></a>

## Εγκατάσταση

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Pango · Cairo · libsoup 3 · [Helion Core](vendor/helion-core/)

```sh
git clone https://github.com/exo273/helion-sheets.git
cd helion-sheets
export CARGO_NET_GIT_FETCH_WITH_CLI=true
cargo test --locked
cargo build --release --locked
./target/release/helion-sheets --install
```

Επιλέξτε μία από τις 14 γλώσσες στην **Προβολή → Γλώσσα** και επανεκκινήστε το Sheets. Η προεπιλεγμένη γλώσσα είναι τα αγγλικά. Ορισμένα παράθυρα και τύποι παραμένουν στα ισπανικά.

[Helion Core](vendor/helion-core/) · [Docs](https://github.com/exo273/helion-docs) · [Slides](https://github.com/exo273/helion-slides) · [Notes](https://github.com/exo273/helion-notes)

[Οδηγός (ES)](MANUAL.md) · [Roadmap](ROADMAP.md) · [Git](CONTRIBUTING.md) · [SVG](helion-sheets.svg) · [Sticker](helion-sheets-sticker.svg)

## Επαλήθευση υπογραφής

Αποθηκεύστε το πακέτο και το αντίστοιχο αρχείο .sigstore.json στον ίδιο φάκελο. Πριν το ανοίξετε, εκτελέστε το Cosign 3 με το ακριβές όνομα του πακέτου. Συνεχίστε μόνο αν εμφανιστεί `Verified OK`.

```sh
file='Helion-Sheets-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-sheets/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Άδεια χρήσης

Το Helion Suite διατίθεται με **AGPL-3.0** για να παραμείνει ελεύθερο και στο cloud. Αν διανέμετε τροποποιημένη έκδοση, διατηρήστε την άδεια και διαθέστε τον αντίστοιχο πηγαίο κώδικα. Αν την παρέχετε ως υπηρεσία δικτύου, προσφέρετε δωρεάν τον κώδικα σε όσους αλληλεπιδρούν μαζί της εξ αποστάσεως. Τα έγγραφά σας (XLSX, DOCX, PDF κ.λπ.) παραμένουν δικά σας και η χρήση των εφαρμογών δεν τα υπάγει στην AGPL.

*Τα στοιχεία τρίτων διατηρούν τις αρχικές τους άδειες. Το Helion Sheets χρησιμοποιεί το IronCalc με MIT ή Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
