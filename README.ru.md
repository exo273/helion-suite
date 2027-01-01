<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <strong>Русский</strong></p>

![Helion Suite · Ваш офис в Linux.](assets/ru/cover.png)

# Helion Suite

**[Скачать · 1.0.0-rc.53](https://github.com/exo273/helion-suite/releases/tag/v1.0.0-rc.53)** · [Changelog](CHANGELOG.md) · [Что нового](docs/WHATS_NEW.md) · [OpenDocument · RC16 → RC58](docs/OPENDOCUMENT.md) · [CLI](docs/CLI.md) · [Issues](https://github.com/exo273/helion-suite/issues) · Linux x86_64 · ARM64 (QEMU) · OpenDocument (ODT, ODS, ODP)

Пишите документы, анализируйте данные, создавайте презентации и делайте заметки. Четыре нативных приложения, которые работают в автономном режиме.

**Linux x86_64 · Rust · GTK 4 · libadwaita · AppImage · Flatpak**

[Анонс](docs/ANNOUNCEMENT.ru.md) · [Установка](#install) · [Быстродействие](#bench) · [Репозитории](#repos)

## Приложения

| Helion | Совместимость | RC | Изменяемый пример |
| --- | --- | --- | --- |
| <img src="assets/icons/docs.svg" width="22" alt=""> [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.ru.md) | DOCX · PDF | 1.0.0-rc.53 | [DOCX](examples/ru/report.docx) |
| <img src="assets/icons/sheets.svg" width="22" alt=""> [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.ru.md) | XLSX · CSV | 1.0.0-rc.53 | [XLSX](examples/ru/sales.xlsx) |
| <img src="assets/icons/slides.svg" width="22" alt=""> [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.ru.md) | MSLIDE · PPTX · ODP | 1.0.0-rc.53 | [MSLIDE](examples/ru/deck.mslide) |
| <img src="assets/icons/notes.svg" width="22" alt=""> [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.ru.md) | Markdown · PDF | 1.0.0-rc.53 | [MD](examples/ru/notes.md) |

### Docs · Документы

Создавайте отчёты со стилями, таблицами и разрывами страниц. Редактируйте файлы DOCX и экспортируйте их в PDF. Откройте отчёт и переключайтесь между форматами A4, Letter и Legal. Перед сохранением PDF проверьте разрывы страниц на миниатюрах.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/ru/dark/docs.webp">
  <img src="assets/ru/light/docs.webp" width="100%" alt="Годовой отчёт с продажами по регионам и столбчатой диаграммой">
</picture>


### Sheets · Электронные таблицы

Сравнивайте суммы с помощью полос в ячейках. Анализируйте заказы с помощью фильтров, формул и сводных таблиц. По примеру продаж за 16 кварталов Sheets прогнозирует следующие четыре с помощью FORECAST.ETS.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/ru/dark/sheets.webp">
  <img src="assets/ru/light/sheets.webp" width="100%" alt="Заказы со столбчатой, линейной и кольцевой диаграммами по регионам">
</picture>


### Slides · Презентации

Показывайте результаты с помощью объёмных диаграмм, переходов и заметок докладчика. Настраивайте цвета и освещение в окне предпросмотра. Начните с образца слайдов, расположите объекты по слоям и проведите репетицию с заметками докладчика. Сохраните копию в формате PPTX или ODP и проверьте результат.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/ru/dark/slides.webp">
  <img src="assets/ru/light/slides.webp" width="100%" alt="Квартальные результаты со столбчатой и кольцевой диаграммами">
</picture>

[Придайте данным объём](assets/ru/light/materials.webp) · [3D](assets/ru/dark/materials.webp)


### Notes · Заметки

Организуйте заметки, ссылочные страницы и создайте карточки. Определите каждую записную книжку по ее обложке. Выберите папку при сохранении.Записные книжки хранятся локально с дополнительной синхронизацией через Nextcloud.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/ru/dark/notes.webp">
  <img src="assets/ru/light/notes.webp" width="100%" alt="Записные книжки с иллюстрированными обложками">
</picture>

## Helion Core

- **Docs · Sheets · Slides** — Выберите шаблон или откройте недавний файл. Приложения разделяют настройки запуска и печати.
- **Nextcloud** — Подключите синхронизированную папку или ваш сервер WebDAV. Вы также можете синтезировать целые ноутбуки.
- **MCP** — Выберите, что может читать помощник, и проверьте предложения перед применением. Внешний провайдер может получить переданные тексты и файлы. Сначала проверьте разрешения.

<a name="install"></a>

## Установка

Релиз-кандидат. Работайте с копиями файлов.

**AppImage** · Разрешите запуск в свойствах файла и откройте его двойным щелчком.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.53-x86_64.flatpak
```

При необходимости GNOME 51 устанавливается отдельно. Изоляция может ограничить локальных агентов и общие папки. Если вы получили архив TAR, сначала распакуйте его.

### Совместимость

Вы можете открыть файлы DOCX, XLSX и PPTX. Расширенное форматирование может варьироваться. Проверьте копию перед обменом.

- **Docs** — Нет поддержки двоичных DOC и зашифрованных документов.
- **Sheets** — Сверьте макросы, внешние подключения и прогнозы ETS с исходными данными.
- **Slides** — Сохраните MSLIDE для материалов и образца слайдов.
- **Notes** — Файл Notes содержит текст в Markdown без обложек.

<a name="bench"></a>

## Быстродействие

Медиана 5 запусков с новым профилем и прогретым системным кешем. Видимое окно в Xvfb и память основного процесса через секунду. Нативный файл без пакета.

Linux x86_64 · Xeon E5-2650 v2 · GTK Cairo

| Helion | Запуск | RSS | Изменяемый пример |
| --- | ---: | ---: | ---: |
| Docs | 318 ms | 174 MiB | DOCX · 390 ms |
| Sheets | 287 ms | 169 MiB | XLSX · 308 ms |
| Slides | 327 ms | 192 MiB | MSLIDE · 474 ms |
| Notes | 556 ms | 215 MiB | — |

[Запуск · CSV](docs/startup.csv) · [Sheets RC 23.2 · CSV](docs/helion-sheets-rc23.2.csv)

<a name="repos"></a>

## Репозитории

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.ru.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.ru.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.ru.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.ru.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.ru.md) · [Helion Core](https://github.com/exo273/helion-docs/tree/main/vendor/helion-core) · [gethelion.app](https://gethelion.app)

Как Helion работает с вашими файлами? Начните с примеров. Если заметите различия, укажите версию, дистрибутив и шаги для воспроизведения на вымышленных данных.

## Проверка подписи

Скачайте пакет и соответствующий файл .sigstore.json в одну папку. Перед открытием запустите Cosign 3 с точным именем пакета. Продолжайте только при появлении сообщения `Verified OK`.

```sh
file='Helion-Docs-1.0.0-rc.53-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-suite/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Лицензия

Helion Suite распространяется под **AGPL-3.0**, чтобы оставаться свободным ПО и в облаке. Распространяя изменённую версию, сохраните лицензию и предоставьте соответствующий исходный код. Если вы предлагаете её как сетевой сервис, бесплатно предложите этот код всем, кто взаимодействует с ней удалённо. Ваши документы (XLSX, DOCX, PDF и другие) остаются вашими. Использование приложений не распространяет на них AGPL.

*Сторонние компоненты сохраняют исходные лицензии. В Helion Sheets используется IronCalc под лицензией MIT или Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
