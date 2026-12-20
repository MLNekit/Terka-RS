# Terraria-RS

Неофициальная переписка Terraria на Rust: движок, клиент, выделенный сервер и инструменты
обработки ассетов.

> **Проект не связан с Re-Logic.** Terraria, её ассеты и торговая марка принадлежат Re-Logic.
> Репозиторий не распространяет ассеты игры: код читает их из легально установленной копии
> после проверки лицензии. Подробности: [docs/LEGAL.md](docs/LEGAL.md).

## Статус

Ранняя стадия. Готов фундамент (M0) и XNB-часть конвейера ассетов (M1):

| Компонент | Состояние |
|---|---|
| Workspace, линты, документация | готово |
| `terraria-assets`: проверка установки/лицензии | готово |
| `terraria-assets`: XNB-контейнер + LZX | готово |
| `terraria-assets`: Texture2D (RGBA, DXT1/3/5, …) | готово |
| `terraria-assets`: DynamicSpriteFont, SoundEffect, Effect | готово |
| `terraria-tools`: CLI проверки/сканирования/распаковки | готово |
| Каталог ассетов, извлечение PNG/WAV | готово |
| XACT-банки (музыка и звуковые банки) | в работе |
| `terraria-saves`: `.wld` v329 (header, секции, тайлы) | в работе |
| `terraria-core`: общие типы тайлов | готово |
| `terraria-world`: chunk-хранилище, освещение, генерация | в работе |
| `terraria-net`: framing, handshake, TCP | в работе |
| `terraria-server`: авторитетный tick мира/сущностей | в работе |
| `terraria-entities`: физика, NPC, снаряды, урон, инвентарь, подбор | в работе |
| `terraria-audio`: XNB-звуки, миксер, cpal | в работе |
| `terraria-client`: окно, камера, рендер мира, HUD | в работе |
| Остальные крейты (сеть, аудио, UI) | запланированы |

Актуальный чекпоинт и план: [docs/LEDGER.md](docs/LEDGER.md), [docs/ROADMAP.md](docs/ROADMAP.md).

## Требования

- Rust 1.100+ (stable, edition 2024). На этой машине тулчейн лежит в
  `C:\Users\Nikita\.cargo\bin` и не добавлен в PATH по умолчанию.
- Terraria из Steam (app id `105600`) для запуска игры и real-data тестов.

## Быстрый старт

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
$env:CARGO_HOME = "E:\Documents\MyAPP\rust_terraria\.cache\cargo"   # кэш внутри проекта

cargo test --workspace

# Проверка установки и ассетов на реальных данных
$env:TERRARIA_DIR = "D:\SteamLibrary\steamapps\common\Terraria"
cargo test -p terraria-assets -- --nocapture
cargo run -p terraria-tools -- assets verify --install $env:TERRARIA_DIR
cargo run -p terraria-tools -- assets check --install $env:TERRARIA_DIR --all

# Сравнить скриншоты (нулевой код при совпадении)
cargo run -p terraria-tools -- parity image expected.png actual.png --diff diff.png

# Открыть сохранённый мир в клиенте (окно 1280×720, WASD/стрелки, колесо — зум)
# Установка берётся из --install или TERRARIA_DIR
cargo run -p terraria-client -- --world "E:\path\to\world.wld" --install $env:TERRARIA_DIR

# Один offscreen-кадр в PNG для parity-сравнения
cargo run -p terraria-client -- --world "E:\path\to\world.wld" --install $env:TERRARIA_DIR --screenshot shot.png

# Сгенерировать новый мир по seed вместо загрузки сохранения
cargo run -p terraria-client -- --generate 123 --install $env:TERRARIA_DIR
```

## Структура репозитория

```
docs/                         цель, архитектура, план, юридические правила, ADR
crates/terraria-core/         общие типы: Tile, LiquidKind
crates/terraria-assets/       конвейер ассетов: лицензия → XNB → Texture2D/…
crates/terraria-saves/        сохранения: .wld v329 (header, секции, тайлы)
crates/terraria-world/        игровая модель мира: chunked tile storage
crates/terraria-entities/     игрок: AABB-физика, коллизии
crates/terraria-audio/        звук: XNB decode, миксер, cpal
crates/terraria-net/          протокол: framing, пакеты, handshake
crates/terraria-server/       авторитетная серверная симуляция мира
crates/terraria-client/       клиент: winit + wgpu, камера, рендер тайлов
tools/terraria-tools/         CLI: verify, scan, check, decompress, texture, sound…
```

## Документация

| Документ | Содержание |
|---|---|
| [docs/GOAL.md](docs/GOAL.md) | цель и критерии приёмки с проверками |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | слои, крейты, инварианты |
| [docs/ROADMAP.md](docs/ROADMAP.md) | этапы M0–M9 и критерии выхода |
| [docs/COMPATIBILITY.md](docs/COMPATIBILITY.md) | сохранения, мультиплеер, tModLoader |
| [docs/LEGAL.md](docs/LEGAL.md) | ассеты, лицензии, чистая комната |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | сборка, тесты, правила кода, субагенты |
| [docs/LEDGER.md](docs/LEDGER.md) | журнал чекпоинтов |

## Лицензия

Код этого проекта — MIT (см. [LICENSE](LICENSE)). Ассеты Terraria не входят в репозиторий и
не покрываются этой лицензией.
