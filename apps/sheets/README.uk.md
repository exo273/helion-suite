<div align="center">
  <img src="helion-sheets.svg" width="88" alt="">
  <h1>Helion Sheets</h1>
  <p><strong>Електронні таблиці для Linux</strong><br>1.0 RC58 · Linux · Rust · GTK 4 · libadwaita</p>
  <p><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <strong>Українська</strong> · <a href="README.ru.md">Русский</a></p>
  <p><a href="#start">Встановлення</a> · <a href="#excel">Сумісність з Excel</a> · <a href="#bench">Швидкодія</a> · <a href="MANUAL.md">Посібник (ES)</a></p>
</div>

**[Завантажити · 1.0.0-rc.58](https://github.com/exo273/helion-sheets/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Що нового](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-sheets/issues) · XLSX · ODS · CSV

Кандидат на випуск. Працюйте з копіями файлів.

Відкривайте книги Excel у Linux і створюйте звіти за допомогою [IronCalc](https://github.com/ironcalc/IronCalc) та компактної стрічки Helion.

![Helion Sheets — Можливості](editor.png)

## Можливості

- Редагуйте клітинки клавішею F2, заповнюйте діапазони, змінюйте форматування й перевіряйте помилки та посилання. Alt+↓ відкриває фільтри та списки перевірки даних.
- Групуйте дати й час, додавайте обчислювані поля та пов’язуйте зведені таблиці за допомогою зрізів і часових шкал. Вихідні діапазони можуть розширюватися автоматично.
- Відкривайте XLSX, XLSM, CSV і TSV. Збережіть копію XLSX або експортуйте в CSV чи PDF. Alt+F8 показує VBA та VBScript без виконання коду. Копії XLSX не містять макросів.
- Helion Core синхронізує файли з Nextcloud і підключає агентів через чат або MCP. Надіслані дані можуть містити відфільтровані рядки.

**Приклади** · [Ventas.xlsx](Ventas.xlsx) · [Pedidos.xlsx](Pedidos.xlsx) · [Resumen.xlsx](Resumen.xlsx) · [Presupuesto.xlsx](Presupuesto.xlsx)

У **Ventas.xlsx** змініть D3 з 6 на 10. Значення F3 зросте з 450 до 750, обидві діаграми оновляться. Ctrl+Z скасовує зміну.

**Посібник іспанською** · [Сполучення клавіш](MANUAL.md#teclado) · [Автоматичне відновлення](MANUAL.md#apertura-y-recuperación) · [Друк і PDF](MANUAL.md#impresión-y-pdf) · [Агенти й Nextcloud](MANUAL.md#helion-core)

<details>
<summary>Зведені таблиці, діаграми, друк і макроси</summary>

![Групуйте дати й час, додавайте обчислювані поля та пов’язуйте зведені таблиці за допомогою зрізів і часових шкал](dinamica.png)
![Приклади — Ventas](grafico.png)
![PDF](impresion.png)
![VBA](macros.png)

</details>

<a name="excel"></a>

## Сумісність з Excel

| Тест | Результат |
| --- | ---: |
| Функції з локальними тестами | 509 / 524 (97,14 %) |
| Збіги результатів формул · автоматичне визначення, 15 книг | 25 319 / 25 319 |
| Фіксована десяткова кома · 14 відкритих книг | 8 659 / 8 670 |
| 33 прогнози ETS · середнє абсолютне відхилення у відсотках / максимум | 0,6925 % / 3,3458 % |

Порівняння зі збереженими значеннями під час першого й повторного відкриття. Охоплення каталогу не означає повної сумісності. 15 функцій потребують додаткових служб. Прогнози ETS приблизні. Вебверсія Excel зберегла сім проміжних підсумків і загальну суму 4 520.

[Excel · ETS · VBA (ES)](COMPATIBILITY.md) · [524 (EN / ES)](COMPATIBILITY.md#índice-de-funciones-del-motor)

<a name="bench"></a>

## Швидкодія

100 004 клітинки та 25 000 множень. Десять запусків після прогрівання, без інтерфейсу та доступу до диска. Швидкодію Excel не вимірювали. F9 вимірює час перерахунку.

| Операція | Медіана (ms) | Min – Max (ms) |
| --- | ---: | ---: |
| Імпорт CSV та обчислення | **346,71** | 339,30 – 359,61 |
| Повторне обчислення без змін | **10,90** | 10,85 – 11,34 |
| Знімок у пам’яті | **12,94** | 12,29 – 14,67 |
| Повторне відкриття XLSX у пам’яті | **884,25** | 867,35 – 901,81 |

[RC23.2 · CSV · 10 вимірювань](benchmarks/rc23.2.csv) · [files::tests::large_import](src/files.rs) · [Rust 1.101.0 · x86_64 · Xeon E5-2650 v2](BENCHMARKS.md)

<a name="start"></a>

## Встановлення

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Pango · Cairo · libsoup 3 · [Helion Core](vendor/helion-core/)

```sh
git clone https://github.com/exo273/helion-sheets.git
cd helion-sheets
export CARGO_NET_GIT_FETCH_WITH_CLI=true
cargo test --locked
cargo build --release --locked
./target/release/helion-sheets --install
```

Виберіть одну з 14 мов у меню **Вигляд → Мова** й перезапустіть Sheets. Мова за замовчуванням — англійська. Деякі вікна й формули залишаються іспанською.

[Helion Core](vendor/helion-core/) · [Docs](https://github.com/exo273/helion-docs) · [Slides](https://github.com/exo273/helion-slides) · [Notes](https://github.com/exo273/helion-notes)

[Посібник (ES)](MANUAL.md) · [Roadmap](ROADMAP.md) · [Git](CONTRIBUTING.md) · [SVG](helion-sheets.svg) · [Sticker](helion-sheets-sticker.svg)

## Перевірка підпису

Завантажте пакунок і відповідний файл .sigstore.json в одну папку. Перед відкриттям запустіть Cosign 3 із точною назвою пакунка. Продовжуйте лише після появи повідомлення `Verified OK`.

```sh
file='Helion-Sheets-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-sheets/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Ліцензія

Helion Suite поширюється за **AGPL-3.0**, щоб залишатися вільним ПЗ і в хмарі. Поширюючи змінену версію, збережіть ліцензію та надайте відповідний вихідний код. Якщо ви пропонуєте її як мережеву послугу, безоплатно запропонуйте цей код усім, хто взаємодіє з нею віддалено. Ваші документи (XLSX, DOCX, PDF тощо) залишаються вашими. Використання застосунків не поширює на них AGPL.

*Сторонні компоненти зберігають початкові ліцензії. Helion Sheets використовує IronCalc за ліцензією MIT або Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
