<div align="center">
  <img src="helion-sheets.svg" width="88" alt="">
  <h1>Helion Sheets</h1>
  <p><strong>Calcul tabelar nativ pentru Linux</strong><br>1.0 RC58 · Linux · Rust · GTK 4 · libadwaita</p>
  <p><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <strong>Română</strong> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>
  <p><a href="#start">Instalare</a> · <a href="#excel">Compatibilitate cu Excel</a> · <a href="#bench">Performanță</a> · <a href="MANUAL.md">Manual (ES)</a></p>
</div>

**[Descarcă · 1.0.0-rc.58](https://github.com/exo273/helion-sheets/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Noutăți](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-sheets/issues) · XLSX · ODS · CSV

Versiune candidată. Lucrează pe copii ale fișierelor.

Deschide registre Excel în Linux și creează rapoarte cu [IronCalc](https://github.com/ironcalc/IronCalc) și panglica compactă Helion.

![Helion Sheets — Funcții](editor.png)

## Funcții

- Editează celule cu F2, completează intervale, aplică formate și verifică erorile și legăturile. Alt+↓ deschide filtrele și listele de validare.
- Grupează date și ore, adaugă câmpuri calculate și conectează tabele pivot prin segmente de filtrare și cronologii. Intervalele sursă se pot extinde automat.
- Deschide XLSX, XLSM, CSV și TSV. Salvează o copie XLSX sau exportă în CSV și PDF. Alt+F8 afișează VBA și VBScript fără a executa codul. Copiile XLSX pierd macrocomenzile.
- Helion Core sincronizează fișiere cu Nextcloud și conectează agenți prin chat sau MCP. Datele partajate pot include rândurile ascunse prin filtrare.

**Exemple** · [Ventas.xlsx](Ventas.xlsx) · [Pedidos.xlsx](Pedidos.xlsx) · [Resumen.xlsx](Resumen.xlsx) · [Presupuesto.xlsx](Presupuesto.xlsx)

În **Ventas.xlsx**, modifică D3 de la 6 la 10. F3 trece de la 450 la 750 și ambele grafice se actualizează. Ctrl+Z anulează modificarea.

**Ghid în spaniolă** · [Comenzi rapide](MANUAL.md#teclado) · [Recuperare automată](MANUAL.md#apertura-y-recuperación) · [Imprimare și PDF](MANUAL.md#impresión-y-pdf) · [Agenți și Nextcloud](MANUAL.md#helion-core)

<details>
<summary>Tabele pivot, grafice, imprimare și macrocomenzi</summary>

![Grupează date și ore, adaugă câmpuri calculate și conectează tabele pivot prin segmente de filtrare și cronologii](dinamica.png)
![Exemple — Ventas](grafico.png)
![PDF](impresion.png)
![VBA](macros.png)

</details>

<a name="excel"></a>

## Compatibilitate cu Excel

| Test | Rezultat |
| --- | ---: |
| Funcții testate local | 509 / 524 (97,14 %) |
| Formule cu rezultate identice · detectare automată, 15 fișiere | 25 319 / 25 319 |
| Virgulă zecimală impusă · 14 fișiere publice | 8 659 / 8 670 |
| 33 de prognoze ETS · abatere procentuală absolută medie / maximă | 0,6925 % / 3,3458 % |

Comparație cu valorile salvate la deschidere și redeschidere. Acoperirea catalogului nu indică echivalența globală. 15 funcții necesită servicii suplimentare. ETS oferă aproximări. Excel pentru web a păstrat cele șapte subtotaluri și totalul de 4.520.

[Excel · ETS · VBA (ES)](COMPATIBILITY.md) · [524 (EN / ES)](COMPATIBILITY.md#índice-de-funciones-del-motor)

<a name="bench"></a>

## Performanță

100.004 celule și 25.000 de înmulțiri. Zece rulări după încălzire, fără interfață sau acces la disc. Excel nu a fost cronometrat. F9 măsoară recalcularea.

| Operație | Mediană (ms) | Min – Max (ms) |
| --- | ---: | ---: |
| Import CSV și calcul | **346,71** | 339,30 – 359,61 |
| Recalculare fără modificări | **10,90** | 10,85 – 11,34 |
| Instantaneu în memorie | **12,94** | 12,29 – 14,67 |
| Redeschidere XLSX în memorie | **884,25** | 867,35 – 901,81 |

[RC23.2 · CSV · 10 măsurători](benchmarks/rc23.2.csv) · [files::tests::large_import](src/files.rs) · [Rust 1.101.0 · x86_64 · Xeon E5-2650 v2](BENCHMARKS.md)

<a name="start"></a>

## Instalare

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Pango · Cairo · libsoup 3 · [Helion Core](vendor/helion-core/)

```sh
git clone https://github.com/exo273/helion-sheets.git
cd helion-sheets
export CARGO_NET_GIT_FETCH_WITH_CLI=true
cargo test --locked
cargo build --release --locked
./target/release/helion-sheets --install
```

Alege una dintre cele 14 limbi din **Vizualizare → Limbă** și repornește Sheets. Limba implicită este engleza.

[Helion Core](vendor/helion-core/) · [Docs](https://github.com/exo273/helion-docs) · [Slides](https://github.com/exo273/helion-slides) · [Notes](https://github.com/exo273/helion-notes)

[Manual (ES)](MANUAL.md) · [Roadmap](ROADMAP.md) · [Git](CONTRIBUTING.md) · [SVG](helion-sheets.svg) · [Sticker](helion-sheets-sticker.svg)

## Verificarea semnăturii

Descarcă pachetul și fișierul .sigstore.json aferent în același dosar. Înainte de deschidere, rulează Cosign 3 cu numele exact al pachetului. Continuă doar dacă apare `Verified OK`.

```sh
file='Helion-Sheets-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-sheets/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licență

Helion Suite este distribuită sub **AGPL-3.0** pentru a rămâne liberă inclusiv în cloud. Dacă distribui o versiune modificată, păstrează licența și furnizează codul sursă corespunzător. Dacă o oferi ca serviciu în rețea, oferă gratuit codul tuturor celor care interacționează cu ea de la distanță. Documentele tale (XLSX, DOCX, PDF etc.) rămân ale tale și utilizarea aplicațiilor nu le supune licenței AGPL.

*Componentele terțe își păstrează licențele originale. Helion Sheets folosește IronCalc sub MIT sau Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
