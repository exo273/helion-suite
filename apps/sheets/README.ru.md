<div align="center">
  <img src="helion-sheets.svg" width="88" alt="">
  <h1>Helion Sheets</h1>
  <p><strong>Электронные таблицы для Linux</strong><br>1.0 RC58 · Linux · Rust · GTK 4 · libadwaita</p>
  <p><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <strong>Русский</strong></p>
  <p><a href="#start">Установка</a> · <a href="#excel">Совместимость с Excel</a> · <a href="#bench">Производительность</a> · <a href="MANUAL.md">Руководство (ES)</a></p>
</div>

**[Скачать · 1.0.0-rc.58](https://github.com/exo273/helion-sheets/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Что нового](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-sheets/issues) · XLSX · ODS · CSV

Релиз-кандидат. Работайте с копиями файлов.

Открывайте книги Excel в Linux и создавайте отчёты с помощью [IronCalc](https://github.com/ironcalc/IronCalc) и компактной ленты Helion.

![Helion Sheets — Возможности](editor.png)

## Возможности

- Редактируйте ячейки клавишей F2, заполняйте диапазоны, меняйте форматирование и проверяйте ошибки и ссылки. Alt+↓ открывает фильтры и списки проверки данных.
- Группируйте даты и время, добавляйте вычисляемые поля и связывайте сводные таблицы срезами и временными шкалами. Исходные диапазоны могут расширяться автоматически.
- Открывайте XLSX, XLSM, CSV и TSV. Сохраняйте копию XLSX или экспортируйте в CSV и PDF. Alt+F8 показывает VBA и VBScript без выполнения кода. Копии XLSX не содержат макросов.
- Helion Core синхронизирует файлы с Nextcloud и подключает агентов через чат или MCP. Передаваемые данные могут включать отфильтрованные строки.

**Примеры** · [Ventas.xlsx](Ventas.xlsx) · [Pedidos.xlsx](Pedidos.xlsx) · [Resumen.xlsx](Resumen.xlsx) · [Presupuesto.xlsx](Presupuesto.xlsx)

В **Ventas.xlsx** измените D3 с 6 на 10. Значение F3 вырастет с 450 до 750, обе диаграммы обновятся. Ctrl+Z отменяет изменение.

**Руководство на испанском** · [Сочетания клавиш](MANUAL.md#teclado) · [Автоматическое восстановление](MANUAL.md#apertura-y-recuperación) · [Печать и PDF](MANUAL.md#impresión-y-pdf) · [Агенты и Nextcloud](MANUAL.md#helion-core)

<details>
<summary>Сводные таблицы, диаграммы, печать и макросы</summary>

![Группируйте даты и время, добавляйте вычисляемые поля и связывайте сводные таблицы срезами и временными шкалами](dinamica.png)
![Примеры — Ventas](grafico.png)
![PDF](impresion.png)
![VBA](macros.png)

</details>

<a name="excel"></a>

## Совместимость с Excel

| Тест | Результат |
| --- | ---: |
| Функции с локальными тестами | 509 / 524 (97,14 %) |
| Совпадения результатов формул · автоопределение, 15 книг | 25 319 / 25 319 |
| Фиксированная десятичная запятая · 14 открытых книг | 8 659 / 8 670 |
| 33 прогноза ETS · среднее абсолютное отклонение в процентах / максимум | 0,6925 % / 3,3458 % |

Сравнение с сохранёнными значениями при первом и повторном открытии. Охват каталога не означает полной совместимости. Для 15 функций нужны дополнительные службы. Прогнозы ETS приблизительны. Excel в браузере сохранил семь промежуточных итогов и общую сумму 4 520.

[Excel · ETS · VBA (ES)](COMPATIBILITY.md) · [524 (EN / ES)](COMPATIBILITY.md#índice-de-funciones-del-motor)

<a name="bench"></a>

## Производительность

100 004 ячейки и 25 000 умножений. Десять запусков после прогрева, без интерфейса и доступа к диску. Скорость Excel не измерялась. F9 измеряет время пересчёта.

| Операция | Медиана (ms) | Min – Max (ms) |
| --- | ---: | ---: |
| Импорт CSV и расчёт | **346,71** | 339,30 – 359,61 |
| Пересчёт без изменений | **10,90** | 10,85 – 11,34 |
| Снимок в памяти | **12,94** | 12,29 – 14,67 |
| Повторное открытие XLSX в памяти | **884,25** | 867,35 – 901,81 |

[RC23.2 · CSV · 10 измерений](benchmarks/rc23.2.csv) · [files::tests::large_import](src/files.rs) · [Rust 1.101.0 · x86_64 · Xeon E5-2650 v2](BENCHMARKS.md)

<a name="start"></a>

## Установка

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Pango · Cairo · libsoup 3 · [Helion Core](vendor/helion-core/)

```sh
git clone https://github.com/exo273/helion-sheets.git
cd helion-sheets
export CARGO_NET_GIT_FETCH_WITH_CLI=true
cargo test --locked
cargo build --release --locked
./target/release/helion-sheets --install
```

Выберите один из 14 языков в меню **Вид → Язык** и перезапустите Sheets. Язык по умолчанию — английский. Часть окон и формул остаётся на испанском.

[Helion Core](vendor/helion-core/) · [Docs](https://github.com/exo273/helion-docs) · [Slides](https://github.com/exo273/helion-slides) · [Notes](https://github.com/exo273/helion-notes)

[Руководство (ES)](MANUAL.md) · [Roadmap](ROADMAP.md) · [Git](CONTRIBUTING.md) · [SVG](helion-sheets.svg) · [Sticker](helion-sheets-sticker.svg)

## Проверка подписи

Скачайте пакет и соответствующий файл .sigstore.json в одну папку. Перед открытием запустите Cosign 3 с точным именем пакета. Продолжайте только при появлении сообщения `Verified OK`.

```sh
file='Helion-Sheets-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-sheets/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Лицензия

Helion Suite распространяется под **AGPL-3.0**, чтобы оставаться свободным ПО и в облаке. Распространяя изменённую версию, сохраните лицензию и предоставьте соответствующий исходный код. Если вы предлагаете её как сетевой сервис, бесплатно предложите этот код всем, кто взаимодействует с ней удалённо. Ваши документы (XLSX, DOCX, PDF и другие) остаются вашими. Использование приложений не распространяет на них AGPL.

*Сторонние компоненты сохраняют исходные лицензии. В Helion Sheets используется IronCalc под лицензией MIT или Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
