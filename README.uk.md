<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <strong>Українська</strong> · <a href="README.ru.md">Русский</a></p>

![Helion Suite · Ваш офіс на Linux.](assets/uk/cover.png)

# Helion Suite

**[Завантажити · 1.0.0-rc.53](https://github.com/exo273/helion-suite/releases/tag/v1.0.0-rc.53)** · [Changelog](CHANGELOG.md) · [Що нового](docs/WHATS_NEW.md) · [OpenDocument · RC16 → RC58](docs/OPENDOCUMENT.md) · [CLI](docs/CLI.md) · [Issues](https://github.com/exo273/helion-suite/issues) · Linux x86_64 · ARM64 (QEMU) · OpenDocument (ODT, ODS, ODP)

Пишіть документи, аналізуйте дані, створюйте презентації та робіть нотатки. Чотири програми для Linux, що працюють без інтернету.

**Linux x86_64 · Rust · GTK 4 · libadwaita · AppImage · Flatpak**

[Оголошення](docs/ANNOUNCEMENT.uk.md) · [Встановлення](#install) · [Швидкодія](#bench) · [Репозиторії](#repos)

## Програми

| Helion | Сумісність | RC | Приклад для редагування |
| --- | --- | --- | --- |
| <img src="assets/icons/docs.svg" width="22" alt=""> [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.uk.md) | DOCX · PDF | 1.0.0-rc.53 | [DOCX](examples/uk/report.docx) |
| <img src="assets/icons/sheets.svg" width="22" alt=""> [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.uk.md) | XLSX · CSV | 1.0.0-rc.53 | [XLSX](examples/uk/sales.xlsx) |
| <img src="assets/icons/slides.svg" width="22" alt=""> [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.uk.md) | MSLIDE · PPTX · ODP | 1.0.0-rc.53 | [MSLIDE](examples/uk/deck.mslide) |
| <img src="assets/icons/notes.svg" width="22" alt=""> [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.uk.md) | Markdown · PDF | 1.0.0-rc.53 | [MD](examples/uk/notes.md) |

### Docs · Документи

Створюйте звіти з таблицями й розривами сторінок. Редагуйте файли DOCX та експортуйте їх у PDF. Відкрийте звіт і перемикайтеся між форматами A4, Letter та Legal. Перед збереженням PDF перевірте розриви сторінок на мініатюрах.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/uk/dark/docs.webp">
  <img src="assets/uk/light/docs.webp" width="100%" alt="Річний звіт із продажами за регіонами та стовпчастою діаграмою">
</picture>


### Sheets · Електронні таблиці

Порівнюйте суми за смужками в клітинках. Аналізуйте замовлення за допомогою фільтрів, формул і зведених таблиць. На основі прикладу продажів за 16 кварталів Sheets прогнозує наступні чотири за допомогою FORECAST.ETS.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/uk/dark/sheets.webp">
  <img src="assets/uk/light/sheets.webp" width="100%" alt="Замовлення зі стовпчастою, лінійною та кільцевою діаграмами за регіонами">
</picture>


### Slides · Презентації

Показуйте результати за допомогою об’ємних діаграм, переходів і нотаток доповідача. Почніть зі зразка слайдів, розташуйте об’єкти на шарах і проведіть репетицію з нотатками доповідача. Збережіть копію у форматі PPTX або ODP та перевірте результат.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/uk/dark/slides.webp">
  <img src="assets/uk/light/slides.webp" width="100%" alt="Квартальні результати зі стовпчастою та кільцевою діаграмами">
</picture>

[Додайте даним глибини](assets/uk/light/materials.webp) · [3D](assets/uk/dark/materials.webp)


### Notes · Нотатки

Упорядковуйте нотатки, пов’язуйте сторінки й створюйте навчальні картки. Виберіть папку при збереженні. Блокноти зберігаються локально з додатковою синхронізацією через Nextcloud.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/uk/dark/notes.webp">
  <img src="assets/uk/light/notes.webp" width="100%" alt="Блокноти з обкладинками">
</picture>

## Helion Core

- **Docs · Sheets · Slides** — Виберіть шаблон або відкрийте нещодавній файл. Програми мають спільні налаштування запуску та друку.
- **Nextcloud** — Підключіть синхронізовану папку або сервер WebDAV. Ви можете синхронізувати цілі блокноти.
- **MCP** — Виберіть, що може читати помічник, і перегляньте пропозиції перед застосуванням. Зовнішній постачальник може отримувати надіслані тексти та файли. Спершу перевірте дозволи.

<a name="install"></a>

## Встановлення

Кандидат на випуск. Працюйте з копіями файлів.

**AppImage** · Дозвольте виконання у властивостях файлу й відкрийте його подвійним клацанням.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.53-x86_64.flatpak
```

За потреби GNOME 51 встановлюється окремо. Ізоляція може обмежити локальних агентів і спільні папки. Якщо ви отримали архів TAR, спочатку розпакуйте його.

### Сумісність

Можна відкривати DOCX, XLSX і PPTX. Складне форматування може змінюватися. Перевірте копію перед надсиланням.

- **Docs** — Без підтримки двійкових DOC і зашифрованих документів.
- **Sheets** — Звірте макроси, зовнішні підключення та прогнози ETS з оригіналом.
- **Slides** — Збережіть MSLIDE для матеріалів і зразка слайдів.
- **Notes** — Файл Notes містить текст у Markdown без обкладинок.

<a name="bench"></a>

## Швидкодія

Медіана 5 запусків із новим профілем і прогрітим кешем системи. Видиме вікно в Xvfb і пам’ять головного процесу за секунду. Нативний файл без пакета.

Linux x86_64 · Xeon E5-2650 v2 · GTK Cairo

| Helion | Запуск | RSS | Приклад для редагування |
| --- | ---: | ---: | ---: |
| Docs | 318 ms | 174 MiB | DOCX · 390 ms |
| Sheets | 287 ms | 169 MiB | XLSX · 308 ms |
| Slides | 327 ms | 192 MiB | MSLIDE · 474 ms |
| Notes | 556 ms | 215 MiB | — |

[Запуск · CSV](docs/startup.csv) · [Sheets RC 23.2 · CSV](docs/helion-sheets-rc23.2.csv)

<a name="repos"></a>

## Репозиторії

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.uk.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.uk.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.uk.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.uk.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.uk.md) · [Helion Core](https://github.com/exo273/helion-docs/tree/main/vendor/helion-core) · [gethelion.app](https://gethelion.app)

Як Helion працює з вашими файлами? Почніть із прикладів. Якщо помітите відмінності, вкажіть версію, дистрибутив і кроки для відтворення з вигаданими даними.

## Перевірка підпису

Завантажте пакунок і відповідний файл .sigstore.json в одну папку. Перед відкриттям запустіть Cosign 3 із точною назвою пакунка. Продовжуйте лише після появи повідомлення `Verified OK`.

```sh
file='Helion-Docs-1.0.0-rc.53-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-suite/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Ліцензія

Helion Suite поширюється за **AGPL-3.0**, щоб залишатися вільним ПЗ і в хмарі. Поширюючи змінену версію, збережіть ліцензію та надайте відповідний вихідний код. Якщо ви пропонуєте її як мережеву послугу, безоплатно запропонуйте цей код усім, хто взаємодіє з нею віддалено. Ваші документи (XLSX, DOCX, PDF тощо) залишаються вашими. Використання застосунків не поширює на них AGPL.

*Сторонні компоненти зберігають початкові ліцензії. Helion Sheets використовує IronCalc за ліцензією MIT або Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
