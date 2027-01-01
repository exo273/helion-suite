<div align="center">
  <img src="helion-slides.svg" width="80" alt="">
  <h1>Helion Slides</h1>
  <p><strong>Презентації · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Завантажити · 1.0.0-rc.58](https://github.com/exo273/helion-slides/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Що нового](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-slides/issues) · MSLIDE · PPTX · ODP

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <strong>Українська</strong> · <a href="README.ru.md">Русский</a></p>

Показуйте результати за допомогою об’ємних діаграм, переходів і нотаток доповідача. Ви можете створювати та зберігати файли в автономному режимі. Синхронізація та зовнішні послуги вимагають доступу до мережі.

[Приклад для редагування · MSLIDE](showcase/uk/deck.mslide) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.uk.md) · [Посібник (ES)](MANUAL.md) · [Встановлення](#install) · [Збирання й тестування](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/uk/dark/slides.webp">
  <img src="showcase/uk/light/slides.webp" width="100%" alt="Квартальні результати зі стовпчастою та кільцевою діаграмами">
</picture>

## Приклад для редагування

Почніть зі зразка слайдів, розташуйте об’єкти на шарах і проведіть репетицію з нотатками доповідача. Збережіть копію у форматі PPTX або ODP та перевірте результат.

### Додайте даним глибини

Змініть кут, заокруглення й прозорість. Перегляньте ефект матового скла перед збереженням.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/uk/dark/materials.webp">
  <img src="showcase/uk/light/materials.webp" width="100%" alt="Редактор діаграм 3D з попереднім переглядом">
</picture>

## Сумісність · Microsoft PowerPoint

**MSLIDE · PPTX · ODP** · Збережіть MSLIDE для матеріалів і зразка слайдів.

[Cristal.mslide](assets/Cristal.mslide) · [Datos.mslide](assets/Datos.mslide) · [Ensayo.mslide](assets/Ensayo.mslide) (ES)

## Helion Core

Виберіть шаблон або відкрийте нещодавній файл. Програми мають спільні налаштування запуску та друку.

**Nextcloud** · WebDAV / HTTPS

**MCP** · Виберіть, що може читати помічник, і перегляньте пропозиції перед застосуванням. Зовнішній постачальник може отримувати надіслані тексти та файли. Спершу перевірте дозволи.

<a name="install"></a>

## Встановлення

Кандидат на випуск. Працюйте з копіями файлів.

**AppImage** · Дозвольте виконання у властивостях файлу й відкрийте його подвійним клацанням.

**Flatpak** · Helion Slides · GNOME 51

```sh
flatpak install --user ./Helion-Slides-1.0.0-rc.58-x86_64.flatpak
```

За потреби GNOME 51 встановлюється окремо. Ізоляція може обмежити локальних агентів і спільні папки. Якщо ви отримали архів TAR, спочатку розпакуйте його.

<a name="build"></a>

## Збирання й тестування

[Helion Core](vendor/helion-core/) · `vendor/helion-core`

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.12 · WebKitGTK 6.0 · GStreamer · libadwaita ≥ 1.5 · Cairo · Pango · Hunspell · libsoup 3

```sh
git clone https://github.com/exo273/helion-slides.git
cd helion-slides
cargo build --release --locked
cargo test --locked
```

[Посібник (ES)](MANUAL.md) · [COMPATIBILIDAD.md](COMPATIBILIDAD.md) · [RESPALDO.md](RESPALDO.md) · [ROADMAP.md](ROADMAP.md)

## Репозиторії

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.uk.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.uk.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.uk.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.uk.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.uk.md) · [Helion Core](vendor/helion-core/)

Як Helion працює з вашими файлами? Почніть із прикладів. Якщо помітите відмінності, вкажіть версію, дистрибутив і кроки для відтворення з вигаданими даними.

[GitHub Issues](https://github.com/exo273/helion-slides/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-slides.svg) · [Sticker](helion-slides-sticker.svg)

## Перевірка підпису

Завантажте пакунок і відповідний файл .sigstore.json в одну папку. Перед відкриттям запустіть Cosign 3 із точною назвою пакунка. Продовжуйте лише після появи повідомлення `Verified OK`.

```sh
file='Helion-Slides-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-slides/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Ліцензія

Helion Suite поширюється за **AGPL-3.0**, щоб залишатися вільним ПЗ і в хмарі. Поширюючи змінену версію, збережіть ліцензію та надайте відповідний вихідний код. Якщо ви пропонуєте її як мережеву послугу, безоплатно запропонуйте цей код усім, хто взаємодіє з нею віддалено. Ваші документи (XLSX, DOCX, PDF тощо) залишаються вашими. Використання застосунків не поширює на них AGPL.

*Сторонні компоненти зберігають початкові ліцензії.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
