<div align="center">
  <img src="helion-slides.svg" width="80" alt="">
  <h1>Helion Slides</h1>
  <p><strong>Презентации · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Скачать · 1.0.0-rc.58](https://github.com/exo273/helion-slides/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Что нового](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-slides/issues) · MSLIDE · PPTX · ODP

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <strong>Русский</strong></p>

Показывайте результаты с помощью объёмных диаграмм, переходов и заметок докладчика. Настраивайте цвета и освещение в окне предпросмотра. Можно создавать и сохранять файлы в автономном режиме.Синхронизация и внешние сервисы требуют сетевого доступа.

[Изменяемый пример · MSLIDE](showcase/ru/deck.mslide) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.ru.md) · [Руководство (ES)](MANUAL.md) · [Установка](#install) · [Сборка и тестирование](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/ru/dark/slides.webp">
  <img src="showcase/ru/light/slides.webp" width="100%" alt="Квартальные результаты со столбчатой и кольцевой диаграммами">
</picture>

## Изменяемый пример

Начните с образца слайдов, расположите объекты по слоям и проведите репетицию с заметками докладчика. Сохраните копию в формате PPTX или ODP и проверьте результат.

### Придайте данным объём

Настройте угол, скругление и прозрачность. Оцените эффект матового стекла перед сохранением.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/ru/dark/materials.webp">
  <img src="showcase/ru/light/materials.webp" width="100%" alt="Редактор диаграмм 3D с предпросмотром">
</picture>

## Совместимость · Microsoft PowerPoint

**MSLIDE · PPTX · ODP** · Сохраните MSLIDE для материалов и образца слайдов.

[Cristal.mslide](assets/Cristal.mslide) · [Datos.mslide](assets/Datos.mslide) · [Ensayo.mslide](assets/Ensayo.mslide) (ES)

## Helion Core

Выберите шаблон или откройте недавний файл. Приложения разделяют настройки запуска и печати.

**Nextcloud** · WebDAV / HTTPS

**MCP** · Выберите, что может читать помощник, и проверьте предложения перед применением. Внешний провайдер может получить переданные тексты и файлы. Сначала проверьте разрешения.

<a name="install"></a>

## Установка

Релиз-кандидат. Работайте с копиями файлов.

**AppImage** · Разрешите запуск в свойствах файла и откройте его двойным щелчком.

**Flatpak** · Helion Slides · GNOME 51

```sh
flatpak install --user ./Helion-Slides-1.0.0-rc.58-x86_64.flatpak
```

При необходимости GNOME 51 устанавливается отдельно. Изоляция может ограничить локальных агентов и общие папки. Если вы получили архив TAR, сначала распакуйте его.

<a name="build"></a>

## Сборка и тестирование

[Helion Core](vendor/helion-core/) · `vendor/helion-core`

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.12 · WebKitGTK 6.0 · GStreamer · libadwaita ≥ 1.5 · Cairo · Pango · Hunspell · libsoup 3

```sh
git clone https://github.com/exo273/helion-slides.git
cd helion-slides
cargo build --release --locked
cargo test --locked
```

[Руководство (ES)](MANUAL.md) · [COMPATIBILIDAD.md](COMPATIBILIDAD.md) · [RESPALDO.md](RESPALDO.md) · [ROADMAP.md](ROADMAP.md)

## Репозитории

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.ru.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.ru.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.ru.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.ru.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.ru.md) · [Helion Core](vendor/helion-core/)

Как Helion работает с вашими файлами? Начните с примеров. Если заметите различия, укажите версию, дистрибутив и шаги для воспроизведения на вымышленных данных.

[GitHub Issues](https://github.com/exo273/helion-slides/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-slides.svg) · [Sticker](helion-slides-sticker.svg)

## Проверка подписи

Скачайте пакет и соответствующий файл .sigstore.json в одну папку. Перед открытием запустите Cosign 3 с точным именем пакета. Продолжайте только при появлении сообщения `Verified OK`.

```sh
file='Helion-Slides-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-slides/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Лицензия

Helion Suite распространяется под **AGPL-3.0**, чтобы оставаться свободным ПО и в облаке. Распространяя изменённую версию, сохраните лицензию и предоставьте соответствующий исходный код. Если вы предлагаете её как сетевой сервис, бесплатно предложите этот код всем, кто взаимодействует с ней удалённо. Ваши документы (XLSX, DOCX, PDF и другие) остаются вашими. Использование приложений не распространяет на них AGPL.

*Сторонние компоненты сохраняют исходные лицензии.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
