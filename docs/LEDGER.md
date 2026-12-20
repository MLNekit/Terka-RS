# Журнал контрольных точек

## 2026-12-20 · M0 «Фундамент» + старт M1

**Сделано**

- Инициализирован git-репозиторий, Cargo workspace (edition 2024, Rust 1.100).
- Документация: GOAL, ARCHITECTURE, ROADMAP, COMPATIBILITY, LEGAL, DEVELOPMENT, ADR.
- Крейт `terraria-assets`: проверка установки/лицензии, XNB-контейнер (LZX), Texture2D.
- CLI `terraria-tools`: verify, scan, check, decompress, texture.

**Проверено**

- `cargo test --workspace` (unit + real-data при `TERRARIA_DIR`).
- `terraria-tools assets check --install ... --all` на всех XNB установки.
- Установка: Terraria 1.4.6.2, Steam app id 105600, 15 134 файла в Content.

**Дальше**

- XACT-банки, каталог ассетов, извлечение PNG/WAV.
- M2: парсеры сохранений `.plr`/`.wld`/`.map` с миграцией.

## 2026-12-20 · M1: все XNB установки декодируются

**Сделано**

- `DynamicSpriteFontReader` (Terraria): страницы атласа, глифы, cropping,
  символы, kerning; реальные шрифты — 159–160 страниц, 38 636 глифов.
- `SoundEffectReader`: WAVEFORMATEX, сэмплы, loop-точки, длительность.
- `EffectReader`: скомпилированный шейдер как непрозрачный байткод.
- `Texture2D` читается из вложенного графа объектов, а не только как корневой ассет.
- `terraria-tools assets check` декодирует все четыре типа и печатает статистику.
- Исправлены два некорректных синтетических теста (BC3 alpha, цепочка mip-уровней).

**Проверено**

- `cargo test --workspace` с `TERRARIA_DIR`: 30 тестов, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- `terraria-tools assets check --all`: 16 005 из 16 005 XNB, 0 ошибок;
  15 134 текстуры, 5 шрифтов (797 страниц), 863 звука, 3 эффекта.
- Формат шрифта разобран до точного конца payload на всех 5 файлах.

**Дальше**

- XACT-банки, каталог ассетов с ленивой загрузкой, извлечение PNG/WAV.
- Затем M2: парсеры `.plr`/`.wld`/`.map` и round-trip на копиях сохранений.
