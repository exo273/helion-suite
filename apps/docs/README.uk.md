<div align="center">
  <img src="helion-docs.svg" width="80" alt="">
  <h1>Helion Docs</h1>
  <p><strong>Документи · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Завантажити · 1.0.0-rc.58](https://github.com/exo273/helion-docs/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Що нового](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-docs/issues) · DOCX · ODT · PDF

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <strong>Українська</strong> · <a href="README.ru.md">Русский</a></p>

Створюйте звіти з таблицями й розривами сторінок. Редагуйте файли DOCX та експортуйте їх у PDF. Ви можете створювати та зберігати файли в автономному режимі. Синхронізація та зовнішні послуги вимагають доступу до мережі.

[Приклад для редагування · DOCX](showcase/uk/report.docx) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.uk.md) · [Посібник (ES)](MANUAL.md) · [Встановлення](#install) · [Збирання й тестування](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/uk/dark/docs.webp">
  <img src="showcase/uk/light/docs.webp" width="100%" alt="Річний звіт із продажами за регіонами та стовпчастою діаграмою">
</picture>

## Приклад для редагування

Відкрийте звіт і перемикайтеся між форматами A4, Letter та Legal. Перед збереженням PDF перевірте розриви сторінок на мініатюрах.

## Сумісність · Microsoft Word

**DOCX · ODT · PDF** · Без підтримки двійкових DOC і зашифрованих документів.

[DOCX](Tablas.docx) · [PDF](Tablas.pdf) · [Revision.docx](Revision.docx) · [Revision.pdf](Revision.pdf) (ES)

## Helion Core

Виберіть шаблон або відкрийте нещодавній файл. Програми мають спільні налаштування запуску та друку.

**Nextcloud** · WebDAV / HTTPS

**MCP** · Виберіть, що може читати помічник, і перегляньте пропозиції перед застосуванням. Зовнішній постачальник може отримувати надіслані тексти та файли. Спершу перевірте дозволи.

<a name="install"></a>

## Встановлення

Кандидат на випуск. Працюйте з копіями файлів.

**AppImage** · Дозвольте виконання у властивостях файлу й відкрийте його подвійним клацанням.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.58-x86_64.flatpak
```

За потреби GNOME 51 встановлюється окремо. Ізоляція може обмежити локальних агентів і спільні папки. Якщо ви отримали архів TAR, спочатку розпакуйте його.

<a name="build"></a>

## Збирання й тестування

[Helion Core](vendor/helion-core/) · `vendor/helion-core`

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Cairo · Pango · Hunspell · libsoup 3

```sh
git clone https://github.com/exo273/helion-docs.git
cd helion-docs
cargo build --release --locked
cargo test --locked
```

[Посібник (ES)](MANUAL.md) · [ATAJOS.md](ATAJOS.md) · [VALIDACION.md](VALIDACION.md) · [RENDIMIENTO.md](RENDIMIENTO.md) · [ROADMAP.md](ROADMAP.md)

## Репозиторії

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.uk.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.uk.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.uk.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.uk.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.uk.md) · [Helion Core](vendor/helion-core/)

Як Helion працює з вашими файлами? Почніть із прикладів. Якщо помітите відмінності, вкажіть версію, дистрибутив і кроки для відтворення з вигаданими даними.

[GitHub Issues](https://github.com/exo273/helion-docs/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-docs.svg) · [Sticker](helion-docs-sticker.svg)

## Перевірка підпису

Завантажте пакунок і відповідний файл .sigstore.json в одну папку. Перед відкриттям запустіть Cosign 3 із точною назвою пакунка. Продовжуйте лише після появи повідомлення `Verified OK`.

```sh
file='Helion-Docs-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-docs/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Ліцензія

Helion Suite поширюється за **AGPL-3.0**, щоб залишатися вільним ПЗ і в хмарі. Поширюючи змінену версію, збережіть ліцензію та надайте відповідний вихідний код. Якщо ви пропонуєте її як мережеву послугу, безоплатно запропонуйте цей код усім, хто взаємодіє з нею віддалено. Ваші документи (XLSX, DOCX, PDF тощо) залишаються вашими. Використання застосунків не поширює на них AGPL.

*Сторонні компоненти зберігають початкові ліцензії.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
