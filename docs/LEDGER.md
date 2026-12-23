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

## 2026-12-20 · M1: каталог ассетов и извлечение

**Сделано**

- `AssetCatalog`: обход `Content` без выхода за корень через symlink/junction,
  нормализованные относительные ключи и размеры файлов.
- `AssetCache` + `Asset`: ленивое декодирование XNB и повторная выдача через `Arc`.
- Извлечение: `assets texture` (PNG), `assets font` (все страницы шрифта в PNG),
  `assets sound` (RIFF/WAV), `assets effect` (байткод).
- Команды извлечения создают родительские каталоги.

**Проверено**

- `cargo test --workspace` с `TERRARIA_DIR`: 37 тестов, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Реальный каталог загрузил текстуру, шрифт, звук и эффект из установки.
- Извлечены WAV (`Coin_0`) и 160 PNG-страниц шрифта `Combat_Crit`;
  PNG-энкодер проверен обратным декодированием в тесте.

**Дальше**

- XACT-банки.
- M2: `.plr`/`.wld`/`.map`.

## 2026-12-20 · M2: `.wld` v329 читается

**Сделано**

- Новый крейт `terraria-saves`: bounds-checked reader/writer, версионируемые ошибки.
- File header `.wld`: версия 329, `relogic`, тип файла, revision, favorite,
  таблица секций, bitset frame-important блоков.
- Секция world header: имя, seed, generator version, GUID, id, границы,
  `maxTilesX/Y`; остальные поля сохраняются как raw-байты.
- Секция тайлов: column-major сетка, оба RLE-режима, frame-important данные,
  палитра block/wall, жидкости, extended block/wall id.
- Пересохранение неизменённого мира побайтово идентично исходнику.

**Проверено**

- Эталонный мир 1.4.6.2 (`RustTest`, seed 12345, 4200×1200) создан
  `TerrariaServer.exe`; все пути направлены внутрь `.cache`, установка игры
  не изменялась.
- `cargo test -p terraria-saves` с `TERRARIA_WORLD`: 9 тестов, 0 падений.
- Сетка тайлов: ровно 5 040 000 тайлов, 2 409 226 непустых; курсор заканчивается
  ровно на границе секции.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Дальше**

- Кодирование тайлов и запись изменённого мира.
- Остальные секции `.wld`, затем `.plr` и `.map`.

## 2026-12-20 · M2: тайлы пишутся обратно

**Сделано**

- Кодировщик тайлов: оба RLE-режима, ограничение run одной колонкой,
  исключение блоков 423/520 (как в оригинальном saver), frame/paint/liquid/
  extended id.
- `WorldFile::set_tiles`: замена секции тайлов с проверкой размеров;
  `to_bytes` пересчитывает указатели секций.

**Проверено**

- Семантический round-trip: `decode(encode(grid)) == grid` на реальном мире.
- Перекодированный мир (2 889 561 байт против 2 987 878 исходных) успешно
  загружен оригинальным `TerrariaServer.exe` 1.4.6.2 и запустил сервер.
- Побайтовое совпадение не достигнуто: эвристики разбиения run у оригинала
  отличаются. Это не влияет на загрузку и данные тайлов.
- `cargo test -p terraria-saves` с `TERRARIA_WORLD`: 13 тестов, 0 падений.

**Дальше**

- API редактирования тайлов и остальные секции `.wld`.
- `.plr` игрок и `.map`.

## 2026-12-20 · M2: world header v329 разобран до конца

**Сделано**

- Прочитана вся последовательность полей world-header секции версии 329:
  seed-флаги, время, spawning/layers, боссы, погода, фоны, события, NPC,
  team spawns, world manifest.
- В модели сохранены ключевые поля: game mode, moon, spawn, surface, rock
  layer, dungeon, crimson, hard mode; остальные остаются в raw-секции.
- Добавлены проверяемые границы коллекций и строк.

**Проверено**

- На реальном мире парсер заканчивается ровно на границе секции:
  `unparsed header = 0`.
- Значения: spawn (2095, 232), surface 331, rock 427, dungeon (3413, 190),
  classic mode.
- `cargo test --workspace` с `TERRARIA_WORLD`: все тесты зелёные.

**Дальше**

- Секции chests/signs/NPCs/entities/town/bestiary/powers/footer.
- `.plr` и `.map`.

## 2026-12-20 · M2: chests, signs, footer

**Сделано**

- Разобраны секции сундуков (174 сундука, слоты предметов с stack/id/prefix),
  табличек (0 в тестовом мире) и footer.
- Каждая секция проверяется на точное потребление байтов.

**Проверено**

- Реальный мир 1.4.6.2: `chests=174 signs=0 footer=(true, "RustTest", …)`.
- `cargo test -p terraria-saves` с `TERRARIA_WORLD`: все тесты зелёные.

**Дальше**

- NPCs/tile entities/town/bestiary/journey powers.
- Затем игровая модель мира и клиент.

## 2026-12-20 · M2: остальные секции мира

**Сделано**

- NPCs: shimmered ids, town NPCs (имя, позиция, дом, вариант, despawn),
  celestial pillars. В тестовом мире 2 town NPC.
- Weighted pressure plates, town manager, bestiary, journey creative powers.
- Все разобранные секции проверяются на точное потребление байтов.
- Tile entities пока сохраняются raw: формат сложный и относится к будущему
  entity-слою.

**Проверено**

- Реальный мир 1.4.6.2: `npcs=2 shimmered=0 pillars=0 plates=0 rooms=0
  bestiary=0 powers=default`.
- `cargo test -p terraria-saves` с `TERRARIA_WORLD`: все тесты зелёные.

**Дальше**

- Игровая модель мира (`terraria-core`/`terraria-world`).
- Первый клиент с рендером фрагмента мира.
- `.plr`/`.map` после появления эталонных файлов или документированного формата.

## 2026-12-20 · M3: начало игровой модели мира

**Сделано**

- `terraria-core`: общий `Tile` и `LiquidKind`, без зависимостей от engine/IO.
- `terraria-saves` переведён на типы ядра; сохранения по-прежнему проходят
  все тесты на реальном мире.
- `terraria-world`: chunk-хранилище 64×64 с доступом по координатам,
  границами чанков и проверкой выхода за мир.

**Проверено**

- `cargo test -p terraria-core -p terraria-saves`: 18 тестов, 0 падений,
  реальный мир 1.4.6.2 читается.
- `cargo test -p terraria-world`: 6 тестов, 0 падений (границы чанков,
  отсутствие общей памяти, жидкости, неверные размеры).

**Дальше**

- Загрузка сохранённого мира в `World`-модель.
- Первый клиентский вертикальный срез: окно, камера, рендер фрагмента.
- `.plr` отложен: файл зашифрован, без эталонного образца и вне границы
  обхода DRM; `.map` требует реального образца для проверки версии.

## 2026-12-20 · M5: первый клиентский вертикальный срез

**Сделано**

- `terraria-client`: `winit` 0.30 + `wgpu` 31, ApplicationHandler-цикл.
- `loader`: реальный `.wld` → `terraria-world::World`.
- Камера с центрированием на spawn, панорамированием, зумом и клиппингом
  видимого диапазона.
- wgpu-пайплайн: динамический vertex buffer, uniform камеры, WGSL-шейдер,
  цветные quad'ы тайлов (debug-палитра по block id, стены темнее, жидкости
  тонируются).
- Аргументы `--world` и `--frames`; размер окна пока фиксирован 1280×720.

**Проверено**

- `cargo run -p terraria-client -- --world <RustTest.wld> --frames 2`:
  `loaded RustTest (4200x1200), spawn (2095, 232)` и `rendered 2 frames`.
- `cargo test --workspace` с `TERRARIA_WORLD`: 72 теста, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Дальше**

- Текстурный батчинг тайлов и стен из XNB вместо debug-цветов.
- Физика игрока, коллизии, сущности.
- UI/инвентарь, затем сеть.

## 2026-12-20 · M5: текстурный рендер тайлов и стен

**Сделано**

- Текстурированный wgpu-пайплайн: XNB-атласы загружаются через `AssetCache`,
  кэшируются в GPU-текстурах и рисуются одним draw call на уникальную текстуру.
- Nearest-neighbor сэмплер, sRGB-текстуры, UV из исходного прямоугольника.
- Для frame-important блоков используются точные `frameX`/`frameY`.
- Для остальных блоков и стен — neighbor-эвристика 3×3 с ограничением по
  размерам текстуры.
- Стены рисуются до блоков; отсутствующие текстуры заменяются white-fallback
  с debug-цветом.
- Клиент принимает `--install` (или `TERRARIA_DIR`).

**Проверено**

- `cargo run -p terraria-client -- --world RustTest.wld --install <game> --frames 2`:
  `rendered 2 frames (10 textures loaded, 0 missing, 10 draw calls)`.
- `cargo test --workspace` с `TERRARIA_WORLD`: 74 теста, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Все 16 005 XNB установки по-прежнему декодируются.

**Ограничения**

- Framing обычных блоков и стен не паритетен оригиналу; подробности и план в
  [RENDERING_PARITY.md](RENDERING_PARITY.md).
- Нет освещения, параллакса, анимации жидкостей, частиц.
- Один draw call на текстуру вместо атласного батчинга.

**Дальше**

- Восстановить точный framing и освещение, затем сравнивать кадры с оригиналом.
- Физика игрока и сущности.

## 2026-12-20 · M4: физика игрока и коллизии

**Сделано**

- Новый крейт `terraria-entities`: `Player` с AABB-хитбоксом, гравитацией,
  ускорением/трением, прыжком с latch, ограничением скорости падения.
- Осевое разрешение коллизий по тайлам и substeps (не более 8 px за шаг),
  защита от tunneling на высокой скорости.
- Определение `on_ground` отдельной пробой под хитбоксом.
- Клиент: фиксированный шаг 60 Гц с аккумулятором, управление A/D + Space/W,
  камера следит за игроком, игрок рисуется поверх мира.
- `terraria-client` зависит от `terraria-entities`.

**Проверено**

- `cargo test -p terraria-entities`: 6 тестов (падение, ходьба, стена,
  прыжок только с земли, потолок, tunneling).
- `cargo test --workspace` с `TERRARIA_WORLD`: 80 тестов, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (10 textures loaded, 0 missing, 11 draw calls)`.

**Ограничения**

- Твёрдость тайлов пока `block != 0`; нет реестра свойств (платформы,
  наклонные блоки, мебель, двери).
- Константы движения предварительные, не паритетные оригиналу.
- Нет NPC, снарядов, урона и инвентаря.

**Дальше**

- Реестр свойств тайлов и платформы/склоны.
- NPC и снаряды, затем боевые системы.

## 2026-12-20 · M4: реестр свойств, платформы и склоны

**Сделано**

- `TileProperties`/`TileRegistry`: solid, one-way platform, переопределения
  по block id и эвристическая таблица из frame-important bitset.
- Декодирование slope-битов (`SlopeType` 1–4) из flags.
- Коллизия AABB с треугольником склона через SAT.
- One-way платформы: посадка только сверху при движении вниз; `down`
  проваливает сквозь.
- `terraria-client` строит реестр из заголовка мира и передаёт его в физику.

**Проверено**

- `cargo test -p terraria-entities`: 13 тестов (физика + свойства/склоны).
- `cargo test --workspace` с `TERRARIA_WORLD`: 81 тест, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (10 textures loaded, 0 missing, 11 draw calls)`.

**Ограничения**

- Свойства тайлов эвристические: точный реестр solid/platform для всех ID
  не восстановлен; wood platform (19) и несколько non-solid ID заданы явно.
- Нет плавного подъёма по склонам, half-block, дверей.
- Константы движения предварительные.

**Дальше**

- Точные свойства тайлов и step-up по склонам.
- NPC, снаряды, урон.

## 2026-12-20 · M4: step-up, NPC, снаряды, урон

**Сделано**

- Step-up по склонам: подъём до 16 px только если блокирует slope без
  solid-тайла; стены по-прежнему непреодолимы.
- Общий AABB-запрос коллизий вынесен в `collision`.
- Платформы дополнены публичным набором ID: 19, 427, 435–439.
- `terraria-core::Rect` для хитбоксов и пересечений.
- NPC-ходок: гравитация, патруль, разворот у стены, жизнь, контактный урон.
- Снаряд: движение, lifetime, остановка о твёрдое, попадание в NPC.
- Игрок: жизнь, урон, i-frames 0.5 s.
- Клиент: NPC и снаряды рисуются overlays, выстрел левой кнопкой мыши,
  прицел по курсору.

**Проверено**

- `cargo test -p terraria-entities`: 23 теста (физика, свойства, склоны,
  платформы, NPC, снаряды, урон).
- `cargo test --workspace` с `TERRARIA_WORLD`: 94 теста, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (10 textures loaded, 0 missing, 11 draw calls)`.

**Ограничения**

- Таблица свойств тайлов частичная: точные solid/platform для всех ID не
  восстановлены.
- NPC AI общий, не повторяет поведение конкретных Terraria NPC; нет добычи.
- Константы движения, урона и i-frames предварительные.

**Дальше**

- Точные свойства тайлов из проверенных данных.
- Инвентарь, оружие и конкретные AI NPC.

## 2026-12-20 · M4: slime AI

**Сделано**

- `Npc::slime`: прыжковый AI с гравитацией, погоней за целью по X,
  разворотом от стены и интервалом между прыжками.
- `update_toward(target)` отделён от `update()`; walker сохранён.
- Клиент спавнит slime и передаёт ему позицию игрока.

**Проверено**

- `cargo test -p terraria-entities`: 25 тестов, включая два slime-теста
  (движение к цели и отсутствие прохода сквозь стену).
- `cargo test --workspace` с `TERRARIA_WORLD`: 96 тестов, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (10 textures loaded, 0 missing, 11 draw calls)`.

**Ограничения**

- Один тип AI; поведение не сверено с оригинальным slime.
- Нет выпадения добычи и анимаций.

**Дальше**

- Инвентарь и оружие.
- Больше AI NPC и точные свойства тайлов.

## 2026-12-20 · M4: инвентарь и использование оружия

**Сделано**

- `ItemDefinition`/`ItemRegistry`/`ItemStack`: стабильные id, max stack,
  weapon stats (`damage`, `use_time`, `projectile_speed`).
- `Inventory`: фиксированные слоты, стекование, переполнение, выбор слота,
  взятие одного предмета.
- `WeaponUse`: cooldown по `use_time`, запрет использования не-оружия.
- Клиент: стартовый лук и факелы в инвентаре, выбор слотов клавишами 1–0,
  выстрел создаёт снаряд с параметрами выбранного оружия.

**Проверено**

- `cargo test -p terraria-entities`: 33 теста, включая стекование,
  переполнение, выбор, cooldown и non-weapon.
- `cargo test --workspace` с `TERRARIA_WORLD`: 104 теста, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (10 textures loaded, 0 missing, 11 draw calls)`.

**Ограничения**

- Item ID и статы предварительные; оригинальные предметы ещё не перенесены.
- Нет HUD, подбора, выпадения, крафта и баффов.

**Дальше**

- HUD/hotbar и подбор предметов.
- Больше AI NPC, точные свойства тайлов и framing.

## 2026-12-20 · M4/M5: подбор предметов и hotbar

**Сделано**

- `terraria-entities::drop::ItemDrop`: гравитация и коллизии, pickup delay,
  частичный подбор с сохранением остатка, деактивация после полного подбора.
- Клиент обновляет дропы, подбирает их в инвентарь и рисует overlay.
- HUD: отдельный screen-space uniform камеры и проход поверх мира; hotbar
  с подсветкой выбранного слота и цветными маркерами предметов.
- Спавн тестовых дропов у игрока для проверки подбора.

**Проверено**

- `cargo test -p terraria-entities --test drop`: 4 теста (падение, задержка,
  пересечение, частичный подбор).
- `cargo test --workspace` с `TERRARIA_WORLD`: 121 тест, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (10 textures loaded, 0 missing, 12 draw calls)`.

**Ограничения**

- HUD без текста и иконок предметов, только цветные маркеры.
- Дропы не выпадают из NPC; тестовые дропы создаются при старте.
- Нет крафта, экипировки и баффов.

**Дальше**

- Выпадение добычи из NPC и подбор в реальном бою.
- Текст/HUD на шрифтах Terraria, затем точный framing.

## 2026-12-20 · M4: loot и летающий NPC

**Сделано**

- Loot-таблица у NPC (`Vec<ItemStack>`), slime и demon eye оставляют Gel.
- При смерти NPC клиент превращает loot в `ItemDrop` рядом с телом.
- Летающий AI `demon_eye`: наведение на цель без гравитации, коллизии с миром.
- Item registry клиента дополнен Gel.

**Проверено**

- `cargo test -p terraria-entities`: 39 тестов, включая loot, flying AI,
  контактный урон и снаряд.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (10 textures loaded, 0 missing, 12 draw calls)`.

**Ограничения**

- Loot всегда гарантирован, без шансов и таблиц по типам NPC.
- Demon eye AI упрощённый, не паритетный.
- Текстовая HUD ещё не реализована.

**Дальше**

- Текстовая HUD на декодированных шрифтах.
- Больше AI и точные свойства тайлов.

## 2026-12-20 · M5: текстовая HUD на DynamicSpriteFont

**Сделано**

- Загрузка `Fonts/Mouse_Text.xnb` через `AssetCache`, page 0 как GPU-текстура.
- Карта глифов: source rect, crop-offset, advance из kerning.
- `layout_text`: перенос строк, пропуск пробелов, fallback на default character.
- UI-проход расширен текстовым диапазоном поверх solid-HUD.
- HUD показывает HP, число NPC/дропов и выбранный предмет.

**Проверено**

- `cargo test -p terraria-client`: 17 тестов, включая kerning, newline,
  пробелы и UV.
- `cargo test --workspace` с `TERRARIA_WORLD`: 126 тестов, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (10 textures loaded, 0 missing, 13 draw calls)`.

**Ограничения**

- Используется только page 0 и ASCII; остальные страницы/языки не подключены.
- Нет точной раскладки Terraria UI, иконок и шрифтов разных размеров.
- Framing остаётся эвристическим.

**Дальше**

- Иконки/текст предметов и полный UI, затем точный framing и больше AI.

## 2026-12-20 · M5: offscreen screenshot и parity-конвейер

**Сделано**

- `terraria-client --screenshot <png>`: рендер в offscreen-текстуру, readback
  через `copy_texture_to_buffer`, распаковка строк с padding 256 и запись PNG.
- Общий `draw` для оконного и offscreen-путей.
- `--zoom` для воспроизводимых кадров.
- Проверка конвейера: собственные кадры → `terraria-tools parity image`.

**Проверено**

- `--screenshot shot1.png --zoom 1.0`: `1280x720`, 13 draw calls.
- `--screenshot shot2.png --zoom 2.0`: 11 draw calls.
- `parity image shot1 shot1` → `0/921600` различий.
- `parity image shot1 shot2 --diff diff.png` →
  `19264/921600 (2.09%)`, mean 2.313, max 249, diff-карта записана.
- `cargo test --workspace` с `TERRARIA_WORLD`: 126 тестов, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Блокер**

- Эталонный кадр оригинальной Terraria 1.4.6.2 не захвачен. Нужен управляемый
  запуск оригинального клиента с фиксированным миром/камерой и ручной
  screenshot; после этого parity-прогон станет содержательным.

**Дальше**

- Захватить эталонные кадры (ручной шаг) и сравнить framing/lighting.
- Продолжать независимые подсистемы: UI, AI, контент.

## 2026-12-20 · M5: реальные иконки предметов

**Сделано**

- `ItemDefinition::icon` — Terraria item texture id.
- Клиент загружает `Images/Item_*.xnb` через `AssetCache` и кэширует их на GPU.
- Hotbar рисует реальные иконки поверх слотов, с сохранением пропорций и
  центрированием; HUD-текст показывает имя и количество.
- Стартовые предметы: Wooden Bow (icon 39), Torch (8), Gel (23).

**Проверено**

- Smoke: `rendered 5 frames (10 world textures, 2 item icons, 0 missing, 15 draw calls)`.
- Offscreen: `--screenshot shot3.png` → 15 draw calls.
- Diff с предыдущим кадром без иконок:
  `362/921600 pixels differ (0.04%)`, diff-карта записана.
- `cargo test --workspace` с `TERRARIA_WORLD`: 127 тестов, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Маппинг item id → texture id известен только для трёх предметов.
- Иконки рисуются по одной текстуре на draw call; атласного батчинга нет.
- HUD всё ещё не повторяет точную раскладку Terraria.

**Дальше**

- Полный item registry с иконками и стеками.
- Атласный батчинг UI и точный framing после эталонных кадров.

## 2026-12-20 · M6: terraria-net framing и handshake

**Сделано**

- Новый крейт `terraria-net`.
- Terraria frame: `u16` длина всей рамки, `u8` message id, payload;
  границы 3..=65535, чистое EOF, отказ при переполнении.
- Payload primitives: little-endian числа, `.NET 7BitEncodedInt`, UTF-8 строки
  с 7-bit длиной, bounds-checked чтение.
- Handshake: `ConnectRequest(Terraria<release>)` → `ContinueConnecting(slot,
  server flags)`.
- Blocking TCP-транспорт и локальный сервер/клиент handshake.

**Проверено**

- `cargo test -p terraria-net`: 12 тестов, включая round-trip, все усечения
  валидной рамки, короткие длины, переполнение, неверную версию/id, хвостовые
  байты и реальный TCP handshake на `127.0.0.1:0`.
- `cargo test --workspace` с `TERRARIA_WORLD`: 139 тестов, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Только начальный handshake; world info, tile sections и player sync не
  реализованы.
- Точный release-номер протокола 1.4.6.2 пока параметр (в тестах 329).
- Нет rate limiting, reconnect и Steam P2P.

**Дальше**

- World Info и tile section messages.
- Rate limiting и защита от медленных/злонамеренных клиентов.

## 2026-12-20 · M6: World Info и Tile Section

**Сделано**

- `World Info (7)`: разбор стабильного префикса (время, флаги, размеры, spawn,
  слои, id, имя, game mode), остаток сохраняется lossless.
- `Tile Section (10)`: header, проверка размеров, zlib-декомпрессия с лимитами,
  сохранение исходного payload для точной обратной записи.
- Добавлена зависимость `flate2` (permissive, pure-Rust backends).

**Проверено**

- `cargo test -p terraria-net`: 20 тестов, включая World Info round-trip,
  усечённое имя, tile-section uncompressed/compressed round-trip, битый zlib,
  усечённый header и неверные размеры.
- `cargo test --workspace` с `TERRARIA_WORLD`: 147 тестов, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Тайлы внутри секции пока не интерпретируются; chest/sign/entity списки не
  разобраны.
- Точный формат сообщений 7/10 для 1.4.6.2 не сверен с живым сервером.

**Дальше**

- Tile decoder и chest/sign/tile-entity секции.
- Rate limiting и fuzz сетевых парсеров.

## 2026-12-20 · M6: Tile Section decoder

**Сделано**

- Полный декодер сетевого tile stream: RLE по строкам, 1–3 flag-байта,
  block/wall id, frame-important координаты, paint, жидкости, wires,
  slope/half-block, actuator/inactive.
- `SectionTile` с полями сетевого формата и конвертацией в `terraria_core::Tile`.
- Chests и signs разбираются в типизированные записи; tile-entity count
  читается, данные сохраняются raw.
- `TileSection::parse(frame, frame_important)` учитывает bitset
  frame-important блоков.
- Исходный stored payload сохраняется для точной обратной записи.

**Проверено**

- `cargo test -p terraria-net`: 24 теста, включая uncompressed/compressed
  section round-trip, frame-important кадр, RLE overflow, усечённый tile stream,
  отрицательный chest count, битый zlib, усечённый header и неверные размеры.
- `cargo test --workspace` с `TERRARIA_WORLD`: 151 тест, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Tile entity payload сохраняется raw, без типизированного разбора.
- Точная совместимость с живым сервером 1.4.6.2 не проверена.
- Обратная запись использует исходный payload; пересборка из изменённых
  тайлов ещё не реализована.

**Дальше**

- Tile entity codecs и пересборка section из модели.
- Fuzz сетевых парсеров и rate limiting.

## 2026-12-20 · M6: rebuild, mutation-тесты, rate limiting

**Сделано**

- `TileSection::encode`/`rebuild`: обратная сборка tile stream из модели,
  включая RLE-разбиение по пределу `i16`, flags, block/wall/frame/paint/liquid,
  wires, slope, actuator, chests/signs и tile-entity tail; повторное zlib-сжатие.
- Мутационные тесты frame reader и Tile Section: сотни искажений валидных
  данных не должны вызывать панику.
- `TokenBucket` для rate limiting: burst, refill по времени, отказ при
  превышении, валидация конфигурации.

**Проверено**

- `cargo test -p terraria-net`: 34 теста, включая rebuild-паритет,
  двухбайтовый RLE на длинном ране, мутации и token bucket.
- Неизменённая uncompressed-секция после rebuild совпадает побайтово.
- `cargo test --workspace` с `TERRARIA_WORLD`: 161 тест, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Tile entity payload по-прежнему raw.
- Rate limiter не подключён к server loop.
- Совместимость с живым сервером 1.4.6.2 не проверена.

**Дальше**

- Tile entity codecs.
- Подключить rate limiting к серверному циклу и добавить reconnect.

## 2026-12-20 · M6: tile entity codecs и rate-limited server loop

**Сделано**

- `tile_entity`: полный набор кодеков 1.4 (TrainingDummy, ItemFrame,
  LogicSensor, DisplayDoll, WeaponsRack, HatRack, FoodPlatter, Pylon,
  DeadCellsDisplayJar, KiteAnchor, CritterAnchor), version-gated поля.
- `TileSection::tile_entities(version)` разбирает сохранённый tail по запросу.
- `Server`: bind/accept/serve_handshake с connection-bucket и отдельным
  packet-bucket на соединение; каждый handshake-пакет расходует токен.

**Проверено**

- `cargo test -p terraria-net`: 43 теста, включая round-trip всех entity types,
  DisplayDoll/HatRack, unknown/truncated entity, connection burst, packet limit
  в handshake и успешный handshake через `Server` на localhost.
- `cargo test --workspace` с `TERRARIA_WORLD`: 170 тестов, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Reconnect и многоклиентный серверный цикл не реализованы.
- Совместимость с живым сервером Terraria 1.4.6.2 не проверена.

**Дальше**

- Reconnect, player sync и больше сообщений протокола.

## 2026-12-20 · M6: player sync и reconnect

**Сделано**

- `Update Player (13)`: slot, control/pulley/misc/sleeping, selected item,
  позиция, опциональная скорость, lossless remainder.
- `SessionRegistry`: слоты игроков, состояние (имя, позиция, жизнь),
  grace-период после обрыва, восстановление или очистка при новом connect.
- TCP-интеграция: handshake → player sync по сокету → disconnect →
  reconnect в пределах grace с восстановлением слота/состояния.

**Проверено**

- `cargo test -p terraria-net`: 54 теста, включая PlayerSync round-trip,
  усечённый payload, reconnect до/после grace, исчерпание слотов и TCP sync+
  reconnect.
- `cargo test --workspace` с `TERRARIA_WORLD`: 181 тест, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Reconnect не имеет identity-token: слот выбирается по первому доступному в
  grace-окне.
- Нет полноценного многоклиентного цикла и остальных sync-сообщений.
- Совместимость с живым сервером 1.4.6.2 не проверена.

**Дальше**

- Identity-token reconnect, многоклиентный цикл и NPC/item sync.

## 2026-12-20 · M6: identity-token reconnect и session loop

**Сделано**

- `SessionRegistry`: identity-token на слот, резервирование слота в grace,
  reconnect только по совпадающему токену, очистка после grace.
- Session-сообщения 250/251 (`SessionRequest`/`SessionResponse`) как
  документированное расширение протокола.
- `SessionServer`: accept-loop, handler-поток на клиента, handshake, session
  exchange, чтение `Update Player` до EOF и обновление состояния игрока.
- TCP-интеграция: два клиента получают разные слоты; клиент A шлёт sync,
  отключается; клиент C с токеном A восстанавливает слот и состояние.

**Проверено**

- `cargo test -p terraria-net`: 58 тестов, включая token mismatch,
  reservation, session message round-trip и multi-client TCP sync/reconnect.
- `cargo test --workspace` с `TERRARIA_WORLD`: 185 тестов, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Session-сообщения 250/251 не совместимы с ванильным Terraria-сервером.
- NPC/item/world-data sync ещё нет.
- Reconnect-токен не является криптографическим секретом (монотонный счётчик).

**Дальше**

- NPC/item sync и криптостойкий reconnect-токен.
- Steam P2P и проверка с живым сервером.

## 2026-12-20 · M6: NPC и item sync codecs

**Сделано**

- `NPC Update (23)`: slot, позиция/скорость, target, flags, AI-float'ы,
  net id, optional difficulty/strength/life, lossless remainder.
- `Item Drop (21)`: slot, позиция/скорость, stack, prefix, no-delay, net id.
- SessionServer handler уже принимает `Update Player`; NPC/item кодеки
  готовы к broadcast-слою.

**Проверено**

- `cargo test -p terraria-net`: 65 тестов, включая NPC/item round-trip,
  усечённые payload, неверный life width, wrong ids и TCP-передачу обоих
  сообщений.
- `cargo test --workspace` с `TERRARIA_WORLD`: 192 теста, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Серверный broadcast NPC/item изменений ещё не реализован.
- Формат не сверен с живым сервером 1.4.6.2.

**Дальше**

- Broadcast NPC/item sync между клиентами и криптостойкий reconnect-токен.
- Steam P2P.

## 2026-12-20 · M6: NPC/item broadcast

**Сделано**

- `SessionServer` хранит hub sender-каналов по слотам.
- На каждое соединение: writer-поток, читающий канал и пишущий frames в сокет.
- Входящие `NPC Update`/`Item Drop` валидируются и рассылаются остальным
  клиентам без эха отправителю.
- Мёртвые каналы удаляются из hub.

**Проверено**

- `cargo test -p terraria-net`: 66 тестов, включая TCP-тест: клиент A шлёт
  NPC и item sync, клиент B получает и разбирает оба сообщения.
- `cargo test --workspace` с `TERRARIA_WORLD`: 193 теста, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Сервер пока ретранслирует клиентские сообщения; авторитетной симуляции
  NPC/items нет.
- Reconnect-токен не криптостойкий.
- Совместимость с живым сервером 1.4.6.2 не проверена.

**Дальше**

- Авторитетная серверная симуляция и криптостойкий токен.
- Steam P2P.

## 2026-12-20 · M6: CSPRNG-токен и серверный entity snapshot

**Сделано**

- Reconnect-токен теперь из OS CSPRNG (`getrandom`); при ошибке RNG слот
  не выдаётся.
- `ServerEntities` хранит последние валидированные NPC/item состояния.
- Hub рассылает обновления остальным клиентам, а новому клиенту после session
  response отправляется snapshot через его writer-поток.

**Проверено**

- `cargo test -p terraria-net`: 67 тестов, включая late-join snapshot по TCP.
- `cargo test --workspace` с `TERRARIA_WORLD`: 194 теста, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Сервер хранит и распространяет состояние, но ещё не симулирует NPC/items
  самостоятельно: обновления приходят от клиентов.
- Токен криптостойкий, но транспорт не шифруется.
- Совместимость с живым сервером 1.4.6.2 не проверена.

**Дальше**

- Авторитетный tick симуляции NPC/items на сервере.
- Шифрование транспорта и Steam P2P.

## 2026-12-20 · M6: серверный tick NPC/items

**Сделано**

- `SimulationConfig`: скорость NPC, гравитация items, границы мира.
- `ServerEntities::tick`: NPC идёт к ближайшему подключённому игроку, item
  интегрирует скорость/гравитацию и отражается от границ.
- `SessionServer::tick`: шаг симуляции + broadcast обновлений всем клиентам.
- `SessionRegistry::player_positions` для целей симуляции.

**Проверено**

- `cargo test -p terraria-net`: 69 тестов, включая TCP-тест, где клиент B
  получает после tick изменённые сервером NPC/item, а не исходные данные A.
- `cargo test --workspace` с `TERRARIA_WORLD`: 196 тестов, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Симуляция без мира: нет коллизий NPC/items с тайлами, AI-контента и урона
  по серверным правилам.
- Транспорт не шифруется.
- Совместимость с живым сервером 1.4.6.2 не проверена.

**Дальше**

- Подключить мир к серверной симуляции и добавить урон/спавн.
- Шифрование транспорта и Steam P2P.

## 2026-12-20 · M4/M7: boss AI-прототип

**Сделано**

- Eye of Cthulhu: полёт без гравитации, hover над игроком, периодические
  рывки к цели, ускорение и сокращение интервала во второй фазе.
- Переход во вторую фазу при жизни ≤ 50%.
- Доступ к фазе и скорости NPC для тестов и отладки.
- Клиент спавнит босса и рисует его отдельным цветом overlay.

**Проверено**

- `cargo test -p terraria-entities`: 42 теста, включая hover, phase transition
  и проверку скорости рывка.
- `cargo test --workspace` с `TERRARIA_WORLD`: 199 тестов, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (10 world textures, 2 item icons, 0 missing, 15 draw calls)`.

**Ограничения**

- Boss-прототип: нет оригинальных статов, фазовых атак, слуг, дропа и
  текстур; поведение не сверено с Terraria.
- Нет серверной авторитетности для боссов.

**Дальше**

- Больше AI и атак боссов, дроп, серверная симуляция.
- Точный framing после эталонных кадров.

## 2026-12-20 · M5: аудио-подсистема

**Сделано**

- `terraria-audio`: декодирование XNB `SoundEffect` в f32 (PCM 8/16/24/32,
  float32).
- Миксер голосов: громкость, сумма, остановка, линейный resampling,
  mono→stereo.
- `AudioEngine` на cpal 0.18: default device, f32/i16/u16, callback-микс,
  сбор ошибок потока.
- Реальный звук `Coin_0`: 44 100 Hz, 1 канал, 30 737 frames.
- Ручной smoke `play_coin` успешно открыл поток и воспроизвёл звук.

**Проверено**

- `cargo test -p terraria-audio` с `TERRARIA_DIR`: 12 тестов, 0 падений.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: 211 тестов,
  0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- XACT-музыка (`xgs`/`xsb`/`xwb`) не реализована.
- Нет пространственного звука, категорий, вариаций и loop-регионов.
- Клиент пока не проигрывает игровые звуковые события.

**Дальше**

- XACT/XWB парсер и музыка.
- Подключить звуковые события к клиенту.

## 2026-12-20 · M5: клиентские звуковые события и XWB

**Сделано**

- Клиент загружает `Coin_0`/`Coin_1` из установки и проигрывает их на выстрел
  и подбор предмета; отсутствие аудиоустройства не останавливает игру.
- Исследован `Wave Bank.xwb`: WBND/version 46, 104 entry, ADPCM-формат,
  segment table и quirk длины wave data (256-байтовые единицы).
- Зафиксирован блокер музыки: нужен ADPCM-декодер и разбор XGS/XSB cues.

**Проверено**

- Smoke клиента: `audio: 2 sounds loaded`, кадр отрисован.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: 211 тестов,
  0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Музыка не воспроизводится: ADPCM-декодер и XACT cue mapping не реализованы.
- Нет пространственного аудио и точных громкостей звуковых событий.

**Дальше**

- ADPCM-декодер и XGS/XSB cue mapping.
- Звуковые события для большего числа действий.

## 2026-12-20 · M5: XWB и ADPCM-музыка

**Сделано**

- Ленивый XWB reader: header, bank data, entry metadata, чтение волны.
- MS ADPCM decoder с grouped header и adaptation table.
- Установлен фактический block size XACT: `(stored + 22) * channels`.
- Трейлинг неполного ADPCM-блока отбрасывается.
- Пример `play_music`: декодирование entry 0 и воспроизведение двух секунд.

**Проверено**

- `cargo test -p terraria-audio` с `TERRARIA_DIR`: 19 тестов.
- Реальный `Wave Bank.xwb`: 104 entry, entry 0 ADPCM 44.1 kHz stereo,
  первый блок декодируется в 256 PCM samples.
- `cargo run -p terraria-audio --example play_music`: exit 0.
- `cargo test --workspace`: 218 тестов, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- XGS/XSB cue mapping, loop-регионы и категории ещё не разобраны.
- Нет спектрограммного сравнения с оригинальным плеером.

**Дальше**

- XGS/XSB cue mapping и loop-регионы.
- Дальше контент, боссы и точный framing.

## 2026-12-20 · M5: XSB cue mapping и loop-регионы

**Сделано**

- `XsbCueMap` для XSB v46: header offsets, simple cue index, name offsets,
  sound entries; имя cue → wave index.
- Реальная карта: `Music_1 → 2`, `Music_2 → 1`, `Music_3 → 0`.
- `Mixer::play_looping` и loop-wrap по `[start, end)`.
- `play_music` выбирает `Music_1` по имени и использует loop-регион XWB.

**Проверено**

- `cargo test -p terraria-audio` с `TERRARIA_DIR`: 25 тестов, включая
  synthetic XSB, реальные 104 cue и loop-wrap.
- `cargo run -p terraria-audio --example play_music`: exit 0.
- `cargo test --workspace`: 224 теста, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- XGS global settings (категории/громкость) не разобраны.
- Сложные cues и variations не поддерживаются.
- Loop-границы не сверены с оригиналом.

**Дальше**

- XGS categories, complex cues и variations.
- Параллельно контент, боссы, framing, .plr/.map.

## 2026-12-20 · M5: музыка в клиенте; XGS исследован

**Сделано**

- Клиент при старте выбирает `Music_1` через `CueMap` и играет её с loop
  region из XWB.
- Проведена инвентаризация `TerrariaMusic.xgs`: header-поля, offset'ы,
  имена категорий `Global`/`Default`/`Music` и переменных.
- Создан `docs/reference/xgs-settings.md` с известными фактами и блокером.

**Проверено**

- Client smoke: `music: Music_1 (wave 2)`, затем кадры отрисованы.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: 224 теста,
  0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Блокер**

- Category entry XGS (30 байт на 3 категории) не имеет подтверждённой
  семантики полей; кодировку volume нельзя угадывать. Нужен открытый reader
  или runtime oracle.

**Дальше**

- Восстановить XGS category volume из проверенного источника.
- Продолжать независимые подсистемы: контент, боссы, framing.

## 2026-12-20 · M5: XGS categories и громкость музыки

**Сделано**

- `terraria-audio::xgs::XgsSettings`: header, category entries (10 байт),
  имена через name-index table, parent/visibility/fade/instance limit.
- Volume byte → dB → linear amplitude по формуле XACT.
- Клиент применяет `Music` category volume к музыкальному голосу.
- Реальная XGS: 3 категории, `Default`/`Music` с parent `Global`.

**Проверено**

- `cargo test -p terraria-audio` с `TERRARIA_DIR`: 30 тестов, включая
  synthetic XGS, bad magic/version/offset и реальный XGS.
- Client smoke: `music: Music_1 (wave 2) (category volume 1.001)`.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: 229 тестов,
  0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- XGS variables, RPC presets и DSP-параметры не подключены.
- Сложные cues/variations XSB не поддерживаются.
- Громкость не сверена с оригинальным проигрывателем.

**Дальше**

- XGS variables/RPC и сложные cues.
- Контент, боссы, framing, .plr/.map.

## 2026-12-20 · M5: XGS variables/RPC и XSB variations

**Сделано**

- XGS variables: accessibility, initial/min/max, имена через name-index.
- XGS RPC: variable, parameter, точки (x/y/type).
- XSB complex cues: variation-таблицы типов 0/1/3/4, вложенные simple
  sounds, несколько wave-target'ов на cue.
- `CueMap::cues` возвращает все цели, `wave_for` — первую.

**Проверено**

- `cargo test -p terraria-audio` с `TERRARIA_DIR`: 35 тестов, включая
  synthetic XGS variables/RPC, real XGS (8 variables, 1 RPC), variation waves,
  variation→sound, complex cue→sound, unsupported variation и большой count.
- `cargo test --workspace`: 234 теста, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- XGS DSP presets/params и runtime-применение RPC не реализованы.
- Complex sounds с clip-графами не разрешаются в волны.
- Громкость не сверена с оригиналом.

**Дальше**

- DSP и runtime RPC.
- Контент, боссы, framing, .plr/.map.

## 2026-12-20 · M5: DSP-параметры и runtime RPC

**Сделано**

- XGS DSP presets: accessibility, parameter count; параметры
  (type/value/min/max/unknown) отдельным блоком.
- `evaluate_rpc`: линейная интерполяция, клампинг за диапазоном.
- `volume_rpc_gain`: RPC переменной `Volume`, перевод hundredths-of-dB в
  amplitude.
- Клиент: `--music-volume` (0..1), gain применяется к музыкальному голосу.

**Проверено**

- `cargo test -p terraria-audio` с `TERRARIA_DIR`: 35 тестов, включая
  synthetic DSP, RPC-интерполяцию и реальную кривую `Volume`.
- Client smoke: `RPC gain 1.995` при music volume 1.0.
- `cargo test --workspace`: 234 теста, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- DSP-параметры не применяются к аудио-эффектам.
- RPC `kind` не интерпретируется.
- Громкость не сверена с оригинальным проигрывателем.

**Дальше**

- DSP-эффекты и проверка громкости.
- Контент, боссы, framing, .plr/.map.

## 2026-12-20 · M6: авторитетный GameState

**Сделано**

- Новый крейт `terraria-server`: владение миром, реестром тайлов, слотами
  игроков, NPC и снарядами.
- `GameState::tick`: физика игроков, наведение NPC на ближайшего игрока,
  контактный урон, движение снарядов и попадания, удаление неактивных.
- `npc_snapshots`: преобразование серверных NPC в `NpcSync` для сети.
- API для добавления/удаления игроков, NPC и снарядов.

**Проверено**

- `cargo test -p terraria-server`: 6 тестов (движение slime к игроку,
  контактный урон, смерть NPC от снаряда, приземление игрока, snapshot
  round-trip, удаление игрока).
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: 240 тестов,
  0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- TCP-цикл сервера ещё не подключён к `GameState`.
- Нет спавна контента, bosses-логики в серверном tick и сохранения игроков.
- DSP-эффекты XGS не применяются.

**Дальше**

- Подключить `GameState` к `SessionServer`, добавить спавн контента.
- DSP-эффекты и точный framing.

## 2026-12-20 · M6: GameServer связывает симуляцию и сеть

**Сделано**

- `terraria-net::SessionServer::broadcast_npc`: сохранение NPC в серверном snapshot-состоянии и рассылка клиентам.
- `terraria-server::GameServer`: владеет `SessionServer` и `GameState`, делегирует accept-loop и публикует NPC-снапшоты после каждого tick.
- `GameServer::tick`: шаг симуляции → `npc_snapshots` → broadcast.
- TCP-тест: клиент подключается, сервер тикает мир, клиент получает авторитетное NPC-состояние по сети.

**Проверено**

- `cargo test -p terraria-server`: 7 тестов, включая TCP-публикацию.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: 241 тест,
  0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Полного серверного цикла с несколькими игроками, reconnect и спавном контента
  ещё нет.
- Нет серверной симуляции boss-фаз и item lifecycle.
- DSP-эффекты не применяются.

**Дальше**

- Спавн контента и многоклиентный серверный цикл.
- DSP-эффекты и точный framing.

## 2026-12-20 · M6: серверный спавн и multi-client NPC

**Сделано**

- `GameServer::spawn_npc`: добавляет NPC в `GameState` и сразу публикует его всем клиентам.
- Публикация NPC вынесена в общий `publish_npcs`, используется tick и spawn.
- TCP-тест с двумя клиентами: оба получают серверный spawn и последующий tick-update.

**Проверено**

- `cargo test -p terraria-server`: 8 тестов.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: 242 теста,
  0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Спавн только NPC; item spawn и удаление сущностей на сервере ещё нет.
- Нет boss-фаз, loot и полного серверного цикла.
- DSP-эффекты XGS не применяются.

**Дальше**

- Item spawn/lifecycle, boss-фазы и полный серверный цикл.
- DSP-эффекты и точный framing.

## 2026-12-20 · M6: серверный loot lifecycle

**Сделано**

- `GameState` хранит item drops и обновляет их физикой каждый tick.
- При смерти NPC его loot превращается в `ItemDrop`.
- `GameState::item_snapshots` отдаёт `ItemSync` для сети.
- `SessionServer::broadcast_item` сохраняет item в серверном snapshot-состоянии и рассылает клиентам.
- `GameServer` публикует и NPC, и items после tick/spawn.
- TCP-тест: сервер убивает NPC, клиент получает item-drop.

**Проверено**

- `cargo test -p terraria-server`: 11 тестов (8 game + 3 TCP).
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: 245 тестов,
  0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Item pickup на сервере не реализован: drops остаются в мире.
- Нет boss-loot-таблиц и полного серверного цикла.
- DSP-эффекты XGS не применяются.

**Дальше**

- Item pickup/lifetime, boss loot и полный серверный цикл.
- DSP-эффекты и точный framing.

## 2026-12-20 · M6: серверный pickup, lifetime и boss loot

**Сделано**

- `ItemDrop` получил настраиваемое время жизни; просроченный дроп
  деактивируется.
- `GameState` хранит `Inventory` на игрока и `ItemRegistry`; подбор идёт в
  инвентарь, остаток остаётся в мире.
- `GameState` обновляет дропы физикой и удаляет подобранные/истёкшие.
- Eye of Cthulhu оставляет два предмета (Gel и Demonite Ore).
- Клиентский item registry дополнен Demonite Ore.

**Проверено**

- `cargo test -p terraria-server`: 14 тестов (11 game + 3 TCP).
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: 249 тестов,
  0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Нет boss-loot-шансов, item ownership и полного серверного цикла.
- DSP-эффекты XGS не применяются.
- Точный framing по-прежнему требует эталонных кадров.

**Дальше**

- Дополнительные боссы и AI, полный серверный цикл.
- DSP-эффекты и точный framing.

## 2026-12-20 · Модель тайлов: active отдельно от type

**Сделано**

- `Tile.active` отделён от `block`: тип 0 (Dirt) может быть активным.
- `is_active()` сохраняет совместимость с ненулевыми типами.
- Обновлены `.wld` reader/writer, network tile section, collision и рендер.
- `SectionTile.active` для сетевого формата.
- Клиент теперь загружает текстуру Dirt.

**Проверено**

- Реальный мир: 2 669 096 активных тайлов, из них 259 870 Dirt
  (раньше Dirt ошибочно считался воздухом).
- Round-trip `.wld` сохраняется.
- Smoke клиента: 11 world textures, 0 missing, 16 draw calls.
- `cargo test --workspace`: все тесты зелёные.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Мир всё ещё загружается из оригинального сохранения; собственная генерация
  мира не реализована.
- Точный framing/lighting не паритетны.

**Дальше**

- Собственная генерация мира и дальнейшее расширение контента.

## 2026-12-20 · M3: детерминированная генерация мира

**Сделано**

- `SplitMix64` в `terraria-core` для воспроизводимых последовательностей.
- `terraria-world::generation`: конфиг `width/height/seed/dirtDepth/caveThreshold`.
- Генерация: fBm-рельеф, grass/dirt/stone слои, пещеры по 2D-шуму,
  bedrock-полоса и очищенный spawn-карман.
- Возвращается `GeneratedWorld { world, spawnX, spawnY }`.

**Проверено**

- Одинаковый seed даёт идентичные тайлы и spawn.
- Разные seed расходятся.
- Surface = grass, ниже dirt, глубже есть stone.
- Spawn-карман свободен.
- Пещеры присутствуют.
- Все workspace-тесты проходят; `cargo clippy ... -D warnings` чисто.

**Ограничения**

- Это не паритетная генерация Terraria: нет биомов, руд, структур,
  деревьев, жидкостей и точных алгоритмов оригинального worldgen.
- Генератор пока не подключён к клиенту как источник мира.
- Точный framing/lighting не паритетны.

**Дальше**

- Подключить генератор к клиенту и добавить биомы/руды/структуры.
- Точный framing после захвата эталонов.

## 2026-12-20 · M3/M5: сгенерированный мир в клиенте

**Сделано**

- `LoadedWorld` больше не зависит от `WorldInfo`: хранит name/spawn напрямую.
- `terraria-client --generate <seed>` создаёт мир генератором, строит tile registry,
  освещение и запускает обычный клиент.
- `--world` и `--generate` взаимоисключающие; требуется ровно один источник.
- Добавлен тест загрузки сгенерированного мира.

**Проверено**

- `cargo run -p terraria-client -- --generate 123 --install <game> --frames 5`:
  `loaded Generated 123 (4200x1200), spawn (2100, 493)`, отрисовано 5 кадров,
  3 world textures, 0 missing.
- `cargo test -p terraria-client`: 19 тестов, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Генерация не паритетна Terraria: нет биомов, руд, структур, деревьев и жидкостей.
- Точный framing/lighting не паритетны.

**Дальше**

- Биомы, руды и структуры в генераторе.
- Точный framing после захвата эталонов.

## 2026-12-20 · M3: биомы, руды и руины в worldgen

**Сделано**

- Пустынные края: sand вместо grass/dirt на первых/последних 10% ширины.
- Рудные жилы (Copper/Iron/Silver/Gold) эллиптическими кластерами только в stone,
  с зависимостью типа от глубины.
- Детерминированные подземные руины: вырезанная комната, каменный пол,
  факел.
- Количество руд/руин масштабируется от площади/ширины мира.

**Проверено**

- `cargo test -p terraria-world --test generation`: 8 тестов, включая
  пустынные края, наличие руд и факела в руинах.
- `cargo run -p terraria-client -- --generate 123 ... --frames 5`:
  4 world textures, 0 missing, 9 draw calls.
- `cargo test --workspace`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Биомы/руды/структуры упрощённые, не паритетны Terraria.
- Нет деревьев, жидкостей, сундуков и сложных структур.
- Точный framing/lighting не паритетны.

**Дальше**

- Деревья, жидкости, сундуки и более сложные структуры.
- Точный framing после эталонов.

## 2026-12-20 · M3/M5: деревья, вода и рендер жидкостей

**Сделано**

- Детерминированные surface-деревья: ствол и крона из tile 5 только на grass.
- Подземные водоёмы в воздушных карманах с твёрдым полом.
- Клиентский liquid-слой: вода/лава/мёд/shimmer рисуются overlay-квадом
  с прозрачностью по количеству и поверх блоков.
- Liquid-группа использует fallback-текстуру и не увеличивает missing-count.

**Проверено**

- `cargo test -p terraria-world --test generation`: 10 тестов, включая деревья
  и воду.
- `cargo test -p terraria-client`: 20 тестов, включая порядок Wall→Block→Liquid.
- `cargo run -p terraria-client -- --generate 123 ...`: 5 world textures,
  11 draw calls, 0 missing.
- `cargo test --workspace`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Деревья и вода статические, без симуляции жидкостей и роста.
- Сундуки в worldgen ещё не размещаются.
- Точный framing/lighting не паритетны.

**Дальше**

- Сундуки и более сложные структуры, симуляция жидкостей.
- Точный framing после эталонов.

## 2026-12-20 · M5/M6: DSP-цепочка и servants

**Сделано**

- `terraria-audio::dsp`: one-pole low-pass и feedback echo, упорядоченная
  `DspChain`.
- `Mixer` применяет DSP-цепочку к итоговому миксу; API `dsp_mut`/`set_dsp`.
- XGS DSP parameters остаются разобранными данными: их type→effect mapping
  не установлен, в реальном XGS DSP preset'ов нет.
- Eye of Cthulhu во второй фазе периодически призывает servant NPC,
  с интервалом и лимитом.

**Проверено**

- `cargo test -p terraria-audio`: 40 тестов, включая low-pass, echo, порядок
  эффектов и применение DSP в микшере.
- `cargo test -p terraria-server`: 15 тестов, включая servant-спавн.
- `cargo test --workspace`: 255 тестов, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- DSP-эффекты не управляются XGS-параметрами.
- Boss-поведение прототипное, без оригинальных статов и атак.
- Точный framing требует эталонных кадров.

**Дальше**

- Больше боссов/AI и полный серверный цикл.
- Точный framing после захвата эталонов.

## 2026-12-20 · M4/M7: King Slime и публикация фазы

**Сделано**

- King Slime: большой slime-босс с прыжками к игроку, телепортом при
  дистанции > 600 px и второй фазой ниже 50% жизни.
- Фаза босса попадает в `NpcSync.ai[0]`, поэтому клиент получает
  авторитетное состояние.
- Исправлена граница мира: небо над миром открыто, нижняя/боковые границы
  твёрдые.

**Проверено**

- `cargo test -p terraria-entities`: 46 тестов, включая прыжки King Slime,
  phase 2, телепорт и открытое небо.
- `cargo test -p terraria-server`: TCP-тест публикует King Slime и его
  phase 2 клиенту.
- `cargo test --workspace`: 260 тестов, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Boss-поведение прототипное, не сверено с оригинальными параметрами.
- Нет серверной атаки/урона по правилам Terraria.
- Точный framing по-прежнему требует эталонных кадров.

**Дальше**

- Дополнительные боссы и атаки, серверный урон и дроп.
- Точный framing после захвата эталонов.

## 2026-12-20 · M7: boss-specific servants и loot по TCP

**Сделано**

- Eye of Cthulhu во второй фазе призывает demon eye, King Slime — slime.
- Boss-loot публикуется клиентам: TCP-тест получает Gel и Demonite Ore после смерти Eye of Cthulhu.
- Фаза босса передаётся в `NpcSync.ai[0]`.

**Проверено**

- `cargo test -p terraria-server`: 18 тестов (13 game + 5 TCP).
- `cargo test --workspace`: 262 теста, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Boss-атаки остаются контактными/призывными; нет полноценных projectile-атак и серверного урона по правилам Terraria.
- Boss-параметры прототипные.
- Точный framing не восстановлен.

**Дальше**

- Boss projectile-атаки, урон и фазы по оригинальным правилам.
- Точный framing после эталонных кадров.

## 2026-12-20 · M6/M7: boss hazards и Player HP

**Сделано**

- Серверные hazard-снаряды боссов: движение к ближайшему игроку, время жизни,
  коллизия с игроком и урон.
- `Player HP (16)` codec и публикация изменений здоровья через
  `SessionServer`; HP хранится в snapshot-состоянии.
- `GameServer` отслеживает последнее известное HP и рассылает только изменения.
- Boss-specific servants: Eye → demon eye, King Slime → slime.

**Проверено**

- `cargo test -p terraria-server`: 20 тестов (14 game + 6 TCP).
- `cargo test --workspace`: 267 тестов, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Hazard-урон и boss-атаки прототипные, не по точным правилам Terraria.
- Нет полноценного серверного цикла и всех sync-сообщений.
- Точный framing не восстановлен.

**Дальше**

- Boss-атаки/урон по оригинальным правилам и больше боссов.
- Точный framing после захвата эталонов.

## 2026-12-20 · M7: boss-паттерны и hazard→HP

**Сделано**

- Eye of Cthulhu: тройной веер hazard-снарядов.
- King Slime: радиальный залп из 8 снарядов.
- Каждый hazard имеет свой урон и время жизни.
- TCP-тест цепочки: boss hazard ранит игрока → сервер публикует `Player HP` клиенту.

**Проверено**

- `cargo test -p terraria-server`: 23 теста (16 game + 7 TCP).
- `cargo test --workspace`: 270 тестов, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Паттерны и урон прототипные, не по точным правилам Terraria.
- Нет полноценного серверного цикла и всех sync-сообщений.
- Точный framing не восстановлен.

**Дальше**

- Больше боссов/AI и урон по оригинальным правилам.
- Точный framing после эталонных кадров.

## 2026-12-20 · M3/M5: освещение и сравнение скриншотов

**Сделано**

- `terraria-world::Lighting`: per-tile RGB, небесный свет до первого
  непрозрачного блока, BFS-распространение, разное затухание для блоков,
  стен и воздуха, источники света (факелы, лава).
- Клиент вычисляет свет при загрузке и умножает его на цвет тайлов/стен
  в вершинном tint.
- `terraria-tools parity image`: сравнение PNG, метрики (differing, mean,
  max), diff-карта, ненулевой код при расхождениях.

**Проверено**

- `cargo test -p terraria-world`: 9 тестов, включая освещение.
- `cargo test --workspace` с `TERRARIA_WORLD`: 116 тестов, 0 падений.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Parity CLI: одинаковые PNG → `0/77760` различий; разные →
  `40872/77760 (52.56%)`, diff-карта записана.
- Smoke клиента: `rendered 5 frames (10 textures loaded, 0 missing, 11 draw calls)`.

**Ограничения**

- Освещение не паритетное: один сэмпл на тайл, упрощённая модель
  поглощения и цветовых источников.
- Эталонные скриншоты оригинальной Terraria ещё не захвачены; инструмент
  сравнения готов, но эталоны нужно добавить локально.
- Framing остаётся эвристическим.

**Дальше**

- Захват эталонных кадров и итерации освещения/framing по diff-метрикам.
- HUD инвентаря и подбор предметов.

## 2026-12-20 · M5: измерена сетка атласа 18×18

**Сделано**

- По alpha-структуре `Tiles_0` установлено: кадр занимает 18×18 px,
  из них 16×16 контента и 2 px прозрачного паддинга справа/снизу.
- `Wall_1` (468×180) раскладывается ровно в 26×10 таких ячеек.
- Эвристические source-координаты блоков и стен переведены с шага 16 на 18;
  точные `frameX/frameY` уже хранятся в этой сетке.

**Проверено**

- `cargo test -p terraria-client`: 14 тестов, включая UV для блока и стены.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (10 textures loaded, 0 missing, 11 draw calls)`.

**Ограничения**

- Выбор кадра для обычных блоков/стен остаётся neighbor-эвристикой, а не
  точным алгоритмом Terraria. Исправлен только шаг сетки.

**Дальше**

- Восстановить точные правила выбора кадров и сравнить со скриншотами.

## 2026-12-20 · M3: симуляция жидкостей

**Сделано**

- `terraria-world::liquids`: детерминированный `step`/`settle` по
  прямоугольной `TileRegion`.
- Вода перетекает вниз в свободные тайлы, затем выравнивается по
  горизонтали с соседями того же типа; твёрдые блоки непроходимы.
- Разные типы жидкостей не смешиваются; `LiquidStats` считает переносы и шаги.
- `total_liquid` для проверки сохранения количества.

**Проверено**

- `cargo test -p terraria-world` (library + generation + lighting + world):
  23 теста, 0 падений.
- Падение вниз, горизонтальное растекание, удержание в бассейне с
  сохранением суммы (255 на дне), блокировка твёрдым полом.
- `cargo test --workspace`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Простая дискретная модель: один проход вниз + горизонтальное выравнивание,
  не оригинальный алгоритм Terraria.
- Нет взаимодействий лава+вода, испарения, поглощения губкой и давления.
- Симуляция пока не подключена к серверному tick или клиенту.
- Точный framing/lighting не паритетны.

**Дальше**

- Подключить симуляцию к игровому циклу и добавить взаимодействия жидкостей.
- Сундуки и структуры; точный framing после эталонов.

## 2026-12-20 · M4/M5: добыча/установка блоков и инкрементальное освещение

**Сделано**

- `terraria-world::edits`: `mine` снимает блок, сохраняя стену, жидкость, краску
  и flags; `place` ставит блок только в сухой свободный тайл.
- `Lighting::update_columns`: пересчёт полных колонок после правки с расширением
  на `MAX_LIGHT_RADIUS` в стороны; результат совпадает с полным `compute`.
- Клиент: добыча блоков выбранной киркой с накоплением урона по тайлу,
  установка блоков правой кнопкой с расходом предмета.
- Дроп и подбор выкопанных блоков; таблица предметов расширена землёй, камнем,
  деревом, песком, рудами и медной киркой.
- После каждой правки жидкость в окрестности 33×129 устаканивается,
  освещение пересчитывается только для затронутых колонок.
- Исправлен баг освещения: неактивный тайл типа Dirt считался непрозрачным
  и гасил целые колонки (весь мир был тёмным). Теперь свет блокирует только
  активный твёрдый блок.

**Проверено**

- `terraria-world::lighting` тест: после добычи, установки и переноса факела
  инкрементальный свет побайтно совпадает с полным пересчётом на мире 80×60.
- `terraria-world::edits`: 4 теста (сохранение жидкости/стены, воздух,
  установка, занятые и мокрые тайлы отклоняются).
- `terraria-client::interaction`: 5 тестов, включая полный цикл
  «вода над блоком → блок выкопан → вода утекла вниз, масса 255 сохранена».
- `loads_a_real_world_when_available`: свет в точке spawn > 100 (после фикса).
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Правила добычи (hit points, pickaxe power) и таблица дропа эвристические,
  не из оригинальных данных Terraria.
- Нет анимации удара, частиц и звуков добычи; установка без проверки
  соседства и без смещения жидкости.
- Освещение по-прежнему не паритетно оригиналу.

**Дальше**

- Сундуки и структуры; взаимодействие лава+вода; больше типов блоков/предметов.
- Точный framing/lighting после эталонных кадров.

## 2026-12-20 · M4/M5: смерть и респавн игрока

**Сделано**

- `Player`: `is_dead`, `heal` с клампом по максимуму, `respawn` (полная жизнь,
  позиция, сброс скорости и краткая неуязвимость).
- Клиент: пока игрок мёртв, физика и контактный урон NPC не применяются;
  через 3 секунды игрок возрождается в точке спавна.
- HUD показывает «You were slain... respawn in N» с обратным отсчётом.

**Проверено**

- `cargo test -p terraria-entities --test player`: 12 тестов, включая
  кламп лечения, смерть при нуле жизни и респавн с неуязвимостью.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Нет штрафов за смерть, выпадения предметов и серверного респавна.
- Время респавна фиксированное (3 с), а не как в оригинале.
- Точный framing/lighting не паритетны.

**Дальше**

- Серверный респавн, штрафы за смерть и больше боссов.
- Сундуки, крафт и точный framing после эталонов.

## 2026-12-20 · M3/M4/M5: сундуки (хранение, лут, UI, перенос)

**Сделано**

- `terraria-world::chest`: `Chest` с именем и фиксированными слотами,
  `ChestItem`, операции `add`/`take`/`drain`/`is_empty`.
- `World` хранит сундуки по позиции тайла: `chest`/`chest_mut`/`set_chest`/
  `remove_chest`/`chests`/`chest_count`, с проверкой границ мира.
- `edits::mine` возвращает `MinedBlock { tile, chest }`: сундук отсоединяется
  вместе с содержимым и больше не висит в мире.
- Worldgen: руины содержат сундук (тайл 21) с записью `Chest` в мире.
- Клиент: правый клик по сундуку открывает панель, левый клик по слоту
  переносит стак в инвентарь (с возвратом остатка), Escape закрывает панель.
- Пустые сундуки детерминированно заполняются стартовым лутом по позиции;
  выкопка сундука высыпает его содержимое как дропы.
- Панель сундука рисуется над hotbar: фон, сетка слотов, подсветка под
  курсором, иконки предметов и заголовок.

**Проверено**

- `cargo test -p terraria-world`: 37 тестов (14 lib + 11 generation +
  4 lighting + 8 world), включая хранение/удаление сундуков, лут при выкопке
  и наличие сундуков в сгенерированных руинах.
- `cargo test -p terraria-client`: 32 теста, включая детерминированный лут,
  сохранение существующего лута, пропуск неизвестных id, перенос стака,
  пустой слот и геометрию панели.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Сундуки реальных `.wld` пока не переносятся в `World`: в сохранении
  хранятся Terraria item ids, а реестр клиента использует собственные id.
- Нет перетаскивания предметов, переименования, сортировки и сохранения
  сундуков обратно в `.wld`.
- UI упрощённый: нет тултипов, звуков открытия и анимации.
- Точный framing/lighting не паритетны.

**Дальше**

- Крафт и рецепты; перенос сундуков в сохранения при появлении общего
  пространства item ids.
- Больше боссов и точный framing после эталонных кадров.

## 2026-12-20 · M4/M5: крафт (рецепты, станции, UI)

**Сделано**

- `terraria-entities::crafting`: `Recipe` (output, ingredients, optional
  station tile), `CraftingRegistry::available` с фильтром по инвентарю и
  достижимым станциям, `can_craft` и атомарный `craft`.
- `craft` не тратит ингредиенты, если результат не помещается целиком.
- `Inventory`: `count`, `remove`, `capacity_for` с тестами.
- Клиент: панель крафта по клавише C, строки рецептов, клик по строке
  создаёт предмет, Escape закрывает панель.
- Станции определяются по активным тайлам в радиусе 4 от игрока
  (`crafting::nearby_stations`).
- Рецепты: факелы (дерево+гель), верстак (дерево), лук (дерево, нужен
  верстак). Верстак (item 14 ↔ tile 18) можно ставить и добывать.
- `crafting_layout`: панель слева над hotbar с клампом по viewport.

**Проверено**

- `cargo test -p terraria-entities --lib`: 13 тестов, включая доступность
  рецепта, нехватку ингредиента, требование станции, порядок выдачи,
  расход ингредиентов и атомарный отказ при переполнении.
- `cargo test -p terraria-client`: 36 тестов, включая поиск станций,
  границы мира и геометрию панели.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Мало рецептов; нет порядка рецептов как в Terraria, категорий и звуков.
- Станции только по радиусу и tile id; нет GUI инвентаря с сеткой.
- Нет крафта из сундуков (только из инвентаря).
- Точный framing/lighting не паритетны.

**Дальше**

- Больше рецептов и предметов, станции (наковальня, печь), баффы.
- Больше боссов и точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: новые NPC AI и босс Queen Bee

**Сделано**

- `Npc::zombie`: наземный преследователь, идёт к цели, разворачивается
  у стены и прыгает при препятствии.
- `Npc::cave_bat`: нерегулярный полёт с колебанием и периодической сменой
  направления, стремится к цели.
- `Npc::queen_bee`: босс с фазами, парением над игроком и рывками в сторону
  цели; во второй фазе (полжизни) ускоряется.
- `boss_phase` публикует фазу Queen Bee в общий snapshot.
- Сервер: Queen Bee призывает пещерных мышей во второй фазе и стреляет
  веером из 5 жал в сторону ближайшего игрока.

**Проверено**

- `cargo test -p terraria-entities --test combat`: 21 тест, включая
  преследование зомби, сближение мыши, фазу 2 и скорость рывка Queen Bee.
- `cargo test -p terraria-server`: 18 game + 7 TCP тестов, включая
  веер из 5 снарядов и призыв мышей.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Параметры AI (скорости, урон, здоровье) прототипные, не сверены
  с оригиналом.
- Сегментированных боссов (червь) и полноценного поведения Queen Bee
  (пчелиный шар, жало-снаряды как NPC) нет.
- Клиент пока не подключён к серверу как полноценный клиент мультиплеера.

**Дальше**

- Подключить клиент к серверу (сетевая игра), затем больше AI/боссов.
- Точный framing после эталонных кадров.

## 2026-12-20 · M6: клиент подключается к серверу

**Сделано**

- `terraria-net::client`: `NetClient` выполняет TCP-handshake и запрашивает
  сессию, `recv`/`send_player`/`send_npc`/`send_item`, `into_split` с фоновым
  reader-потоком и `NetSender` для записи; `ServerMessage` разбирает
  NPC/item/HP/player-сообщения.
- `terraria-client::multiplayer`: `Multiplayer`-сессия (connect/poll/send),
  слияние авторитетных NPC-снапшотов по серверному slot id без дублей,
  обновление item-дропов по net id, применение HP только к своему слоту.
- Клиент получил `--connect host:port`: отправляет PlayerSync каждый
  фиксированный тик, применяет NPC/item/HP от сервера, отключает локальный
  AI и локальный лут у серверных NPC; при обрыве возвращается в офлайн.
- При подключении локальная демо-сцена NPC очищается, чтобы id не
  пересекались с серверными слотами.

**Проверено**

- `cargo test -p terraria-net --test client`: 2 in-process TCP теста
  (snapshot NPC приходит клиенту, PlayerSync доходит до SessionRegistry;
  split-клиент принимает сообщения через канал).
- `cargo test -p terraria-client --lib`: 41 тест, включая слияние NPC/item,
  HP только для своего слота и полную TCP-сессию с `SessionServer`.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke без `--connect`: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.
- `--connect 127.0.0.1:1` завершается понятной ошибкой соединения.

**Ограничения**

- Синхронизации тайлов мира (World Info/Tile Section) в клиент-серверном
  цикле пока нет: клиент загружает мир локально.
- Предсказания нет: физика игрока локальная, позиция отправляется на сервер.
- Подбор предметов и выстрелы клиента не публикуются на сервер.
- Точный framing/lighting не паритетны.

**Дальше**

- Синхронизация мира при подключении и предсказание движения.
- Больше AI/боссов и точный framing после эталонных кадров.

## 2026-12-20 · M6: синхронизация мира при подключении

**Сделано**

- `WorldInfo::new` и `TileSection::new` собирают сообщения из модели;
  `TileSection::new` проверяет размеры и количество тайлов.
- `terraria-server::world_sync`: мир кодируется в World Info + Tile Sections
  200×150 (row-major), с chest-записями и `section_count`.
- `SessionServer::set_initial_frames`: стартовые кадры уходят каждому новому
  клиенту сразу после session response, до snapshot сущностей.
- `GameServer::publish_world(&WorldInfo)` кодирует текущий мир и публикует
  его для будущих подключений.
- `NetClient` разбирает World Info и Tile Section в `ServerMessage`.
- Клиент `--connect` применяет секции к локальному миру, сверяет размеры
  с World Info и один раз пересчитывает освещение после серии секций;
  chest-записи создают пустые сундуки.

**Проверено**

- `cargo test -p terraria-net --lib`: 17 тестов, включая round-trip
  собранной секции через frame и отказ при неверном числе тайлов.
- `cargo test -p terraria-server --test world_sync`: клиент подключается к
  `GameServer`, получает World Info и 4 секции для мира 260×160 и
  восстанавливает блоки, стены, жидкости и сундук.
- `cargo test -p terraria-client --lib`: 44 теста, включая применение
  секции, клиппинг за границей мира и TCP-сессию с world snapshot.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- frame-important bitset не передаётся: frame-координаты блоков не
  синхронизируются; содержимое сундуков идёт отдельно и пока не передаётся.
- Провода, склоны, half-block и actuator из packed flags не маппятся.
- Предсказания движения нет: клиент остаётся авторитетным для собственной
  физики, сервер получает позицию.
- Клиентский мир должен совпадать по размерам с серверным, иначе секции
  клиппятся.
- Точный framing/lighting не паритетны.

**Дальше**

- Предсказание движения и реконсиляция с серверными PlayerSync.
- Синхронизация содержимого сундуков и расходуемых предметов.

## 2026-12-20 · M6: предсказание движения и реконсиляция

**Сделано**

- `PlayerSync::with_remainder`: хвост сообщения можно заполнить расширением.
- Клиент: `Prediction` хранит историю вводов с монотонной последовательностью,
  `acknowledge` отбрасывает подтверждённое и возвращает остаток для реплея;
  устаревшие подтверждения игнорируются.
- `u32` sequence кодируется в хвост `PlayerSync` (`with_sequence`/`sequence`).
- `Multiplayer::send_player_input` записывает ввод и отправляет позицию/скорость;
  `acknowledge` отдаёт вводы к реплею.
- App: каждый симулированный фиксированный тик отправляет ввод; по эху своего
  слота применяет авторитетную позицию/скорость и проигрывает неподтверждённые
  вводы через обычную физику.
- Сервер: `PlayerSync` каждого слота сохраняется в `ServerEntities`,
  попадает в snapshot новым клиентам и рассылается всем клиентам, включая
  отправителя (эхо для реконсиляции).

**Проверено**

- `cargo test -p terraria-client --lib multiplayer`: 12 тестов, включая
  реплей неподтверждённых вводов до совпадения с непрерывным предсказанием,
  игнор устаревших ack, round-trip sequence и TCP-тест: после эха seq 0
  позиция сходится с предсказанной после 5 кадров.
- `cargo test -p terraria-net --test session_tcp`: 4 теста, включая
  reconnect-сценарий с эхом player-кадра и snapshot для позднего клиента.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Сервер пока ретранслирует позицию клиента, а не симулирует её сам;
  расхождение возникает только из задержки/потери, но не из серверной физики.
- Sequence хранится в хвосте `PlayerSync` (расширение, не vanilla-поле).
- Нет интерполяции других игроков и отката по времени.
- Точный framing/lighting не паритетны.

**Дальше**

- Серверная симуляция игроков и интерполяция чужих игроков.
- Синхронизация содержимого сундуков и расходуемых предметов.

## 2026-12-20 · M6: серверная симуляция вводов и интерполяция игроков

**Сделано**

- `Input::to_control_bits`/`from_control_bits` (left/right/up/down/jump)
  в `terraria-entities`, с тестом на все 32 комбинации.
- `PlayerState` хранит `sequence` и `control` из последнего `PlayerSync`;
  `SessionRegistry::players()` отдаёт подключённые слоты.
- Session-слой больше не рассылает сырые клиентские кадры: он только
  записывает состояние слота.
- `GameState`: у слота своё `Input`, `set_player_input`, итератор
  `player_entries`; tick симулирует игроков с их вводом.
- `GameServer::tick`: создаёт игрока слота по первому sync, применяет ввод,
  симулирует шаг и публикует авторитетный `PlayerSync` (позиция, скорость,
  последняя последовательность) каждому клиенту.
- `SessionServer::broadcast_player` сохраняет авторитетный кадр в snapshot
  новых подключений.
- Клиент: `Interpolated` сглаживает позиции других игроков (экспоненциальное
  приближение без перелёта); App рисует их отдельным overlay и обновляет
  каждый кадр.

**Проверено**

- `cargo test -p terraria-entities --test player`: 13 тестов, включая
  round-trip control-битов.
- `cargo test -p terraria-net --test player_sync`: 6 тестов, включая
  sequence-расширение через frame.
- `cargo test -p terraria-server --test game`: 19 тестов, включая движение
  серверного игрока от ввода.
- `cargo test -p terraria-client --lib multiplayer`: 13 тестов, включая
  TCP-тест с `GameServer`: клиент отправляет ввод, сервер тикает, клиент
  получает авторитетную позицию и сходится к ней; интерполяция без перелёта.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Серверная физика игрока использует те же прототипные константы, что и
  клиент; расхождение возможно при изменении мира на сервере без клиента.
- Нет отката по времени и буфера истории для чужих игроков: только
  экспоненциальная интерполяция.
- Sequence хранится в хвосте `PlayerSync` (расширение, не vanilla-поле).
- Подбор предметов и выстрелы клиента по-прежнему не публикуются на сервер.
- Точный framing/lighting не паритетны.

**Дальше**

- Синхронизация выстрелов, подбора и содержимого сундуков.
- Больше контента и точный framing после эталонных кадров.

## 2026-12-20 · M6: синхронизация выстрелов и подбора предметов

**Сделано**

- `terraria-net::projectile_sync`: расширение `PROJECTILE_SPAWN (252)` с
  owner, позицией, скоростью и уроном; парсер отвергает NaN/inf и
  отрицательный урон.
- `SessionServer` держит ограниченные очереди (по 1024) спавнов снарядов и
  pickup-запросов; `GameServer::tick` забирает их.
- `GameServer` создаёт снаряды в `GameState`, поэтому урон по NPC, смерть и
  лут идут авторитетной симуляцией; при подборе сервер удаляет дроп и
  рассылает `Item Drop` со `stack = 0` как удаление.
- У дропов появились стабильные серверные net id (`next_drop_id`), а не
  индексы массива; `GameState::remove_drop` и `item_snapshots` работают по ним.
- Клиент при выстреле отправляет `ProjectileSpawn` (локальный снаряд остаётся
  визуальным) и больше не наносит урон NPC локально при подключении.
- Клиент при полном подборе сетевого дропа отправляет `Item Pickup (253)`.

**Проверено**

- `cargo test -p terraria-net --lib projectile_sync`: 4 теста (round-trip,
  чужой id, невалидные значения, усечённый payload).
- `cargo test -p terraria-server --test projectile_sync`: клиент стреляет →
  сервер убивает слизня → клиент получает `ItemSync` с Gel.
- `cargo test -p terraria-server --test pickup_sync`: клиент получает дроп,
  шлёт pickup → сервер удаляет его и рассылает удаление.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Содержимое сундуков ещё не синхронизируется.
- Клиент при подключении всё ещё сам подбирает дропы и лишь сообщает серверу;
  инвентарь на сервере и клиенте не сверяется.
- Снаряды не транслируются другим клиентам: каждый видит только свои.
- Точный framing/lighting не паритетны.

**Дальше**

- Синхронизация содержимого сундуков и трансляция снарядов другим клиентам.
- Больше контента и точный framing после эталонных кадров.

## 2026-12-20 · M6: синхронизация содержимого сундуков

**Сделано**

- `terraria-net::chest_sync`: расширение `CHEST_SYNC (254)` с kind
  (запрос/содержимое), позицией и слотами `(item, stack)`; лимит 64 слота,
  отказ для неизвестного kind, переполнения и стека без item.
- `Chest::from_items`: восстановление точного набора слотов.
- `SessionServer` держит ограниченную очередь chest-сообщений с меткой слота;
  добавлены `send_to` (ответ конкретному клиенту) и `broadcast_frame`.
- `GameState::world_mut` для авторитетных правок мира.
- `GameServer::tick`: на запрос отвечает содержимым сундука из мира, на
  обновление записывает его в мир и рассылает клиентам.
- Клиент: при открытии сундука отправляет запрос, применяет полученное
  содержимое, после переноса предмета публикует полное содержимое.

**Проверено**

- `cargo test -p terraria-net --lib chest_sync`: 6 тестов (round-trip,
  запрос без слотов, неизвестный kind, стек без item, лимит слотов,
  усечённый payload).
- `cargo test -p terraria-server --test chest_sync`: клиент запрашивает
  сундук, получает слоты, отправляет изменённое содержимое, серверный мир
  обновляется.
- `cargo test -p terraria-client --lib chest`: 10 тестов, включая wire
  round-trip содержимого и отказ для запросов/позиций вне мира.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Обновления сундуков не сохраняются в `.wld` при выходе.
- Сундуки из реальных сохранений по-прежнему не попадают в `World`
  из-за расхождения item ids.
- Нет транзакций и проверки владения: последнее присланное содержимое
  побеждает (клиент считается доверенным).
- Снаряды не транслируются другим клиентам.
- Точный framing/lighting не паритетны.

**Дальше**

- Больше контента и боссов; перенос item ids к Terraria-совместимым.
- Точный framing после эталонных кадров.

## 2026-12-20 · M2: чтение и запись `.map`

**Сделано**

- `terraria-saves::map`: `MapFile` (version, revision, favorite, имя мира,
  world id, width/height, палитра, тайлы), `MapTile` (классификация, тип,
  paint, свет), `MapPalette` (счётчики и bitset'ы мультивариантов).
- Заголовок по документированному формату: magic `relogic`, тип файла 1,
  world name, height перед width, 6 палитровых счётчиков, битовые массивы,
  опции палитры.
- Данные: raw-deflate, структуры с флагами (цвет, классификация, word-type,
  light, RLE byte/word); RLE разворачивается, дополнительные байты света
  читаются по одному на дубликат; границы и лимит 64M тайлов проверяются.
- Запись: заголовок сохраняется, тайлы кодируются без RLE и сжимаются raw
  deflate; `parse(write(map)) == map`.
- Переиспользованы `ByteReader`/`ByteWriter`; в `ByteWriter` добавлены
  `seven_bit_int` и `string`.

**Проверено**

- `cargo test -p terraria-saves --lib map`: 11 тестов (round-trip карты,
  сохранение полей заголовка включая UTF-8 имя, RLE с индивидуальным светом,
  усечённые данные, переполнение числа тайлов, неверный magic/тип,
  нулевые размеры, padding-биты палитры, несогласованная палитра, неверное
  число тайлов).
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Нет реального `.map` из 1.4.6.2: формат проверен на синтетических данных.
- Палитровые цвета и рендер карты не реализованы: хранятся только индексы.
- Запись не минимизирует размер (без RLE), но валидна по формату.
- Точный framing/lighting не паритетны.

**Дальше**

- Проверить на реальном `.map` от пользователя, когда появится образец.
- Рендер миникарты и больше контента; точный framing после эталонных кадров.

## 2026-12-20 · M4/M5: босс Skeletron и рендер миникарты

**Сделано**

- `Npc::skeletron`: парящий босс, орбита вокруг цели при подготовке и рывок
  к ней; во второй фазе (полжизни) быстрее и чаще атакует.
- Сервер: Skeletron (id 8) стреляет веером из 3 черепов; призыв слуг
  ограничен явной таблицей боссов, поэтому Skeletron никого не призывает.
- `terraria-client::minimap::render`: один RGBA-пиксель на тайл `.map`,
  фиксированные цвета по классификации, яркость по уровню света, различие
  неба и ада по строке.

**Проверено**

- `cargo test -p terraria-entities --test combat`: 23 теста, включая фазу 2
  и скорость рывка Skeletron.
- `cargo test -p terraria-server --test game`: 21 тест, включая веер черепов
  и отсутствие слуг у Skeletron.
- `cargo test -p terraria-client --lib minimap`: 3 теста (пиксели,
  затемнение светом, небо/ад).
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Параметры Skeletron и паттерны прототипные, руки/сегменты не реализованы.
- Миникарта не использует палитровые цвета игры: фиксированная палитра
  по классификации, не паритет.
- Точный framing/lighting не паритетны.

**Дальше**

- Больше боссов и AI, сегментированные боссы (червь).
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: сегментированный босс Eater of Worlds

**Сделано**

- `Npc::eater_of_worlds`: голова червя, летает сквозь блоки (без tile
  collision, с клампом по границам мира), фаза 2 при полжизни, ускоряется.
- `Npc::worm_segment`: сегмент тела без собственного AI.
- `Ai::EaterOfWorlds { phase }` и `Ai::WormSegment`; `boss_phase` публикует
  фазу головы.
- `GameState::add_eater_of_worlds`: спавнит голову (id 9) и до 10 сегментов
  (id 10+).
- `update_worm_chains` каждый тик держит сегменты на расстоянии 20 px
  друг от друга позади головы; без живой головы всё тело погибает.
- Серверный паттерн: голова во второй фазе стреляет радиальным веером из 6
  снарядов; слуг не призывает.

**Проверено**

- `cargo test -p terraria-entities --test combat`: 25 тестов, включая
  проход головы сквозь стену и отсутствие AI у сегмента.
- `cargo test -p terraria-server --test game`: 24 теста, включая цепочку
  сегментов с шагом 20 px, радиальный веер и смерть сегментов вместе
  с головой.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Урон и здоровье сегментов независимы от головы, разделения червя
  на несколько червей нет.
- Сегменты не имеют собственной анимации/рендера.
- Параметры босса прототипные, не сверены с оригиналом.
- Точный framing/lighting не паритетны.

**Дальше**

- Больше боссов и AI; общий пул здоровья сегментов и разделение червя.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: общий пул здоровья и разделение червя

**Сделано**

- `WormState` в `GameState`: голова, упорядоченные сегменты, общий пул жизни
  и максимум.
- Урон по любому сегменту или голове вычитается из общего пула;
  голова синхронизирует свою жизнь с пулом (`Npc::sync_health`), поэтому
  фаза 2 зависит от общего состояния червя.
- При гибели сегмента хвост отделяется в нового червя: спавнится новая
  голова (id от 100), пул делится пополам, цепочка продолжает следовать за
  своим головным сегментом.
- Пустой пул или мёртвая голова убивают все оставшиеся сегменты.
- `worm_count` для проверки состояния в тестах.

**Проверено**

- `cargo test -p terraria-server --test game`: 27 тестов, включая
  уменьшение пула от урона по сегменту, `worm_count == 2` после разделения,
  двух живых голов и смерть червя при пустом пуле.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Новые головы сегментов используют прототипные статы, а не точные
  Terraria-параметры; деление пула приближённое.
- Сегменты по-прежнему без собственной анимации/рендера.
- Точный framing/lighting не паритетны.

**Дальше**

- Больше боссов и AI; точные статы и поведение сегментов.
- Точный framing после эталонных кадров.

## 2026-12-20 · M6: синхронизация правок тайлов между клиентами

**Сделано**

- `terraria-net::tile_edit`: расширение `TILE_EDIT (249)` с итоговым
  состоянием тайла (координаты, active, block, wall, liquid, liquid kind);
  парсер отвергает отрицательные координаты, неизвестный тип жидкости и
  block без active.
- `SessionServer` держит ограниченную очередь (4096) правок с меткой слота;
  добавлен `broadcast_frame_except` для пересылки остальным клиентам.
- `GameServer::tick` применяет правку к своему миру и пересылает её другим
  клиентам.
- Клиент отправляет правку после добычи и установки блока, а полученные
  правки применяет к миру и помечает освещение к пересчёту.

**Проверено**

- `cargo test -p terraria-net --lib tile_edit`: 6 тестов (round-trip, все
  типы жидкости, отрицательные координаты, block без active, неизвестная
  жидкость, усечённый payload).
- `cargo test -p terraria-server --test tile_edit_sync`: клиент A правит
  тайл, сервер применяет его, клиент B получает правку по TCP.
- `cargo test -p terraria-client --lib multiplayer`: применение правки к
  миру и отказ вне границ.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Правки не трогают записи сундуков: выкопанный на другом клиенте сундук
  останется в мире сервера.
- Сервер не устаканивает жидкости после правки.
- Инвентарь не синхронизируется; снаряды не транслируются другим клиентам.
- Точный framing/lighting не паритетны.

**Дальше**

- Синхронизация инвентаря и трансляция снарядов.
- Больше контента и точный framing после эталонных кадров.

## 2026-12-20 · M6: трансляция снарядов другим клиентам

**Сделано**

- Очередь снарядов в `SessionServer` теперь хранит `(slot, ProjectileSpawn)`,
  поэтому сервер знает владельца.
- `GameServer::tick` создаёт снаряд в `GameState`, подменяет `owner` на
  реальный слот сессии и пересылает кадр остальным клиентам через
  `broadcast_frame_except`.
- `NetClient` разбирает `PROJECTILE_SPAWN` из серверных сообщений;
  клиент добавляет чужие снаряды как визуальные.

**Проверено**

- `cargo test -p terraria-server --test projectile_broadcast`: клиент A
  стреляет, сервер применяет снаряд, клиент B получает его по TCP с
  исходными координатами/скоростью/уроном и owner = слот A.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Снаряды транслируются только в момент спавна; дальнейшее движение чужой
  клиент симулирует сам, поэтому возможно расхождение.
- Инвентарь по-прежнему не синхронизируется.
- Точный framing/lighting не паритетны.

**Дальше**

- Синхронизация инвентаря; при необходимости периодические снапшоты снарядов.
- Больше контента и точный framing после эталонных кадров.

## 2026-12-20 · M6: синхронизация инвентаря клиента на сервер

**Сделано**

- `terraria-net::inventory_sync`: расширение `INVENTORY_SYNC (248)` с player
  slot, выбранным слотом и всеми слотами `(item, stack)`; лимит 100 слотов,
  отказ для пустого/некорректного selected и стека без item.
- `Inventory::replace`: замена всех слотов и выбранного слота с клампом.
- `SessionServer` держит ограниченную очередь (256) инвентарей с меткой слота;
  `GameServer::tick` заменяет инвентарь соответствующего серверного игрока.
- Клиент отправляет полный инвентарь при изменении (сравнение с последним
  отправленным, throttling 0.1 с).

**Проверено**

- `cargo test -p terraria-net --lib inventory_sync`: 5 тестов (round-trip,
  некорректный selected, стек без item, лимит слотов, усечённый payload).
- `cargo test -p terraria-entities --test inventory`: `replace` меняет слоты
  и клампит selected.
- `cargo test -p terraria-server --test inventory_sync`: клиент подключается,
  создаёт серверного игрока, отправляет инвентарь; `GameState` хранит его.
- `cargo test -p terraria-client --lib multiplayer`: конверсия инвентаря
  в сетевое сообщение и wire round-trip.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Обратной синхронизации инвентаря клиенту нет: клиент авторитетен для
  своего инвентаря, сервер лишь хранит копию.
- Нет сверки инвентаря при reconnect и нет анти-чит проверок.
- Точный framing/lighting не паритетны.

**Дальше**

- Обратная синхронизация инвентаря и сверка при reconnect.
- Больше контента и точный framing после эталонных кадров.

## 2026-12-20 · M6: возврат инвентаря клиенту и регрессия диспетчеризации

**Сделано**

- `GameServer` запоминает слоты, приславшие инвентарь (`inventory_known`),
  и один раз на подключение отправляет им сохранённую копию через
  `send_to`; метка «отправлено» ставится только после реальной доставки.
- `send_to` теперь возвращает `bool`, а не молча теряет кадр, если writer
  сессии ещё не зарегистрирован.
- `NetSender::shutdown` закрывает только write-half: reader дочитывает кадры
  до EOF сервера, поэтому тестовые сокеты не сбрасываются RST с непрочитанными
  данными.
- Клиент применяет полученный инвентарь своего слота и обновляет кэш
  «последнего отправленного».
- Исправлена ошибка диспетчеризации: `INVENTORY_SYNC` не был импортирован,
  из-за чего в `match` это было связывание переменной, перехватывавшее все
  кадры (включая `UPDATE_PLAYER`) и приводившее к попытке разобрать любой кадр
  как инвентарь. Константа импортирована.

**Проверено**

- `cargo test -p terraria-server --test inventory_reconnect`: клиент получает
  свой сохранённый инвентарь после реконнекта с токеном.
- `cargo test -p terraria-net --test client_messages`: 3 регрессионных теста
  (player-кадр разбирается как Player, inventory как Inventory, неизвестный
  id сохраняется как Other).
- `cargo test -p terraria-client --lib multiplayer`: применение серверного
  инвентаря к локальной копии.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Сервер отправляет инвентарь только при подключении, не при каждом изменении;
  анти-чит проверок нет.
- Гонка «сервер отправил копию, а клиент уже изменил предмет» теоретически
  может затереть одно изменение.
- Точный framing/lighting не паритетны.

**Дальше**

- Sequence-номера для инвентаря и больше боссов/контента.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: sequence инвентаря и Brain of Cthulhu

**Сделано**

- `InventorySync` получил `u32 sequence`; `PacketReader/Writer` научились
  `u32`.
- Клиент увеличивает sequence при каждой отправке, принимает серверную копию
  только если её sequence не старше последней отправленной
  (`inventory_is_current`) и нет неотправленных локальных изменений, затем
  принимает sequence сервера.
- Сервер запоминает sequence каждого слота и возвращает его в копии при
  подключении.
- `Npc::brain_of_cthulhu`: блинк к цели и рывок, фаза 2 при полжизни.
- `Npc::creeper`: летающий слуга.
- Сервер: Brain (id 30) призывает криперов (id 31) во второй фазе и стреляет
  крестом из 4 снарядов.

**Проверено**

- `cargo test -p terraria-net --lib inventory_sync`: 5 тестов, включая
  round-trip sequence.
- `cargo test -p terraria-server --test inventory_reconnect`: клиент получает
  копию с sequence 1 после реконнекта.
- `cargo test -p terraria-client --lib multiplayer`: отказ устаревшей копии
  (`inventory_is_current`).
- `cargo test -p terraria-entities --test combat`: 27 тестов, включая фазу 2
  и скорость рывка Brain.
- `cargo test -p terraria-server --test game`: 29 тестов, включая крест из 4
  снарядов и призыв криперов.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Sequence сравнивается без учёта переполнения `u32`.
- Серверная копия всё ещё может прийти между локальным изменением и его
  отправкой; защита держится на сравнении с последним отправленным.
- Параметры Brain прототипные; криперы не связаны с пулом здоровья Brain.
- Точный framing/lighting не паритетны.

**Дальше**

- Связь криперов с пулом здоровья Brain и больше боссов.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: криперы Brain на общем пуле здоровья

**Сделано**

- Криперы получают уникальные id от `FIRST_SERVANT_ID` (500+), поэтому
  их можно отслеживать по отдельности.
- `GameState::creeper_owner` связывает крипера с Brain: урон по криперу
  перенаправляется в здоровье Brain (общий пул).
- При смерти Brain все его криперы погибают; связи очищаются.
- Снаряды по-прежнему попадают в обычных NPC по их индексу, поэтому
  дублирующиеся id обычных NPC не ломаются.

**Проверено**

- `cargo test -p terraria-server --test game`: 31 тест, включая
  «урон по криперу уменьшает жизнь Brain» и «криперы умирают вместе с Brain».
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Криперы не имеют собственной жизни: весь урон идёт в Brain, поэтому
  поодиночке не умирают.
- Параметры Brain прототипные, не сверены с оригиналом.
- Точный framing/lighting не паритетны.

**Дальше**

- Больше боссов и контента.
- Точный framing после эталонных кадров.

## 2026-12-20 · M6: frame-important bitset в синхронизации мира

**Сделано**

- `terraria-net::tile_frames`: расширение `TILE_FRAMES (247)` с
  `u16 count` + bitset, лимит 8192 байта и `is_frame_important`.
- Reader клиента (`NetClient::recv` и фоновый поток `into_split`) поглощает
  bitset и применяет его к последующим Tile Section; `ServerMessage::parse`
  остаётся со пустым bitset для обратной совместимости.
- `GameState` хранит frame-important bitset (`set_frame_important`).
- `world_sync::world_frames` кодирует секции с bitset; `publish_world`
  отправляет `TILE_FRAMES` перед World Info, если bitset не пуст.

**Проверено**

- `cargo test -p terraria-net --lib tile_frames`: 3 теста (round-trip,
  is_frame_important, лимит, усечённый payload).
- `cargo test -p terraria-server --test world_sync`: 2 теста; сундук с frame
  (36, 18) восстанавливается клиентом после передачи bitset.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Bitset берётся из `GameState`; загрузчик реального мира пока не передаёт его
  серверу автоматически.
- Провода/склоны/actuator/half-block по-прежнему не маппятся.
- Точный framing/lighting не паритетны.

**Дальше**

- Передавать bitset из загрузчика мира и больше боссов/контента.
- Точный framing после эталонных кадров.

## 2026-12-20 · M6: периодические снапшоты снарядов

**Сделано**

- `Projectile` получил `net_id`/`owner`, сеттеры позиции и скорости и геттеры
  скорости.
- `ProjectileSpawn` получил `i16 id`; клиент отправляет `id = 0`, сервер
  назначает стабильный id.
- `GameServer` выдаёт id, создаёт снаряд с владельцем и рассылает спавн
  остальным клиентам.
- Каждые 0.1 с сервер публикует снапшоты всех активных снарядов с тем же id
  (всем, кроме владельца).
- Клиент обновляет удалённый снаряд по id (позиция/скорость) или создаёт его,
  без дублей.

**Проверено**

- `cargo test -p terraria-net --lib projectile_sync`: 4 теста, включая
  round-trip с id.
- `cargo test -p terraria-server --test projectile_broadcast`: стартовый кадр
  с назначенным id и owner, затем снапшот с тем же id и сдвинутой позицией.
- `cargo test -p terraria-client --lib multiplayer`: снапшот обновляет
  существующий снаряд, а не создаёт второй.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Удаление снарядов не транслируется: удалённый снаряд истекает по своему
  времени жизни.
- Снапшоты рассылаются каждые 0.1 с без дельта-сжатия.
- Точный framing/lighting не паритетны.

**Дальше**

- Трансляция удаления снарядов и больше боссов/контента.
- Точный framing после эталонных кадров.

## 2026-12-20 · M5/M6: Harpy с дальним боем и bitset в загрузчике

**Сделано**

- `LoadedWorld` сохраняет frame-important bitset из `.wld` (пустой для
  сгенерированных миров); хост может передать его в
  `GameState::set_frame_important`.
- `Npc::harpy`: летающий враг, который сближается на дальней дистанции,
  отходит вблизи и держится на средней; таймер атаки обновляется в AI.
- `Npc::take_ranged_attack`: consume атаки с кулдауном 2 с (только Harpy).
- Сервер: Harpy (id 40) стреляет пером в ближайшего игрока; клиент маппит
  net id 40 в Harpy.

**Проверено**

- `cargo test -p terraria-entities --test combat`: 29 тестов, включая
  сближение Harpy и кулдаун атаки.
- `cargo test -p terraria-server --test game`: 32 теста, включая стрельбу
  пером.
- `cargo test -p terraria-client --lib loader` с `TERRARIA_WORLD`: реальный мир
  сохраняет непустой bitset, сгенерированный — пустой.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- У Harpy нет собственного projectile-снаряда: перо идёт серверным hazard.
- Bitset из загрузчика пока никто не передаёт в `GameState` автоматически:
  это делает хост при создании сервера.
- Точный framing/lighting не паритетны.

**Дальше**

- Хостинг сервера из загруженного мира с передачей bitset.
- Точный framing после эталонных кадров.

## 2026-12-20 · M6: хостинг из загруженного мира (bitset → GameState)

**Сделано**

- Интеграционный тест `terraria-client/tests/host_world.rs` поднимает
  `GameServer` из загруженного мира: bitset из `LoadedWorld` передаётся в
  `GameState::set_frame_important`, мир публикуется, клиент подключается и
  восстанавливает тайлы.
- Проверяется, что bitset реального мира помечает сундук (21) как
  frame-important, а после передачи клиент получает frame-координаты
  (36, 18) для сундука.
- Передача идёт через `TILE_FRAMES` → reader клиента → Tile Section.

**Проверено**

- `cargo test -p terraria-client --test host_world` с `TERRARIA_WORLD`:
  клиент получает World Info и секцию, сундук сохраняет frame (36, 18).
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Сам хостинг живёт в тесте: отдельного серверного бинарника/режима `--host`
  пока нет, поэтому клиент не может запустить встроенный сервер из CLI.
- Тест передаёт маленький мир с bitset от реального: полная передача
  4200×1200 в тесте слишком медленная для обычного прогона.
- Точный framing/lighting не паритетны.

**Дальше**

- Режим `--host` с встроенным сервером и полный цикл без внешнего процесса.
- Точный framing после эталонных кадров.

## 2026-12-20 · M5/M6: режим `--host` со встроенным сервером

**Сделано**

- `terraria-client::host::EmbeddedServer`: binds `127.0.0.1:0`, публикует мир
  (bitset из загрузчика → `GameState::set_frame_important`), принимает
  локального клиента и тикает симуляцию в фоновом потоке каждые 15 мс;
  `Drop` останавливает цикл.
- `--host` в CLI (взаимоисключающий с `--connect`); клиент подключается
  к встроенному серверу тем же `Multiplayer`-путём.
- Параметры запуска сгруппированы в `ClientOptions`, HUD показывает адрес
  хостинга.
- `terraria-server` стал обычной зависимостью клиента (встроенный сервер).

**Проверено**

- `cargo test -p terraria-client --lib host`: встроенный сервер отдаёт мир
  с frame (36, 18) и публикует PlayerSync после ввода клиента.
- `cargo run -p terraria-client -- --generate 123 --host --frames 5`:
  `connected to 127.0.0.1:<port> as slot 0`, `multiplayer: world 'Generated 123'`,
  `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- В host-режиме принимается только один клиент; дополнительные соединения
  не обслуживаются.
- Мир дублируется в памяти (клиент и сервер держат копии).
- Нет меню/выбора режима: только CLI-флаг.
- Точное совпадение с оригиналом не доказано.

**Дальше**

- Больше контента и боссов; устранение дублирования мира.
- Точный framing после эталонных кадров.

## 2026-12-20 · M6: удаление мёртвых NPC на клиенте

**Сделано**

- `GameServer` отслеживает опубликованные NPC id (`published_npcs`).
- Когда NPC исчезает из snapshot (смерть, despawn), сервер шлёт `NpcSync`
  с `life = 0`; клиент по нему удаляет сущность.
- Клиентское `apply_npc_sync` трактует нулевую жизнь как удаление и больше
  не оставляет мёртвых врагов на карте.

**Проверено**

- `cargo test -p terraria-server --test npc_removal`: слизень убит на сервере,
  клиент получает кадр удаления с `npc_id = 2`.
- `cargo test -p terraria-client --lib multiplayer`: removal-снапшот очищает
  список NPC.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Кадр удаления остаётся в snapshot-состоянии сервера и отправляется новым
  клиентам как обычный NPC с нулевой жизнью (безвредно).
- Удаление по id: при совпадении id разных сущностей (обычные NPC с одним
  типом) удаляются все совпавшие на клиенте.
- Точный framing/lighting не паритетны.

**Дальше**

- Уникальные сетевые id обычных NPC и больше контента/боссов.
- Точный framing после эталонных кадров.

## 2026-12-20 · M6: уникальные сетевые id NPC

**Сделано**

- `Npc::net_id` (уникальная личность) отделён от `id` (тип NPC);
  `set_net_id`/`net_id()`.
- `GameState::add_npc` выдаёт каждому заспавненному NPC уникальный id
  из счётчика `next_npc_id`.
- `NpcSync` теперь несёт `npc_id = net_id` (личность) и
  `net_id = id` (тип); клиент создаёт сущность по типу, а обновляет и
  удаляет по личности.
- Удаление мёртвого NPC больше не затрагивает других NPC того же типа.

**Проверено**

- `cargo test -p terraria-server --test game`: 33 теста, включая уникальные
  `npc_id` у двух слизней при одинаковом `net_id = 2`.
- `cargo test -p terraria-server --test npc_removal`: кадр удаления совпадает
  с id ранее полученного NPC.
- `cargo test -p terraria-server --test server_tcp`: 7 тестов (проверки типа
  переведены на `net_id`).
- `cargo test -p terraria-client --lib multiplayer`: удаление по личности
  убирает только совпавшего NPC.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Личность и тип всё ещё сосуществуют в одном `u16`-пространстве id;
  общего реестра типов NPC нет.
- Клиентский маппинг типов остаётся эвристическим (некоторые типы
  отображаются в generic NPC).
- Точный framing/lighting не паритетны.

**Дальше**

- Реестр типов NPC и больше боссов/контента.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: реестр типов NPC и Wall of Flesh

**Сделано**

- `NpcType` в `terraria-entities`: перечисление известных типов с `id()`,
  `from_id()` и `spawn(x, y)`; клиентский маппинг типов использует реестр
  вместо ручного match.
- `Npc::wall_of_flesh`: босс-стена 60×400, движется по горизонтали к цели,
  вертикально следует за игроком, фаза 2 при полжизни ускоряется; проходит
  сквозь блоки с клампом по границам мира.
- Сервер: Wall of Flesh (id 50) стреляет веером из 3 снарядов с высоким
  уроном; слуг не призывает.

**Проверено**

- `cargo test -p terraria-entities --test combat`: 32 теста, включая
  движение Wall of Flesh, фазу 2 и round-trip `NpcType`.
- `cargo test -p terraria-server --test game`: 34 теста, включая веер
  из 3 снарядов.
- `cargo test -p terraria-client --lib multiplayer`: 20 тестов (реестр типов
  задаёт тип сущности, личность приходит из сети).
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Wall of Flesh не связан с адским ландшафтом и не тянет игрока; параметры
  прототипные.
- `NpcType` покрывает только типы, известные клиенту; сегменты червя и слуги
  остаются вне реестра.
- Точный framing/lighting не паритетны.

**Дальше**

- Расширить реестр и добавить ещё боссов/врагов.
- Точный framing после эталонных кадров.

## 2026-12-20 · M6: трансляция удаления снарядов

**Сделано**

- `terraria-net::projectile_sync`: `PROJECTILE_REMOVE (246)` с `i16 id`,
  парсер и тест round-trip.
- `NetClient` разбирает удаление в `ServerMessage::ProjectileRemove`.
- `GameServer::publish_projectiles` отслеживает опубликованные id
  (`published_projectiles`) и перед очередным снапшотом рассылает удаления
  для исчезнувших снарядов.
- Клиент удаляет удалённый снаряд по net id (`apply_projectile_remove`),
  поэтому чужие снаряды больше не висят до истечения своего времени жизни.

**Проверено**

- `cargo test -p terraria-net --lib projectile_sync`: 5 тестов, включая
  round-trip удаления.
- `cargo test -p terraria-server --test projectile_broadcast`: после спавна и
  снапшота клиент B получает удаление с тем же id.
- `cargo test -p terraria-client --lib multiplayer`: удаление убирает снаряд
  по net id.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Удаления приходят только на периодическом проходе (до 0.1 с задержки).
- Клиент не подтверждает удаления; потеря кадра оставляет снаряд до истечения
  его времени жизни.
- Точный framing/lighting не паритетны.

**Дальше**

- Больше контента и боссов; расширение реестра типов.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: Duke Fishron и удаление сундуков по правке тайла

**Сделано**

- `Npc::duke_fishron` (тип 60) добавлен в реестр `NpcType`: парящий босс
  с рывками к цели, вторая фаза при полжизни ускоряется.
- Сервер: Duke Fishron стреляет веером из 5 «пузырей» в сторону игрока.
- `CHEST_SYNC` получил kind `CHEST_REMOVE (2)`; клиент удаляет локальную
  запись, если она есть.
- `GameServer` при удалённой правке, убравшей блок, удаляет запись сундука
  из мира и рассылает удаление остальным клиентам.

**Проверено**

- `cargo test -p terraria-net --lib chest_sync`: 7 тестов, включая
  round-trip удаления.
- `cargo test -p terraria-server --test tile_edit_sync`: клиент A убирает
  блок сундука, клиент B получает `CHEST_REMOVE`, запись исчезает из мира.
- `cargo test -p terraria-client --lib chest`: удаление убирает локальный
  сундук, повторное удаление возвращает false.
- `cargo test -p terraria-entities --test combat`: 34 теста, включая
  Duke Fishron и round-trip реестра.
- `cargo test -p terraria-server --test game`: 35 тестов, включая веер
  из 5 снарядов Duke Fishron.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Содержимое удаляемого сундука не высыпается на сервер как item drops:
  запись просто исчезает.
- Параметры Duke Fishron прототипные, не сверены с оригиналом.
- Точный framing/lighting не паритетны.

**Дальше**

- Спавн содержимого удалённого сундука и больше боссов/контента.
- Точный framing после эталонных кадров.

## 2026-12-20 · M6: содержимое удалённого сундука высыпается дропами

**Сделано**

- При удалённой правке, убравшей сундук, `GameServer` теперь не только
  рассылает `CHEST_REMOVE`, но и добавляет каждый предмет из сундука в мир
  как `ItemDrop` со стабильным сетевым id.
- Дропы публикуются обычными `Item Drop` снапшотами, поэтому все клиенты
  видят и могут подобрать содержимое.
- Позиция дропа вычисляется без потери точности (`u16 → f32`).

**Проверено**

- `cargo test -p terraria-server --test tile_edit_sync`: клиент A убирает
  блок сундука с предметом (2 × 5), клиент B получает `CHEST_REMOVE` и затем
  `Item Drop` с `net_id = 2`, `stack = 5`.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Предметы высыпаются в одной точке с небольшим смещением; разлёт/скорость
  не моделируются.
- Если дроп упадёт в незагруженный клиенту регион, он всё равно существует
  на сервере.
- Точный framing/lighting не паритетны.

**Дальше**

- Разлёт дропов и больше боссов/контента.
- Точный framing после эталонных кадров.

## 2026-12-20 · M6: сегменты и слуги адресуются по net_id

**Сделано**

- `NpcType::EaterOfWorldsSegment` (тип 10): все сегменты одного типа, но
  с уникальными `net_id` от `add_npc`.
- `WormState` хранит сетевые личности головы и сегментов, а не диапазоны
  типов; поиск, урон, разделение и удаление идут по `net_id`.
- Новая голова при разделении создаётся через `add_npc`, поэтому получает
  уникальную личность автоматически; счётчики `next_worm_id` и
  `next_servant_id` удалены.
- `creeper_owner` связывает `net_id` крипера с `net_id` Brain; слуги
  спавнятся через `add_npc`.
- Исправлен дефект: удаление осиротевших криперов искало NPC по типу,
  а не по сетевой личности, и не находило цель.

**Проверено**

- `cargo test -p terraria-server --test game`: 35 тестов, включая
  уникальные `npc_id` у двух слизней, цепочку сегментов по сетевой личности,
  разделение червя и смерть криперов вместе с Brain.
- `cargo test -p terraria-client --lib multiplayer`: 20 тестов.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Тип и личность всё ещё делят `u16`-пространство; реестр покрывает не все
  типы (слуги, кроме криперов, остаются вне реестра).
- Сегменты не имеют собственной анимации/рендера.
- Точный framing/lighting не паритетны.

**Дальше**

- Больше боссов/контента и расширение реестра.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: естественный спавн врагов через NpcType

**Сделано**

- `GameState` получил выключаемый спавнер: таймер, детерминированный
  `SplitMix64` и цикл по `NpcType` (slime, zombie, demon eye, cave bat).
- Враги появляются на расстоянии ~24 тайла по горизонтали от первого игрока,
  с клампом по границам мира, и уважают лимит 100 NPC.
- По умолчанию спавн выключен, поэтому существующие сценарии и тесты
  остаются детерминированными.
- Встроенный сервер (`--host`) включает спавн.

**Проверено**

- `cargo test -p terraria-server --test game`: 38 тестов, включая
  «по умолчанию не спавнит», «спавнит врагов рядом с игроком» и
  «не превышает лимит NPC».
- `cargo test -p terraria-client --lib host`: встроенный сервер тикает.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Спавн без учёта биомов, времени суток и освещённости; тип врага просто
  циклится.
- Враги появляются и в воздухе, и в блоках (позиция не проверяется на
  занятость).
- Точный framing/lighting не паритетны.

**Дальше**

- Условия спавна (тайл под ногами, биом, день/ночь) и больше врагов.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: условия спавна врагов

**Сделано**

- Точка спавна ищется сканом ±20 тайлов по вертикали: нужен активный твёрдый
  тайл и три свободных тайла над ним; NPC ставится дном на землю.
- Пустой мир без земли больше не спавнит врагов.
- Тип врага выбирается по условиям: подземелье (ниже трети высоты мира) —
  пещерная мышь/слизень; ночь на поверхности — зомби/демон-глаз; день —
  слизень.
- Добавлен `GameState::set_time` для проверки времени суток.

**Проверено**

- `cargo test -p terraria-server --test game`: 43 теста, включая
  «нет земли — нет спавна», «спавн не внутри блоков», подземную таблицу,
  ночную и дневную таблицы.

- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Биомы и освещённость не учитываются; выбор типа случайный внутри таблицы.
- Проверка свободного места приблизительная (3 тайла над землёй).
- Точный framing/lighting не паритетны.

**Дальше**

- Биомные таблицы спавна и больше врагов/боссов.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: биомные таблицы спавна и Vulture

**Сделано**

- `Biome` (`Forest`, `Desert`, `Underground`) определяется по окружению игрока:
  глубина ниже трети мира важнее биома, иначе сравнение счётчиков песка и
  травы в радиусе 4 тайлов.
- Биомно-временные таблицы спавна: лес (день/ночь), пустыня (день/ночь),
  подземелье.
- `NpcType::Vulture` (42) и `Npc::vulture`: летает вокруг цели, затем
  пикирует на неё со вдвое большей скоростью.

**Проверено**

- `cargo test -p terraria-entities --test combat`: 35 тестов, включая
  пикирование Vulture и round-trip реестра.
- `cargo test -p terraria-server --test game`: 46 тестов, включая
  определение пустыни по песку, пустынную таблицу спавна и приоритет
  глубины над пустыней.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Биом определяется эвристикой по двум типам блоков; снег, джунгли, порча
  и подземные биомы не различаются.
- Vulture использует прототипные статы и не стреляет.
- Точный framing/lighting не паритетны.

**Дальше**

- Больше биомов, врагов и боссов.
- Точный framing после эталонных кадров.

## 2026-12-20 · M6: трансляция атак боссов (hazard) клиентам

**Сделано**

- `Hazard` получил `net_id`; `GameState` выдаёт отрицательные id (отдельно от
  положительных id клиентских снарядов).
- `GameServer::publish_projectiles` рассылает hazard-атаки как серверные
  `PROJECTILE_SPAWN` с `owner = 255` и удаляет их через `PROJECTILE_REMOVE`,
  когда время жизни истекло.
- Клиент применяет их существующим путём снарядов: атаки боссов теперь видны
  всем подключённым игрокам, а не только серверу.

**Проверено**

- `cargo test -p terraria-server --test server_tcp`: 8 тестов, включая
  публикацию hazard как серверного снаряда с отрицательным id и owner 255.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Hazard-снаряды рассылаются на периодическом проходе (0.1 с), а не при каждом изменении.
- Клиент симулирует их дальше сам, поэтому позиции могут расходиться с сервером.
- Точный framing/lighting не паритетны.

**Дальше**

- Больше контента и боссов; проверка hazard-коллизий на клиенте.
- Точный framing после эталонных кадров.

## 2026-12-20: клиентская обработка hazard-снарядов и Hornet

**Сделано**

- Клиент больше не симулирует удалённые снаряды локально: серверные снаряды
  и hazard-атаки двигаются только снапшотами сервера
  (`multiplayer::is_server_owned`), поэтому не пропадают за стенами из-за
  локальной tile-коллизии.
- `NpcType::Hornet` (43) и `Npc::hornet`: быстрый летун с колебанием и
  жалом-атакой (`take_ranged_attack` работает для Harpy и Hornet).
- Hornet добавлен в подземную таблицу спавна.

**Проверено**

- `cargo test -p terraria-entities --test combat`: 36 тестов, включая
  преследование и кулдаун атаки Hornet.
- `cargo test -p terraria-server --test game`: 46 тестов, включая подземную
  таблицу с Hornet.
- `cargo test -p terraria-client --lib multiplayer`: 21 тест, включая
  «только локальные снаряды симулируются локально».
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Удалённые снаряды между снапшотами выглядят «замороженными» (шаг 0.1 с).
- Жало Hornet использует общий hazard-канал с уроном Harpy.
- Точный framing/lighting не паритетны.

**Дальше**

- Отдельные типы атак для разных врагов и больше боссов/контента.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: предметы призыва боссов

**Сделано**

- `NpcType::from_summon_item`: центральная таблица «item id → босс»
  (Slime Crown, item 15 → King Slime).
- `terraria-net::boss_summon`: расширение `BOSS_SUMMON (245)` с item и
  позицией; парсер отвергает нулевой item и неконечные координаты.
- `GameState::try_add_npc` уважает лимит NPC при призыве.
- `SessionServer` держит ограниченную очередь (64) запросов с меткой слота;
  `GameServer` клампит позицию по миру и спавнит босса.
- Клиент: новый предмет Slime Crown, рецепт (10 геля + 1 золотая руда),
  при использовании предмета в мультиплеере отправляется запрос, офлайн
  босс спавнится локально; предмет расходуется.

**Проверено**

- `cargo test -p terraria-net --lib boss_summon`: 4 теста (round-trip,
  нулевой item, неконечные координаты, усечённый payload).
- `cargo test -p terraria-entities --test combat`: 37 тестов, включая
  таблицу призыва.
- `cargo test -p terraria-server --test boss_summon`: клиент присылает
  запрос, сервер спавнит King Slime и публикует NPC по TCP.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Один предмет призыва; нет проверки условий (арена, время, биом).
- Клиент расходует предмет даже если сервер отказал (лимит NPC).
- Точный framing/lighting не паритетны.

**Дальше**

- Больше предметов призыва и серверная валидация условий.
- Точный framing после эталонных кадров.

## 2026-12-20 · M2/M5: сохранение правок мира в `.wld`

**Сделано**

- `TileGrid::new`/`set_tile` для сборки сетки; `Chest::new`, `ChestItem::new`,
  `Chest::items_mut`.
- `WorldFile::set_chests` пишет секцию сундуков в том же формате, что и
  парсер.
- `terraria-client::loader`: `apply_world_to_save` переносит рантайм-мир
  (тайлы + сундуки) в распарсенный `WorldFile`, `save_edited_world`
  перечитывает исходник, применяет правки и пишет в отдельный файл
  (оригинал не трогается).
- `LoadedWorld` хранит исходный путь; CLI `--save-edits <path>` сохраняет
  мир при выходе в офлайн-режиме.

**Проверено**

- `cargo test -p terraria-saves --test world edits_tiles`: реальный мир,
  изменённый тайл и слот сундука переживают `to_bytes` → `parse`.
- `cargo test -p terraria-client --lib loader`: `save_edited_world` пишет
  копию с изменённым тайлом и предметом сундука, затем перечитывает её.
- CLI: `--world RustTest.wld --save-edits ... --frames 5` → файл записан
  (magic `relogic`, type 2), а `terraria-saves` тест на нём проходит
  byte-identical round-trip.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Сундуки рантайма хранят клиентские item ids, а не Terraria-совместимые.
- Сохранение только явным `--save-edits` и только в одиночном режиме:
  в мультиплеере мир принадлежит серверу.
- tile entities и прочие секции не редактируются, а переносятся как есть.
- Точный framing/lighting не паритетны.

**Дальше**

- Общий item id: перенос сундуков из/в реальные сохранения.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: серверный респавн игрока и обработка обрыва

**Сделано**

- `GameState` хранит точку спавна (`set_spawn_point`) и таймер респавна на слот:
  мёртвый игрок не двигается, через 3 с возрождается с полным здоровьем
  в точке спавна; здоровье снова публикуется.
- Встроенный сервер задаёт точку спавна из `WorldInfo` загруженного мира.
- Обрыв соединения (RST/abort/broken pipe/not connected) в `session_loop`
  считается нормальным дисконнектом, а не ошибкой сервера.

**Проверено**

- `cargo test -p terraria-server --test game`: 48 тестов, включая
  «мёртвый игрок не двигается» и «возрождается в точке спавна».
- `cargo test --workspace` три раза подряд с `TERRARIA_DIR`/`TERRARIA_WORLD`:
  exit 0 (нестабильный reset-тест больше не падает).
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Время респавна и точка спавна прототипные; штрафов за смерть нет.
- Клиент и сервер возрождают независимо, позиция корректируется PlayerSync.
- Точный framing/lighting не паритетны.

**Дальше**

- Штрафы за смерть и больше боссов/контента.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: Queen Slime

**Сделано**

- `Npc::queen_slime` (тип 61) в реестре `NpcType`: парит над целью, периодически пикирует на неё; во второй фазе (полжизни) быстрее и чаще.
- Сервер: Queen Slime стреляет радиальным веером из 5 снарядов и призывает слизней во второй фазе.

**Проверено**

- `cargo test -p terraria-entities --test combat`: 39 тестов, включая фазу 2 и скорость пикирования Queen Slime.
- `cargo test -p terraria-server --test game`: 50 тестов, включая веер из 5 снарядов и призыв слизней.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Параметры и паттерны прототипные, не сверены с оригиналом.
- Призванные слизни не связаны с пулом здоровья Queen Slime.
- Точный framing/lighting не паритетны.

**Дальше**

- Связь слуг с пулом здоровья и больше боссов/контента.
- Точный framing после эталонных кадров.

## 2026-12-20 · M5/M6: время суток в общем ядре и TIME_SYNC

**Сделано**

- `terraria_core::time`: `DAY_LENGTH = 120 с`, `day_fraction`, `is_night`
  с обработкой отрицательного и неконечного времени.
- Сервер использует общее время вместо локальной константы.
- `terraria-net::time_sync`: расширение `TIME_SYNC (244)` с `f32 time`;
  парсер отвергает отрицательное и неконечное время.
- `GameServer` публикует время раз в секунду симуляции.
- Клиент применяет время: цвет фона сцены плавно меняется от дневного к ночному
  (`sky::sky_color`), HUD показывает часы и day/night.

**Проверено**

- `cargo test -p terraria-core --lib time`: 3 теста (фазы, ночь, отрицательное
  и неконечное время).
- `cargo test -p terraria-net --lib time_sync`: 3 теста (round-trip,
  невалидные значения, усечённый payload).
- `cargo test -p terraria-client --lib sky`: 3 теста (полдень ярче полуночи,
  диапазон каналов, повтор цикла).
- `cargo test -p terraria-server --test server_tcp`: время публикуется клиенту.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- День/ночь меняет только цвет фона и HUD; освещение тайлов не пересчитывается.
- Время публикуется раз в секунду, без интерполяции часов на клиенте между кадрами.
- Точный framing/lighting не паритетны.

**Дальше**

- Учитывать время суток в освещении мира.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: The Destroyer и обобщённый червь

**Сделано**

- `NpcType::TheDestroyer` (62) и `Npc::the_destroyer`: голова механического червя на общем burrowing-AI.
- `WormState` хранит `head_kind`, поэтому цепочка червя больше не привязана к Eater of Worlds.
- `GameState::add_worm(head_kind, x, y, segments)` — общий спавн сегментированного босса; `add_eater_of_worlds` делегирует в него.
- При разделении новая голова создаётся того же вида, что и исходная.
- Сервер: The Destroyer (62) стреляет кольцом из 8 лазеров во второй фазе.

**Проверено**

- `cargo test -p terraria-server --test game`: 52 теста, включая «The Destroyer разделяется на вторую голову того же типа» и «кольцо из 8 лазеров».
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Параметры прототипные; The Destroyer не спавнит слуг-проб.
- Сегменты всех червей используют один тип (10).
- Точный framing/lighting не паритетны.

**Дальше**

- Больше боссов и контента.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: Plantera

**Сделано**

- `NpcType::Plantera` (63) и `Npc::plantera`: парит над целью, во второй фазе (полжизни) ускоряется втрое и переходит в преследование по прямой.
- Сервер: Plantera стреляет кольцом из 10 «шипов» с малым уроном.

**Проверено**

- `cargo test -p terraria-entities --test combat`: 41 тест, включая фазу 2 и скорость преследования Plantera.
- `cargo test -p terraria-server --test game`: 53 теста, включая кольцо из 10 снарядов.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Параметры и паттерны прототипные; крюков/щупалец Plantera нет.
- Точный framing/lighting не паритетны.

**Дальше**

- Больше боссов и контента.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: Golem и применение фазы босса из сети

**Сделано**

- `NpcType::Golem` (64) и `Npc::golem`: наземный босс с гравитацией, ходит к цели, периодически прыгает; во второй фазе быстрее.
- Сервер: Golem стреляет двумя снарядами с высоким уроном.
- `Npc::set_boss_phase`: клиент применяет фазу босса из `NpcSync.ai[0]` (кламп 1..=2), поэтому чужие боссы отображаются в правильной фазе; не-боссовые AI игнорируют.

**Проверено**

- `cargo test -p terraria-entities --test combat`: 44 теста, включая ходьбу Golem, фазу 2 и применение сетевой фазы.
- `cargo test -p terraria-server --test game`: 54 теста, включая два снаряда Golem.
- `cargo test -p terraria-client --lib multiplayer`: 22 теста, включая применение фазы из снапшота.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Параметры Golem прототипные; кулаки/лазерные глаза не реализованы.
- Фаза применяется только к известным phase-driven AI.
- Точный framing/lighting не паритетны.

**Дальше**

- Больше боссов и контента.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: Moon Lord

**Сделано**

- `NpcType::MoonLord` (65) и `Npc::moon_lord`: финальный босс, парит над целью и совершает рывки; во второй фазе (полжизни) быстрее и чаще.
- Сервер: Moon Lord стреляет кольцом из 12 снарядов с высоким уроном и призывает «истинные глаза» (demon eye) во второй фазе.

**Проверено**

- `cargo test -p terraria-entities --test combat`: 46 тестов, включая фазу 2 и скорость рывка Moon Lord.
- `cargo test -p terraria-server --test game`: 56 тестов, включая кольцо из 12 снарядов и призыв глаз.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Параметры прототипные; настоящие лучи и три глаза не реализованы.
- Точный framing/lighting не паритетны.

**Дальше**

- Больше механик боссов (лучи, уязвимые точки) и контент.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: Empress of Light с дневным разъярением

**Сделано**

- `NpcType::EmpressOfLight` (66) и `Npc::empress_of_light`: парит над целью и совершает рывки; во второй фазе (полжизни) быстрее и чаще.
- Сервер: паттерн зависит от времени суток — ночью 6 лучей, днём (разъярённая) 12 лучей с уроном 18. Это связывает `TIME_SYNC`/общий цикл суток с боем.
- `set_boss_phase` понимает Empress, поэтому фаза приходит и на клиент.

**Проверено**

- `cargo test -p terraria-entities --test combat`: 48 тестов, включая фазу 2 и скорость рывка Empress.
- `cargo test -p terraria-server --test game`: 57 тестов, включая 6 лучей ночью и 12 днём.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Параметры прототипные; нет настоящих лунных лучей и условий арены.
- Точный framing/lighting не паритетны.

**Дальше**

- Больше механик боссов и контента.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4: баффы и дебаффы

**Сделано**

- `terraria-entities::buffs`: `BuffKind` (OnFire, Poisoned, Regeneration), `Buffs` с таймерами, обновлением до большей длительности, лимитом 60 с и накоплением дробного урона между тиками.
- Урон/лечение дебаффов идут напрямую в жизнь, минуя i-frames.
- `Player` владеет `Buffs`: тикает в `update`, очищает при `respawn`; `Player` больше не `Copy` (только `Clone`).
- Источники: касание лавы на сервере и в клиенте даёт On Fire (5 с), контакт Hornet даёт Poisoned (5 с).
- HUD показывает активные эффекты с оставшимся временем.

**Проверено**

- `cargo test -p terraria-entities --lib buffs`: 5 тестов (обновление длительности, истечение, накопление урона, регенерация, лимит).
- `cargo test -p terraria-entities --test player`: урон от яда, лечение регенерацией, очистка при респавне.
- `cargo test -p terraria-entities --test combat`: Hornet накладывает яд при контакте.
- `cargo test -p terraria-server --test game`: лава накладывает On Fire.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Эффекты не синхронизируются по сети (клиент и сервер тикают свои).
- Нет иконок, звуков и визуальных эффектов баффов.
- Точный framing/lighting не паритетны.

**Дальше**

- Синхронизация баффов и больше эффектов/контента.
- Точный framing после эталонных кадров.

## 2026-12-20 · M6: состояние тайла (провода, склоны, актуатор) в Tile Section

**Сделано**

- `SectionTile::from_tile`: packed save flags → wires (red/blue/green/yellow), block shape (half-block/склоны), actuator и actuated.
- `SectionTile::as_tile`: обратное упаковывание в flag word (shape 1 = half-block, 2..5 = склоны, биты проводов/актуатора).
- `world_sync` использует общий маппинг вместо ручного копирования полей, поэтому состояние тайлов переживает клиент-серверную передачу.

**Проверено**

- `cargo test -p terraria-net --lib state_tests`: round-trip flags через `from_tile`/`as_tile`, half-block shape.
- `cargo test -p terraria-server --test world_sync`: тайл с проводом и склоном сохраняет `flags` после TCP-передачи.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Paint/echo/illuminant coating и shimmer не переносятся этими полями.
- Точный смысл Slope-вариантов в коллизии остаётся эвристическим.
- Точный framing/lighting не паритетны.

**Дальше**

- Больше состояния тайлов (paint/coating) и контента.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: синхронизация баффов по сети

**Сделано**

- Новое расширение протокола `Buff Sync (243)`: `u8 slot, u8 count`, затем пары `(u8 kind, f32 remaining)`; парсер проверяет конечность и диапазон 0..=60 с, точное потребление payload.
- `BuffKind::id`/`from_id` — стабильные сетевые id (1 On Fire, 2 Poisoned, 3 Regeneration); `Buffs::clear`.
- Сервер авторитетен для таймеров: `GameState::player_buffs` + `GameServer::publish_buffs` шлют полный список слота при изменении с точностью до секунды (baseline без отправки, как у HP).
- `SessionServer::broadcast_buffs` сохраняет список в snapshot для новых подключений; `ServerMessage::Buffs` доставляет его клиенту.
- Клиент заменяет локальные баффы для своего слота (`apply_buff_sync`), неизвестные id игнорирует; чужие слоты не трогает.

**Проверено**

- `cargo test -p terraria-net --lib buff_sync`: round-trip, пустой список, отказ NaN/бесконечности/отрицательного/больше 60 с, чужая id и обрезанный payload.
- `cargo test -p terraria-client --lib buff_sync`: применение только к своему слоту, замена локального списка, игнор неизвестного id.
- `cargo test -p terraria-server --test server_tcp player_buffs`: бафф On Fire публикуется кадром Buff Sync по TCP.
- `cargo test -p terraria-entities --lib buffs`: 7 тестов, включая wire-id round-trip и `clear`.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Баффы других игроков не отрисовываются (нет удалённых визуализаций).
- Нет иконок, звуков и визуальных эффектов баффов.
- Точный framing/lighting не паритетны.

**Дальше**

- Иконки/эффекты баффов и больше контента.
- Точный framing после эталонных кадров.

## 2026-12-20 · M6: paint и coating в Tile Section

**Сделано**

- `SectionTile` получил `block_coating`/`wall_coating` (биты `COATING_ECHO`, `COATING_ILLUMINANT`).
- Кодек Tile Section читает и пишет четвёртый flag-байт с цепочкой присутствия (`b3` bit 0 → `b4`), по документированным битам полного flag-слова: 19/20 paint, 25/26 echo coating блока/стены, 27/28 illuminant coating.
- `SectionTile::from_tile`/`as_tile` переносят coating в обе стороны вместе с paint; `world_sync` автоматически передаёт его.
- Упаковка flag-байтов вынесена в `tile_flag_bytes`, чтобы `write_tile_run` оставался коротким.

**Проверено**

- `cargo test -p terraria-net --lib tile_section`: 5 тестов, включая codec round-trip с paint+coating и маппинг всех четырёх coating-битов через `from_tile`/`as_tile`.
- `cargo test -p terraria-server --test world_sync`: TCP-передача сохраняет flags тайла с проводом, склоном и coating.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Shiny coating в документированных битах не описан и не переносится.
- `wall_extra` (доп. байт расширенного wall id) не восстанавливается из Tile Section.
- Точный framing/lighting не паритетны.

**Дальше**

- `wall_extra` и wall-id high byte в Tile Section.
- Точный framing после эталонных кадров.

## 2026-12-20 · M6: расширенный wall id через Tile Section

**Сделано**

- `SectionTile.wall` несёт полный 16-битный wall id; `from_tile` собирает его из `Tile.wall`/`Tile.wall_extra`, `as_tile` разбирает обратно в модель сохранения (low-байт, маркер 256 и `wall_extra` = старший байт).
- `as_tile` восстанавливает документированный бит 22 («wall id is int16») в packed flags, поэтому flags расширенной стены тоже round-trip'ятся.
- Модель `.wld` не менялась: byte-identical round-trip реального мира остаётся нетронутым.

**Проверено**

- `cargo test -p terraria-net --lib tile_section`: 6 тестов, включая маппинг расширенной стены (low 200 + high 7) в обе стороны и codec round-trip тайла с wall 700.
- `cargo test -p terraria-server --test world_sync`: TCP-передача сохраняет wall id, wall high byte и flags тайла с проводом, склоном, coating и расширенной стеной.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Модель сохранения хранит low-байт стены с маркером 256 и отдельный high-байт; это работает byte-exact, но wall id в памяти не является прямым 16-битным значением. Отдельная задача — привести модель `.wld` к честному id.
- Точный framing/lighting не паритетны.

**Дальше**

- Больше контента (предметы, боссы, биомы).
- Точный framing после эталонных кадров.

## 2026-12-20 · M4: Skeletron Prime

**Сделано**

- `NpcType::SkeletronPrime = 67`, конструктор `Npc::skeletron_prime` (5500 HP, contact damage 35, лут).
- `Ai::SkeletronPrime { phase, timer, spinning }`: первая фаза — зависание над целью и рывок; вторая (с половины здоровья) чередует рывок и быстрое вращение по орбите вокруг цели (скорость 275 px/s против 375 у рывка).
- Фаза входит в `boss_phase`/`set_boss_phase`, поэтому передаётся по сети существующим каналом.
- Сервер: во второй фазе Skeletron Prime выпускает радиальный залп из 8 лазеров (210 px/s, урон 20).
- `NpcType::spawn`/`from_id` поддерживают новый тип.

**Проверено**

- `cargo test -p terraria-entities --test combat skeletron_prime`: переход во вторую фазу на половине здоровья и наблюдаемое вращение по орбите.
- `cargo test -p terraria-server --test game skeletron_prime`: радиальный залп даёт ровно 8 hazard-снарядов.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Руки Skeletron Prime не моделируются: босс — одна сущность.
- Нет предмета призыва (Mechanical Skull) и естественного спавна.
- Спрайт/звуки босса не подключены; точный framing/lighting не паритетны.

**Дальше**

- Следующий босс или набор предметов; руки/слуги Prime.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4: The Twins (Retinazer и Spazmatism)

**Сделано**

- `NpcType::Retinazer = 68` и `NpcType::Spazmatism = 69` с конструкторами `Npc::retinazer`/`Npc::spazmatism` (8000/9000 HP, разный contact damage и лут).
- `Ai::Retinazer` держит дистанцию (орбита ~220 px) и делает короткие рывки; `Ai::Spazmatism` кружит ближе (~100 px) и бьёт чаще и быстрее. Оба переходят во вторую фазу на половине здоровья, ускоряясь.
- Обе фазы входят в `boss_phase`/`set_boss_phase`, поэтому передаются по сети существующим каналом.
- Сервер: во второй фазе Retinazer стреляет парными лазерами (320 px/s, урон 22), Spazmatism — веером из 5 снарядов пламени (200 px/s, урон 16).
- `NpcType::spawn`/`from_id` поддерживают оба типа.

**Проверено**

- `cargo test -p terraria-entities --test combat twins`: обе сущности переходят во вторую фазу на половине здоровья.
- `cargo test -p terraria-entities --test combat spazmatism`: максимальная скорость Spazmatism выше, чем у Retinazer.
- `cargo test -p terraria-server --test game retinazer`: ровно 2 hazard-снаряда.
- `cargo test -p terraria-server --test game spazmatism`: ровно 5 hazard-снарядов.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Пара не координируется: каждый глаз независим, общего боя «The Twins» и предмета призыва (Mechanical Eye) нет.
- Спрайты/звуки не подключены; точный framing/lighting не паритетны.

**Дальше**

- Следующий босс или набор предметов; координация Twins.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4: Lunatic Cultist

**Сделано**

- `NpcType::LunaticCultist = 70` и конструктор `Npc::lunatic_cultist` (3200 HP, contact damage 28, лут).
- `Ai::LunaticCultist { phase, timer, charging, blinks }`: рывок к цели, затем телепорт (blink) в новую точку вокруг цели с клампом по границам мира, затем зависание и следующий рывок; вторая фаза с половины здоровья ускоряет цикл.
- Фаза входит в `boss_phase`/`set_boss_phase`, поэтому передаётся по сети существующим каналом.
- Сервер: во второй фазе выпускает веер из 4 болтов (260 px/s, урон 20).
- `NpcType::spawn`/`from_id` поддерживают новый тип.

**Проверено**

- `cargo test -p terraria-entities --test combat lunatic`: переход во вторую фазу на половине здоровья и наблюдаемый телепорт (скачок позиции > 50 px за шаг).
- `cargo test -p terraria-server --test game lunatic`: ровно 4 hazard-снаряда.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Нет клонов/Ancient Visions и других механик оригинала; спрайты/звуки не подключены.
- Точный framing/lighting не паритетны.

**Дальше**

- Следующий босс или набор предметов.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4: Deerclops

**Сделано**

- `NpcType::Deerclops = 71` и конструктор `Npc::deerclops` (5000 HP, contact damage 30, лут).
- `Ai::Deerclops { phase, timer }` — наземный босс: ходит к цели с гравитацией и столкновениями, периодически прыгает-топает, прыгает и к цели выше себя; вторая фаза с половины здоровья сокращает интервал топота.
- Фаза входит в `boss_phase`/`set_boss_phase`, поэтому передаётся по сети существующим каналом.
- Сервер: во второй фазе топот даёт кольцо из 6 ледяных осколков (190 px/s, урон 22).
- `NpcType::spawn`/`from_id` поддерживают новый тип.

**Проверено**

- `cargo test -p terraria-entities --test combat deerclops`: переход во вторую фазу на половине здоровья; босс проходит вперёд > 50 px и совершает прыжок (vy < -100).
- `cargo test -p terraria-server --test game deerclops`: ровно 6 hazard-снарядов.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Нет теневых рук, льда и других механик оригинала; спрайты/звуки не подключены.
- Точный framing/lighting не паритетны.

**Дальше**

- Следующий босс или набор предметов.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4: Martian Saucer

**Сделано**

- `NpcType::MartianSaucer = 72` и конструктор `Npc::martian_saucer` (6000 HP, contact damage 30, лут).
- `Ai::MartianSaucer { phase, timer, direction }` — новый тип полёта без рывков: аппарат страйфит вбок от цели, разворачиваясь по таймеру, и плавно держит высоту над целью; вторая фаза с половины здоровья ускоряет страйф.
- Фаза входит в `boss_phase`/`set_boss_phase`, поэтому передаётся по сети существующим каналом.
- Сервер: во второй фазе бомбовый залп из 3 бомб, падающих вниз с боковым разлётом (260 px/s, урон 24).
- `NpcType::spawn`/`from_id` поддерживают новый тип.

**Проверено**

- `cargo test -p terraria-entities --test combat martian`: переход во вторую фазу на половине здоровья; за 10 с скорость меняет знак в обе стороны (страйф).
- `cargo test -p terraria-server --test game martian`: ровно 3 hazard-снаряда.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Нет фаз «щита»/десанта и марсианского события; спрайты/звуки не подключены.
- Точный framing/lighting не паритетны.

**Дальше**

- Следующий босс или набор предметов.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: расходуемые предметы (зелья лечения)

**Сделано**

- `terraria_entities::item`: `Consumable::Potion { heal, buff, seconds }` с `apply(&mut Player)` и общая таблица `consumable_effect(item)` (16 Lesser Healing Potion: +50 HP и Regeneration 5 с; 17 Healing Potion: +100 HP и Regeneration 8 с). Таблицу используют и клиент, и сервер.
- `Player::heal` уже существовал; покрыт тестом на кламп.
- Новое расширение протокола `Consumable Use (242)`: `u16 item`, ноль отвергается; кодек с тестами и лимитом очереди на сервере.
- Клиент: предметы 16/17 в реестре, рецепты (gel + gold / gel + demonite), использование по ЛКМ до выстрела: эффект применяется локально, предмет списывается и запрос уходит серверу.
- Сервер: `apply_consumables` до применения инвентарных синков проверяет наличие предмета в авторитетном инвентаре слота, списывает один и применяет эффект к серверному игроку; HP и баффы публикуются существующими каналами.
- `session_loop` разгружен helper'ом `enqueue` для ограниченных клиентских очередей.

**Проверено**

- `cargo test -p terraria-entities --lib item`: эффект зелья лечит и накладывает Regeneration; неизвестные id без эффекта.
- `cargo test -p terraria-entities --test player healing`: лечение клампится к максимуму.
- `cargo test -p terraria-net --lib consumable`: round-trip, отказ нулевого item, чужая id, обрезанный payload.
- `cargo test -p terraria-server --test consumable`: по TCP клиент просит зелье, серверный игрок вылечен (40 → 90), опубликованы Player HP и Buff Sync, в инвентаре остался один экземпляр.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Нет potion sickness, анимации/звука использования и эффектов зелий кроме Regeneration.
- Иконки зелий не заданы (item id без текстуры).
- Точный framing/lighting не паритетны.

**Дальше**

- Больше эффектов и предметов; следующий босс.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4: руки Skeletron Prime

**Сделано**

- `NpcType::PrimeArm = 73` и конструктор `Npc::prime_arm` (700 HP, contact damage 20, `Ai::PrimeArm` без собственного AI — позицию задаёт сервер).
- `GameState` хранит `PrimeArms { head, arms, angle }`: при появлении головы Skeletron Prime автоматически спавнятся 4 руки, каждая получает свой net id.
- `update_prime_arms` вращает руки по орбите вокруг головы (радиус 70 px, 1.6 рад/с), выкидывает погибшие руки и убивает оставшиеся, когда голова мертва или исчезла.
- Руки участвуют в обычном контакте с игроком и удаляются общим `retain`, как прочие NPC.

**Проверено**

- `cargo test -p terraria-server --test game prime`: после спавна головы 4 руки, за тик их позиции меняются (орбита), после смерти головы рук не остаётся.
- `cargo test -p terraria-server --test game skeletron_prime`: радиальный залп головы по-прежнему 8 снарядов.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Руки не стреляют и не имеют отдельного визуального типа; нет анимации вращения.
- Точный framing/lighting не паритетны.

**Дальше**

- Атаки рук (пушки/лазер) и следующий контент.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4: атаки рук Skeletron Prime

**Сделано**

- Во второй фазе Skeletron Prime каждая живая рука дополнительно стреляет прицельным лазером (280 px/s, урон 16) из своей текущей позиции на орбите.
- Атака использует существующее состояние `PrimeArms`: руки ищутся по net id головы, поэтому залп исчезает вместе с руками.
- Голова по-прежнему даёт кольцо из 8 лучей (210 px/s, урон 20).

**Проверено**

- `cargo test -p terraria-server --test game skeletron_prime`: ровно 12 hazard-снарядов (8 от головы + 4 от рук), руки остаются на орбите.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Все руки одинаковы (нет отдельной пушки/пилы/тисков/лазера) и не имеют визуального типа.
- Точный framing/lighting не паритетны.

**Дальше**

- Разные типы рук и следующий контент.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: вторжение гоблинов

**Сделано**

- `NpcType::Goblin = 74` и `Npc::goblin` (80 HP, contact damage 12, лут) на существующем наземном AI преследования.
- `GameState::Invasion { wave, required, kills }`: `start_invasion` запускает событие, спавнер раз в секунду ставит гоблинов рядом с первым игроком (тот же поиск места и лимит NPC), убийства продвигают волну (4 + 3 за волну, 3 волны), после последней событие завершается.
- Новое расширение протокола `Event Status (241)`: `kind, wave, required, kills` с валидацией; сервер публикует старт/смену волны/конец, статус входит в snapshot новых клиентов.
- Клиент хранит статус и рисует в HUD «Goblin Invasion wave N: kills/required».

**Проверено**

- `cargo test -p terraria-net --lib event_status`: round-trip none/invasion, отказ несогласованных полей, чужая id и обрезанный payload.
- `cargo test -p terraria-server --test game invasion`: за 2 с появляется гоблин; волны доходят до конца по убийствам и событие завершается.
- `cargo test -p terraria-server --test server_tcp invasion`: статус первой волны уходит клиенту по TCP.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Нет запуска события из игры (только серверный API) и награды за завершение; спавн только гоблинов-ходоков.
- Точный framing/lighting не паритетны.

**Дальше**

- Триггер события (знамя гоблинов/ночь) и награда; другие события.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: триггер и награда вторжения

**Сделано**

- `Consumable::GoblinBattleStandard`: общий эффект предмета 18; сервер по запросу `Consumable Use` списывает знамя и запускает вторжение, клиент применяет предмет и (офлайн) выпускает отряд из 4 гоблинов, так как офлайн-симуляции события нет.
- Предмет 18 «Goblin Battle Standard» в реестре и рецепт (wood 10 + gold ore 5).
- Награда при завершении последней волны: дропы gold ore 5 и gel 10 рядом с первым игроком (с сетевыми id, поэтому видны всем клиентам).

**Проверено**

- `cargo test -p terraria-entities --lib item`: знамя не меняет жизнь/баффы игрока; эффект таблицы известен.
- `cargo test -p terraria-server --test consumable`: по TCP отправка знамени запускает вторжение (wave 1) и списывает предмет из авторитетного инвентаря; зелье по-прежнему лечит.
- `cargo test -p terraria-server --test game invasion`: волны завершаются по убийствам и появляется награда (gold ore).
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Офлайн-знамя даёт только отряд гоблинов без волн и HUD; событие полностью живёт на сервере.
- Нет звуков/иконок предмета и события; точный framing/lighting не паритетны.

**Дальше**

- Blood Moon или следующий босс; офлайн-симуляция событий.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: Blood Moon

**Сделано**

- `GameState` хранит `blood_moon` и переход `was_night`: на смене дня и ночи с шансом 1/4 начинается Blood Moon, на рассвете событие заканчивается; `start_blood_moon()` позволяет форсировать его.
- Во время события интервал естественного спавна втрое меньше, а таблица врагов фиксирована (`Zombie`, `DemonEye`, `DemonEye`) независимо от биома.
- `Event Status (241)` получил `kind = 2` (Blood Moon) с нулевыми полями прогресса; сервер публикует его при старте/конце, статус входит в snapshot.
- HUD клиента показывает «Blood Moon»; статус вторжения имеет приоритет, если активны оба события.

**Проверено**

- `cargo test -p terraria-net --lib event_status`: round-trip Blood Moon и отказ статуса с ненулевой волной.
- `cargo test -p terraria-server --test game blood_moon`: событие живёт ночью и снимается на рассвете; за 9 с при событии спавнится больше врагов, чем без него.
- `cargo test -p terraria-server --test server_tcp blood_moon`: статус Blood Moon уходит клиенту по TCP.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Нет уникальных врагов и наград Blood Moon, музыки и визуального красного неба; шанс триггера не тестируется напрямую (тестируется поведение события).
- Точный framing/lighting не паритетны.

**Дальше**

- Уникальные враги/награды событий и следующий контент.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4: враги Blood Moon

**Сделано**

- `NpcType::BloodZombie = 75` (`Npc::blood_zombie`, 120 HP, 16 урона, дроп gold ore) и `NpcType::Drippler = 76` (`Npc::drippler`, 60 HP, летающий преследователь, дроп gel).
- Таблица спавна Blood Moon заменена на `[BloodZombie, Drippler, DemonEye]`, поэтому событие теперь приводит своих врагов, а не только ночных.
- `from_id`/`spawn` поддерживают оба типа.

**Проверено**

- `cargo test -p terraria-entities --test combat blood_moon`: Blood Zombie идёт к цели и несёт gold ore в луте, Drippler летит к цели.
- `cargo test -p terraria-server --test game blood_moon`: событие заканчивается на рассвете, спавнит больше врагов, и все появившиеся NPC принадлежат таблице Blood Moon, среди них есть новые типы.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Нет уникальных механик Blood Moon (кровавая вода, особые дропы-редкости), спрайтов и звуков.
- Точный framing/lighting не паритетны.

**Дальше**

- Следующий босс или набор предметов.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4: предметы призыва боссов

**Сделано**

- `NpcType::from_summon_item` теперь знает 19 Suspicious Looking Eye → Eye of Cthulhu, 20 Abeemination → Queen Bee, 21 Mechanical Skull → Skeletron Prime, 22 Lihzahrd Power Cell → Golem (15 Slime Crown уже был).
- Клиентский реестр предметов получил эти 4 предмета, рецепты из gel/wood/iron/gold ore.
- Офлайн призыв спавнит босса напрямую, онлайн идёт через существующий `Boss Summon`; составные боссы (руки Prime) достраиваются сервером.

**Проверено**

- `cargo test -p terraria-entities --test combat summon_items`: все 5 предметов маппятся в своих боссов, чужие id отвергаются.
- `cargo test -p terraria-server --test boss_summon`: призыв Slime Crown по TCP публикует King Slime; призыв Mechanical Skull по TCP спавнит Skeletron Prime вместе с 4 руками.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Предметы без иконок и звуков; офлайн-призыв не создаёт серверные части (руки, сегменты).
- Точный framing/lighting не паритетны.

**Дальше**

- Следующий босс или набор предметов.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: Solar Eclipse

**Сделано**

- `GameState` хранит `solar_eclipse` и переход `was_day`: на смене ночи и дня с шансом 1/5 начинается Solar Eclipse, на закате событие заканчивается; `start_solar_eclipse()` форсирует его.
- Новые враги: `NpcType::Mothron = 77` (мини-босс, 300 HP, 20 урона, дроп gold ore) и `NpcType::Vampire = 78` (90 HP, летающий, 14 урона, дроп gel).
- Таблица спавна события: `[Mothron, Vampire, Vampire]`; интервал спавна втрое меньше, как у Blood Moon.
- `Event Status (241)` получил `kind = 3` (Solar Eclipse) с нулевыми полями прогресса; HUD клиента показывает «Solar Eclipse».

**Проверено**

- `cargo test -p terraria-net --lib event_status`: round-trip Solar Eclipse и отказ несогласованных полей.
- `cargo test -p terraria-server --test game solar`: событие живёт днём и снимается на закате; за 12 с все появившиеся NPC из таблицы события (Mothron/Vampire).
- `cargo test -p terraria-server --test server_tcp solar`: статус Solar Eclipse уходит клиенту по TCP.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Нет уникальных механик Solar Eclipse, спрайтов, звуков и музыки; шанс триггера не тестируется напрямую.
- Точный framing/lighting не паритетны.

**Дальше**

- Следующий босс или набор предметов.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4: Pumpking

**Сделано**

- `NpcType::Pumpking = 79` и конструктор `Npc::pumpking` (2200 HP, contact damage 30, лут).
- `Ai::Pumpking { phase, timer, charging }`: широкое круговое зависание с рывками; вторая фаза с половины здоровья ускоряет и сокращает цикл.
- Серверная атака: спиральный залп из 10 «клинков», угол которого смещается на 0.4 рад между залпами (`boss_volley`).
- Фаза передаётся по сети существующим каналом.

**Проверено**

- `cargo test -p terraria-entities --test combat pumpking`: переход во вторую фазу на половине здоровья.
- `cargo test -p terraria-server --test game pumpking`: первый залп даёт 10 hazard-снарядов, второй смещён по углу (спираль).
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Нет события Pumpkin Moon, отдельных лиц/фаз оружия и звуков; спрайты не подключены.
- Точный framing/lighting не паритетны.

**Дальше**

- Следующий босс или событие; уникальные механики Pumpking.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: Pumpkin Moon

**Сделано**

- `InvasionKind { Goblin, PumpkinMoon }` и `Invasion.kind`: волновые события обобщены; параметры волн (3/5 волн, стартовые убийства, шаг, враг, кто считается убитым) заданы на виде события.
- `start_pumpkin_moon()` запускает событие из 5 волн; спавнятся Scarecrow, а с 3-й волны — Pumpking (не больше одного живого).
- `NpcType::Scarecrow = 80` (`Npc::scarecrow`, 140 HP, 14 урона, наземный преследователь, дроп gel).
- `Event Status (241)` получил `kind = 4` (Pumpkin Moon) с волной и прогрессом; HUD клиента показывает «Pumpkin Moon wave N: kills/required».
- Награда по завершении переиспользует дропы волнового события.

**Проверено**

- `cargo test -p terraria-net --lib event_status`: round-trip Pumpkin Moon и валидации.
- `cargo test -p terraria-server --test game pumpkin`: волны продвигаются убийствами Scarecrow, на 3-й волне появляется Pumpking; спиральный залп Pumpking смещается между залпами.
- `cargo test -p terraria-server --test server_tcp pumpkin`: статус Pumpkin Moon (wave 1) уходит клиенту по TCP.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Нет запуска события из игры (только API), уникальных врагов Pumpkin Moon и награды по волнам; спрайты/звуки не подключены.
- Точный framing/lighting не паритетны.

**Дальше**

- Триггер Pumpkin Moon (предмет/ночь) и больше врагов события.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: триггер Pumpkin Moon

**Сделано**

- `Consumable::PumpkinMoonMedallion` и эффект предмета 23 в общей таблице; сервер по запросу `Consumable Use` списывает медальон и запускает Pumpkin Moon.
- Предмет 23 «Pumpkin Moon Medallion» в клиентском реестре и рецепт (wood 10 + gold ore 5 + gel 5).
- Офлайн-клиент выпускает 3 Scarecrow и Pumpking как упрощённую замену волновому событию.

**Проверено**

- `cargo test -p terraria-entities --lib item`: предметы событий не меняют жизнь/баффы игрока.
- `cargo test -p terraria-server --test consumable`: по TCP медальон запускает `InvasionKind::PumpkinMoon` (wave 1) и списывается из авторитетного инвентаря; зелье и знамя работают как раньше.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Офлайн-медальон даёт только отряд врагов без волн и HUD; предметы без иконок и звуков.
- Точный framing/lighting не паритетны.

**Дальше**

- Больше врагов и награды событий; следующий босс или набор предметов.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4: враги Pumpkin Moon

**Сделано**

- `NpcType::Hellhound = 81` (быстрый наземный преследователь, 160 HP, 16 урона, дроп gold ore) и `NpcType::Poltergeist = 82` (летающий, 120 HP, 14 урона, дроп gel).
- Спавн волновых событий использует таблицу врагов на вид события: у Pumpkin Moon это Scarecrow/Hellhound/Poltergeist со случайным выбором, у вторжения гоблинов — прежний гоблин.
- Убийства любого врага события (и Pumpking для Pumpkin Moon) считаются в прогресс волны.

**Проверено**

- `cargo test -p terraria-server --test game pumpkin`: все появившиеся NPC принадлежат набору Pumpkin Moon; волны по-прежнему продвигаются, на 3-й волне появляется Pumpking; спиральный залп смещается.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- У новых врагов нет уникального AI (наземный/летающий преследователь), спрайтов и звуков.
- Точный framing/lighting не паритетны.

**Дальше**

- Следующий босс или набор предметов.
- Точный framing после эталонных кадров.

## 2026-12-20 · M6: честный 16-битный wall id

**Сделано**

- `Tile.wall` теперь всегда полный 16-битный wall id: парсер `.wld` больше не делает `wrapping_add(256)` и складывает low-байт со старшим (`low | high << 8`).
- Поле `Tile.wall_extra` удалено из модели и всех потребителей (saves, world edits, Tile Section): старший байт живёт внутри `wall`, writer `.wld` пишет `(wall >> 8)` при `wall > 255`.
- Tile Section маппит wall напрямую (`from_tile`/`as_tile`), без промежуточной модели сохранения; бит 22 («wall id int16») восстанавливается в packed flags при `wall > 255`.

**Проверено**

- `cargo test -p terraria-saves` с `TERRARIA_WORLD`: реальный мир декодируется и пишется байт-в-байт; edits round-trip проходят.
- `cargo test -p terraria-net --lib tile_section`: 6 тестов, включая расширенную стену 0x07c8 в обе стороны.
- `cargo test -p terraria-server --test world_sync`: TCP-передача сохраняет wall id 0x07c8, flags, провод, склон и coating.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Мир, где старший байт wall присутствует при нулевом значении, потерял бы этот байт при перезаписи; оригинальный writer такого не создаёт, реальный мир round-trip'ится.
- Точный framing/lighting не паритетны.

**Дальше**

- Следующий босс или набор предметов.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: Frost Moon

**Сделано**

- `InvasionKind::FrostMoon` (6 волн, стартовые 6 убийств, шаг 5) и `start_frost_moon()`.
- Новые враги: `NpcType::ZombieElf = 83`, `NpcType::GingerbreadMan = 85` (наземные преследователи с лутом).
- Босс `NpcType::IceQueen = 84` (`Npc::ice_queen`, 2600 HP, `Ai::IceQueen` с широким кружением и рывками, вторая фаза ускоряется); появляется с 3-й волны, как Pumpking.
- Общая логика события: `InvasionKind::boss()` и таблица врагов на вид события.
- Серверная атака Ice Queen: кольцо из 12 ледяных осколков (170 px/s, урон 20).
- `Event Status (241)` получил `kind = 5` (Frost Moon); HUD показывает «Frost Moon wave N: kills/required».

**Проверено**

- `cargo test -p terraria-net --lib event_status`: round-trip Frost Moon и валидации.
- `cargo test -p terraria-server --test game frost`: волны продвигаются убийствами Gingerbread Man, на 3-й волне появляется Ice Queen.
- `cargo test -p terraria-server --test server_tcp frost`: статус Frost Moon (wave 1) уходит клиенту по TCP.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Нет предмета-триггера Frost Moon, уникальных дропов и звуков; спрайты не подключены.
- Точный framing/lighting не паритетны.

**Дальше**

- Триггер Frost Moon и следующий контент.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: триггер Frost Moon

**Сделано**

- `Consumable::NaughtyPresent` и эффект предмета 24 в общей таблице; сервер по запросу `Consumable Use` списывает подарок и запускает Frost Moon.
- Предмет 24 «Naughty Present» в клиентском реестре и рецепт (wood 10 + gold ore 5 + iron ore 5).
- Офлайн-клиент выпускает 3 Zombie Elf и Ice Queen как упрощённую замену волновому событию.

**Проверено**

- `cargo test -p terraria-entities --lib item`: предметы событий не меняют жизнь/баффы игрока.
- `cargo test -p terraria-server --test consumable`: по TCP подарок запускает `InvasionKind::FrostMoon` (wave 1) и списывается из авторитетного инвентаря; зелье, знамя и медальон работают как раньше.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Офлайн-подарок даёт только отряд врагов без волн и HUD; предметы без иконок и звуков.
- Точный framing/lighting не паритетны.

**Дальше**

- Следующий босс или набор предметов.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: Pirate Invasion

**Сделано**

- `InvasionKind::Pirate` (4 волны) и `start_pirate_invasion()`.
- Новые враги: `NpcType::PirateDeckhand = 86`, `NpcType::PirateCorsair = 87` (наземные преследователи с лутом).
- Босс `NpcType::FlyingDutchman = 88` (`Npc::flying_dutchman`, 3000 HP, `Ai::FlyingDutchman` — горизонтальные проходы вдоль цели с покачиванием, вторая фаза ускоряется); появляется с 3-й волны.
- Серверная атака Flying Dutchman: борт из 4 тяжёлых ядер (240 px/s, урон 26).
- `Event Status (241)` получил `kind = 6` (Pirate Invasion); HUD показывает «Pirate Invasion wave N: kills/required».

**Проверено**

- `cargo test -p terraria-net --lib event_status`: round-trip Pirate Invasion и валидации.
- `cargo test -p terraria-server --test game pirate`: волны продвигаются убийствами, на 3-й волне появляется Flying Dutchman.
- `cargo test -p terraria-server --test server_tcp pirate`: статус Pirate Invasion (wave 1) уходит клиенту по TCP.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Нет предмета-триггера пиратского события, уникальных дропов и звуков; спрайты не подключены.
- Точный framing/lighting не паритетны.

**Дальше**

- Триггер пиратского события и следующий контент.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: триггер Pirate Invasion

**Сделано**

- `Consumable::PirateMap` и эффект предмета 25 в общей таблице; сервер по запросу `Consumable Use` списывает карту и запускает Pirate Invasion.
- Предмет 25 «Pirate Map» в клиентском реестре и рецепт (wood 10 + gold ore 5 + gel 5).
- Офлайн-клиент выпускает 3 Pirate Deckhand и Flying Dutchman как упрощённую замену волновому событию.

**Проверено**

- `cargo test -p terraria-entities --lib item`: предметы событий не меняют жизнь/баффы игрока.
- `cargo test -p terraria-server --test consumable`: по TCP карта запускает `InvasionKind::Pirate` (wave 1) и списывается из авторитетного инвентаря; остальные зелья/предметы событий работают как раньше.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Офлайн-карта даёт только отряд врагов без волн и HUD; предметы без иконок и звуков.
- Точный framing/lighting не паритетны.

**Дальше**

- Следующий босс или набор предметов.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: экипировка и защита

**Сделано**

- `terraria_entities::armor`: `ArmorSlot { Head, Chest, Legs }`, `ArmorStats`, таблица `armor_stats` (26-28 — железные шлем/кольчуга/поножи) и `set_defense`.
- `Player` получил слоты брони и `defense`: `equip` надевает/снимает вещь (чужая для слота игнорируется) и возвращает предыдущую, `take_damage` уменьшает урон на `defense / 2` (минимум 1).
- Новое расширение протокола `Equip Sync (240)`: `u16 head, chest, legs`; сервер проверяет id по общей таблице и применяет к авторитетному игроку.
- Клиент: 3 предмета железной брони в реестре, рецепты у верстака (iron 15/25/20), ЛКМ экипирует выбранную броню (возвращая старую в инвентарь или дроп), HUD показывает `DEF`.

**Проверено**

- `cargo test -p terraria-entities --test player armor`: полный сет даёт 7 защиты и уменьшает 30 урона до 27; чужая для слота вещь игнорируется.
- `cargo test -p terraria-net --lib equip_sync`: round-trip и отказ чужой id/обрезанного payload.
- `cargo test -p terraria-server --test server_tcp equipped_armor`: по TCP сервер применяет сет (defense 7) и игнорирует вещь в неправильном слоте.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Один сет брони, без set-бонусов, визуала на игроке и UI-слотов экипировки.
- Сервер доверяет клиентским id предметов брони (как и остальному инвентарю); нет отдельной проверки, что вещь была в инвентаре.
- Точный framing/lighting не паритетны.

**Дальше**

- Больше сетов, set-бонусы и UI экипировки; следующий босс или событие.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: больше сетов брони и set-бонус

**Сделано**

- `ArmorStats` получил `set`, добавлен `SET_BONUS_DEFENSE = 2`: полный сет из трёх вещей одного набора даёт +2 защиты.
- Медный (29-31: 1/2/1) и золотой (32-34: 3/4/3) сеты рядом с железным (26-28: 2/3/2); всего 9 предметов брони.
- Клиентский реестр и рецепты у верстака для новых сетов (copper ore 15/25/20, gold ore 15/25/20).
- `Equip Sync` не менялся: сервер считает set-бонус по той же таблице.

**Проверено**

- `cargo test -p terraria-entities --lib armor`: полный железный сет = 7 + 2, медный слабее железного, смешанный набор без бонуса.
- `cargo test -p terraria-entities --test player armor`: defense 9 уменьшает 30 урона до 26.
- `cargo test -p terraria-server --test server_tcp equipped_armor`: сервер применяет сет по TCP и видит defense 9.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Set-бонус только в защите; нет визуала на игроке и UI слотов экипировки.
- Сервер доверяет клиентским id предметов брони.
- Точный framing/lighting не паритетны.

**Дальше**

- UI экипировки и больше сетов; следующий босс или событие.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4: панель экипировки

**Сделано**

- Новый клиентский модуль `equipment` с чистой геометрией панели (`equipment_layout`) и тестами; панель справа по центру экрана, по строке на слот.
- Клавиша `E` открывает/закрывает панель (взаимно исключается с сундуком и крафтом), Escape закрывает её перед выходом из игры.
- Панель рисует фон, строки с подсветкой под курсором, названия надетых предметов (или `empty`) и итоговую защиту.
- Клик по строке снимает броню: вещь возвращается в инвентарь (или выпадает дропом, если места нет) и отправляется `Equip Sync`; общий `send_equipment` переиспользуется экипировкой и снятием.
- `ArmorSlot::from_index` для обратного маппинга строк.

**Проверено**

- `cargo test -p terraria-client --lib equipment`: строки лежат внутри панели и идут сверху вниз; при крошечном viewport геометрия остаётся положительной.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Панель только снимает броню (надеть можно ЛКМ из hotbar), не переставляет вещи мышью и не рисует иконки.
- Сервер доверяет клиентским id брони.
- Точный framing/lighting не паритетны.

**Дальше**

- Drag-and-drop в панели, иконки и следующий контент.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4: полосы здоровья боссов

**Сделано**

- Новый клиентский модуль `boss_bar`: `BossBar { label, life, max_life, bounds }`, `fraction`/`fill` с клампом и `boss_bars(npcs, viewport, max)` для живых NPC с фазой босса, стопкой по центру сверху.
- `NpcType::name()` — отображаемые имена всех типов.
- HUD рисует до 3 полос (фон + красная заливка) и подписи `Имя HP/MAX`; полосы видны и в одиночной игре, и в мультиплеере.
- Клиент теперь применяет жизнь из `Npc Sync` (`apply_npc_state` вызывает `sync_health`), поэтому полосы отражают реальное здоровье, а не максимум.

**Проверено**

- `cargo test -p terraria-client --lib boss_bar`: только боссы с фазой получают полосу, полосы центрируются и идут вниз, fraction/fill клампятся, лимит количества работает.
- `cargo test -p terraria-client --lib npc_snapshot_applies_life`: жизнь из снапшота применяется к существующему NPC.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Полосы текстовые, без иконок и стилей оригинала; показываются первые 3 босса в порядке списка NPC.
- Точный framing/lighting не паритетны.

**Дальше**

- Следующий босс/событие или больше UI-деталей.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4/M6: аксессуары

**Сделано**

- `terraria_entities::accessory`: `ACCESSORY_SLOTS = 2`, `AccessoryStats { defense, move_speed, regen_per_second }` и таблица (35 Shackle +1 защита, 36 Band of Regeneration 0.5 HP/с, 37 Hermes Boots +40 px/с).
- `Player` получил 2 слота аксессуаров и `equip_accessory`; общий `recompute_equipment` складывает защиту брони и аксессуаров, скорость и регенерацию. Регенерация тикает в `update`, скорость увеличивает предел движения.
- `Equip Sync (240)` расширен двумя полями аксессуаров (5 слотов всего); сервер валидирует их по таблице.
- Клиент: 3 аксессуара в реестре и рецептах, панель экипировки показывает 5 строк, клик снимает аксессуар так же, как броню; ЛКМ надевает аксессуар в первый свободный слот.

**Проверено**

- `cargo test -p terraria-entities --lib accessory`: известные аксессуары дают эффекты, неизвестный id ничего.
- `cargo test -p terraria-entities --test player`: 22 теста, включая защиту/снятие аксессуара, регенерацию Band of Regeneration и рост предельной скорости с Hermes Boots.
- `cargo test -p terraria-net --lib equip_sync`: round-trip пяти слотов и отказ чужой id/обрезанного payload.
- `cargo test -p terraria-server --test server_tcp equipped_armor`: сервер применяет броню и аксессуар по TCP и игнорирует вещь в неправильном слоте.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Два слота аксессуаров, простые эффекты; нет визуала аксессуаров на игроке.
- Сервер доверяет клиентским id предметов.
- Точный framing/lighting не паритетны.

**Дальше**

- Больше аксессуаров и эффектов; следующий босс или событие.
- Точный framing после эталонных кадров.

## 2026-12-20 · M4: провода (плита → дротиковая ловушка)

**Сделано**

- Новый модуль `terraria_world::wiring`: `is_wired` по документированным битам проводов, `signal_component` (BFS по 4-соседству среди тайлов с проводом), константы `PRESSURE_PLATE = 135` и `DART_TRAP = 137` (подтверждены вики).
- Сервер: у игрока есть кулдаун плиты; если игрок пересекает тайл нажимной плиты, по компоненту проводов ищутся дротиковые ловушки и каждая выпускает снаряд-дротик в сторону игрока (300 px/s, урон 20) через существующий hazard-канал.
- Сигнал не проходит через разрыв и по диагонали; плита без проводов ничего не делает.

**Проверено**

- `cargo test -p terraria-world --lib wiring`: линия проводов — один компонент, разрыв останавливает сигнал, диагональ не соединяет, без провода компонент пуст.
- `cargo test -p terraria-server --test game wired`: плита с проводом до ловушки выпускает ровно один дротик в сторону игрока и не повторяет его в следующий тик (кулдаун).
- `cargo test -p terraria-server --test game unwired`: плита без проводов не стреляет.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Нет инструмента для прокладки проводов, переключателей, таймеров и других механизмов; цвет плиты и ориентация ловушки не учитываются (дротик летит в игрока).
- Кулдаун общий на игрока, а не на ловушку.
- Точный framing/lighting не паритетны.

**Дальше**

- Проводной инструмент, переключатели и таймеры; следующий босс или событие.
- Точный framing после эталонных кадров.

## 2026-12-21 · M4/M6: проводной инструмент

**Сделано**

- `Tile` в ядре получил общие константы wire-битов и методы `wire_bits`/`set_wire_bits` (red/blue/green/yellow).
- `Tile Edit (249)` расширен байтом проводов; парсер отвергает неизвестные биты, сервер и клиент восстанавливают провода поверх остального состояния тайла.
- Предмет 38 «Red Wrench» (рецепт: iron 5 + wood 3) и клиентская логика: правый клик по тайлу переключает красный провод, отправляет edit и учитывает общий таймер.
- Пока ключ выбран, клиент подсвечивает провода в видимой области (цвет по типу провода), поэтому прокладка видна.

**Проверено**

- `cargo test -p terraria-core --lib wire`: round-trip wire-битов.
- `cargo test -p terraria-net --lib tile_edit`: 7 тестов, включая перенос проводов и отказ неизвестных битов.
- `cargo test -p terraria-server --test tile_edit_sync`: edit с проводом применяется к миру сервера и пересылается второму клиенту.
- `cargo test -p terraria-server --test game wired`: провод от плиты по-прежнему приводит к выстрелу ловушки.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Только красный провод; нет синего/зелёного/жёлтого инструмента, переключателей и таймеров.
- Подсветка проводов рисует упрощённые прямоугольники; цвет плиты и ориентация ловушки не учитываются.
- Точный framing/lighting не паритетны.

**Дальше**

- Переключатели, таймеры и цветные инструменты; следующий босс или событие.
- Точный framing после эталонных кадров.

## 2026-12-21 · M4: таймеры в проводной системе

**Сделано**

- `terraria_world::wiring::timer_period`: тайлы 144/145/146 = таймеры на 1/3/5 секунд.
- `GameState` при загрузке мира один раз сканирует таймеры (`scan_wire_timers`) и хранит их обратный отсчёт; в тике каждый таймер пульсирует со своим периодом.
- Общий `fire_wire_component` стреляет из всех дротиковых ловушек компонента; плита использует его с целью-игроком, таймер — с центром первого игрока (или вправо, если игроков нет).

**Проверено**

- `cargo test -p terraria-world --lib wiring`: периоды таймеров и прежние тесты компонента.
- `cargo test -p terraria-server --test game wired`: 1-секундный таймер с проводом до ловушки даёт по снаряду каждую секунду (два за два интервала); плита по-прежнему стреляет.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Таймеры находятся только при загрузке мира: поставленный позже таймер не активируется до перезагрузки; нет предмета-таймера и переключателей.
- Ориентация ловушки не учитывается: снаряд летит в игрока.
- Точный framing/lighting не паритетны.

**Дальше**

- Переключатели (lever), предметы-таймеры и обновление индекса при правках; следующий босс или событие.
- Точный framing после эталонных кадров.

## 2026-12-21 · M4/M6: рычаги

**Сделано**

- `terraria_world::wiring::LEVER = 132` (подтверждено вики: переключение рычага всегда шлёт сигнал).
- Новое расширение `Wire Toggle (239)`: `u16 x, u16 y`; кодек с валидацией, очередь на сервере, `send_wire_toggle` у клиента.
- Клиент: правый клик по рычагу под курсором отправляет запрос.
- Сервер: `GameState::toggle_wire` проверяет тайл-рычаг и запускает `fire_wire_component` (цель — ближайший игрок), поэтому ловушки в цепи стреляют.
- `serve_session` разгружен вынесенной `accept_session`, а обработка правки тайла с сундуком вынесена в `apply_tile_edit` (лимиты clippy).

**Проверено**

- `cargo test -p terraria-net --lib wire_toggle`: round-trip и отказ чужой id/обрезанного payload.
- `cargo test -p terraria-server --test game lever`: рычаг с проводом до ловушки выпускает дротик; не-рычаг возвращает false.
- `cargo test -p terraria-server --test wire_toggle`: по TCP запрос клиента запускает ловушку на сервере.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Визуальное состояние рычага (вкл/выкл) не отображается; нет предмета-рычага для установки.
- Офлайн-рычаг ничего не делает (проводная логика живёт на сервере).
- Точный framing/lighting не паритетны.

**Дальше**

- Предметы-рычаги и таймеры, обновление индекса при правках; следующий босс или событие.
- Точный framing после эталонных кадров.

## 2026-12-21 · M4/M6: устанавливаемые рычаг и таймер

**Сделано**

- Предметы 39 «Lever» и 40 «1 Second Timer» в клиентском реестре и рецептах; `item_places` ставит тайлы 132 и 144, `block_drop` возвращает эти предметы при добыче.
- `GameState::on_tile_edited` обновляет индекс таймеров после каждой серверной правки тайла: поставленный таймер сразу начинает пульсировать, удалённый исчезает из индекса.
- `GameServer::apply_tile_edit` вызывает обновление индекса после успешной записи тайла.

**Проверено**

- `cargo test -p terraria-client --lib rules_cover`: предметы-механизмы round-trip'ятся через свои тайлы.
- `cargo test -p terraria-server --test wire_toggle`: по TCP установленный клиентом 1-секундный таймер с проводом приводит к выстрелу ловушки; переключатель рычага по-прежнему работает.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Офлайн-таймер не пульсирует (проводная логика живёт на сервере); нет 3/5-секундных таймеров как предметов и 3-го/5-го периодов в реестре предметов.
- Визуальное состояние рычага не отображается.
- Точный framing/lighting не паритетны.

**Дальше**

- Цветные провода и другие механизмы; следующий босс или событие.
- Точный framing после эталонных кадров.

## 2026-12-21 · M4: отбрасывание при попадании

**Сделано**

- `Npc` получил таймер отбрасывания: `apply_knockback(vx, vy, seconds)` задаёт скорость и прерывает AI на короткое время; `knockback_timer` для наблюдения.
- В `update_toward` при активном отбрасывании NPC скользит с затуханием скорости вместо работы AI.
- `Projectile::hit_npc` толкает NPC вдоль направления снаряда (140 px/s, 0.18 с).
- Боссы устойчивы к отбрасыванию (`boss_phase().is_some()`), как в оригинале.

**Проверено**

- `cargo test -p terraria-entities --test combat knock`: отбрасывание пересиливает преследование и заканчивается по таймеру; попадание снаряда толкает NPC; босс игнорирует толчок.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0 (все прежние босс-тесты снова проходят).
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Отбрасывание не синхронизируется отдельно: клиенты видят позицию/скорость из обычных NPC-снапшотов.
- Нет сопротивления отбрасыванию у обычных NPC и разных весов.
- Точный framing/lighting не паритетны.

**Дальше**:
- Сопротивление/вес отбрасывания и следующий контент.
- Точный framing после эталонных кадров.

## 2026-12-21 · M4: цветные провода

**Сделано**

- `signal_component` теперь цвето-зависимый: BFS идёт по парам (тайл, цвет), сигнал передаётся только по совпадающему цвету, а мультицветный тайл не мостит цепи. Возвращает достигнутые тайлы.
- Предметы 41/42/43 «Blue/Green/Yellow Wrench» (красный ключ 38 уже был); `interaction::wire_color` задаёт цвет для каждого ключа, `try_wire` переключает именно его, подсветка проводов работает при любом ключе.
- Рецепты новых ключей и записи в клиентском реестре.

**Проверено**

- `cargo test -p terraria-world --lib wiring`: 7 тестов, включая «красный и синий не соединяются» и «мультицветный тайл не мостит цвета»; прежние тесты линии/разрыва/диагонали проходят.
- `cargo test -p terraria-client --lib wrenches`: каждый ключ переключает свой бит, не-ключ ничего.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Подсветка проводов показывает один приоритетный цвет на тайл; нет отдельных предметов-переключателей для каждого цвета.
- Офлайн-логика проводов по-прежнему отсутствует.
- Точный framing/lighting не паритетны.

**Дальше**

- Больше механизмов (ловушки разных типов); следующий босс или событие.
- Точный framing после эталонных кадров.

## 2026-12-21 · M4/M6: Martian Madness

**Сделано**

- `InvasionKind::MartianMadness` (5 волн) и `start_martian_madness()`.
- Новый враг `NpcType::MartianDrone = 89` (`Npc::martian_drone`, 70 HP, летающий преследователь, 14 урона, дроп gel).
- Босс события — уже существующий Martian Saucer: появляется с 3-й волны и использует свой спиральный/страйф-залп.
- `Event Status (241)` получил `kind = 7` (Martian Madness); HUD показывает «Martian Madness wave N: kills/required».

**Проверено**

- `cargo test -p terraria-net --lib event_status`: round-trip Martian Madness и валидации.
- `cargo test -p terraria-server --test game martian_madness`: волны продвигаются убийствами Martian Drone, на 3-й волне появляется Martian Saucer.
- `cargo test -p terraria-server --test server_tcp martian`: статус Martian Madness (wave 1) уходит клиенту по TCP.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Нет предмета-триггера Martian Madness (только API), уникальных дропов и звуков; спрайты не подключены.
- Удалённые броня/баффы других игроков по-прежнему не отрисовываются (нет спрайтов удалённых игроков).
- Точный framing/lighting не паритетны.

**Дальше**

- Триггер Martian Madness и больше мультиплеерных визуалов; следующий контент.
- Точный framing после эталонных кадров.

## 2026-12-21 · M4/M6: триггер Martian Madness

**Сделано**

- `Consumable::MartianBeacon` и эффект предмета 44 в общей таблице; сервер по запросу `Consumable Use` списывает маяк и запускает Martian Madness.
- Предмет 44 «Martian Beacon» в клиентском реестре и рецепт (iron 8 + gold 8 + gel 5, верстак).
- Офлайн-клиент выпускает 3 Martian Drone и Martian Saucer как упрощённую замену волновому событию.

**Проверено**

- `cargo test -p terraria-entities --lib item`: предметы событий не меняют жизнь/баффы игрока.
- `cargo test -p terraria-server --test consumable`: по TCP маяк запускает `InvasionKind::MartianMadness` (wave 1) и списывается из авторитетного инвентаря; остальные зелья/предметы событий работают как раньше.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Офлайн-маяк даёт только отряд врагов без волн и HUD; предметы без иконок и звуков.
- Точный framing/lighting не паритетны.

**Дальше**

- Следующий босс или событие; больше мультиплеерных визуалов.
- Точный framing после эталонных кадров.

## 2026-12-21 · M6: визуалы баффов удалённых игроков

**Сделано**

- Клиент хранит `Buff Sync` других слотов (`remote_buffs`) и удаляет запись при пустом списке.
- Маркер удалённого игрока окрашивается по его сильнейшему эффекту: огонь важнее яда, яд важнее регенерации (чистые хелперы `multiplayer::buff_tint`/`buff_label`).
- Над удалённым игроком в экранных координатах рисуется подпись `P<slot>: <эффекты>`.
- Протокол не менялся: сервер уже рассылал баффы всех слотов.

**Проверено**

- `cargo test -p terraria-client --lib remote_buff`: приоритет цветов (дебафф важнее баффа) и подпись с известными эффектами; неизвестные id игнорируются.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Удалённые игроки остаются прямоугольниками: спрайтов и визуала брони нет (Equip Sync не рассылается другим клиентам).
- Точный framing/lighting не паритетны.

**Дальше**

- Рассылка экипировки другим клиентам и спрайты игроков; следующий контент.
- Точный framing после эталонных кадров.

## 2026-12-21 · M6: экипировка удалённых игроков

**Сделано**

- Новое расширение `Remote Equip (238)`: `u8 slot` + 5 item id. Сервер после применения `Equip Sync` рассылает экипировку всем, хранит её в `ServerEntities` (snapshot для новых клиентов) и удаляет при пустом наборе.
- Клиент хранит экипировку других слотов и добавляет названия предметов к подписи удалённого игрока (вместе с баффами).
- Тестовая сеть: два клиента, один отправляет `Equip Sync`, второй получает `Remote Equip` с его слотом и id.

**Проверено**

- `cargo test -p terraria-net --lib remote_equip`: round-trip, отказ чужой id и обрезанного payload, `is_empty`/`item`.
- `cargo test -p terraria-server --test server_tcp equipment_is_relayed`: экипировка первого клиента приходит второму с slot 0 и теми же id.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Удалённые игроки остаются прямоугольниками: экипировка показывается текстом, без спрайтов.
- Точный framing/lighting не паритетны.

**Дальше**

- Спрайты игроков и брони; следующий контент.
- Точный framing после эталонных кадров.

## 2026-12-21 · M4: Everscream

**Сделано**

- `NpcType::Everscream = 90` и конструктор `Npc::everscream` (2600 HP, contact damage 28, лут).
- `Ai::Everscream { phase, timer }`: «дрейфующий» босс без рывков — кружит вокруг цели по меняющемуся радиусу и углу; вторая фаза с половины здоровья ускоряется.
- Серверная атака чередуется по номеру залпа: кольцо из 8 украшений (190 px/s, урон 18) и прицельный веер из 3 игл (300 px/s, урон 22), без цели веер летит вправо.
- Фаза передаётся по сети существующим каналом; имя типа добавлено в `NpcType::name`.

**Проверено**

- `cargo test -p terraria-entities --test combat everscream`: переход во вторую фазу на половине здоровья.
- `cargo test -p terraria-server --test game everscream`: первый залп даёт 8 снарядов, второй добавляет 3 (чередование).
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Ограничения**

- Нет события Frost Moon-специфичных дропов, спрайтов и звуков; AI — упрощённый дрейф.
- Точный framing/lighting не паритетны.

**Дальше**

- Следующий босс или событие; уникальные дропы.
- Точный framing после эталонных кадров.

## 2026-12-21 · M3: исправление проекции мира и HUD

**Сделано**

- Скриншот выявил сдвиг: шейдер трактует `offset` как центр экрана, но world-uniform получал левый верхний угол видимой области, а UI-uniform — ноль. Из-за этого весь мир, overlay и HUD были смещены на пол-экрана.
- World-uniform теперь получает центр камеры (`camera.center()`), UI-uniform — половину размера поверхности (и при создании, и при resize), поэтому (0,0) UI совпадает с левым верхним углом.

**Проверено**

- Offscreen-скриншот сцены: HP/DEF и выбранный предмет в левом верхнем углу, полоса Eye of Cthulhu по центру сверху, hotbar по центру снизу, игрок ровно в центре экрана.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: 0 failed.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Точный tile/wall framing по-прежнему не проверен против оригинала.

**Дальше**

- Сверка кадра с эталонными кадрами пользователя.

## 2026-12-21 · M3: выравнивание тайлов деревьев и разбор кроны

**Сделано**

- `block_source` для тайла 5 добавляет x+2: лист Tiles_5 имеет 22-пиксельную сетку, а спрайт каждой ячейки занимает 16×16 со смещением (2,0). Стволы деревьев стали ровными, без разрывов.
- Добавлен рендер-тест на смещение дерева и неизменность обычных блоков.

**Исследовано (Research Memory)**

- Крона деревьев не входит в Tiles_5: в установке есть отдельные `Tree_Tops_0..31.xnb` (например, 246×82) и `Tree_Branches_0..31.xnb` (84×126), по стилю дерева. Для рендера кроны нужен маппинг frame тайла → стиль → суб-прямоугольник и якорь крупного спрайта; это отдельная задача.
- Подземная тьма на скриншоте объяснима: небесный свет затравливается во все открытые колонки, а в замкнутых пещерах источников нет. Оригинал тоже тёмный без факелов; в нашей модели отсутствует свет, который несёт игрок с факелом.

**Проверено**

- `cargo test -p terraria-client --lib tree_frames`: смещение дерева (46,22) и обычного блока (36,18).
- Скриншот реального мира: стволы без разрывов (`.cache/screens/real_tree2.png`).
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Открытые пункты**

- Крона/ветви деревьев (Tree_Tops/Tree_Branches): нужен маппинг стиля и якорей.
- Переносимый игроком свет (факел в руке) и амбиентное освещение.

**Дальше**

- Реализовать крону деревьев и свет от игрока.
- Точный framing после эталонных кадров.

## 2026-12-21 · M3: крона деревьев

**Сделано**

- `TextureKey::TreeTop(style)` → `Images/Tree_Tops_<style>.xnb`; видимые вершины деревьев собираются в `visible_keys`.
- `tree_top_style`: крона ставится только на верхушку ствола (сверху не дерево, снизу дерево), стиль берётся из 44-пиксельного блока frame (эвристика первого прохода, не сверена с оригиналом).
- Крона рисует первый вариант спрайта 80×80 с якорем «низ на верхушке ствола»; свет применяется как к блокам.
- Ветви (`Tree_Branches_*`) пока не рисуются.

**Проверено**

- `cargo test -p terraria-client --lib only_trunk`: крона якорится только на верхушке ствола, не на средних и нижних тайлах.
- Скриншот реального мира: у деревьев появились зелёные кроны (`.cache/screens/real_tree3.png`).
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (6 world textures, 3 item icons, 0 missing, 13 draw calls)`.

**Ограничения**

- Стиль и вариант кроны выбраны эвристикой; ветви не рисуются; крона масштабируется в 16-пиксельную сетку без точной геометрии оригинала.
- Точный framing/lighting не паритетны.

**Дальше**

- Точная геометрия кроны/ветвей и переносимый свет; сверка с эталонными кадрами.

## 2026-12-21 · Паритетная система тестирования

**Сделано**

- Новый crate `tools/terraria-parity`:
  - image-diff двух PNG: число и доля различающихся пикселей, максимальная и средняя дельта каналов, bounding box, heatmap-диф; строгий допуск по умолчанию (0 различий).
  - world-diff двух `.wld`: сравнение всех тайлов по полям (block/wall/frame/liquid/paint/flags) с координатами первых расхождений.
  - CLI `terraria-parity image|world` с кодами возврата 0/1/2.
- Клиент: опция `--ticks N` прогоняет ровно N фиксированных шагов без ввода и рандома перед скриншотом; тело фиксированного шага вынесено в `App::step`, а `advance_ticks` используется screenshot-путём.
- `docs/PARITY_TESTING.md`: строгий протокол (фиксированные переменные, захват эталона пользователем из оригинала, чекпоинты `--ticks`, правила детерминизма, сравнение сохранений, политика допусков, что не покрыто).
- `docs/RENDERING_PARITY.md` обновлён под реальный инструмент (`terraria-parity`).

**Проверено**

- `cargo test -p terraria-parity`: 6 тестов (идентичные кадры проходят строгий допуск, один пиксель локализуется, разные размеры отвергаются, heatmap, PNG round-trip, реальный мир против отредактированной копии).
- Детерминизм чекпоинта: два независимых прогона `--ticks 120` дали `0/921600 pixels differ, PASS`.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (6 world textures, 3 item icons, 0 missing, 13 draw calls)`.

**Ограничения**

- Эталоны оригинала пока не захвачены: это может сделать только пользователь, запустив оригинальный клиент.
- Звук и `.plr` не покрыты; сравнение по сиду мира станет осмысленным после паритета worldgen.

**Дальше**

- Захватить эталонные кадры и сохранения оригинала по протоколу, прогнать diff и исправить первые расхождения.

## 2026-12-21 · M4: биомы Snow и Jungle

**Сделано**

- `Biome` расширен вариантами `Snow` и `Jungle`; детекция считает снег/лёд (тайлы 147/161) и джунглевую траву (60) рядом с игроком, приоритет: джунгли > снег > пустыня > лес.
- Новый враг `NpcType::IceSlime = 91`; таблицы спавна: снег днём `[IceSlime, Slime]`, ночью `[Zombie, DemonEye]`, джунгли днём `[Hornet, Slime]`, ночью `[Hornet, DemonEye]`.
- Tile id подтверждены вики (Snow 147, Ice 161); Jungle Grass 60 согласуется с Mud 59 в реальном мире.
- TCP-тест `equipment_is_relayed` переведён на фоновый reader через `NetClient::into_split`, чтобы короткий read-timeout не мог прочитать неполный кадр (источник нестабильных прогонов).

**Проверено**

- `cargo test -p terraria-server --test game biome`: пустыня, снег и джунгли детектируются по своим тайлам, глубина перекрывает биом.
- `cargo test -p terraria-server --test game snow`: снежный спавн выдаёт только Ice Slime/Slime.
- `cargo test -p terraria-server --test server_tcp equipment_is_relayed`: передача экипировки стабильна.
- `cargo test --workspace` (2 прогона): exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (6 world textures, 3 item icons, 0 missing, 13 draw calls)`.

**Ограничения**

- Worldgen пока не создаёт снежные/джунглевые зоны; биомы определяются на реальных мирах.
- Точный framing/lighting не паритетны.

**Дальше**

- Следующий контент или система.

## 2026-12-21 · M3: первый эталонный кадр оригинала

**Сделано**

- По разовому разрешению пользователя оригинальный клиент 1.4.6.2 запущен с `-savedirectory` во временный каталог `.cache/parity/game` (реальная среда не изменялась; тестовый мир скопирован туда как RustTest).
- Захвачен кадр в мире RustTest в точке спавна днём (1920×1080), сохранён в `.cache/parity/reference/real_spawn_1920.png`; игра закрыта без сохранения (процесс завершён, мир и персонаж пользователя не записаны).
- Из эталона вырезан центральный кадр 1280×720 и сравнён с нашим offscreen-кадром того же мира (`--ticks 0`) через `terraria-parity image`.

**Результат**

- `672232/921600` пикселей различаются (72.94%), max channel delta 254, mean 35.353.
- Heatmap показывает совпадение положения рельефа, деревьев и подземной структуры; основные расхождения: фоновые слои неба (параллакс, облака, горы), HUD, спрайт игрока, геометрия кроны деревьев.

**Ограничения**

- Сравнение полного кадра включает HUD и фон, поэтому 72.94% не означает расхождения тайлов; следующий шаг — скрыть UI в обеих реализациях и включить фоновые слои.
- Точный tile/wall framing пока не сверен.

**Дальше**

- Повторить захват с скрытым HUD, добавить фоновые слои и сравнить чистый мир; зафиксировать допуски по слоям.

## 2026-12-21 · M3: чистое сравнение мира и послойные метрики

**Сделано**

- Клиент получил `--no-hud`: screenshot без HUD, overlay-маркеров, иконок и текста.
- `terraria-parity image --bands N`: разбивка расхождений по горизонтальным полосам (`BandDiff` с долей), плюс тест.
- Повторное сравнение захваченного эталона оригинала (центральный кроп 1280×720) с нашим кадром `--ticks 0 --no-hud`.

**Результат**

- Всего 70.65% (было 72.94% с HUD), mean 33.776.
- По полосам: 0..480 — 99-100% (отсутствующий параллакс-фон), 480..600 (поверхность, игрок, NPC, деревья) — 24.60%, 600..720 (подземелье) — 0.72%.

**Ограничения**

- Послойные допуски не заданы: структурные слои (фон и спрайты) сначала нужно устранить.
- Точный tile/wall framing пока не сверен.

**Дальше**

- Фоновые слои неба, затем спрайты игрока/NPC и точная геометрия деревьев.

## 2026-12-21 · M3: градиентное небо

**Сделано**

- `sky::sky_gradient(time)` возвращает цвета зенита и горизонта (горизонт = прежний `sky_color`, зенит темнее и синее), с тестом.
- Рендерер получил `set_sky_gradient` и фоновый проход: полноэкранный градиентный квад рисуется первым, под миром, через UI-проекцию; `push_gradient` пишет вершины с разными цветами верх/низ.
- Клиент задаёт цвет и градиент неба и в окне, и в screenshot-пути.

**Результат**

- Повторное сравнение эталона (центральный кроп 1280×720) с `--ticks 0 --no-hud`: средняя дельта каналов 33.776 → **11.261**; доля различающихся пикселей не изменилась (70.65%), потому что строгий счётчик считает любой ненулевой пиксель.

**Ограничения**

- Параллакс-слои (горы, облака, деревья фона) не реализованы: нужен маппинг Background ID → слой и параллакс-коэффициенты.
- Время мира не читается из сохранения (парсер пропускает поле), поэтому наш кадр использует `world_time = 0`.
- Точный framing/lighting не паритетны.

**Дальше**

- Время мира из сохранения, точные цвета неба и параллакс-слои.

## 2026-12-21 · M3: время мира из сохранения и калибровка неба

**Сделано**

- `WorldInfo` парсит сохранённые `time` (f64, тики) и `day` (bool) с геттерами; raw-секция по-прежнему пишется byte-exact.
- `terraria_core::time::from_save(ticks, day)` переводит тики Terraria в наши секунды цикла: день 54000 тиков и ночь 32400 тиков отображаются на половины нашего симметричного цикла. С тестами.
- `LoadedWorld.time` инициализирует `world_time` клиента из сохранения (раньше всегда 0).
- Модель неба: цвета заданы в display-пространстве и переводятся в linear (гамма 2.2) перед отправкой в кадр; константа дня откалибрована по измеренному эталону [0.42, 0.50, 0.72]. День держит полную яркость, сумерки коротким переходом.

**Результат**

- Эталон против нашего кадра: средняя дельта каналов 33.776 → **11.220**; доля различающихся пикселей по-прежнему 70.65%. Нижняя полоса (подземелье) 0.72%, небо всё ещё расходится из-за отсутствующих параллакс-слоёв.

**Ограничения**

- Параллакс-фон (горы, облака, солнце, деревья) не реализован.
- Ночь не калибрована по эталону (нет ночного захвата).
- Точный tile/wall framing не сверен.

**Дальше**

- Параллакс-слои из `Background_*` и ночной эталон.

## 2026-12-21 · M3: параллакс-слои неба

**Сделано**

- `TextureKey::Background(id)` → `Images/Background_<id>.xnb`; слои загружаются через общий кэш текстур.
- `push_backgrounds`: горизонтальная тайлинг-развёртка каждого слоя в экранном пространстве под миром, параллакс от центра камеры, отдельный draw на текстуру.
- Опознаны текстуры: `Background_7` (горы, 1024×435) и `Background_11` (хвойная линия, 1024×480) выгружены в PNG и сопоставлены с эталонным кадром.
- Якорение: горная линия на горизонте (центр экрана + половина роста игрока), хвойная линия у нижнего края экрана, чтобы было видно только вершины деревьев.

**Результат**

- `terraria-parity image --bands`: 69.61% различающихся пикселей (было 70.65% без параллакса), средняя дельта 14.320 (у плоского неба 11.220). Визуально слои корректны, но коэффициенты параллакса, якоря и тонировка пока эвристические.

**Проверено**

- Скриншот `--ticks 0 --no-hud`: горы позади хвойной линии, небо открыто.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (8 world textures, 3 item icons, 0 missing, 16 draw calls)`.

**Ограничения**

- Параллакс-коэффициенты и якоря не сверены с оригиналом; тонировка/прозрачность слоёв отсутствует.
- Ночной эталон не захвачен.
- Известный риск: одиночные прогоны `cargo test --workspace` иногда завершаются кодом 101, при повторных прогонах (5 подряд по server/client и полный набор) падений нет; дефект не локализован.

**Дальше**

- Калибровка параллакса и тонировки по эталону, ночной захват.

## 2026-12-21 · Паритетный align-инструмент

**Сделано**

- `terraria-parity align <ref> <actual> --region x,y,w,h --max-shift-x/y`: поиск целочисленного сдвига, при котором кадры лучше всего совпадают (грубый проход по 4 px, затем уточнение до 1 px); метрика — средняя абсолютная дельта каналов.
- Документированная семантика: `expected(x, y) ~ actual(x + dx, y + dy)`.
- Первое измерение по небесной области (0..470) на спавне: `dx = 8, dy = -3`, mean 20.640.

**Проверено**

- `cargo test -p terraria-parity --lib alignment`: сдвинутая копия изображения восстанавливается точно ((6, 2)), метрика мала.
- `cargo run -p terraria-parity -- align ...`: вывод сдвига и метрики на реальном эталоне.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Сдвиг ищется по всему региону сразу, поэтому смешивает слои с разными параллаксами; для по-слойной калибровки нужны отдельные области или маски.
- Точный tile/wall framing и ночной эталон не проверены.

**Дальше**

- По-слойная калибровка (горы отдельно от хвойной линии), тонировка слоёв и ночной захват.

## 2026-12-21 · M3/M4: калибровка параллакса и враги Solar Eclipse

**Сделано**

- По-слойный `terraria-parity align`: горы (область 0..200) дали `dx=129, dy=-48` (mean 15.222), хвойная линия (240..380) — `dx=130, dy=-99` (mean 25.464). Оба результата упёрлись в границы поиска, то есть глобальным сдвигом слои не выравниваются: расходятся масштаб, тонировка и формулы позиционирования оригинала. Коэффициенты параллакса оставлены эвристическими, метод зафиксирован как недостаточный.
- Solar Eclipse расширен врагами `NpcType::Frankenstein = 92` (220 HP, 18 урона, gold ore) и `NpcType::SwampThing = 93` (200 HP, 16 урона, gel); таблица события теперь из 5 записей.

**Проверено**

- `cargo test -p terraria-server --test game solar_eclipse_spawns`: все появившиеся NPC принадлежат набору события.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (8 world textures, 3 item icons, 0 missing, 16 draw calls)`.

**Ограничения**

- Параллакс не откалиброван: нужен по-слойный поиск с маской или точные формулы оригинала.
- Точный tile/wall framing не сверен; ночной эталон не захвачен.

**Дальше**

- По-слойная калибровка с маской, ночной захват; следующий контент.

## 2026-12-21 · M6: здоровье удалённых игроков в HUD

**Сделано**

- Клиент хранит `Player HP` других слотов (`remote_health`) и рисует над прямоугольником удалённого игрока полосу здоровья (тёмный фон + зелёная заливка) через чистый `multiplayer::health_fill` с клампом.
- Подпись удалённого игрока начинается с `HP current/max`, затем экипировка и баффы.

**Проверено**

- `cargo test -p terraria-client --lib remote_health`: заливка клампится (половина, отрицательное, сверх максимума, нулевой максимум).
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (8 world textures, 3 item icons, 0 missing, 16 draw calls)`.

**Ограничения**

- Удалённые игроки по-прежнему прямоугольники без спрайтов; полоса рисуется мировыми прямоугольниками.
- Точный framing/lighting не паритетны.

**Дальше**

- Спрайты игроков/брони; следующий контент.

## 2026-12-21 · M3: маскированный align

**Сделано**

- `best_alignment` получил необязательную маску: сравниваются только пиксели, непрозрачные в маске (в координатах actual-кадра); размеры маски обязаны совпадать с кадром.
- CLI `terraria-parity align --mask <png>`.
- Маска горного слоя построена из `Background_7` той же тайлинг-развёрткой и якорем, что в рендерере (сдвиг фазы из центра камеры, низ на горизонте).

**Измерения**

- Маскированный align по горам: `dx=8, dy=-3`, mean 20.921 (без упора в границы поиска).
- Эксперимент: сдвиг якоря гор на 3 px вниз дал `dx=8, dy=-3`, mean 20.905, общая дельта 14.313 против 14.320. Изменение в пределах шума, поэтому правка откачена: остаток сдвига не является ошибкой якоря.

**Проверено**

- `cargo test -p terraria-parity --lib`: 8 тестов, включая маскированный поиск и пустую маску (mean = MAX).
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

**Ограничения**

- Остаток `dx=8, dy=-3` не объяснён; вероятно, внутреннее смещение текстуры/масштаб слоя, а не якорь.
- Ночной эталон не захвачен; точный tile/wall framing не сверен.

**Дальше**

- Разобрать остаток сдвига (масштаб слоя), захватить ночной эталон; следующий контент.

## 2026-12-21 · M6: правка сохранённого времени мира

**Сделано**

- `WorldInfo` запоминает байтовое смещение поля времени в секции заголовка (`time_offset`).
- `WorldFile::set_time(time, day)` патчит f64-тики и флаг дня прямо в raw-секции 0, обновляет модель и возвращает false при слишком короткой секции. Остальные байты сохраняются.

**Проверено**

- `cargo test -p terraria-saves time_can_be`: реальный RustTest переводится в ночь (16200 тиков), заново парсится с ожидаемыми time/day, затем возврат исходного времени даёт исходные байты файла.
- `cargo test --workspace` с `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: чисто.
- Smoke: `rendered 5 frames (8 world textures, 3 item icons, 0 missing, 16 draw calls)`.

**Ограничения**

- Нет CLI для правки времени: используется тестовым кодом.
- Точный framing/lighting не паритетны.

**Дальше**

- Создать ночную копию RustTest и захватить ночной эталон из оригинала.

## 2026-12-21 · M6: ночная калибровка неба

**Сделано**

- `world_time` CLI: перезапись сохранённого времени и флага дня копии мира.
- Ночная копия RustTest (16200 тиков, night) загружена изолированным оригинальным клиентом; снят ночной эталон `.cache/parity/reference/real_spawn_night_1920.png` (1920x1080).
- Медиана чистого участка неба (x 40–140, y 100–320): display `[0.027, 0.035, 0.071]`; p10–p90 по R: 0.024–0.031.
- `NIGHT` в `sky.rs` заменён с `[0.02, 0.03, 0.09]` на измеренное значение; добавлен тест `midnight_matches_the_measured_night_sky`.

**Проверено**

- `cargo test -p terraria-client sky`: 6 passed.
- `cargo clippy -p terraria-client --all-targets -- -D warnings`: чисто.

**Ограничения**

- Замер сделан в точке спавна в полночь; звёзды и точный градиент к горизонту отдельно не моделируются.
- Паритет с оригиналом по-прежнему не доказан.

**Дальше**

- Сравнить ночной кадр своего клиента с эталоном и продолжить с остаточным сдвигом параллакса.

## 2026-12-21 · M6: ночной паритет мира без сущностей

**Сделано**

- `--no-entities` у клиента: кадр содержит только мир, без игрока, NPC, дропов и снарядов; HUD отключается отдельно через `--no-hud`.
- Освещение принимает цвет небесного света: `Lighting::compute_with_sky`. Ночной ambient `[0.075, 0.10, 0.11]` от дневного измерен по поверхности вдали от источников света.
- Параллакс-фон тонируется по времени суток: линейная тонировка в полночь `[0.0045, 0.0045, 0.0041]` измерена как отношение ночь/день одинаковых участков эталонов.
- `terraria-parity image --bands` печатает среднюю дельту канала для каждой полосы.

**Измерено** (ночь, RustTest, спавн, 1280x720, ticks 0, без сущностей и HUD)

- До калибровки: 66.71% пикселей, mean 53.077.
- После: mean **5.380**; полосы 0..120 → 4.971, 120..240 → 6.438, 240..360 → 8.773, 360..480 → 11.982, 480..600 → 0.111, 600..720 → 0.005.
- Доля различающихся пикселей остаётся 66.71%: строгий счётчик считает любой ненулевой пиксель, а небо расходится субпиксельно; средняя дельта показывает реальное сближение.

**Ограничения**

- В оригинале ночью есть облака и звёзды, у нас их нет.
- Линия деревьев (360..480) расходится: у оригинала пальма и другая геометрия крон.
- Паритет по-прежнему не доказан.

**Дальше**

- Слой облаков и звёзд ночного неба.
- Разобрать остаточный сдвиг параллакса.

**Дополнение**

- `terraria-parity image --regions N` описывает крупнейшие связные области различий: bounding box, доля заполнения, средние цвета эталона и нашего кадра, средняя дельта. Это числовая замена визуального просмотра.
- Ночной кадр, крупнейшая область: `0,0 1280x525`, 91.2% заполнена, эталон `[11,16,16]`, наш `[2,5,6]`, mean 10.78 — теперь видно, что после тонировки фон стал в среднем темнее оригинала; это следующий параметр для калибровки.
- Регионы печатают и знаковое смещение `bias` (эталон минус наш кадр): положительное значит, что мы темнее оригинала. Проверка тонировки 0.02 дала худшую общую дельту (5.526 против 5.380), поэтому оставлено измеренное 0.0045.

## 2026-12-21 · M6: world-only базлайн ночью

**Сделано**

- `terraria-parity image --ignore x,y,w,h`: явное исключение областей из сравнения (для ещё не реализованных сущностей), каждая область печатается.
- Регионы различий дополнены знаковым смещением `bias` (эталон минус наш кадр).

**Измерено** (ночь, RustTest, спавн, 1280x720, ticks 0, без сущностей и HUD, игрок исключён областью `560,300 180x180`)

- 63.20% различающихся пикселей, mean **4.195**; полосы: 4.971 / 6.438 / 6.079 / 7.567 / 0.111 / 0.005.
- Крупнейшая область `0,0 1280x525`: эталон `[9,13,15]`, наш `[2,5,7]`, bias `[+7,+8,+8]`, mean 8.88.
- Попытка поднять ночную тонировку фона до 0.02 ухудшила общую дельту (5.526 против 5.380 без исключения игрока), поэтому оставлено измеренное 0.0045.

**Вывод**

- Остаточное расхождение фона структурное: у оригинала облака и другая раскладка слоёв в тех же местах, где у нас горы; глобальная тонировка этого не исправляет.

## 2026-12-21 · M6: --time override

**Сделано**

- `terraria-client --time <fraction>`: переопределяет время суток без копии мира; влияет и на небо, и на освещение (`loader::load_with_time`).

**Проверено**

- День-мир с `--time 0.75` против ночной копии мира: `0/921600` различающихся пикселей, PASS — кадр зависит только от времени, не от остальных полей сейва.
- `cargo test -p terraria-client`: 88 passed; clippy: чисто.

**Дневной базлайн и эксперимент со сдвигом**

- День, world-only, игрок исключён: 66.27% пикселей, mean **13.338** (ночью 4.195). Днём ошибки видны сильнее: полосы 14.295 / 18.577 / 25.795 / 19.834 / 1.092 / 0.432.
- Крупнейшая область дня: эталон `[94,114,148]`, наш `[82,123,148]`, bias `[+12,-10,+1]` — расходится оттенок фона.
- Сдвиг параллакс-слоёв на измеренные `(-8,+3)` px ухудшил день (13.338 → 13.363) и почти не изменил ночь (4.195 → 4.190); сдвиг относится к облакам оригинала, которых у нас нет. Откатан.

## 2026-12-21 · M6: числовое описание различий и поиск текстур

**Сделано**

- `terraria-parity image`: полосы печатают среднюю дельту; крупнейшие связные области различий печатают bounding box, заполнение, средние цвета обеих сторон, знаковое смещение `bias` (эталон минус наш кадр) и среднюю дельту.
- `terraria-parity image --ignore x,y,w,h` (повторяемый): явное исключение областей (например, ещё не реализованного игрока); каждая область печатается.
- `terraria-parity locate <reference> <template>`: ищет самый контрастный патч текстуры в эталоне по нормированной кросс-корреляции (инвариантно к яркости/торировке), грубый проход с шагом и уточнение до 1 px, выводит топ совпадений.

**Проверено**

- bg_7 (горы) в дневном эталоне: `(581,13)`, score 0.895 — вертикальный якорь нашего слоя (`top ≈ 13`) верен.
- bg_11 (хвойный) в дневном эталоне: `(110,221)`, score 0.773 (перекрыт передним планом, ниже порога уверенности 0.8).
- `cargo test -p terraria-parity`: 11 passed; clippy: чисто.

**Дальше**

- Прогнать `locate` по остальным `bg_*` и сверить набор слоёв и смещения; затем облака/звёзды.

## 2026-12-21 · M6: деревья по данным оригинала

**Сделано**

- `WorldInfo` читает `tree_x` и tree-top variations (13 зон; список хранится в заголовке).
- `TreeStyles`: areaId по грунту (лес делится по `tree_x`, затем биомы в порядке оригинала); лесной стиль: `variation 0 → 0`, `5 → 10`, иначе `5 + variation`.
- Ствол тайла 5 рисуется 20×20 из 22-пиксельной ячейки со смещением −2 и в биомной группе `Tiles_5` (`176·(group+1)`).
- Крона: только `frameX==22 && frameY>=198`, вариант из `frameY` (220→1, 242→2), источник `(frame*82, 0, 80, 80)`, якорь низ-центр клетки.
- Ветви: `frameX 44` (правая) / `66` (левая), источник `(0|42, frame*42, 40, 40)`, dest `(x*16−24 | x*16, y*16−12)`.

**Проверено**

- Раскладка листов измерена: `Tree_Tops_0` 246×82 (3×1 кадров 82×82), `Tree_Branches_*` 84×126 (2×3 кадров 42×42), `Tiles_5` 1408×264 (64×12 ячеек 22×22, 8 биомных групп по 176).
- RustTest: `treeX=[2858,4200,4200]`, variations `[2,4,0,0,1,5,0,2,3,2,5,2,0]`; для x=2089 → area 0 → variation 2 → style 7.
- День: mean 13.287 (было 13.338); ночь: 4.192 (было 4.195); крона в рендере теперь пальмовидная, как в эталоне.
- `cargo test -p terraria-client`: 88 passed; clippy: чисто.

**Ограничения**

- Биомная группа ствола размечена только для джунглей и снега; нелесные правила кроны не подтверждены.

## 2026-12-21 · M6: звёздное небо

**Сделано**

- `star_alpha(time)` в `sky.rs`: звёзды видны ночью и исчезают днём.
- Звёздное поле в `render.rs`: детерминированные позиции из хэша ячейки 64×64, параллакс 0.02, рисуется поверх фоновых слоёв (как в оригинале), яркость подобрана под измеренный диапазон эталона.

**Проверено**

- В эталоне в чистой области неба (500×300) нет пикселей ярче 60; звёзды приглушены в этот диапазон.
- Ночной кадр: mean 4.194 (без звёзд 4.192) — влияние на метрику минимально, слой отображается.
- `cargo test -p terraria-client`: 89 passed; clippy: чисто.

**Фоновые стили**

- `WorldInfo` теперь читает 13 сохранённых индексов фоновых стилей (0..7 поверхность, 8..12 остальные). RustTest: `[51,1,5,0,2,3,2,5,2,0,9,2,6]`.
- Индекс стиля не равен id `Background_*`-текстуры (51 > 38), поэтому набор реальных слоёв определяется только через `locate` по эталону.

## 2026-12-21 · M6: проверка полной текстуры для locate

**Сделано**

- `full_score(reference, template, x, y, patch)`: корреляция Пирсона по яркости всех непрозрачных пикселей текстуры при найденном смещении патча. Отсекает ложные совпадения одиночного окна (разные текстуры давали один и тот же offset).
- CLI `locate` печатает `full score` и считает совпадение уверенным только при `patch > 0.8` и `full > 0.5`.

**Проверено**

- `cargo test -p terraria-parity --lib`: 12 passed (точное размещение > 0.99, сдвинутое < 0.5, за границей мира 0).
- `cargo check -p terraria-parity --all-targets` и clippy lib/tests чисто. Прогон CLI отложен: фоновые sweep'ы держат старый exe.

## 2026-12-21 · M2: fuzz-устойчивость парсера мира

**Сделано**

- `crates/terraria-saves/tests/robustness.rs`: 32 раунда детерминированных мутаций реального RustTest (1–8 битовых флипов) полностью декодируются, читают footer и перекодируются без паники; усечения (0, 10, 100, 1000, половина, −1 байт) отклоняются при полном декодировании.

**Проверено**

- `cargo test -p terraria-saves --test robustness`: 2 passed (10.76 s); clippy чисто.
- Отмечен пункт M2 в ROADMAP; cargo-fuzz остаётся отдельным пунктом.

**Замечание**

- `WorldFile::parse` ленивая и не валидирует footer/тайлы; усечённый файл отклоняется только при декодировании секций. Это задокументировано тестом.

## 2026-12-21 · M6: проверка полного совпадения текстур

**Сделано**

- `terraria-parity score <reference> <template> --at x,y [--patch N]`: считает корреляцию по всей непрозрачной части текстуры при уже найденном `locate` смещении (быстро, без повторного поиска).
- `locate` в CLI печатает `full score` и требует `patch > 0.8 && full > 0.5`.

**Измерено** (полный эталон 1920×1080, смещения кропа +320/+180)

- Лучшее подтверждение: `bg_17` → full **0.635** в `(989,396)`; `bg_21` 0.458; `bg_11/31` 0.351.
- Облака не подтверждены: максимум `Cloud_16`/`Cloud_29` 0.367, `Cloud_3` 0.343. Вероятная причина: оригинал рисует облака масштабированными, а поиск идёт только при масштабе 1:1.
- Одиночный патч 48×48 даёт много ложных совпадений: разные текстуры находят одну и ту же точку эталона, а полная корреляция это отсекает.

**Ограничения**

- Набор фоновых слоёв этим методом полностью не установлен; для облаков нужен поиск по масштабам.

**Погода из сейва**

- `WorldInfo` читает сохранённое состояние дождя (`raining`, `rain_time`, `max_rain`) и песчаной бури (`sandstorm`, таймеры и severity) вместо пропуска полей. RustTest: без дождя и бури.
- `cargo test -p terraria-saves` и clippy чисто.

**Подтверждённый слой bg_17**

- `score` печатает и позицию текстуры: `bg_17` (1024×540) размещён в `(365,396)` кадра 1920×1080, то есть `(45,216)` в нашем 1280×720.
- Это единственный слой, подтверждённый полной корреляцией (0.635). Остальные кандидаты ≤ 0.46.

## 2026-12-21 · M6: фоновые слои по исходнику, масштабный поиск

**Исследовано** (декомпилированный исходник 1.4.x, подтверждено измерением на установке)

- 13 сохранённых байт фоновых стилей — селекторы `WorldGen.setBG`: treeBG1, corrupt, jungle, snow, hallow, crimson, desert, ocean, mushroom, underworld, treeBG2..4. RustTest: `treeBG1=51`.
- `SetForestBGSet(51)` → горы `[93, 94]`, деревья `[-1, -1, 11]`.
- Порядок и параллаксы поверхности: облачный фон `Background_112` (0.09, ×1.65) и `113` (0.12, ×1.85) при `cloudBGActive`; `Background_93`, `94` (0.15); `Background_11` (0.49, ×1.34).
- В установке `Background_0..343` (344 файла), а не 0..38.
- Облака `Cloud_*` генерируются при загрузке через `UnifiedRandom`, не привязанный к seed, и не сохраняются; в сейве только `cloudBGActive` (в RustTest отрицательный = неактивен), `numClouds=157`, `wind=0.1789`. Точное воспроизведение облаков по сейву невозможно — только статистика.

**Сделано**

- `scale_image` (билинейный ресемплинг) и опция `--scale` у `locate`/`score`.
- `full_score`/`placement` допускают отрицательные координаты и считают корреляцию по видимой части текстуры.

**Измерено**

- `bg_11` при ×1.34: патч 0.944 (при 1:1 было 0.773), но полная корреляция 0.13 → не подтверждён.
- `bg_93` (−0.47), `bg_94`, `bg_112` (шире кадра), `bg_113` не подтверждены.

**Ограничение**

- Матчингом фоновые слои не подтверждаются; нужен другой подход (например, точная модель позиционирования из исходника).

## 2026-12-21 · M6: облачный слой

**Сделано**

- `TextureKey::Cloud(u16)` → `Images/Cloud_*.xnb`.
- Детерминированное поле облаков: ячейки 512×256, хэш задаёт тип (0..41), смещение и масштаб 0.7–1.3, параллакс 0.1, только выше горизонта.
- `cloud_tint(time)`: ночной линейный `[0.0078, 0.0085, 0.0095]` → белый днём.
- Счётчик draw calls учитывает звёзды и облака.

**Измерено** (ночь, RustTest, спавн, 1280×720, ticks 0, без сущностей/HUD, игрок исключён)

- mean **4.134** (без облаков 4.192); полоса 240..360: 5.703 (было 6.049); 360..480: 7.621 (было 7.572).
- 20 draw calls.

**Ограничения**

- Позиции облаков статистические: оригинал генерирует их случайно при загрузке и не сохраняет, поэтому совпадение по конкретным облакам невозможно.

**Плотность облаков**

- 1/2 ячеек: день 14.108, ночь 4.134. 1/4 ячеек: день 14.003, ночь 4.129 (оставлено).
- День без облаков: 13.287. Ухудшение закономерно: позиции облаков в оригинале случайны и невоспроизводимы, поэтому строгая метрика в среднем штрафует любые облака. Для оценки остальных слоёв небо с облаками надо исключать из сравнения, а не подгонять облака под один кадр.

## 2026-12-21 · M3: дождь

**Сделано**

- `WorldInfo` уже читает сохранённое состояние дождя; клиент получает интенсивность из сейва (`raining`, `max_rain`), `--rain <0..1>` переопределяет её для теста.
- Экранный слой дождя: детерминированные капли по хэшу сетки 24 px, падение со скоростью 900 px/s по времени мира, косые штрихи 2×14 px, альфа пропорциональна интенсивности.
- Дождь рисуется поверх мира в экранных координатах (UI-камера), после текста.

**Проверено**

- Юнит-тест: при интенсивности 0 вершин нет, кадр с 0.25 меньше кадра с 1.0, при сдвиге времени капли сдвигаются.
- Визуальный захват с `--rain 0.6`: 2.86% пикселей отличаются от сухого кадра, в регионах видны штрихи 4×18.
- `cargo test -p terraria-client`: 90 passed; clippy чисто.

**Ограничения**

- Анимация завязана на цикл времени мира (прыжок раз в 120 с); серверная симуляция погоды и синхронизация по сети ещё не сделаны.

## 2026-12-21 · Процесс: чистая комната

**Сделано**

- `docs/CLEANROOM.md`: роли (RE-агент → спецификация, реализатор → только спецификация, критик), «огненная стена» (декомпилированный код не попадает в контекст реализатора), формат спецификаций.
- `docs/specs/`: `trees.md` (стили/кадры подтверждены, биомные группы частично), `backgrounds.md` (стили подтверждены; позиционирование не подтверждено: при ×2.68 патч bg_11 0.939, но позиция `(-160,-102)` против предсказанной `(-866,438)`, полная корреляция 0.224).
- `docs/LEGAL.md` ссылается на процесс.

**Проверено**

- Спецификации фиксируют только измеренное или явно помеченное как гипотеза; расхождения не скрываются.

**Группа ствола 6**

- Джунгли ниже уровня поверхности используют группу `Tiles_5` 6, поверхность — 2. Проверено тестом `the_trunk_group_follows_the_ground`; 93 теста клиента passed, clippy чисто.

**Пальмы**

- Ствол `Tiles_323` рисуется 20×20 в `(x·16−2, y·16)` с рядом `22·биом`; крона при `frameX` 88..132 берётся из `Tree_Tops_15` (биом 0..3) или `Tree_Tops_21` (4..7), `frameY` сдвигает её по X и она якорится низом.
- Проверено: тесты `palm_canopies_use_their_biome_sheet` и `palm_canopy_samples_the_column_of_its_frame`; 95 тестов клиента passed, clippy чисто.
- Ограничение: оазисные пальмы (биом +4) не реализованы.

## 2026-12-21 · M3: погода (дождь)

**Сделано**

- `Weather` в `terraria-server`: детерминированный цикл от seed (`SplitMix64`): сушь 120–600 с, дождь 60–300 с, интенсивность плавно идёт к цели 0.3–1.0 и обратно к нулю. `GameState::tick` двигает погоду, `weather()` отдаёт состояние.
- `TimeSync` (extension id 244) несёт `rain` в `0..=1` с валидацией и `InvalidRain`; сервер публикует интенсивность раз в секунду, клиент применяет её к слою дождя.

**Проверено**

- `cargo test -p terraria-net`: 72 unit + все интеграционные (включая диспетчеризацию TimeSync) passed.
- `cargo test -p terraria-server weather`: 2 passed (цикл детерминирован и повторяется от seed; GameState двигает погоду).
- clippy по net/server/client чисто.

**Замечание**

- Веттер и песчаная буря пока не симулируются; сохранённое состояние читается из сейва.

## 2026-12-21 · M4: установка стен

**Сделано**

- `edits::place_wall`: ставит стену, если её нет; блок и жидкость не мешают (стена кладётся за существующим блоком).
- `interaction::item_places_wall`: предмет 45 (Wood Wall) → стена 1.
- Клиент: правый клик стеновым предметом ставит стену; правка идёт через существующий TileEdit и пересчитывает освещение. В стартовый инвентарь добавлен Wood Wall (id 45, иконка Item_30).

**Проверено**

- Тест `walls_go_behind_existing_blocks`: стена ставится за блоком, занятая не перезаписывается.
- `cargo test -p terraria-world -p terraria-client`: 96 клиентских + все world-наборы passed; clippy чисто.

**Мульти-тайловая основа**

- `World::vertical_run(x, y)`: вертикальный ряд активных тайлов с одинаковым block id, включительно `(top, bottom)`. Нужен для дверей и другой мебели. Тест `vertical_runs_span_multi_tiles`; clippy чисто.

## 2026-12-21 · M4: коллизия дверей и флейк server_tcp

**Сделано**

- Реестр тайлов: закрытая дверь (10) — solid, открытая (11) — pass-through (по спеке дверей).
- Тест `equipped_armor_is_applied_by_the_server` после отправки EquipSync ждал фиксированные 10 тиков; кадр приходит по TCP асинхронно. Теперь тест ждёт изменения состояния с дедлайном 2 с, как соседний цикл по defense.

**Проверено**

- `closed_doors_block_and_open_doors_do_not` passed; clippy чисто.
- Флейк: 10/10 прогонов теста подряд passed (ранее падал в полном `cargo test --workspace`).

## 2026-12-21 · M4: открытие и закрытие дверей

**Сделано**

- `interaction`: разбор кадров закрытой (1×3) и открытой (2×3) двери, преобразование состояний (`open_door_tiles`, `close_door_tiles`).
- Клиент: правый клик по двери открывает её (створка уходит в свободную соседнюю колонку, сторону задаёт позиция игрока) или закрывает (только если в проёме нет игрока/NPC). Каждая изменённая клетка синхронизируется через TileEdit.
- Коллизия: закрытая дверь (10) твёрдая, открытая (11) проходима.

**Проверено**

- `doors_convert_between_their_states` (style/hinge, колонки, обратное преобразование, недопустимый hinge) и `closed_doors_block_and_open_doors_do_not`.
- `cargo test -p terraria-client`: 97 passed; clippy чисто.

**Ограничения**

- Номер стиля для дропа двери и оазисные варианты не реализованы; hinge при закрытии детерминирован хэшем, а не случайный, как в оригинале.

**Дроп двери по стилю**

- `interaction::door_drop`: для закрытой и открытой двери стиль извлекается из кадров; стиль 0 (деревянная дверь) дропает предмет 25, прочие стили ещё не размечены. Добыча двери использует его до общей таблицы дропа.
- Тест `wooden_doors_drop_their_item`; `cargo test -p terraria-client`: 98 passed, clippy чисто.

**Полная проверка workspace**

- `cargo test --workspace`: все наборы passed, 0 failed (включая `server_tcp` после исправления гонки); `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

## 2026-12-21 · M3/M4: half-block и исправление slope-битов

**Найдено**

- Поле `blockType` (`(flags>>20)&7`): 0 полный блок, 1 half, 2..5 slope 1..4. Прежний разбор трактовал 1..4 как slope, то есть был сдвинут на единицу: half-тайлы считались склонами, а slope 4 терялся.

**Сделано**

- `Tile::block_shape()`/`is_half_block()`; `Slope::from_flags` исправлен (2..5 → slope 1..4, значение 1 → half).
- Коллизия: `CollisionKind::HalfBlock`, твёрдая только нижняя половина; half приоритетнее slope.
- Рендер: верхние 8 px кадра рисуются в нижнюю половину тайла.

**Проверено**

- Тесты core/entities/client: half-блоки блокируют только нижнюю половину, склоны разбираются корректно, quad начинается с середины тайла; `cargo test -p terraria-client` 99 passed; clippy чисто.

**Ограничения**

- Цикл молотка (full → half → slope → full) не реализован: в прототипе нет предмета-молотка.

## 2026-12-21 · M3: ветер

**Сделано**

- Скорость ветра читается из заголовка мира (`WorldInfo::wind_speed`) и передаётся клиенту.
- `Weather` в сервере: ветер плавно идёт к случайной цели в −1..1, цель меняется каждые 20–80 с; публикуется в `TimeSync` вместе с дождём (`wind`, валидация −10..10).
- Клиент: ветер наклоняет капли дождя (сдвиг по X) и сдвигает облачное поле.

**Проверено**

- `TimeSync` roundtrip с отрицательным ветром; невалидный ветер отклоняется.
- Кадр дождя с ветром отличается по X от безветренного.
- `cargo test -p terraria-net -p terraria-server -p terraria-client -p terraria-saves`: все наборы passed; clippy чисто.

## 2026-12-21 · M3: падение песка

**Сделано**

- `terraria-world::falling`: `step` двигает неподдерживаемые падающие тайлы на 1 вниз за проход (снизу вверх, стек движется целиком, без дублей), `settle` повторяет до стабилизации. Назначение сохраняет стену/краску/жидкость, жидкость не удерживает тайл.
- Клиент вызывает `settle` вокруг правки перед осаждением жидкостей.

**Проверено**

- 5 тестов: падение на 1, опора, стек как единица, сохранение стены, падение колонны до пола; `cargo test -p terraria-client -p terraria-world` passed; clippy чисто.

**Ограничения**

- Набор падающих id: песок 53 подтверждён данными мира; 112/116/234 следуют публичным id и ждут чистой спеки (как и урон падающих блоков).

**Набор падающих тайлов по спеке**

- Полный набор оригинала: 53, 112, 116, 123 (silt), 224 (slush), 234, 330–333 (монеты), 495 (ракушки). Добавлен тест на silt/slush.
- Ограничения: падение реализовано переносом тайла, а не projectile (внутреннее отличие, поведение то же); урон падающих блоков и сплющивание half/slope при посадке пока не реализованы.

**Сплющивание при посадке**

- Падающий тайл, остановленный half-block или склоном, превращает его в полный блок (сброс shape-поля), как оригинальный projectile при попадании.
- Тест `landing_crushes_a_half_block_below`; 7 тестов falling passed, clippy чисто. Урон падающих блоков ждёт спеку с точными значениями.

**Урон падающих блоков**

- `falling::DAMAGE = 10` по спеке (монетные кучи 0, здесь не различаются). `settle_landing` сообщает точку посадки каждого сдвинутого тайла; клиент наносит урон игроку и NPC, пересекающим эту клетку (i-frames игрока ограничивают частоту).
- Тест `landings_are_reported`; 8 тестов falling passed; `cargo test -p terraria-world -p terraria-client` passed; clippy чисто.

**Ограничения**

- Множители сложности и ×2 из оригинала не применены: их точные значения не подтверждены. Урон NPC считается тем же базовым значением.

**Цикл молотка**

- `interaction::hammer_shape`: полный → half → slope 1 → 2 → 3 → 4 → полный (shape-поле 0..5); `hammer_power` для предмета 46 (Copper Hammer).
- Клиент: левый клик молотком по твёрдому тайлу меняет shape-поле, синхронизирует правку и пересчитывает свет; предмет добавлен в стартовый инвентарь.
- Тест `the_hammer_cycles_through_every_shape`; `cargo test -p terraria-client` 100 passed; clippy чисто.

**Ограничение**

- Урон молотка фиксирован: каждый удар меняет форму (в оригинале при ударе 100 это так).

## 2026-12-21 · M4: скелет (fighter AI)

**Сделано**

- `NpcType::Skeleton = 94`, `Npc::skeleton`: 18×40, life 60, контактный урон 20, защита 8.
- Защита NPC добавлена в модель (`defense`, по умолчанию 0) и применяется в `take_damage` (половина защиты).
- `Ai::Skeleton`: ускорение к направлению цели (252 px/s²), максимальная скорость 60 px/s, прыжок 480 px/s при препятствии и 420 px/s при потолке.

**Проверено**

- `skeleton_chases_and_jumps_over_a_wall` (перепрыгивает стену 2 тайла), `skeleton_defense_halves_damage` (10 урона → 6), `skeleton_types_roundtrip` (id 94, имя, spawn).
- `cargo test -p terraria-entities`: все наборы passed; clippy чисто.

**Ограничения**

- Открытие дверей скелетом требует мутации мира из слоя сущностей и пока не подключено; лут-таблица и сопротивление отбрасыванию не реализованы.

**Скелет в спавне**

- Подземная таблица спавна: CaveBat, Slime, Hornet, Skeleton.
- `cargo test -p terraria-server`: все наборы passed; clippy чисто.

**Ограничение**

- Лут-таблица скелета (вероятностные дропы 1/25 и реже) не реализована: текущая модель лута — гарантированный список, для вероятностей нужен отдельный механизм.

**Вероятностный лут**

- `terraria-entities::loot`: `LootEntry` (предмет, стек, шанс) и `LootTable` с fallback-цепочкой (первый успех выигрывает, как у редких дропов оригинала) и независимыми extras. Детерминирован по `SplitMix64`.
- Тесты: гарантированный/невозможный дроп, не более одного из цепочки, детерминизм по seed; clippy чисто.
- Следующее: поле таблицы у NPC (скелет: Hook 1/25 и редкие дропы) и прокрутка при смерти в сервере.

## 2026-12-21 · Handoff (лимит сессии)

**Состояние**

- Последние системы: скелет (AI, защита, спавн), вероятностный лут-механизм, двери, стены, half-block и slope-биты, ветер, песок с уроном, молоток.
- Workspace-гейты зелёные на моменте последних коммитов (`cargo test --workspace` + clippy, запуск через cargo из toolchain).
- Паритет: ночь mean 4.129, день 14.003 (world-only, игрок исключён).

**Следующие действия**

1. Подключить `LootTable` к NPC: поле таблицы, скелет (Hook 1/25 и редкие дропы), прокрутка при смерти в сервере, тесты. Учесть, что id предметов прототипа не совпадают с Terraria.
2. Открытие дверей NPC (мутация мира из слоя сущностей).
3. Фоновые слои: нужен захват с известным состоянием камеры либо модель координат `bgTopY`/`scAdj` (docs/specs/backgrounds.md).
4. `.plr` заблокирован (шифрованный формат, нет образца).

## 2026-12-21 · M4: лут-таблица подключена к NPC и серверу

**Сделано**

- `Npc` получил поле `loot_table: Option<LootTable>`; `roll_loot(&mut SplitMix64)` возвращает гарантированный лут плюс один бросок таблицы.
- Скелет: Hook (item id 2585) с шансом 1/25 в fallback-цепочке.
- Сервер прокручивает таблицу при смерти NPC через собственный `spawn_rng`, а не только выдаёт гарантированный список.
- Учтено несовпадение id: реестр предметов прототипа пока не знает Hook 2585, поэтому предмет выпадает, но не подбирается, пока реестр не пополнится.

**Проверено**

- `skeleton_drops_a_hook_about_one_in_twenty_five` (1000 бросков с фиксированным seed: 20..=60 дропов при ожидании 40), `roll_loot_keeps_guaranteed_drops`.
- `cargo test --workspace`: все наборы passed; `cargo clippy --workspace --all-targets -- -D warnings`: чисто.

## 2026-12-21 · M4: NPC открывают двери, TileEdit с кадрами

**Сделано**

- Правила дверей вынесены в `terraria-world::door` (общие для клиента, сущностей и сервера); клиент реэкспортирует их, поведение не изменилось.
- Скелет при упоре в закрытую дверь ставит запрос `(тайл, верх, сторона)` через `Npc::take_door_request`; сервер открывает дверь в авторитетном мире и ставит изменённые тайлы в очередь публикации.
- `TileEdit` в сети теперь несёт `frame_x`/`frame_y`: двери и мебель синхронизируются между клиентами корректно (раньше кадры терялись).
- `GameServer` рассылает клиентам тайлы, изменённые симуляцией (NPC), а не только правки игроков.

**Проверено**

- `skeleton_requests_a_closed_door` (запрос `(20, 7, true)`), `a_skeleton_opens_a_closed_door` (дверь стала open block 11, опубликовано 6 тайлов), roundtrip `TileEdit` с кадрами и применение кадров на клиенте.
- `cargo test --workspace` и `cargo clippy --workspace --all-targets -- -D warnings` зелёные.

## 2026-12-21 · M4/M6: общий реестр предметов у клиента и сервера

**Проблема**

- Прототипная таблица предметов жила только в клиенте (`default_item_registry`), а серверный `ItemRegistry` по умолчанию пуст. В мультиплеере сервер не мог подобрать ни один дроп: `Inventory::add` возвращал весь стек как leftover.

**Сделано**

- Таблица перенесена в `terraria_entities::item`: `ItemRegistry::prototype()` — единый источник для клиента и сервера.
- Клиент использует `ItemRegistry::prototype()`; встроенный сервер (`EmbeddedServer::start`) получает тот же реестр через `GameState::set_item_registry`.

**Проверено**

- `the_prototype_registry_covers_the_builtin_items`: Gel (99), Wooden Bow (1, оружие), у всех встроенных расходников есть запись в реестре.
- `cargo test --workspace` и `cargo clippy --workspace --all-targets -- -D warnings` зелёные.

**Примечание**

- `cargo fmt --all` переформатировал чужие файлы; форматирование откачено, в коммит входят только целевые изменения.

## 2026-12-21 · M4: стрелок-скелет (Skeleton Archer)

**Источник поведения** (публичная вики Terraria, текущая версия)

- 210 HP, 14 защиты, 45 контактного урона, стрела 70 урона, 45% сопротивления отбрасыванию.
- Стреляет только при линии видимости в пределах 43.75 тайлов, раз в 1.17 с; первый выстрел через 0.58 с; попадание по стрелку сбрасывает замах на 1.08 с.
- 1/3 стрел накладывают On Fire! на 7 секунд.

**Сделано**

- `NpcType::SkeletonArcher = 95` (внутренний id пространства прототипа), `Npc::skeleton_archer`: 18×40, 210 HP, защита 14, контакт 45.
- `Ai::SkeletonArcher { jump_timer, attack_timer, aiming }`: fighter-движение (прыжки через стены, двери) прекращается, пока цель в радиусе и на линии видимости; выстрел через `take_ranged_attack`.
- `collision::line_of_sight`: выборка отрезка каждые полтайла, блокируют только solid/slope/half-block.
- Сервер: стрела-`Hazard` (скорость 360 px/s, урон 70, шанс 1/3 поджога), у `Hazard` появилось поле `debuff` с наложением при попадании. Стрелок добавлен в подземную таблицу спавна.

**Проверено**

- `skeleton_archer_stats_match_the_original`, `skeleton_archer_shoots_only_with_line_of_sight`, `hitting_the_archer_resets_its_draw`, `solid_tiles_block_line_of_sight`, `a_skeleton_archer_shoots_an_arrow` (hazard с уроном 70 летит в цель).
- `cargo test --workspace` и clippy зелёные.

**Ограничения**

- Скорость стрелы и точная механика отбрасывания/сопротивления не подтверждены источником (скорость 360 px/s — первая оценка); сопротивление отбрасыванию 45% ещё не реализовано.

## 2026-12-21 · M4/M5: сопротивление отбрасыванию и карта расхождений

**Сделано**

- `Npc::knockback_resist` (доля сопротивления): `apply_knockback` масштабирует импульс. У стрелка-скелета 0.45 (данные вики), у остальных 0 по умолчанию; боссы по-прежнему сопротивляются полностью.
- Тест `the_archer_resists_part_of_the_knockback`: 100 → 55 у стрелка, 100 у обычного скелета; clippy чисто.

**Паритетные измерения** (без ignore-области игрока)

- `terraria-parity image .cache/parity/reference/real_spawn_1280.png .cache/parity/actual/day_1280.png --bands 8`: 69.63% различающихся пикселей, mean 15.060.
  - Небо (строки 0..450): mean 14.6–32.8, различаются все пиксели; земля (540..720): mean ≈0.4 — совпадает.
  - Максимум в середине неба (270..360: mean 32.8) — там, где рисуются параллакс-слои.
- `terraria-parity image ... real_spawn_night_1280.png night_1280.png`: 66.71%, mean 5.256.
  - Ночное небо в среднем темнее оригинала на (+9,+10,+9); земля совпадает (mean 0.005).
- Вывод: расхождения сосредоточены в небе, особенно в средних строках днём; это упирается в неподтверждённые позиции фоновых слоёв (см. docs/specs/backgrounds.md). Хитмеп: `.cache/parity/reports/day_regions_diff.png`.

## 2026-12-21 · M4: Dark Caster (каст и телепорт)

**Источник поведения** (публичная вики Terraria, классические значения)

- 50 HP, 2 защиты, 20 урона, 40% сопротивления отбрасыванию.
- Casts AI: выпускает три водяные сферы (проходят сквозь стены), затем телепортируется в другое место экрана.

**Сделано**

- `NpcType::DarkCaster = 96` (пространство прототипа), `Npc::dark_caster`: 18×40, 50 HP, защита 2, контакт 20, resist 0.40.
- `Ai::DarkCaster { attack_timer, casts, aiming }`: каст раз в 1.6 с в радиусе 40 тайлов; после трёх кастов телепорт на 12 тайлов за цель (проверка свободного места сдвигом по вертикали); гравитация как у ходока.
- Сервер: водяная сфера-`Hazard` (180 px/s, урон 20, сквозь стены), тип добавлен в подземную таблицу спавна.

**Проверено**

- `dark_caster_stats_match_the_original`, `the_dark_caster_casts_three_times_then_blinks`, `the_dark_caster_does_not_cast_out_of_range`, `a_dark_caster_casts_a_water_sphere`.
- `cargo test --workspace` и clippy зелёные.

**Ограничения**

- Точное поведение телепорта оригинала случайно; здесь детерминированный прыжок за цель. Урон сферы классический (20), без масштабирования сложности.

## 2026-12-21 · M4: дроп Hook у скелета стал настоящим предметом

**Исправление**

- Item id 2585 — это Slime Hook, а не Hook. Настоящий Hook — 118 (проверено по публичной вики). Константа в скелете исправлена на 118.
- В общий реестр `ItemRegistry::prototype()` добавлен Hook (118, max_stack 1, иконка Item_118), поэтому редкий дроп скелета теперь подбирается в hosted-игре.

**Проверено**

- `skeleton_drops_a_hook_about_one_in_twenty_five` (фильтр по 118), `the_prototype_registry_covers_the_builtin_items` (max_stack(118) == 1); clippy чисто.

## 2026-12-21 · Handoff (после серии M4-систем)

**Сделано в этой сессии**

- Вероятностный лут прокручивается при смерти NPC; таблица скелета (Hook 1/25).
- NPC открывают двери; `TileEdit` несёт `frame_x`/`frame_y`; сервер рассылает правки, сделанные симуляцией.
- Общий `ItemRegistry::prototype()` у клиента и сервера (раньше сервер не мог подбирать дроп).
- Skeleton Archer: 210 HP, 14 защиты, 45 контакта, стрела 70, LOS, интервал 1.17 с.
- Сопротивление отбрасыванию (`knockback_resist`), у стрелка 45%.
- Dark Caster: 50 HP, 2 защиты, 20 урона, три каста → телепорт, водяная сфера 20.
- Исправлен id Hook (2585 был Slime Hook; Hook = 118) и добавлен в реестр.

**Гейты**: `cargo test --workspace` и `cargo clippy --workspace --all-targets -- -D warnings` зелёные на `ffd2080`.

**Паритет (1280, без ignore)**: день mean 15.060 (69.63% пикселей), ночь 5.256 (66.71%). Земля совпадает (mean ≈0.4/0.005), расхождения в небе; днём максимум в строках 270..360 (mean 32.8) — область параллакс-слоёв.

**Следующие действия**

1. Фоновые слои: нужен захват с известным состоянием камеры или точная модель `bgTopY`/`scAdj` (docs/specs/backgrounds.md).
2. Рендер сущностей: NPC и игрок рисуются цветными прямоугольниками (`Overlay`), спрайтов нет — крупный M5-разрыв.
3. Прочие AI (Angry Bones, Giant Worm и т.д.); уточнить телепорт и урон Dark Caster по оригиналу.
4. `.plr` заблокирован (шифрованный формат, нет образца).

## 2026-12-21 · M5: спрайтовый рендер NPC

**Сделано**

- `EntitySprite` (лист NPC, мировые границы, кадр-источник, отражение, тинт) и мировой спрайт-батч в рендерере: спрайты группируются по текстуре и рисуются поверх тайлов, под мировыми оверлеями.
- Кэш текстур `Images/NPC_<id>.xnb`; `build_sprite_vertices` вынесена в чистую функцию с тестами (группировка, пропуск неизвестных листов, зеркальные UV).
- `npc_sprites`: таблица проверенных листов (Slime, DemonEye, Zombie, CaveBat, Harpy, Hornet, Skeleton, SkeletonArcher, DarkCaster, EyeOfCthulhu, KingSlime, QueenBee) и выбор кадра по фазе; у NPC с листом больше нет красного прямоугольника.
- `Npc::direction()` для отражения спрайта.
- `docs/specs/npc_sprites.md`: маппинг NpcType → Terraria NPC id для 53 типов (id с вики, размеры из установки) и сетки кадров для 12.

**Проверено**

- `cargo test -p terraria-client`: 104 + 1 passed; `cargo clippy --workspace --all-targets -- -D warnings` чисто.
- Скриншот с NPC: 28 draw calls против 24 с `--no-entities` (3 листа + оверлей); дифф регионов у NPC показывает цвета текстур вместо плоского красного.

**Ограничения**

- Освещение берётся в центре спрайта (одна выборка на NPC); назначение кадров (покой/ходьба/атака) не подтверждено источником; игрок и NPC без листа по-прежнему рисуются прямоугольниками.

## 2026-12-21 · M5: слой игрока через EntitySprite

**Сделано**

- `player_sprites`: стойка игрока из частей `Player_0_*` и `Player_Hair_1` в ячейке 40×56 со смещением (−10,−10) от хитбокса; порядок слоёв «ноги → торс → лицо → волосы», освещение по позиции.
- Жёлтый прямоугольник игрока убран из оверлеев.
- `SpriteKey::PlayerPart` в рендерере: общий кэш листов для NPC и частей игрока.
- `docs/specs/player_sprites.md`: имена `Player_<variant>_<textureID>`, таблица частей, атлас 9×4, смысл кадров, порядок отрисовки.

**Проверено**

- Скриншот с NPC и игроком: 38 draw calls против 28 до слоя игрока (+10 частей); дифф только в области игрока (624,335 30×48) — жёлтый прямоугольник заменён текстурными цветами.
- `cargo test --workspace` и `cargo clippy --workspace --all-targets -- -D warnings` зелёные.

**Ограничения**

- Пока только кадр 0: анимация ходьбы/прыжка (`bodyFrame` 7–19, `legFrame`), передняя/задняя рука и отражение по направлению не подключены (у игрока нет постоянного facing-поля).

**Слой игрока: направление**

- `Player::facing` (последнее направление ходьбы, по умолчанию вправо) и `facing()`; спрайт игрока зеркалится через `flip_x`.
- Тест `faces_the_last_walk_direction`: влево → −1, вправо → 1; workspace-тесты и clippy зелёные.

## 2026-12-21 · M5: анимация игрока (bodyFrame/legFrame, волосы, руки)

**Сделано**

- `Pose` игрока: стойка 0, прыжок/падение 5, ходьба 7–19 (фаза по пройденным пикселям), `legFrame = bodyFrame`.
- Кадр волос `clamp(bodyFrame − 6, 0, 13)`; голова, белки и глаза идут по `bodyFrame`.
- Атласные ячейки: торс (0,0), для кадра 5 — (1,0); передняя рука по таблице X из спеки, Y = 0 для кадров 0–4 и 1 для 5–19; задняя рука Y+2.
- Порядок слоёв: волосы сзади → задняя рука → ноги/штаны/обувь → торс → лицо → волосы спереди → передняя рука. Смещения рук (+6/−5 px) меняют знак по направлению.

**Проверено**

- Тесты: позы по движению, кламп волос, ячейки рук/торса, зеркалирование смещений, волосы сзади и спереди.
- Скриншот: 41 draw call против 38 (+3 листа рук), дифф только в области игрока.
- `cargo test --workspace` и clippy зелёные. Паритет не меняется: его захваты идут с `--no-entities`.

**Ограничения**

- Плечевые рукава, предмет в руке и веко не подключены; кадры 1–4 (использование предмета) и 6 (полёт) не задействованы; тайминги фаз не сверены с оригиналом.

## 2026-12-21 · M5: предметы в мире рисуются иконками

**Сделано**

- `EntitySprite.source` стал `Option<Rect>`: `None` рисует всю текстуру.
- `SpriteKey::Item(u16)` (`Images/Item_<id>.xnb`) в общем спрайт-кэше.
- Выпавшие предметы рисуются своей иконкой 20×20 с освещением; зелёный прямоугольник убран.

**Проверено**

- Скриншот: 42 draw call против 41, дифф только в двух регионах 20×20 у дропов; зелёные прямоугольники заменены текстурными цветами.
- Тест `a_sprite_without_a_source_draws_the_whole_sheet`; `cargo test --workspace` и clippy зелёные.

## 2026-12-21 · M5: спрайтовые листы для всех NPC

- `SpriteInfo` упрощён до модели «один набор кадров + признак анимации в покое»; таблица покрывает все 53 типа `NpcType` (Terraria id из спеки, сетки из анализа альфа-канала реальных текстур).
- Многоколоночные листы (QueenSlime 2×16, Deerclops 5×5) поддержаны row-major; порядок колонок не подтверждён.
- Проверено: тесты таблицы и кадровой математики; скриншот 42 draw call (в сцене только Slime/DemonEye/EyeOfCthulhu, остальные типы ждут источника спавна); `cargo test --workspace` и clippy зелёные.

**Удалённые игроки как спрайты**

- `player_sprites::sprites_for(bounds, facing, on_ground, vx, x, lighting)` вынесен для любой игрокоподобной сущности; локальный игрок вызывает его через `player_sprites`.
- Остальные игроки рисуются тем же набором частей с тинтом баффов; прямоугольник тела убран (полоска здоровья осталась). Направление удалённых игроков пока не синхронизируется, поэтому они смотрят вправо.
- `cargo test -p terraria-client` и clippy зелёные.

## 2026-12-21 · M5: предмет в руке игрока

- `EntitySprite.natural_size`: текстура рисуется в натуральную величину, центрированная в `bounds`; мировые дропы тоже переведены на натуральный размер (без растяжения в 20×20).
- Позиция кисти определена по альфа-границам кадра (2,0) текстуры `Player_0_9`: центр (12.5, 39.5) в ячейке 40×56; предмет рисуется поверх передней руки с учётом зеркалирования по направлению.
- `sprites_for`/`player_sprites` принимают `Option<u16>` с текстурой предмета; App передаёт иконку выбранного слота инвентаря.
- Проверено: скриншот и дифф у кисти (в области руки появились коричневые пиксели лука), дропы больше не растягиваются; тест `natural_size_centers_the_texture_in_its_anchor`; `cargo test --workspace` и clippy зелёные.

**Despawn врагов вне радиуса**

- Обычные NPC дальше 100 тайлов от всех игроков удаляются на сервере до прокрутки лута; боссы (`boss_phase`) остаются. Без игроков despawn не работает (тестовые миры без игрока сохраняют NPC).
- Тест `far_enemies_despawn_but_bosses_stay`; `cargo test -p terraria-server` и clippy зелёные.

## 2026-12-21 · M5: состояния анимации NPC

- `Anim` (покой/воздух/начало ходьбы/тики на кадр) и таблица подтверждённых семейств: Skeleton, Goblin, Vampire, Frankenstein, PirateDeckhand/Corsair, ZombieElf, BloodZombie, SkeletonArcher, DarkCaster; `anim_frame` выбирает кадр по состоянию, иначе остаётся непрерывный цикл.
- Тесты: выбор покой/воздух/ходьба с заворотом, статичный кастер, согласованность таблицы с листами.
- Ограничение: специальная последовательность Zombie 0→1→2→1 и атаки боссов не реализованы; в сцене скриншота нет NPC с Anim, поэтому визуальная проверка ждёт источника спавна.

**Пинг-понг ходьбы Zombie/GingerbreadMan**

- `Anim.ping_pong`: цикл ходьбы идёт 0→1→2→1 вместо заворота; добавлены Zombie и GingerbreadMan (порог 8 тиков из спеки).
- Тест `zombie_like_walks_bounce`; клиентские тесты и workspace-clippy зелёные.

**Синхронизация направления игрока (M6)**

- `PlayerSync` моделирует бит направления Terraria (control bit 7): `DIRECTION_RIGHT`, `with_direction(facing)`, `direction()`; клиент и сервер заполняют его из `Player::facing`.
- Клиент хранит направление удалённых игроков (`remote_facing`) и передаёт его в спрайт: они больше не смотрят всегда вправо.
- Источник бита: публичная документация протокола (control flags), не декомпилированный код.
- Тест roundtrip бита через сериализацию; workspace-тесты и clippy зелёные.

## 2026-12-21 · M5: порядок слоёв спрайтов и спека анимации предмета

- Clean-room отчёт по анимации использования предмета: стили `useStyle`, кадры 1–4, позиции кисти, формулы поворота, тайминги, порядок слоёв. Спека дополнена (docs/specs/player_sprites.md).
- Вскрыта и исправлена архитектурная ошибка: `build_sprite_vertices` группировал по текстуре через BTreeMap и терял порядок слоёв между разными текстурами. Теперь батч идёт непрерывными run-ами в порядке спрайтов (соседние одинаковые текстуры сливаются).
- Предмет в руке теперь рисуется ПОД передней рукой (по умолчанию оригинала `BehindFrontArm`), а не поверх.
- Проверено: скриншот 45 draw calls против 42, дифф только в области кисти/руки; тесты батчинга `sprite_batches_keep_layer_order`, `the_held_item_sits_under_the_front_arm`; workspace-тесты и clippy зелёные.

## 2026-12-21 · M5: поворот спрайтов и позы использования предмета

- `EntitySprite.rotation` и `pivot`: квад поворачивается вокруг мировой точки; UV-математика вынесена в общий `sprite_uvs`.
- `ItemAnimation` (фаза, прицел, shoot) в player_sprites: кадры 1–4 по стилю, позиции кисти по таблице кадров 0–4, поворот предмета по формуле свинга или по прицелу.
- App хранит `item_animation`/`item_animation_max`/`item_aim`, запускает анимацию при выстреле и уменьшает её в тике; флаг `--item-animation <phase>` даёт захват позы для проверки.
- Проверено: скриншот с `--item-animation 1.0` (45 draw calls, дифф только в области руки/предмета 41×39); тесты свинга, выстрела и поворота; `cargo test --workspace` и clippy зелёные.

**Свинг-поза при добыче**

- Удар киркой запускает свинг-анимацию (`item_animation_shoot = false`, длительность `MINE_INTERVAL`), поэтому рука и предмет проходят кадры 1→2→3, как в оригинале (кирка использует useStyle Swing).
- Клиентские тесты и clippy зелёные; кадровая математика свинга покрыта `swing_poses_run_through_frames_one_to_three`.

## 2026-12-21 · M4/M5/M6: тип снаряда, синхронизация и спрайты

- `ProjectileType` (Generic, Arrow, EyeLaser, Feather, Stinger, WaterSphere, Skull) и поле `kind` у `Projectile`; `ProjectileSpawn.kind` в протоколе; клиент, сервер и hazards передают тип.
- Hazard-и дальних атак получили тип: стрела стрелка, водяная сфера кастера, перо Harpy, жало Hornet.
- `projectile_sprites`: маппинг на Terraria-текстуры (Projectile_1/83/38/55/27/270), поворот по скорости с поправкой +90°, кадры по строкам; `SpriteKey::Projectile`.
- `docs/specs/projectiles.md` сохранена из clean-room отчёта (таблицы id, правила отрисовки, поля синхронизации, неподтверждённое).
- Проверено: тест `projectile_kinds_roundtrip`, roundtrip `ProjectileSpawn` с kind, тесты маппинга/поворота/кадров; скриншот с `--spawn-projectile 1` (46 draw calls, дифф в области снаряда); `cargo test --workspace` и clippy зелёные.

## 2026-12-21 · M4/M5: типы снарядов боссов и их спрайты

- `ProjectileType` расширен 17 типами (DeathLaser, CursedFlame, Bomb, QueenStinger, SharknadoBolt, RegalGel, ThornBall, GolemBeam, PhantasmalEye, PrismaticBolt, Fireball, IceSpike, MartianLaser, Cannonball, FrostShard, PineNeedle, FlamingScythe); `from_id` покрывает 0..=23.
- В 24 ветках боссов серверного AI тип снаряда выбирается один раз на ветку (`let shot = ...`) и передаётся в `push_hazard_typed`; ветка `_` остаётся `Generic`.
- `projectile_sprites` знает текстуры новых типов (Projectile_100/96/102/719/385/926/277/259/452/873/467/961/449/240/349/345/329).
- Проверено: roundtrip id 0..=23, скриншот с `--spawn-projectile 2` (лазер 2×60, 46 draw calls, дифф 60×14), `cargo test --workspace` и clippy зелёные.
- Ограничение: одна представительная текстура на ветку босса (разные атаки одной ветки не различаются); хитбокс hazard не равен размеру спрайта.

**Моргание век игрока**

- Слой EyeBlink (`Player_0_15`) добавлен после глаз; кадр выбирается детерминированным циклом `blink_frame` (короткое моргание раз в 4 секунды). Точные длительности кадров ещё сверяются со справочником.
- `sprites_for`/`player_sprites` принимают `ticks` для анимации по времени.
- Проверено: тест `the_eyes_blink_briefly`, скриншот 46 draw calls (+1 лист век), клиентские тесты и workspace-clippy зелёные.

**Плечевые рукава и точные тайминги моргания**

- Clean-room уточнение (по справочнику 1.4.6; для 1.4.6.2 построчно не сверено): заднее плечо (ячейка 1,1) рисуется без смещения; переднее (0,1) имеет «сырое» position −5·dir, скомпенсированное origin, поэтому эффективный сдвиг 0. Порядок: предмет → передняя рука → переднее плечо.
- В слои добавлены задние рукава (0_4, 0_6) перед торсом и передние (0_8, 0_13, 0_6) после передней руки.
- Моргание уточнено до подтверждённого цикла 240 тиков: открыт 234, полузакрыт 2, закрыт 2, полузакрыт 2. Дебафф-моргание (буря, урон, слепота) не реализовано.
- Проверено: тесты `shoulder_sleeves_wrap_the_arms`, обновлённые тесты моргания и рук; скриншот 51 draw call (+5 слоёв рукавов) при 0 различающихся пикселях (для дефолтной рубашки рукава прозрачны); workspace-тесты и clippy зелёные.

**Напряжённое моргание и hold-стили в спеке**

- `blink_frame(ticks, strained)`: при дебаффах (On Fire, Poisoned) цикл 120 тиков — закрыт первые 20, иначе полузакрыт; обычный цикл 240 без изменений. `player_sprites` выводит признак из баффов игрока.
- В спеку добавлен раздел удержания: кадры holdStyle 1–7 и пометка, что составные руки и смещения зависят от предмета; у прототипных предметов данных holdStyle нет, поэтому позы удержания не реализованы.
- Проверено: обновлённый тест моргания (обычный и напряжённый цикл), скриншот 51 draw call и 0 различающихся пикселей (обычное состояние не изменилось), workspace-тесты и clippy зелёные.

**Позы удержания и PlayerLook**

- `PlayerLook` (held, animation, ticks, strained, hold_style) заменил растущий список параметров `sprites_for`; `hold_frame`/`hold_style` реализуют позы удержания (HoldFront/HoldHeavy/HoldGuitar → кадр 3, HoldUp → 2, HoldGolfClub → 0, HoldRadio → 11). Таблица прототипных предметов пока знает только факел.
- Активная анимация использования предмета имеет приоритет над позой удержания.
- Флаг `--selected-slot` для захватов.
- Проверено: тест `hold_styles_change_the_pose`; скриншот с выбранным факелом отличается от лука у игрока и в HUD (51 draw call); workspace-тесты и clippy зелёные.

**Кадры атаки боссов**

- `Npc::attacking()` истинно для заряжающихся глаз (Eye of Cthulhu, Retinazer, Spazmatism).
- `npc_sprites::attack_frame`: диапазон кадров 3–5 с темпом 7 тиков на кадр из подтверждённой таблицы семантики; вне атаки остаётся обычная анимация.
- Проверено: тесты `the_eye_attacks_while_charging` и `attack_frames_stay_inside_their_range`, скриншот после 400 тиков (51 draw call), workspace-тесты и clippy зелёные.

**Движение без коллизии для NPC**

- `Npc::with_no_collision()`/`no_collision()`: `move_x`, `move_y` и гравитация пропускают проверку тайлов; нужно для призраков и червей-землероек.
- Тест `a_no_collision_npc_passes_through_walls` (призрак проходит стену, обычный ходок разворачивается); clippy зелёный.

## 2026-12-21 · M4: Wraith (парение сквозь блоки)

- `Npc::wraith` (24×40 предварительно, 160 HP, защита 16, урон 65, KB resist 0.30) и `Ai::Wraith`: преследование цели до 120 px/s, парение на 2 тайла над найденной поверхностью, позиция ограничена миром.
- `NpcType::Wraith = 97`, лист NPC_82 (кадр 26×50, 4 кадра), серверная ночная таблица. Hardmode в прототипе не смоделирован, поэтому спавн без гейта.
- Найден и исправлен баг: `f32::signum(0.0) == 1.0` уводил призрака вправо до края мира, где всё считается твёрдым.
- Giant Worm пока не реализован: ему нужна сегментная цепь с общим пулом (серверная система червей).
- Проверено: `the_wraith_hovers_two_tiles_over_the_floor`, `the_wraith_chases_through_walls`, `a_no_collision_npc_passes_through_walls`, обновлённый `night_spawns_night_enemies`; `cargo test --workspace` и clippy зелёные.

## 2026-12-21 · M4: Giant Worm в сегментной системе

- `NpcType::GiantWormHead/Body/Tail = 98/99/100` и конструкторы: 18×30 (предварительно), голова 30 HP/урон 8, тело 4/защита 4, хвост 4/защита 6, без коллизии.
- `GameState::add_worm_chain(head, body, tail, ...)` обобщает прежний `add_worm`: последний сегмент получает тип хвоста. `add_giant_worm` создаёт голову, пять тел и хвост.
- Голова летит к цели сквозь блоки (`Ai::Flying` + no-collision), сегменты тянет `update_worms`, пул здоровья общий. Подземная таблица спавна: GiantWormHead, спавн идёт цепочкой.
- Спрайт-листы NPC_10/11/12 добавлены в таблицу.
- Проверено: `a_giant_worm_spawns_with_a_tail_and_one_pool` (7 NPC, один хвост, урон по хвосту уменьшает общий пул), обновлённые `underground_spawns_use_the_underground_table` и `night_spawns_night_enemies`; `cargo test --workspace` и clippy зелёные.

## 2026-12-21 · M4: Face Monster и общий fighter-AI

- `FighterSpec` (скорость, ускорение, прыжок, низкий прыжок) обобщает гуманоидный AI: `update_fighter` общий для скелета и Face Monster, вариант AI сохраняет вызывающий код.
- `Npc::face_monster` (18×44 предварительно, 70 HP, урон 25, защита 10, KB resist 0.60), `Ai::FaceMonster`, `NpcType::FaceMonster = 101`, лист NPC_181 (34×66, 16 кадров).
- Crimson в прототипе не смоделирован, поэтому добавлен в подземную таблицу спавна.
- Проверено: `face_monster_chases_as_a_fighter`, прежние тесты скелета (двери, прыжки) проходят через общий AI; `cargo test --workspace` и clippy зелёные.
- Ограничение: ускорение и хитбокс не подтверждены официально.

## 2026-12-21 · M4: Antlion (стационарный стрелок пустыни)

- Clean-room спека docs/specs/npc_antlion.md: NPC 69, Antlion AI, 45 HP, урон 10, защита 6, KB resist 100%, Sand Ball раз в 200 тиков только вверх при линии видимости, спавн Desert днём.
- `Npc::antlion` (36×40 по кадру головы, официальный хитбокс не подтверждён), `Ai::Antlion { attack_timer, aiming }`, `NpcType::Antlion = 102`, лист NPC_69 (36×40, кадры 0–3, атака 4 не подключена).
- `ProjectileType::SandBall = 24` (Projectile_31, 14×14); сервер шлёт hazard 200 px/s с уроном 10. Гравитации и превращения в песчаный блок у hazard пока нет.
- Спавн: DESERT_DAY.
- Проверено: `antlion_shoots_sand_when_the_target_is_in_sight` (стреляет; стена блокирует и линию видимости, и выстрел), обновлённый `desert_spawns_desert_enemies`; `cargo test --workspace` и clippy зелёные.

## 2026-12-21 · M4: Antlion, физика Sand Ball и точный хитбокс

- Хитбокс Antlion исправлен на официальный 24×24; спрайт головы сдвинут на 4 px вверх от центра (таблица смещений в `npc_sprites`).
- Sand Ball: вылет из центра хитбокса, скорость 720 px/s, гравитация 720 px/s², максимум падения 600 px/s, время жизни 5 с. `Hazard` получил поле `gravity`; при столкновении с тайлом снаряд ставит песок (tile 53) в свободную клетку и исчезает.
- Проверено: `a_sand_ball_arcs_down_and_leaves_sand` (после дуги песок реально поставлен), `antlion_shoots_sand_when_the_target_is_in_sight`; `cargo test --workspace` и clippy зелёные.
- Ограничения: разброс урона ±15%, точная позиция «рта» и отрисовка тела Antlion не реализованы.

## 2026-12-21 · M5: многокомпонентный спрайт NPC (тело Antlion)

- `npc_sprites::ExtraPart`/`extra_parts`: дополнительные текстуры позади основного спрайта; у Antlion это `AntlionBody` со смещением (0, 26) от центра хитбокса.
- `SpriteKey::Misc(stem)` для произвольных текстур `Images/<stem>.xnb`.
- Флаг `--spawn-npc <kind>` для захватов любого NPC.
- Проверено: скриншот с Antlion — 53 draw call (+2), дифф ровно в регионах головы (28×38) и тела (36×28); тест `extra_parts_are_listed_per_type`; `cargo test --workspace` и clippy зелёные.
- Ограничение: контр-вращение тела (−0.3 × поворот головы) не реализовано, потому что голова в нашем рендере пока не вращается.

**Плумбинг поворота NPC**

- `Npc.rotation` с `rotation()`/`set_rotation()`; спрайт головы рисуется с поворотом вокруг origin (18,28), тело — с `rotation_factor = −0.3` вокруг своего центра.
- `ExtraPart.rotation_factor` в таблице частей.
- Формула поворота головы Antlion подтверждена clean-room отчётом: `atan2(ΔY, ΔX) + π/2` при цели выше, кламп ±0.8 рад, выстрел при угле до клампа ±1.2 рад; реализована в `update_antlion`.
- Исправлено по отчёту: голова центрирована по хитбоксу (ошибочное смещение −4 убрано), pivot (centerX, centerY+8), кадры Antlion 0 в покое и 2→3→4 при движении (кадр 4 — не атака).
- Проверено: тест Antlion (поворот в диапазоне при цели выше, 0 при цели ниже), тесты таблицы частей, клиентские и entity-тесты, workspace-clippy зелёные.

## 2026-12-21 · M5: составная рука при питье зелья

- `ItemAnimation.drink`: кадр тела 0, поворот передней руки `dir·(−π/5 − (2π/5)·t)`, предмет по формулам кисти и позиции из clean-room отчёта; передняя рука рисуется одним повёрнутым кадром ArmSkin вокруг плеча `(20−5·dir, 28)`.
- App запускает 17-тиковую анимацию питья при использовании расходника (`item_animation_drink`); выстрел и удар кирки её сбрасывают.
- Спека обновлена точными формулами: постоянный поворот `π/10 − π/2` был ошибкой — угол линейно идёт от −π/5 до −3π/5.
- Проверено: `the_drink_hand_follows_the_composite_arm` (кисть (−0.55, 7.85) при t=0; предмет +7.725/+3.925 от кисти), `cargo test --workspace` и clippy зелёные.
- Ограничения: передний рукав-плечо в позе питья не рисуется; предмет центрируется на кисти, а не по origin оригинала.

**Поза еды (EatFood)**

- `ItemAnimation.drink` заменён на `UsePose { Standard, Drink, Eat }`; `Eat` даёт кадр тела 3, поворот руки `−π/2·dir`, атласную строку по стадии растяжения (Full→3/4→Quarter→None по прогрессу) и длину кисти 10/8/6/4.
- Тест `the_eat_pose_shortens_the_arm` (стадии строк, длины, кадр тела, поворот); клиентские тесты и workspace-clippy зелёные.
- Ограничение: в прототипе нет еды как расходника, поэтому поза доступна только через механизм, а задняя составная рука и точное смещение предмета (`W/2`, `H/2`) не реализованы.

## 2026-12-21 · M4: пауки с лазанием по стенам

- Clean-room спека docs/specs/npc_spiders.md: Wall Creeper (164/165, 80 HP, урон 30, защита 10) и Blood Crawler (239/240, 60 HP, 30, 8); на земле Fighter AI, на стене Spider AI.
- `Ai::Climber`: при фоновой стене в центре NPC прилипает и движется к цели без гравитации (90 px/s), иначе общий fighter-AI. `NpcType::WallCreeper = 103`, `BloodCrawler = 104`, листы NPC_164/239, подземная таблица спавна.
- Проверено: `spider_stats_match_the_original`, `spiders_climb_walls_and_walk_without_them` (без стен идёт за целью, со стеной лезет вверх), обновлённый `underground_spawns_use_the_underground_table`; workspace-тесты и clippy зелёные.
- Ограничения: точные скорости и хитбоксы не подтверждены.

**Стенная текстура пауков**

- `Npc.climbing` (выставляется `Ai::Climber`) и `npc_sprites::wall_sprite`: при лазании клиент рисует NPC_165 (Wall Creeper, 62×62) или NPC_240 (Blood Crawler, 68×68).
- Тесты `wall_variants_are_listed` и проверка `climbing` в `spiders_climb_walls_and_walk_without_them`; workspace-тесты и clippy зелёные.
- Ограничение: в оригинале стенной вариант — отдельный NPC id со своим хитбоксом; у нас статы и хитбокс общие с земным.

**Задняя составная рука и разделение слоёв рук**

- `layers()` теперь возвращает только слои тела; `back_arm()` и `front_arm()` вынесены отдельно, порядок сборки: задняя рука → тело → предмет → передняя рука.
- В позе Eat задняя рука рисуется одним повёрнутым кадром `(5,row)` вокруг пивота `(20 + 6·dir, 30)`, заменяя обычную.
- Проверено: обновлённые тесты слоёв, скриншот без изменений (51 draw call, 0 различающихся пикселей), клиентские тесты и workspace-clippy зелёные.

**Man Eater: спека**

- Clean-room отчёт сохранён в docs/specs/npc_man_eater.md (NPC 43, Plant AI, 110 HP, 34 урона, 10 защиты, KB resist 100%, стебель пассивен, лимиты 15.6/20.3 тайла, 5/2.5 с).
- Блокеры сняты вторым clean-room отчётом: ускорение 126 px/s² (+189 при движении от цели), макс. 180 px/s, предел 250/325 px с циклом 5/2.5 с, стебель из `Chain4` шагом 28 px, хитбокс 30×30, кадры 0→1→2→1.
- Реализовано: `Npc::man_eater`, `Ai::Plant { anchor, timer }` (без гравитации и коллизии), клиентский лист NPC_43 с ping-pong-анимацией и стеблем из сегментов Chain4 под головой. Тест `the_man_eater_reaches_through_walls_within_its_anchor`.
- Проверено скриншотом: `--spawn-npc 105` даёт 53 draw call (+2: голова и стебель), дифф локализован у растения.
- Дополнено: смерть при разрушении якорного тайла (`the_man_eater_dies_with_its_anchor`) и спавн в подземной таблице сервера; `--spawn-npc` ставит NPC на поверхность, чтобы растения укоренялись.
- Не реализовано: точное смещение origin головы (1 px).

## 2026-12-21 · M4: Devourer

- Clean-room спека docs/specs/npc_devourer.md: Terraria NPC 7/8/9, общий пул 100 HP, урон головы/тела/хвоста 31/16/13, защита 2/6/10, 10–14 сегментов, Worm AI сквозь блоки.
- `NpcType::DevourerHead/Body/Tail = 106/107/108` с конструкторами (хитбоксы по видимому контенту, предварительно), `GameState::add_devourer` (голова, девять тел, хвост) и общая диспетчеризация сегментных спавнов; листы NPC_7/8/9; подземная таблица.
- Проверено: `a_devourer_spawns_as_a_chain_with_a_tail` (11 NPC, один хвост), обновлённый ростер подземного спавна; workspace-тесты и clippy зелёные.

## 2026-12-21 · M4: Eater of Souls

- Clean-room спека docs/specs/npc_eater_of_souls.md: Terraria NPC 6, Flying AI, 40 HP, урон 22, защита 8, KB resist 50%, хитбокс 30×30, без гравитации, но со столкновением с блоками; варианты −11/−12 и Crimera.
- `Npc::eater_of_souls`, `NpcType::EaterOfSouls = 109`, лист NPC_6 (2 кадра), подземная таблица спавна; `Ai::Flying` (прямое преследование).
- Проверено: `the_eater_of_souls_chases_but_cannot_pass_walls` (движется к цели, но не проходит стену), обновлённый ростер подземного спавна; workspace-тесты и clippy зелёные.
- Ограничения: кружение/рывок и точные ускорения не реализованы (не официальны), варианты и Crimera не добавлены.

## 2026-12-21 · M4: World Feeder

- Clean-room спека docs/specs/npc_world_feeder.md: Terraria NPC 98/99/100, общий пул 500 HP, урон 70/55/40, защита 36/40/44, 22–27 сегментов, Hardmode Corruption.
- `NpcType::WorldFeederHead/Body/Tail = 110/111/112`, `GameState::add_world_feeder` (голова, 23 тела, хвост), потолок `MAX_WORM_SEGMENTS` поднят до 26, серверный спавн из подземной таблицы, листы NPC_98/99/100.
- Проверено: `a_world_feeder_spawns_as_a_long_chain` (25 NPC, один хвост), обновлённый ростер подземного спавна; workspace-тесты и clippy зелёные.

## 2026-12-21 · M4: Corruptor и Vile Spit

- Clean-room спека docs/specs/npc_corruptor.md: Terraria NPC 94, Flying AI, 230 HP, урон 60, защита 32, KB resist 45%, хитбокс 44×44; Vile Spit — это NPC 112 (не projectile), 420 px/s, урон 65, дебафф Weak 5%.
- `Npc::corruptor`, `Ai::Corruptor { attack_timer, aiming }` (стрельба при линии видимости раз в 3 с, удар сбрасывает таймер), `NpcType::Corruptor = 113`, лист NPC_94, подземная таблица спавна.
- `SpriteKey` добавлен в `ProjectileSprite.texture`, поэтому Vile Spit рисуется из NPC-листа 112 (`ProjectileType::VileSpit = 25`); сервер шлёт hazard 420 px/s, урон 65.
- Проверено: `the_corruptor_spits_only_with_line_of_sight` (плюёт; стена блокирует), workspace-тесты и clippy зелёные.
- Ограничения: дебафф Weak не реализован (в модели баффов нет ослабления урона), afterimage и точные скорости не реализованы.

## 2026-12-21 · M4: Mother Slime и Baby Slime

- Clean-room спека docs/specs/npc_mother_slime.md: NPC 16/‑5, Slime AI, 90/30 HP, урон 20/13, защита 7/4; при смерти Mother спавнит 1–3 Baby.
- `Npc::mother_slime`/`baby_slime`, `NpcType::MotherSlime = 114`, `BabySlime = 115`, листы NPC_16 (44×34) и NPC_1 (32×26, отдельного ассета Baby нет), Mother в подземной таблице.
- Серверный хук смерти: 1–3 Baby Slime со смещением −20/0/+20 px детерминированно от spawn_rng.
- Проверено: `a_mother_slime_sheds_baby_slimes_on_death`, обновлённый ростер подземного спавна; workspace-тесты и clippy зелёные.
- Ограничения: точные смещения/распределение детей, наследование и официальные хитбоксы не подтверждены.

## 2026-12-21 · M4: Piranha (плавающий AI)

- Clean-room спека docs/specs/npc_piranha.md: NPC 58, Swimming AI, 30 HP, урон 25, защита 2; в воде плывёт к игроку с зигзагом, вне воды бьётся; Cavern/Jungle водоёмы.
- `Npc::piranha`, `Ai::Swimmer { timer }`, `NpcType::Piranha = 116`, лист NPC_58 (6 кадров), подземная таблица спавна.
- Проверка воды: тайл в центре NPC с водой; в воде скорость 90 px/s (не документирована), на земле гравитация и подпрыгивание.
- Проверено: `the_piranha_swims_in_water_and_falls_on_land`, обновлённый ростер подземного спавна; workspace-тесты и clippy зелёные.
- Ограничения: точная проверка воды в оригинале, хитбокс и скорость не подтверждены.

## 2026-12-21 · M4: Bone Serpent

- Clean-room спека docs/specs/npc_bone_serpent.md: Terraria NPC 39/40/41, общий пул 300 HP, урон 36/20/16, защита 12/18/18, 14–20 сегментов, Worm AI сквозь блоки, Underworld.
- `Npc::bone_serpent_head/body/tail`, `NpcType::BoneSerpentHead/Body/Tail = 117/118/119`, `GameState::add_bone_serpent` (голова, 15 тел, хвост), серверный спавн, листы NPC_39/40/41.
- Проверено: `a_bone_serpent_spawns_as_a_chain_with_a_tail` (17 NPC, один хвост), обновлённый ростер подземного спавна; workspace-тесты и clippy зелёные.
- Ограничения: хитбоксы сегментов не опубликованы, набор иммунитетов требует перепроверки.

**Хитбокс Sand Ball**

- Hazard `SandBall` получил хитбокс 10×10 (спрайт 14×14) вместо общего 12×12, по спеке Antlion.
- Проверено: `a_sand_ball_arcs_down_and_leaves_sand` проходит, workspace-clippy чистый.

## 2026-12-21 · M4: Crimera

- Clean-room спека docs/specs/npc_crimera.md: NPC 173, Flying AI, 40 HP, урон 22, защита 8, KB resist 50%, хитбокс 30×30; варианты −22/−23; отличие от Eater of Souls только в Expert-ускорении (0.02 против 0.035).
- `Npc::crimera`, `NpcType::Crimera = 120`, лист NPC_173 (42×80, 2 кадра), подземная таблица спавна; `Ai::Flying`.
- Проверено: `crimera_stats_match_the_original`, обновлённый ростер подземного спавна; workspace-тесты и clippy зелёные.
- Ограничения: варианты Little/Big не добавлены (в модели NPC нет масштаба).

## 2026-12-21 · M4: Lost Girl → Nymph (превращение NPC)

- Clean-room спека docs/specs/npc_nymph.md: NPC 195 → 196, Lost Girl стоит неподвижно (250 HP, защита 30), при уроне, близкой цели с LOS (<200 px) или движении превращается в Nymph (300 HP, урон 35, защита 16, fighter 120 px/s).
- `Npc::transform(kind)`: смена типа на лету с сохранением позиции, скорости, net_id, направления и текущего HP; `Ai::LostGirl` и `Ai::Nymph`, `NpcType::LostGirl = 121`, `Nymph = 122`, листы NPC_195/196, подземный спавн.
- Проверено: `the_lost_girl_reveals_the_nymph` (далёкая цель не меняет форму, близкая превращает, HP сохраняется 250 из 300); workspace-тесты и clippy зелёные.
- Ограничения: хитбоксы 20×42 предварительные, визуальный эффект превращения и потеря иммунитета к Confused не подтверждены.

## 2026-12-21 · M4: Giant Tortoise и Ice Tortoise

- Clean-room спека docs/specs/npc_tortoise.md: NPC 153/154, Tortoise AI, 470/400 HP, урон 80/55, защита 30/28, хитбокс 46×32; цикл втягивание 0.5 с → рывок 1.5 с → восстановление, кулдаун 6.67/1.33/0.61 с по дистанции и видимости, удар отменяет рывок.
- `Ai::Tortoise(TortoisePhase)` с состояниями Walk/Retract/Charge/Recover; `Npc::giant_tortoise`/`ice_tortoise`, `NpcType::GiantTortoise = 123`, `IceTortoise = 124`, листы NPC_153/154, подземная таблица.
- Проверено: `the_tortoise_leaps_at_the_target` (скорость рывка >200 px/s после кулдауна); workspace-тесты и clippy зелёные.
- Ограничения: двойная защита/урон в рывке, коррекция в полёте и вода не реализованы; скорости не документированы.

## 2026-12-21 · M4: Mimic

- Clean-room спека docs/specs/npc_mimic.md: NPC 85, Mimic AI, 500 HP, урон 80, защита 30, KB resist 70%, хитбокс 24×24; маскировка и активная форма — один NPC, раскрытие по близости ±100 px, урону или движению; прыжки чередуются (−4/−8 px/tick).
- `Npc::mimic`, `Ai::Mimic { revealed, jumps, timer }`, `NpcType::Mimic = 125`, лист NPC_85 (18 кадров), подземная таблица спавна.
- `Npc::frame_override()`: маскировка рисует кадр Gold Chest (6), прыжок 7–11; App использует его вместо обычной анимации.
- Проверено: `the_mimic_disguises_then_jumps` (далёкая цель не раскрывает, близкая раскрывает и он прыгает); workspace-тесты и clippy зелёные.
- Ограничения: варианты сундуков по высоте и биомные мимики не реализованы.

## 2026-12-21 · M4: Jellyfish

- Clean-room спека docs/specs/npc_jellyfish.md: NPC 63/64/103, Jellyfish AI, 34/70/120 HP, урон 25/30/80, защита 4/6/30, хитбокс 26×26; в воде рывок к игроку 420 px/s (Green 540), вне воды гравитация; Expert+ электризация.
- `Npc::blue_jellyfish`/`green_jellyfish`, `Ai::Jellyfish { drift, vertical }`, `NpcType::BlueJellyfish = 126`, `GreenJellyfish = 127`, листы NPC_63/103, подземная таблица спавна.
- Проверено: `the_jellyfish_bursts_in_water_and_falls_on_land` (без воды падает, в затопленном мире плывёт к цели); workspace-тесты и clippy зелёные.
- Ограничения: электризация, испускаемый свет, блуждание без цели и Pink Jellyfish не реализованы.

## 2026-12-21 · M4: Fire Imp и Burning Sphere

- Clean-room спека docs/specs/npc_fire_imp.md: Terraria NPC 24 (не 62), Caster AI, 70 HP, урон 30, защита 16, хитбокс 18×40; телепорт через 150 тиков, затем каждые 650 (250 после удара), залп из трёх сфер с замахом 120/100/100 тиков.
- Burning Sphere — NPC 25, а не projectile: NPC_25 16×16, 300 px/s, урон 30, On Fire 1/3 на 7 с, проходит сквозь блоки.
- `Npc::fire_imp`, `Ai::FireImp { teleport, shots, windup }`, `NpcType::FireImp = 128`, `ProjectileType::BurningSphere = 26`, листы NPC_24/25, подземная таблица спавна.
- Проверено: `the_fire_imp_teleports_and_casts` (телепорт сдвигает NPC, выпущено ≥3 сферы); workspace-тесты и clippy зелёные.
- Ограничения: свет сферы, точная проверка точки телепорта и тайминги анимации не реализованы/не подтверждены.

## 2026-12-21 · M4: Shark

- Clean-room спека docs/specs/npc_shark.md: NPC 65, Swimming AI, 300 HP, урон 40, защита 2, KB resist 30%; преследует только игрока в воде, спавн в Ocean.
- `Npc::shark`, `NpcType::Shark = 129`, лист NPC_65 (120×48, 4 кадра), подземная таблица спавна; скорость плавания 150 px/s против 90 у прочих пловцов.
- Проверено: `the_shark_swims_faster_than_a_piranha` (за одинаковое время акула уходит дальше) и статы; workspace-тесты и clippy зелёные.
- Ограничения: хитбокс 100×36 предварительный, точные числа Swimming AI, кадровый тайминг и минимальная глубина воды не подтверждены; Orca не добавлена.

## 2026-12-21 · M4: Giant Bat и Giant Flying Fox

- Clean-room спека docs/specs/npc_giant_bat.md: NPC 93/152, Bat AI, 100/220 HP, урон 45/80, защита 16/24; Giant Bat в Cavern (Hardmode), Flying Fox в ночной джунгле.
- `Npc::giant_bat`/`giant_flying_fox` на общем `Ai::Bat`, `NpcType::GiantBat = 130`, `GiantFlyingFox = 131`, листы NPC_93/152 (4 кадра), Giant Bat в подземной таблице.
- Проверено: `giant_bat_stats_match_the_original`; workspace-тесты и clippy зелёные.
- Ограничения: хитбоксы предварительные, дебаффы (Confused, Feral Bite) не реализованы, Flying Fox без записи в таблице спавна.

## 2026-12-21 · M4: Lava Slime

- Clean-room спека docs/specs/npc_lava_slime.md: NPC 59, Slime AI, 50 HP, урон 15, защита 10, иммунитет к лаве; лаву при смерти оставляет только в Expert/Master (и Skyblock).
- `Npc::lava_slime`, `NpcType::LavaSlime = 132`, лист NPC_59 (2 кадра), подземная таблица спавна.
- Проверено: `lava_slime_stats_match_the_original`; workspace-тесты и clippy зелёные.
- Ограничения: лава при смерти не реализована, потому что режимы сложности не смоделированы (Classic-поведение без лавы соответствует модели); иммунитет к лаве и хитбокс не подтверждены.

## 2026-12-21 · M5: карта и мини-карта (первый срез)

- Clean-room спека docs/specs/map.md: 1 ячейка = 1 тайл, классификация как в `.map`, бюджет раскрытия 1000 ячеек, палитра из текстур, режимы portrait/overlay/hidden/fullscreen, рамка 256×264; связь с уже готовым кодеком `.map`.
- `map::MapState` в клиенте: раскрытие видимой области каждый тик с максимумом света, классификация жидкость → блок → стена → фон; HUD рисует панель 70×45 тайлов (148×98 px) в правом верхнем углу.
- `minimap::cell_rgba` вынесен как общая функция цвета.
- Проверено: `reveal_records_classifications`, `reveal_stops_at_the_budget`, `explored_cells_keep_the_brightest_light`; скриншот с `--ticks 10` показывает заполненную панель; workspace-тесты и clippy зелёные.
- Маркеры: игрок (жёлтый 3×3), обычные NPC (красный 2×2), боссы (фиолетовый 2×2) поверх исследованных ячеек; чистая `map::window_rect` с тестом `window_rects_stay_inside_the_window`. Скриншот: 21 отличающийся пиксель ровно внутри панели.
- Сохранение/загрузка: `MapState::to_map_file` и `merge_map_file` конвертируют живую карту в формат `.map` и обратно (максимум света, чужая размерность игнорируется); флаги `--map-in`/`--map-out` пишут файл при закрытии окна и после тиков скриншота.
- Проверено: `map_files_roundtrip_through_the_save_format`; реальный цикл — сохранение 5252 байт при `--ticks 10`, затем загрузка при `--ticks 0`: панель мини-карты совпадает (24 отличающихся пикселя из 14504 — только маркеры игрока/NPC/босса).
- Не реализовано: палитра из текстур, полноэкранный режим/зум.

## 2026-12-21 · M5: полноэкранная карта с зумом и панорамой

- `map_open`, `map_zoom` (2–24 px/тайл), `map_pan`: M открывает/закрывает, Escape закрывает, +/− зум, стрелки панорама; пока карта открыта, ввод игрока отключён.
- `full_map()` рисует только видимое окно тайлов с маркером игрока в центре; флаг `--map-open` для захватов.
- Проверено: скриншот с открытой картой перекрывает всю область 1280×720 (51 draw call, UI-проход); workspace-тесты и clippy зелёные.

## 2026-12-21 · M4: Medusa и окаменение

- Clean-room спека docs/specs/npc_medusa.md: NPC 480, 400 HP, урон 30, защита 20, KB resist 85%; замах 20 тиков → окно взгляда 3 с (4 с при HP<1/3), наложение Stoned при дистанции <700 px, конусе ±45°, взаимном взгляде и линии видимости; длительность 60+остаток тиков, урон 20.
- `Ai::Medusa { phase, timer, cooldown, gaze }`, `Npc::take_gaze()`, `NpcType::Medusa = 133`, лист NPC_480 (25 кадров), подземная таблица спавна.
- `BuffKind::Stoned` (id 4) блокирует ввод игрока (гравитация сохраняется); сервер накладывает дебафф ближайшему игроку, смотрящему на Medusa, одиночный клиент делает то же.
- Проверено: `medusa_petrifies_a_target_in_front`, `stoned_blocks_movement`; workspace-тесты и clippy зелёные.
- Ограничения: взгляд игрока приближён направлением, урон от падения под Stoned не усилен, каменный вид игрока не реализован.

## 2026-12-21 · M5: палитра карты из текстур блоков

- `MapCell.tile_type` (id блока), `map::Palette` (кэш цвет/промах) и `map::average_color` (средний цвет непрозрачных пикселей RGBA-текстуры).
- Клиент лениво грузит `Images/Tiles_<id>.xnb` для видимых ячеек по 4 цвета за тик и затемняет светом карты; стены пока остаются цветом классификации.
- Проверено: `average_color_ignores_transparent_pixels`, `the_palette_caches_colors_and_misses`; скриншот с `--ticks 60` показывает изменившиеся цвета панели мини-карты (регион 140×24); workspace-тесты и clippy зелёные.

**Палитра стен на карте**

- Отдельный кэш `wall_palette`: стены грузят `Images/Wall_<id>.xnb`, блоки — `Tiles_<id>`; `MapCell::is_wall` различает их.
- Проверено: `walls_are_distinguished_from_blocks`; скриншот на поверхности не изменился (в видимой области нет стен), workspace-тесты и clippy зелёные.

## 2026-12-21 · M4: Wyvern

- Clean-room спека docs/specs/npc_wyvern.md: Terraria NPC 87/89/92, общий пул 4000 HP, урон 80/40, защита 10/20, 15 сегментов (голова, ноги, тела, хвост), Worm AI в Space только в Hardmode.
- `Npc::wyvern_head/body/tail`, `NpcType::WyvernHead/Body/Tail = 134/135/136`, `GameState::add_wyvern` (голова, 13 тел, хвост), серверный спавн, листы NPC_87/89/92.
- Проверено: `a_wyvern_spawns_as_a_chain_with_a_tail` (15 NPC, один хвост), обновлённый ростер подземного спавна; workspace-тесты и clippy зелёные.
- Ограничения: «ноги» и варианты тела не смоделированы (цепь использует один тип тела), хитбоксы и константы Worm AI не подтверждены.

## 2026-12-22 · M4: Goblin Sorcerer и Chaos Ball

- Clean-room спека docs/specs/npc_goblin_sorcerer.md: Terraria NPC 29, Caster AI, 40 HP, урон 20, защита 2, хитбокс 18×38; телепорт 2.5/10.83 с (250 тиков после удара), залп из трёх Chaos Ball; во вторжении ~каждый девятый гоблин.
- Chaos Ball — NPC 30, а не projectile: NPC_30 16×16, 364 px/s, урон 20, проходит сквозь блоки.
- `Ai::FireImp` переименован в `Ai::Caster` (общий Caster AI), `Npc::goblin_sorcerer`, `NpcType::GoblinSorcerer = 138`, `ProjectileType::ChaosBall = 27`, листы NPC_29/30, состав вторжения гоблинов расширен.
- Проверено: `the_goblin_sorcerer_casts_three_chaos_balls` (≥3 шара за 12 с); workspace-тесты и clippy зелёные.
- Ограничения: тайминги из 1.4.5.x не перепроверены, свет Chaos Ball не реализован.

## 2026-12-22 · M5: проход экранных текстурных спрайтов и рамка мини-карты

- Рендерер получил `ui_sprites: &[EntitySprite]` (текстуры в экранном пространстве, под HUD): отдельный проход с UI-камерой, батчинг через общий `build_sprite_vertices`.
- `MinimapFrame` загружается из `Images/UI/Minimap/Default/MinimapFrame.xnb` и рисуется в половинном масштабе вокруг окна мини-карты 56×54 тайла; внутренняя область рамки (16,24,224,216) — принятое приближение.
- Проверено: скриншот с `--ticks 10` даёт 52 draw call (+1 лист рамки) и дифф ровно в области мини-карты; workspace-тесты и clippy зелёные.

## 2026-12-22 · M4: Clown и Happy Bomb

- Clown (оригинальный NPC 109): `NpcType::Clown = 139`, fighter-AI с таймером броска (`Ai::Clown`), 800 HP, урон 60, защита 25, KB resist 0.80; хитбокс 58×98 по видимому контенту (оригинальный не опубликован).
- `ProjectileType::HappyBomb = 28` (оригинальный projectile 75): полёт по дуге с гравитацией, взрыв при столкновении с тайлом, по фитилю или касании игрока; взрыв бьёт всех игроков в квадрате 128×128 (8×8 тайлов) на 120.
- Clown добавлен в спавн Blood Moon; текстурные записи NPC_109 (84×126, 12 кадров) и Projectile_75 (22×30).
- Спека: docs/specs/npc_clown.md.
- Проверено: `the_clown_throws_bombs_on_a_timer` (первую секунду бросает 0, затем ≥2 бомб), `clippy --workspace --all-targets -- -D warnings` чисто.
- Ограничения: отскоки бомбы не реализованы; Chattering Teeth Bomb нет; взрыв не бьёт NPC.

## 2026-12-22 · M4: сверка Dark Caster и Water Sphere

- Dark Caster уже был реализован ранее; добавлена отсутствовавшая спека docs/specs/npc_dark_caster.md.
- Water Sphere: скорость 180 → 360 px/s (22.5 тайла/с), текстура Projectile_27 (Water Bolt) → NPC_33 (это «projectile NPC» 33, а не projectile); docs/specs/projectiles.md обновлён.
- Тест Blood Moon теперь допускает Clown (id 139) в спавн-таблице.
- Проверено: workspace-тесты без клиента зелёные, тесты клиентской библиотеки зелёные, clippy зелёный. Полный workspace-прогон блокируется запущенной игрой (exe занят) — не ошибка кода.
- Ограничения: телепорт кастера упрощён (нет квадрата 41×41, проверки Dungeon Brick Wall и площадки 3×4); тайминги не подтверждены.

## 2026-12-22 · M4: модель телепорта кастера

- `try_teleport` переписан по подтверждённой модели: перебор квадрата 41×41 тайл вокруг цели в детерминированно перемешанном порядке (SplitMix64 от состояния NPC), минимум 4 тайла от цели, свободная площадка 3×4 над твёрдой опорой, запрет лавы прямо над опорой, требование стены Подземелья (id 7–9/17–19).
- Константа фиксированного телепорта на 12 тайлов удалена.
- Тесты: `the_dark_caster_casts_three_times_then_blinks` переписан на мир Подземелья (пол + стены) с проверками квадрата, дистанции и опоры; новый `the_dark_caster_does_not_blink_outside_the_dungeon`.
- Проверено: terraria-entities 106+36+… тестов зелёные; workspace-тесты без клиента и тесты клиентской библиотеки зелёные; clippy зелёный. Полный workspace-прогон по-прежнему блокирует запущенная игра (exe занят).
- Ограничения: нет предсказания позиции игрока на 20 тиков, нет проверки actuator, вариант стен не подтверждён.

## 2026-12-22 · M4: Necromancer и Shadow Beam

- Necromancer (оригинальный NPC 283): `NpcType::Necromancer = 140`, 18×40, 300 HP, урон 50, defense 18, KB resist 0.45; `Ai::Necromancer` с телепортом при спавне и каждые 7.5 с, 5 лучей (1.67 с, затем 0.83 с), сброс паттерна при ударе с шансом 50%.
- `ProjectileType::ShadowBeam = 29` (оригинальный projectile 290): hazard 4×4, урон 60, 600 px/s, рикошет по осям от твёрдых тайлов, накладывает `BuffKind::Slow` (id 5; скорость игрока вдвое ниже).
- Спавн: Necromancer добавлен в подземный ростер (гейтинг по Hardmode/Plantera пока не смоделирован).
- Спека: docs/specs/npc_necromancer.md; снаряд внесён в docs/specs/projectiles.md.
- Проверено: `the_necromancer_blinks_then_fires_five_beams`, `the_slow_debuff_halves_move_speed`, серверные `a_necromancer_casts_a_shadow_beam` и `a_shadow_beam_ricochets_off_walls`; workspace-тесты без клиента и клиентская библиотека зелёные; clippy зелёный. Полный workspace-прогон блокирует запущенная игра (exe занят).
- Ограничения: нет предсказания позиции игрока, нет проверки actuator/unsafe-стен; число отскоков луча ограничено только временем жизни.

## 2026-12-22 · M4: Hoplite и Javelin

- Hoplite (оригинальный NPC 481): `NpcType::Hoplite = 141`, 18×40, 70 HP, урон 22, defense 10, KB resist 0.60; `Ai::Hoplite` с остановкой и 100-тиковой анимацией броска (Javelin на 50-м тике), дальность 400 px с линией видимости, стан 0.5 с при ударе.
- `ProjectileType::Javelin = 30` (оригинальный projectile 508): hazard 4×4, урон 18, 480 px/s, разброс ±16 px; конфликт урона 18/36 отмечен в спеке.
- Спавн: Hoplite добавлен в подземный ростер (Marble Cave не смоделирован).
- Спека: docs/specs/npc_hoplite.md; снаряд внесён в docs/specs/projectiles.md.
- Проверено: `the_hoplite_throws_a_javelin_only_in_range`, серверный `a_hoplite_throws_a_javelin`; workspace-тесты без клиента и клиентская библиотека зелёные; clippy зелёный.
- Ограничения: гравитация и пронзание Javelin не реализованы; урон 18 не подтверждён.

## 2026-12-22 · Проверка: полный workspace после закрытия игры

- Окно игры закрыто, exe свободен: `cargo test --workspace` полностью зелёный (все крейты и targets, включая клиентский bin), `cargo clippy --workspace --all-targets -- -D warnings` чистый. Ранее отложенная из-за запущенной игры проверка закрыта.

## 2026-12-22 · M4: Granite Elemental

- Granite Elemental (оригинальный NPC 483): `NpcType::GraniteElemental = 142`, 20×30, 40 HP, урон 24, defense 8, KB resist 0.40; `Ai::GraniteElemental { wander }` — парение без гравитации, плавное преследование (120 px/s + 0.3·расстояние, сглаживание 1/50 за тик), отскок от тайлов ×−0.8 с 0.5 с блуждания.
- `Anim` расширен полями `walk_end` и `flying`; элементаль анимируется кадрами 0–11 по 5 тиков независимо от on_ground (кадр 12 не используется, 13–21 — щит).
- Щит Expert/Master (1/6 при ударе, 120 тиков неуязвимости) не реализован: режимы сложности не смоделированы, в Classic он не включается.
- Спавн: добавлен в подземный ростер (Granite Cave и лимит одного экземпляра не смоделированы).
- Спека: docs/specs/npc_granite_elemental.md.
- Проверено: `the_granite_elemental_floats_toward_its_target`, тесты npc_sprites; полный `cargo test --workspace` зелёный; clippy зелёный.

## 2026-12-22 · M4: Cursed Skull

- Cursed Skull (оригинальный NPC 34): `NpcType::CursedSkull = 143`, 26×28, 40 HP, урон 35, defense 6, KB resist 0.80; `Ai::CursedSkull { timer, dashing }` — полёт сквозь блоки без гравитации, фазы орбиты (2 с) и рывка (0.6 с), дрейф к цели вне 400 px; удержание в границах мира.
- `BuffKind::Cursed` (id 6) добавлен; контакт накладывает его с шансом 1/3 на 4 с. Блокировка использования предметов пока не подключена (нет отдельного item-use входа в движке).
- Спавн: добавлен в подземный ростер.
- Спека: docs/specs/npc_cursed_skull.md.
- Проверено: `the_cursed_skull_dashes_through_blocks` (пересекает стену), полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: AI-числа и тайминги фаз не опубликованы (гипотезы), хитбокс не подтверждён, эффект Cursed не реализован.

## 2026-12-22 · M4: эффект Cursed

- `Player::can_use_items()` возвращает false при активном `BuffKind::Cursed`; клиент блокирует левую кнопку (стрельба, добыча, установка/использование предметов) и установку блоков правой, оставляя движение, двери, сундуки и проводку. Серверной валидации нет.
- Проверено: `cursed_blocks_item_use`; полный `cargo test --workspace` зелёный; clippy зелёный.

## 2026-12-22 · M4: Ice Elemental и Frost Blast

- Ice Elemental (оригинальный NPC 169): `NpcType::IceElemental = 144`, 22×54, 200 HP, урон 55, defense 20, KB resist 0.40; `Ai::IceElemental` — парение в 3 тайлах над землёй, преследование 80 px/s (ускорение 240), стрельба при цели в 600 px и зоне видимости.
- `ProjectileType::FrostBlast = 31` (оригинальный projectile 128): hazard 12×12, урон 90, 240 px/s, без гравитации, останавливается на тайлах, 1/3 шанс Frostburn 6 с.
- `BuffKind::Frostburn` (id 7): урон −3 HP/с (как On Fire, точная скорость не подтверждена).
- Спавн: добавлен в `SNOW_NIGHT` (Hardmode не смоделирован).
- Спека: docs/specs/npc_ice_elemental.md; снаряд внесён в docs/specs/projectiles.md.
- Проверено: `the_ice_elemental_hovers_and_shoots`, серверный `an_ice_elemental_casts_a_frost_blast`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбоксы/скорость/время жизни не подтверждены, pierce не реализован, тайминги стрельбы и анимации гипотетичны.

## 2026-12-22 · M4: Pigron

- Pigron (оригинальные NPC 170/171/180): `NpcType::PigronCorruption/PigronHallow/PigronCrimson = 145/146/147`, 90×66, 210 HP, урон 70, defense 16, KB resist 0.50; общий `Ai::Pigron { phasing, blocked }` — полёт к цели со сглаживанием, отскок от стен, фазирование сквозь блоки после 1.5 с без линии видимости (держится, пока тело пересекает блок).
- Спавн: три варианта в подземном ростере (ледяной биом и Corruption/Crimson/Hallow не смоделированы).
- Тест подземного спавна дополнен текущими id ростера (140–143, 145–147): статический список отставал от таблицы.
- Спека: docs/specs/npc_pigron.md.
- Проверено: `the_pigron_phases_through_blocks`, `underground_spawns_use_the_underground_table`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс не опубликован (90×66 — верхняя граница), тайминги фаз не подтверждены, визуальная прозрачность не воспроизводится.

## 2026-12-22 · M4: Paladin и Paladin's Hammer

- Paladin (оригинальный NPC 290): `NpcType::Paladin = 148`, 34×62, 5000 HP, урон 100, defense 50, KB resist 1.0; `Ai::Paladin` — fighter-ходьба с прыжками, остановка и бросок молота при цели в 600 px и зоне видимости (интервал 2 с).
- `ProjectileType::PaladinsHammer = 32` (оригинальный projectile 300): hazard 38×38, урон 120, 300 px/s, без гравитации (проходит сквозь блоки), 4 с жизни.
- Спавн: Paladin в подземном ростере (post-Plantera гейтинг не смоделирован); список id в тесте спавна дополнен.
- Спека: docs/specs/npc_paladin.md; снаряд внесён в docs/specs/projectiles.md.
- Проверено: `the_paladin_throws_hammers`, серверный `a_paladin_throws_its_hammer`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: тайминги, скорость, гравитация и время жизни молота не подтверждены; хитбокс 34×62 конфликтует с данными о проходе через 3-тайловые коридоры; семантика 12 кадров не подтверждена.

## 2026-12-22 · M4: Bone Lee

- Bone Lee (оригинальный NPC 287): `NpcType::BoneLee = 149`, 40×48, 1000 HP, урон 90, defense 42, KB resist 0.70; `Ai::BoneLee { jump_timer }` через общий `update_fighter` со спекой `BONE_LEE_FIGHTER` (120 px/s против обычных 60, прыжки скелета, открывание дверей).
- Спавн: подземный ростер (post-Plantera гейтинг не смоделирован); список id в тесте спавна дополнен.
- Спека: docs/specs/npc_bone_lee.md.
- Проверено: `bone_lee_is_a_fast_fighter` (за 2 с проходит >150 px), полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: точные скорость/ускорение/прыжок не опубликованы; хитбокс 40×48 предварительный; семантика 16 кадров не подтверждена.

## 2026-12-22 · M4: Giant Shelly

- Giant Shelly (оригинальные NPC 496/497): `NpcType::GiantShelly/GiantShellyOrange = 150/151`, 40×30, 50 HP, урон 16, defense 12, KB resist 0.25.
- `Ai::GiantShelly { phase }` на общих `TortoisePhase`: Walk → Retract (1 с) → Charge (1.5 с) → Recover (1 с); кулдауны 6.67/2.22/1.33 с по дистанции и видимости. При качении defense 24 и урон 24, иначе 12/16; урон отменяет качение.
- `frame_override` отдаёт кадры вращения 5–10 во время качения; ходьба анимируется кадрами 0–3 (добавлен `Anim::bounded`).
- Спавн: оба варианта в подземном ростере (эксклюзивность Crawdad/Shelly/Salamander не смоделирована); список id в тесте спавна дополнен.
- Спека: docs/specs/npc_giant_shelly.md.
- Проверено: `the_giant_shelly_rolls_at_the_target` (качение даёт defense 24 и урон 24, удар сбрасывает), полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: скорости и тайминги кадров не документированы, хитбокс не публикуется, семантика кадров 4–11 частично гипотетична.

## 2026-12-22 · M4: Diabolist и Inferno Bolt

- Diabolist (оригинальные NPC 285/286): `NpcType::DiabolistRed/DiabolistWhite = 152/153`, 18×40; Red 200 HP / урон 50 / def 12 / KB 0.30, White 250 HP / урон 60 / def 10 / KB 0.35.
- `Ai::Diabolist { attack_timer, shots, teleport_timer }`: телепорт при спавне и каждые 6.67 с (общий поиск точки кастера, переименован в `DUNGEON_CASTER_TELEPORT_MIN`), 3 болта с замахом 1.67 с; удар обнуляет таймер телепорта и залп.
- `ProjectileType::InfernoBolt = 33` (оригинальный projectile 291): hazard 12×12, урон 80, 300 px/s, сквозь блоки, On Fire! 8 с, 2.5 с жизни; спрайт-суррогат Projectile_295 (hostile-текстура прозрачна).
- Спавн: оба варианта в подземном ростере (Hardmode/post-Plantera не смоделированы); список id в тесте спавна дополнен.
- Спека: docs/specs/npc_diabolist.md; снаряд внесён в docs/specs/projectiles.md.
- Проверено: `the_diabolist_blinks_and_casts_three_bolts`, серверный `a_diabolist_casts_an_inferno_bolt`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: Inferno Blast (292) не создаётся, скорость/время жизни не подтверждены, семантика 3 кадров не подтверждена.

## 2026-12-22 · M4: Angry Bones

- Angry Bones (оригинальные NPC 31/294/295/296): `NpcType::AngryBones/BigAngryBones/BigMuscleBones/BigHelmetBones = 154–157`, общий `Ai::Skeleton` (fighter с прыжками и дверями), хитбокс 18×40 по конвенции скелетов.
- Статы: 31 → 80/26/8/20%; 294 → 70/34/6/10%; 295 → 70/28/12/30%; 296 → 120/24/14/40%.
- Спавн: четыре варианта в подземном ростере; список id в тесте спавна дополнен.
- Спека: docs/specs/npc_angry_bones.md.
- Проверено: `the_angry_bones_family_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: Short Bones (−13) и Big Boned (−14) не реализованы (отрицательные id и масштаб спрайта), хитбокс и тайминги не подтверждены.

## 2026-12-22 · M4: Desert Spirit и Desert Spirit's Curse

- Desert Spirit (оригинальный NPC 533): `NpcType::DesertSpirit = 158`, 18×40, 220 HP, урон 40, defense 20, KB resist 1.0.
- `Ai::DesertSpirit { attack_timer, shots, teleport_timer }`: телепорт при спавне и каждые 6 с, 5 проклятий (замах 4 с, затем 0.5 с), 2/3 шанс прерывания при ударе.
- `try_teleport`/`teleport_spot` параметризованы флагом `require_dungeon_wall` (true для Dungeon-кастеров, false для Desert Spirit; аргументы сгруппированы под лимит clippy).
- `ProjectileType::DesertCurse = 34` (оригинальный projectile 596): hazard 20×20, 180 px/s, самонаведение на ближайшего игрока, сквозь блоки, без прямого урона; через 3 с взрывается и наносит 60 в радиусе 40 px.
- Спавн: подземный ростер (пустыня/Corruption/Crimson не смоделированы); список id в тесте спавна дополнен.
- Спека: docs/specs/npc_desert_spirit.md; снаряд внесён в docs/specs/projectiles.md.
- Проверено: `the_desert_spirit_blinks_and_casts_curses`, серверный `a_desert_spirit_casts_a_curse`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбоксы, радиус взрыва, скорость и гравитация не подтверждены; сетка кадров проклятия не подтверждена.

## 2026-12-22 · M4: Lamia

- Lamia (оригинальные NPC 528/529): `NpcType::LamiaLight/LamiaDark = 159/160`, 24×44, 350 HP, урон 52, defense 28, KB resist 0.65.
- `Ai::Lamia { jump_timer }` с отдельным `update_lamia`: fighter-ходьба 180 px/s (ускорение 252), прыжки через препятствия и **без открывания дверей** (в оригинале Lamia не открывает двери).
- Спавн: оба варианта в подземном ростере (Underground Desert и Hardmode не смоделированы); список id в тесте спавна дополнен.
- Клиент: `NPC_528/529` (кадр 50×62, idle 0 / ходьба 1–7 / воздух 8), добавлен `Anim::walking`.
- Спека: docs/specs/npc_lamia.md.
- Проверено: `the_lamia_variants_match_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: гравитация и прыжковые константы общие с проектом (не 0.3 px/тик²), смещение спрайта не проверено.

## 2026-12-22 · M4: Ghoul

- Ghoul (оригинальные NPC 524–527): `NpcType::Ghoul/VileGhoul/TaintedGhoul/DreamerGhoul = 161–164`, 30×48, статы 180/50/26, 250/60/30, 220/64/32, 300/54/32; общий `Ai::Skeleton`.
- Контактные дебаффы вариантов: Cursed Inferno 7 с, Ichor 7 с, Confused 14 с.
- `BuffKind::CursedInferno` (id 8, урон −3/с), `BuffKind::Ichor` (id 9, эффект пока не реализован), `BuffKind::Confused` (id 10, инверсия горизонтального управления в `Player::update`).
- Спавн: четыре варианта в подземном ростере (биомы не смоделированы); список id в тесте спавна дополнен.
- Спека: docs/specs/npc_ghoul.md.
- Проверено: `the_ghoul_variants_match_the_original`, `confused_reverses_horizontal_input`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс не опубликован, эффект Ichor не реализован, открывание дверей и веса спавна не подтверждены.

## 2026-12-22 · M4: Meteor Head

- Meteor Head (оригинальный NPC 23): `NpcType::MeteorHead = 165`, 22×22 (датамайн, не подтверждено), 26 HP, урон 40, defense 6, KB resist 0.60; `no_collision = true` + общий `Ai::Flying` (летит сквозь блоки).
- Контактный On Fire! с шансом 1/3 на 7 с (детерминированный `SplitMix64`).
- Спавн: подземный ростер (метеоритный биом не смоделирован); список id в тесте спавна дополнен.
- Спрайт: `NPC_23` (26×28, 2 кадра мерцания пламени).
- Спека: docs/specs/npc_meteor_head.md.
- Проверено: `the_meteor_head_flies_through_blocks`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс не подтверждён, скорости AI не известны, огненный след не реализован.

## 2026-12-22 · M4: Mummy

- Mummy (оригинальные NPC 78/79/80/630): `NpcType::Mummy/DarkMummy/LightMummy/BloodMummy = 166–169`, 18×40, статы 130/50/16, 180/60/18, 200/55/18, 180/60/18; общий `Ai::Skeleton`.
- Контактные дебаффы: Slow 1/8 (15 с); Silenced 1/5 + Darkness 1/4 (два ролла); Confused 1/14 (5 с). `damage_player` переработан на общий `SplitMix64`-ролл.
- `BuffKind::Silenced` (id 11) и `Darkness` (id 12) добавлены (эффекты пока не подключены).
- Спавн: четыре варианта в подземном ростере; список id в тесте спавна дополнен.
- Спека: docs/specs/npc_mummy.md.
- Проверено: `the_mummy_variants_match_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: скорость/ускорение общие, Dark/Blood ×1.5 не реализован, эффекты Silenced/Darkness не реализованы.

## 2026-12-22 · M4: Ice Golem и Frost Beam

- Ice Golem (оригинальный NPC 243): `NpcType::IceGolem = 170`, 60×126, 4000 HP, урон 60, defense 32, KB resist 0.95; `Ai::IceGolem` — fighter с прыжками и дверями, останавливается на земле для выстрела при цели в 700 px и зоне видимости; кулдаун 0.5 + 15·(HP/max HP) с (линейная аппроксимация).
- `ProjectileType::FrostBeam = 35` (оригинальный projectile 257): hazard 8×8, урон 64, 600 px/s, останавливается на тайлах, Chilled 45 с; 20% шанс Frozen на 1 с.
- `BuffKind::Chilled` (id 13) замедляет вдвое, `Frozen` (id 14) блокирует управление.
- Спавн: добавлен в `SNOW_NIGHT` (Hardmode/Blizzard не смоделированы).
- Спека: docs/specs/npc_ice_golem.md; снаряд внесён в docs/specs/projectiles.md.
- Проверено: `the_ice_golem_fires_frost_beams`, серверный `an_ice_golem_fires_a_frost_beam`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс и параметры Frost Beam не подтверждены, Blizzard и лимит одного голема не смоделированы.

## 2026-12-22 · M4: Crawdad

- Crawdad (оригинальные NPC 494/495): `NpcType::Crawdad/CrawdadBlue = 171/172`, 28×22, 50 HP, урон 28, defense 6, KB resist 0.
- `Ai::Crawdad { jump_timer, claw_timer }`: fighter-ходьба 90 px/s + 20-тиковая клешнёвая атака вплотную и на земле (стоит на месте); урон ×1.5 первые 5 тиков, затем 52 (×1.875).
- Спавн: оба варианта в подземном ростере (эксклюзивность тройки не смоделирована); список id в тесте спавна дополнен.
- Спрайты: `NPC_494`/`NPC_495` (8 кадров), ходьба 0–4.
- Спека: docs/specs/npc_crawdad.md.
- Проверено: `the_crawdad_claw_boosts_contact_damage`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: увеличение хитбокса клешни и условие «ниже поверхности/ночью» не реализованы.

## 2026-12-22 · M4: Sand Poacher

- Sand Poacher (оригинальные NPC 530/531): `NpcType::SandPoacher = 173`, 60×40, 320 HP, урон 66, defense 24, KB resist 0.50; `Ai::Climber` (общий с пауками) — лазание по стенам, ходьба без стен.
- Клиент: земная текстура `NPC_530` (64×46, 5 кадров) и стенная `NPC_531` (58×80, 4 кадра) через `wall_sprite`; семантика как у Wall Creeper/Blood Crawler (один вид, два id в оригинале).
- `BuffKind::AcidVenom` (id 15): контакт накладывает 100% на 4 с, урон −4 HP/с (приближение).
- Спавн: подземный ростер (Hardmode/Underground Desert не смоделированы); список id в тесте спавна дополнен.
- Спека: docs/specs/npc_sand_poacher.md.
- Проверено: `the_sand_poacher_poisons_on_contact`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс и веса спавна не подтверждены, точный DPS Acid Venom не подтверждён.

## 2026-12-22 · M4: Sand Elemental и Ancient Storm

- Sand Elemental (оригинальный NPC 541): `NpcType::SandElemental = 174`, 30×76, 5000 HP, урон 40, defense 30, KB resist 0.95; `Ai::SandElemental` — полёт к цели со сглаживанием, скорость 100 + 150·(1 − HP/max), коллизия с тайлами и отскок.
- `ProjectileType::AncientStorm = 36` (оригинальный projectile 657): hazard 10×10, урон 60, неподвижный, 5 с жизни, спрайт 60×60. Атака раз в 4 с создаёт 3 смерча вокруг игрока со случайным разбросом.
- Спавн: добавлен в `DESERT_DAY`/`DESERT_NIGHT` (Hardmode и Sandstorm не смоделированы).
- Спека: docs/specs/npc_sand_elemental.md; снаряд внесён в docs/specs/projectiles.md.
- Проверено: `the_sand_elemental_flies_and_summons_storms`, серверный `a_sand_elemental_summons_ancient_storms`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: тайминги и дальность не подтверждены, урон смерча однократный (i-frames не моделируются), Mark (658) не воспроизводится.

## 2026-12-22 · M4: Ragged Caster и Lost Soul

- Ragged Caster (оригинальные NPC 281/282): `NpcType::RaggedCaster/RaggedCasterOpenCoat = 175/176`, 18×40, 400/450 HP, урон 40/35, defense 20/28, KB resist 0.40/0.50.
- `Ai::RaggedCaster { attack_timer, shots, teleport_timer }`: первый телепорт через 0.67 с, далее каждые 9 с; 9 Lost Soul за цикл (залпы по 3, интервалы 0.33/1.0 с, первый замах 1.67 с); удар → кулдаун 2.33 с и стоп стрельбы.
- `ProjectileType::LostSoul = 37` (оригинальный projectile 293): hazard 12×12, урон 80, 200 px/s, самонаведение (общий код с Desert Curse), сквозь блоки, 2.5 с, Blackout 4 с; визуал из Glow_293 (54×108 × 7).
- `BuffKind::Blackout` (id 16): тип и таймер, эффект освещения не подключён.
- Спавн: оба варианта в подземном ростере; список id в тесте спавна дополнен.
- Спека: docs/specs/npc_ragged_caster.md; снаряд внесён в docs/specs/projectiles.md.
- Проверено: `the_ragged_caster_fires_nine_lost_souls`, серверный `a_ragged_caster_casts_lost_souls`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: скорость Lost Soul не опубликована, Blackout не реализован, противоречие о стене спавна не решено.

## 2026-12-22 · M4: Skeleton Commando и ракета

- Skeleton Commando (оригинальный NPC 293): `NpcType::SkeletonCommando = 177`, 18×40, 400 HP, урон 60, defense 28, KB resist 0.60; fighter-ходьба, на земле при цели в 700 px и зоне видимости останавливается и стреляет (кулдаун 1.5 с, первый выстрел через 0.75 с, удар → 1.25 с).
- `ProjectileType::Rocket = 38` (оригинальный projectile 303): hazard 14×14, 720 px/s, сталкивается с тайлами, без гравитации; взрыв 128×128 наносит 120 всем игрокам в области. Урон принят 120 (вики), IL-число 60 отмечено в спеке.
- Спавн: подземный ростер (post-Plantera не смоделирован); список id в тесте спавна дополнен.
- Спека: docs/specs/npc_skeleton_commando.md; снаряд внесён в docs/specs/projectiles.md.
- Проверено: `the_skeleton_commando_fires_rockets`, серверный `a_skeleton_commando_fires_a_rocket`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: конфликт урона ракеты, On Fire не накладывается, прямое попадание не создаёт взрыв.

## 2026-12-22 · M4: Skeleton Sniper

- Skeleton Sniper (оригинальный NPC 291): `NpcType::SkeletonSniper = 178`, 18×40, 400 HP, урон 60, defense 28, KB resist 0.60.
- Движение вынесено в общий `update_marksman` (Commando и Sniper): fighter-ходьба, остановка и стрельба на земле при цели в радиусе и зоне видимости.
- `Ai::SkeletonSniper`: первый выстрел через 1.67 с, цикл 3.33 с, попадание сбрасывает на 2.17 с.
- `ProjectileType::SniperBullet = 39` (оригинальный projectile 302): hazard 4×4, урон 200, 5280 px/s, без гравитации; коллизия с тайлами считается 8 субшагами за тик (аналог extraUpdates), чтобы не пролетать тонкие стены.
- Уточнено: конфликт урона ракеты Commando (120 vs 60) объясняется множителем ×2 враждебных снарядов в Classic; спека Commando обновлена.
- Спавн: подземный ростер; список id в тесте спавна дополнен.
- Спека: docs/specs/npc_skeleton_sniper.md; снаряд внесён в docs/specs/projectiles.md.
- Проверено: `the_skeleton_sniper_fires`, серверный `a_skeleton_sniper_fires_a_bullet`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: семантика кадров NPC покадрово не подтверждена, тайминги для 1.4.6.2 отдельно не перепроверены.

## 2026-12-22 · M4: Tactical Skeleton

- Tactical Skeleton (оригинальный NPC 292): `NpcType::TacticalSkeleton = 179`, 18×40, 400 HP, урон 60, defense 28, KB resist 0.60.
- `Ai::TacticalSkeleton { jump_timer, attack_timer, aiming }` через общий `update_marksman`: первый веер через 1 с, цикл 2 с, попадание сбрасывает на 1.5 с.
- `ProjectileType::DeadeyeBullet = 40` (оригинальный projectile 180): веер из 4 снарядов под углами ±0.15/±0.05 рад, 900 px/s, урон 100, 4×4, без гравитации, 1.5 с жизни.
- Спавн: подземный ростер; список id в тесте спавна дополнен.
- Спека: docs/specs/npc_tactical_skeleton.md; снаряд внесён в docs/specs/projectiles.md.
- Проверено: `the_tactical_skeleton_fires`, серверный `a_tactical_skeleton_fires_a_fan` (≥4 пуль), полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс NPC не публикуется, углы веера и скорость пуль не опубликованы (гипотезы).

## 2026-12-22 · M4: Antlion Charger

- Antlion Charger (оригинальные NPC 580/508): `NpcType::AntlionCharger/GiantAntlionCharger = 180/181`; 62×28, 80 HP, урон 25, defense 10, KB 0.50 и 80×36, 110 HP, урон 38, defense 16, KB 0.60.
- Общий fighter без открывания дверей вынесен в `update_ground_fighter(spec)` (переименован из `update_lamia`); Lamia и Charger используют разные `FighterSpec` (`LAMIA_FIGHTER`, `CHARGER_FIGHTER`).
- `Ai::AntlionCharger { jump_timer }`: разгон 252 px/s² до 120 px/s, прыжки через препятствия, без дверей.
- Спавн: оба варианта в подземном ростере; список id в тесте спавна дополнен.
- Спрайты: `NPC_580`/`NPC_508`, 6 кадров.
- Спека: docs/specs/npc_antlion_charger.md.
- Проверено: `the_antlion_charger_variants_match_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбоксы и константы рывка не подтверждены, баг сверхскорости не воспроизводится, Sandstorm-спавн не смоделирован.

## 2026-12-22 · M4: Salamander

- Salamander (оригинальные NPC 498–506): `NpcType::Salamander = 182`, 24×44, 65 HP, урон 18, defense 10, KB resist 0.55. Девять оригинальных вариантов отличаются только палитрой, поэтому в проекте один тип с текстурой NPC_498 (внутренний id space свой).
- `Ai::Salamander { jump_timer, attack_timer, fired }`: ходьба через `update_ground_fighter` (без дверей); при цели <190 px и в зоне видимости запускается 70-тиковый цикл, выстрел один на 35-м тике.
- `ProjectileType::PoisonSpit = 41` (оригинальный projectile 572): hazard 10×10, 420 px/s, урон 14, без гравитации, сталкивается с тайлами, шанс 2/3 на Poisoned 3 с. Текстура оригинала полностью прозрачна (рисуется пылью) — в клиенте используется она же, снаряд невидим.
- Спавн: подземный ростер.
- Спрайт NPC: `NPC_498` (11 кадров; ходьба 0–7, воздух 10).
- Спека: docs/specs/npc_salamander.md.
- Проверено: `the_salamander_spits_at_close_targets`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: 8 палитровых вариантов не отдельные типы, кадры плевка и пыль не воспроизводятся.

## 2026-12-22 · M4: Giant Cursed Skull

- Giant Cursed Skull (оригинальный NPC 289): `NpcType::GiantCursedSkull = 183`, 44×44 (оригинальный хитбокс), 400 HP, урон 60, defense 20, KB resist 0.80, `no_collision`.
- `Ai::CursedSkull` расширен полем `attack_timer`; выстрел Shadowflames раз в 2 с отдаётся `take_ranged_attack` только для Giant Cursed Skull (тип проверяется до заимствования AI).
- `ProjectileType::Shadowflame = 42` (оригинальный projectile 299): hazard 6×6, урон 50, 900 px/s, сквозь блоки, накладывает Cursed 4 с. Текстура оригинала прозрачна, визуал невидим.
- Спавн: подземный ростер; список id в тесте спавна дополнен. Спрайт: `NPC_289` (52×64, 6 кадров).
- Спека: docs/specs/npc_giant_cursed_skull.md; снаряд внесён в docs/specs/projectiles.md.
- Проверено: `the_giant_cursed_skull_casts_shadowflames`, серверный `a_giant_cursed_skull_casts_shadowflames`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: AI-тайминги и параметры снаряда не подтверждены, палитровые кадры/Glow_289/Extra_289 не подтверждены, pierce не воспроизводится.

## 2026-12-22 · M4: Basilisk

- Basilisk (оригинальный NPC 532): `NpcType::Basilisk = 184`, 32×31 (оригинальный хитбокс), 270 HP, урон 65, defense 34, KB resist 0.70.
- AI: переиспользован `Ai::AntlionCharger` (заряжающийся наземный fighter без дверей) с `CHARGER_FIGHTER`; константы проекта, не оригинала.
- Спавн: подземный ростер (Hardmode не смоделирован); список id в тесте спавна дополнен.
- Спрайт: `NPC_532` (80×40, 8 кадров).
- Спека: docs/specs/npc_basilisk.md.
- Проверено: `the_basilisk_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: константы рывка не подтверждены, двери не документированы, семантика кадров не проверена.

## 2026-12-22 · M4: Dune Splicer

- Dune Splicer (оригинальные NPC 510/511/512): `NpcType::DuneSplicerHead/Body/Tail = 185/186/187`; голова 46×24, 500 HP, урон 58, defense 18, KB resist 1.0; тело 50×18, урон 54, defense 28; хвост 46×18, урон 50, defense 34. Хитбоксы по видимому контенту (не опубликованы).
- `GameState::add_dune_splicer`: цепочка «голова + 16 тел + хвост» (18 сегментов) через общий `add_worm_chain` с единым пулом HP.
- Спавн: `DuneSplicerHead` в подземном ростере, диспетчер создаёт цепочку; список id в тесте спавна дополнен.
- Спрайты: `NPC_510/511/512`, кадр 50×24, 2 кадра.
- Спека: docs/specs/npc_dune_splicer.md.
- Проверено: `the_dune_splicer_segments_match_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбоксы не опубликованы, константы Worm AI и бонус в бурю не подтверждены, разбиение листов на кадры выведено из альфы.

## 2026-12-22 · M4: Antlion Swarmer

- Antlion Swarmer (оригинальные NPC 581/509): `NpcType::AntlionSwarmer/GiantAntlionSwarmer = 188/189`; 70×36, 60 HP, урон 29, defense 8, KB 0.50 и 100×52, 90 HP, урон 34, defense 12, KB 0.70. Хитбоксы по видимому контенту (не опубликованы).
- AI: общий `Ai::Flying` (полёт к цели, 80 px/s); Flying Fish AI не подтверждён численно.
- Спавн: оба варианта в подземном ростере (биомы и Sandstorm не смоделированы); список id в тесте спавна дополнен.
- Спрайты: `NPC_581`/`NPC_509`, 9 кадров.
- Спека: docs/specs/npc_antlion_swarmer.md.
- Проверено: `the_antlion_swarmer_variants_match_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбоксы не опубликованы, константы AI не подтверждены, послеобраз не воспроизводится.

## 2026-12-22 · M4: Tomb Crawler

- Tomb Crawler (оригинальные NPC 513/514/515): `NpcType::TombCrawlerHead/Body/Tail = 190/191/192`; голова 26×28, 60 HP, урон 18, defense 0; тело 26×20, урон 7, defense 12; хвост 26×20, урон 7, defense 14; KB resist 1.0. Хитбоксы по видимому контенту (не опубликованы).
- `GameState::add_tomb_crawler`: цепочка «голова + 8 тел + хвост» (10 сегментов) через общий `add_worm_chain`.
- Спавн: `TombCrawlerHead` в подземном ростере; список id в тесте спавна дополнен.
- Спрайты: `NPC_513/514/515`, по одному кадру.
- Спека: docs/specs/npc_tomb_crawler.md.
- Проверено: `the_tomb_crawler_segments_match_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбоксы не опубликованы, константы Worm AI и лимит одной особи не смоделированы.

## 2026-12-22 · M4: Derpling

- Derpling (оригинальный NPC 177): `NpcType::Derpling = 193`, 66×62 (хитбокс не опубликован), 300 HP, урон 80, defense 26, KB resist 0.50.
- `Ai::Derpling { jump_timer }`: Herpling-подобный прыгун — высокий прыжок (520 px/s) при касании земли, управление в воздухе к цели (120 px/s, ускорение 252), обычная гравитация и коллизия.
- Спавн: добавлен в `JUNGLE_DAY` (Hardmode не смоделирован; в оригинале только поверхностные джунгли днём).
- Спрайт: `NPC_177` (76×76, 3 кадра; анимация bouncing 0/1/1–2).
- Спека: docs/specs/npc_derpling.md.
- Проверено: `the_derpling_hops_toward_its_target` (прыгает и смещается к цели), полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс не опубликован, константы прыжка не подтверждены, семантика 3 кадров не подтверждена.

## 2026-12-22 · M4: гейтинг Hardmode

- `GameState` получил флаг `hardmode` (по умолчанию false) с `hardmode()`/`set_hardmode()`.
- `requires_hardmode(kind)` — первый проход по спекам (Wraith, Ice Elemental/Golem, Pigron×3, Necromancer, Paladin, Bone Lee, Diabolist×2, Ragged Caster×2, Giant Cursed Skull, Skeleton Commando/Sniper, Tactical Skeleton, Basilisk, Dune Splicer, Desert Spirit, Lamia×2, Ghoul×4, Sand Poacher, Clown, Medusa, World Feeder, Mimic, Corruptor, Giant/Ice Tortoise, Wyvern, Giant Bat/Flying Fox, Derpling).
- `allowed_spawns(table)` фильтрует таблицу до Hardmode (таблица только из Hardmode-врагов сохраняется как есть); `enemy_type()` выбирает из отфильтрованного пула.
- Спека: docs/specs/hardmode_gating.md.
- Проверено: `hardmode_gates_hardmode_enemies`, `underground_spawns_use_the_underground_table` (до Hardmode не спавнится ни один Hardmode-only враг), полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: переключение не привязано к Wall of Flesh (API), список неполон, биомы по-прежнему не моделируются.

## 2026-12-22 · M4: Herpling

- Herpling (оригинальный NPC 174): `NpcType::Herpling = 194`, 52×26 (справочник 1.4.5.6, официально не публикуется), 220 HP, урон 65, defense 26, KB resist 0.70.
- AI: переиспользован `Ai::Derpling` (Herpling AI, стиль 41); константы прыжка упрощены и общие с Derpling.
- Спавн: подземный ростер (Crimson не смоделирован); список id в тесте спавна дополнен.
- Спрайт: `NPC_174` (70×46, 5 кадров; кадр 4 только в Bestiary).
- Спека: docs/specs/npc_herpling.md.
- Проверено: `the_herpling_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: точные константы прыжков Herpling не перенесены, хитбокс не публикуется.

## 2026-12-22 · M4: Moth

- Moth (оригинальный NPC 205): `NpcType::Moth = 195`, 78×64 (хитбокс не документирован), 1000 HP, урон 70, defense 28, KB resist 0.60.
- AI: общий `Ai::Flying` (преследование, 80 px/s); оригинал летает «очень медленно», число не опубликовано.
- Спавн: подземный ростер (Underground Jungle и Hardmode не смоделированы); список id в тесте спавна дополнен.
- Спрайт: `NPC_205` (80×66, 3 кадра маха крыла).
- Спека: docs/specs/npc_moth.md.
- Проверено: `the_moth_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс и параметры Flying AI не подтверждены, семантика кадров и веса спавна не подтверждены.

## 2026-12-22 · M4: Bee

- Bee/Small Bee (оригинальные NPC 210/211): `NpcType::Bee/SmallBee = 196/197`; 16×16, 20 HP, урон 20, defense 5 и 10×10, 10 HP, урон 15, defense 2; KB resist 0.50; общий `Ai::Flying`.
- Контактный Poisoned не добавлен: в Classic его нет (только Expert/Master).
- Спавн: оба варианта в подземном ростере (ульи и Jungle не смоделированы); список id в тесте спавна дополнен.
- Спрайты: `NPC_210`/`NPC_211`, по 4 кадра.
- Спека: docs/specs/npc_bee.md.
- Проверено: `the_bee_variants_match_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбоксы и числа AI не подтверждены, атака врагов и спавн из ульев не смоделированы.

## 2026-12-22 · M4: Black Recluse

- Black Recluse (оригинальные NPC 163/238): `NpcType::BlackRecluse = 198`, 50×20 (земной хитбокс), 350 HP, урон 90, defense 40, KB resist 0.75; `Ai::Climber` (общий с пауками) с земной текстурой `NPC_163` и стенной `NPC_238` через `wall_sprite`.
- Контакт: 10% шанс Acid Venom (4 с).
- Спавн: подземный ростер (Spider Nest и Hardmode не смоделированы); список id в тесте спавна дополнен.
- Спека: docs/specs/npc_black_recluse.md.
- Проверено: `the_black_recluse_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: стенные статы (урон 100, 36×36) не моделируются, Web Spit (Expert) не реализован, скорости Spider AI не подтверждены.

## 2026-12-22 · M4: Jungle Creeper

- Jungle Creeper (оригинальные NPC 236/237): `NpcType::JungleCreeper = 199`, 50×20 (хитбокс не публичен), 400 HP, урон 100, defense 28, KB resist 0.75; `Ai::Climber` с земной текстурой `NPC_236` и стенной `NPC_237` через `wall_sprite`.
- Контакт: 10% шанс Acid Venom (4 с).
- Спавн: подземный ростер (Underground Jungle и Hardmode не смоделированы); список id в тесте спавна дополнен.
- Спека: docs/specs/npc_jungle_creeper.md.
- Проверено: `the_jungle_creeper_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс не публичен, Web Spit (Expert) не реализован, скорости AI и семантика кадров не подтверждены.

## 2026-12-22 · M4: Moss Hornet

- Moss Hornet (оригинальный NPC 176): `NpcType::MossHornet = 200`, 34×32, 220 HP, урон 70, defense 22, KB resist 0.50; AI переиспользован `Ai::Hornet` (общий с Hornet).
- Сервер: жало Hornet/Moss Hornet летит как `ProjectileType::Stinger`; у Moss Hornet урон 60 (у Hornet 12), шанс 1/3 наложить Poisoned на 10 с (уточнение для общего Stinger-пути).
- Спавн: подземный ростер (Underground Jungle и Hardmode не смоделированы); список id в тесте спавна дополнен.
- Спрайт: `NPC_176` (48×47, 2 кадра).
- Спека: docs/specs/npc_moss_hornet.md.
- Проверено: `the_moss_hornet_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: размерные варианты не реализованы, тайминги стрельбы и скорость жала не подтверждены.

## 2026-12-22 · M4: Angry Trapper

- Angry Trapper (оригинальный NPC 175): `NpcType::AngryTrapper = 201`, 40×40 (хитбокс не публикуется), 300 HP, урон 100, defense 30, KB resist 0.75; общий `Ai::Plant` (Plant AI).
- Дальность Plant AI теперь зависит от типа: Angry Trapper 31.2/40.6 тайла (normal/extended) против 15.6/20.3 у Man Eater.
- Клиент: `NPC_175` (3 кадра, пасть ping-pong 0→1→2→1), стебель `Chain14` (ширина 24) вместо общего `Chain4`.
- Спавн: подземный ростер (Jungle и Hardmode не смоделированы); список id в тесте спавна дополнен.
- Спека: docs/specs/npc_angry_trapper.md.
- Проверено: `the_angry_trapper_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс не публикуется, поворот головы вдоль стебля и точные тайминги кадров не подтверждены.

## 2026-12-22 · M4: Arapaima

- Arapaima (оригинальный NPC 157): `NpcType::Arapaima = 202`, 60×24 (хитбокс не опубликован), 200 HP, урон 75, defense 30, KB resist 0; общий `Ai::Swimmer`.
- Спавн: подземный ростер (Jungle, Hardmode и водоёмы не смоделированы); список id в тесте спавна дополнен.
- Спрайт: `NPC_157` (84×28, 6 кадров плавания).
- Спека: docs/specs/npc_arapaima.md.
- Проверено: `the_arapaima_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс не опубликован, параметры Swimming AI не подтверждены, прыжок из воды отдельно не реализован.

## 2026-12-22 · M4: Goldfish

- Goldfish (оригинальные NPC 55/57/465): `NpcType::Goldfish/CorruptGoldfish/ViciousGoldfish = 203/204/205`, 26×22 (хитбоксы не опубликованы), 5 HP/0 урона, 100/30/6, 110/31/7; общий `Ai::Swimmer`.
- Walker- (230) и Gold-варианты (592/593) не реализованы; Hallow-варианта в оригинале нет.
- Спавн: все три в подземном ростере (вода и биомы не смоделированы); список id в тесте спавна дополнен.
- Спрайты: `NPC_55/57/465` (38×28, 6 кадров).
- Спека: docs/specs/npc_goldfish.md.
- Проверено: `the_goldfish_variants_match_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: walker/gold-варианты не реализованы, flop и дождевая конверсия приближены общим Swimmer, хитбоксы не опубликованы.

## 2026-12-22 · M4: Rune Wizard

- Rune Wizard (оригинальный NPC 172): `NpcType::RuneWizard = 206`, 34×56 (хитбокс не публикуется), 600 HP, урон 200, defense 30, KB resist 0.70.
- `Ai::RuneWizard { attack_timer, shots, teleport_timer }`: первый телепорт через 2.5 с, далее каждые 10.83 с (общий поиск точки кастера без требования dungeon-стены), 6 Rune Blast с замахом 1.25 с; удар прерывает и ставит 3.33 с.
- `ProjectileType::RuneBlast = 43` (оригинальный projectile 129): hazard 14×14, урон 80, 300 px/s, сквозь блоки, без дебаффа.
- Спавн: подземный ростер (Cavern-глубина и редкость 1/400 не смоделированы); список id в тесте спавна дополнен.
- Спрайты: `NPC_172` (40×70, 3 кадра), `Projectile_129` (16×16).
- Спека: docs/specs/npc_rune_wizard.md; снаряд внесён в docs/specs/projectiles.md.
- Проверено: `the_rune_wizard_blinks_and_casts_six_blasts`, серверный `a_rune_wizard_casts_a_rune_blast`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс NPC, скорость/время жизни/дебафф Rune Blast и семантика кадров не подтверждены.

## 2026-12-22 · M4: Tim

- Tim (оригинальный NPC 45): `NpcType::Tim = 207`, 34×56 (хитбокс не публикуется), 200 HP, урон 20, defense 4, KB resist 0.40.
- `Ai::Tim { attack_timer, shots, teleport_timer }`: первый телепорт через 2.5 с, далее каждые 10.83 с, 3 Chaos Ball с замахом 1.67 с; удар прерывает и ставит 4.17 с.
- Сервер: Tim стреляет уже существующим `ProjectileType::ChaosBall` (360 px/s, сквозь блоки), урон 20.
- Спавн: подземный ростер (Cavern-глубина, редкость 1/400 и буст от Gem Robe не смоделированы); список id в тесте спавна дополнен.
- Спрайт: `NPC_45` (40×70, 3 кадра; альфа-силуэт общий с Rune Wizard).
- Спека: docs/specs/npc_tim.md.
- Проверено: `tim_blinks_and_casts_three_chaos_balls`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс не публикуется, время жизни Chaos Ball не подтверждено, семантика кадров не подтверждена.

## 2026-12-22 · M4: Pufferfish

- Pufferfish (оригинальный NPC 688): `NpcType::Pufferfish = 208`, 32×16 (оригинальный хитбокс), 5 HP, урон 0, defense 0, KB resist 0.50; общий `Ai::Swimmer`.
- Спавн: подземный ростер (Ocean и вода не смоделированы); список id в тесте спавна дополнен.
- Спрайт: `NPC_688` (46×42, 6 кадров: 0–3 плавание, 4–5 надувание).
- Спека: docs/specs/npc_pufferfish.md.
- Проверено: `the_pufferfish_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: надувание/всплытие не реализованы, семантика кадров и веса спавна не подтверждены.

## 2026-12-22 · M4: Angler Fish

- Angler Fish (оригинальный NPC 102): `NpcType::AnglerFish = 209`, 38×24 (хитбокс не опубликован), 90 HP, урон 80, defense 22, KB resist 0; общий `Ai::Swimmer`.
- Контакт: шанс 1/5 наложить `BuffKind::Bleeding` (id 17) на 45 с.
- `BuffKind::Bleeding`: блокирует естественную регенерацию (Regeneration и регенерация от аксессуаров), пока активен; проверено тестом `bleeding_blocks_regeneration`.
- Спавн: подземный ростер (вода, Cavern и Jungle не смоделированы); список id в тесте спавна дополнен.
- Спрайт: `NPC_102` (48×28, 6 кадров).
- Спека: docs/specs/npc_angler_fish.md.
- Проверено: `the_angler_fish_matches_the_original`, `bleeding_blocks_regeneration`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс не опубликован, скорость относительно Piranha не подтверждена (общая скорость Swimmer), тайминг кадров не подтверждён.

## 2026-12-22 · M4: Pink Jellyfish

- Pink Jellyfish (оригинальный NPC 64): `NpcType::PinkJellyfish = 210`, 26×26 (оригинальный хитбокс), 70 HP, урон 30, defense 6, KB resist 0; общий `Npc::jellyfish`/`Ai::Jellyfish`.
- Электризация (Expert+) не реализована (моделируется Classic); контактного дебаффа у Pink нет.
- Спавн: подземный ростер (Ocean и вода не смоделированы); список id в тесте спавна дополнен.
- Спрайт: `NPC_64` (56×46, 7 кадров: 0–3 плавание, 4–6 электризация).
- Спека: docs/specs/npc_pink_jellyfish.md.
- Проверено: `the_pink_jellyfish_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: электризация/свет не реализованы, веса спавна не подтверждены, вертикальное дублирование строк текстуры не выяснено.

## 2026-12-22 · M4: Fungo Fish

- Fungo Fish (оригинальный NPC 256): `NpcType::FungoFish = 211`, 26×26 (хитбокс не подтверждён), 140 HP, урон 90, defense 20, KB resist 0; общий `Npc::jellyfish`/`Ai::Jellyfish`.
- Не электризуется (единственное исключение среди медуз) — в проекте электризация не моделируется, отдельного кода не потребовалось.
- Спавн: подземный ростер (Glowing Mushroom biome и вода не смоделированы); список id в тесте спавна дополнен.
- Спрайт: `NPC_256` (34×43, 4 кадра пульсации).
- Спека: docs/specs/npc_fungo_fish.md.
- Проверено: `the_fungo_fish_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс, скорость рывка, свет и веса спавна не подтверждены.

## 2026-12-22 · M4: Blood Jelly

- Blood Jelly (оригинальный NPC 242): `NpcType::BloodJelly = 212`, 26×26 (хитбокс не опубликован), 150 HP, урон 75, defense 20, KB resist 0; общий `Npc::jellyfish`/`Ai::Jellyfish`.
- Электризация не моделируется (Classic); Monster Meat не добавлен (item id не заведён).
- Спавн: подземный ростер (Crimson и вода не смоделированы); список id в тесте спавна дополнен.
- Спрайт: `NPC_242` (50×56, 7 кадров: 0–3 пульсация, 4–6 электризация).
- Спека: docs/specs/npc_blood_jelly.md.
- Проверено: `the_blood_jelly_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс, скорость рывка, свет и строка монет не подтверждены.

## 2026-12-22 · M4: Orca

- Orca (оригинальный NPC 692): `NpcType::Orca = 213`, 120×44 (хитбокс не опубликован), 400 HP, урон 50, defense 20, KB resist 0.30; общий `Ai::Swimmer`.
- Спавн: подземный ростер (Ocean и вода не смоделированы); список id в тесте спавна дополнен. Заметка «Orca не добавлена» в спеке Shark обновлена.
- Спрайт: `NPC_692` (136×62, 16 кадров).
- Спека: docs/specs/npc_orca.md.
- Проверено: `the_orca_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс не опубликован, параметры Swimming AI не документированы, поведение вне воды не описано.

## 2026-12-22 · M4: Demon

- Demon (оригинальный NPC 62): `NpcType::Demon = 214`, 60×48 (хитбокс не опубликован), 120 HP, урон 32, defense 8, KB resist 0.20.
- `Ai::Demon { timer, attack_timer, aiming }`: движение Bat AI через общий `update_bat`, залп при цели в 700 px и зоне видимости раз в 3 с.
- `ProjectileType::DemonSickle = 44` (оригинальный projectile 44): 4 серпа под углами ±0.3/±0.1 рад, 300 px/s, урон 42, шанс 1/3 на Darkness 15 с, останавливается на блоках.
- Спавн: подземный ростер (Underworld не смоделирован); список id в тесте спавна дополнен.
- Спрайты: `NPC_62` (86×62, 5 кадров), `Projectile_44` (48×48, вращение по скорости).
- Спека: docs/specs/npc_demon.md; снаряд внесён в docs/specs/projectiles.md.
- Проверено: `the_demon_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс, тайминги залпов и параметры серпа не подтверждены, Voodoo Demon не реализован.

## 2026-12-23 · M4: Voodoo Demon

- Voodoo Demon (оригинальный NPC 66): `NpcType::VoodooDemon = 215`, 60×48, 140 HP, урон 32, defense 8, KB resist 0.20; тот же `Ai::Demon` (Bat AI + залп Demon Sickle), что у Demon.
- Данные взяты из отчёта субагента по Demon (тот же research), новый research не требовался.
- Guide Voodoo Doll не добавлен (item id не заведён в проекте); спека Demon обновлена.
- Спавн: подземный ростер; список id в тесте спавна дополнен. Спрайт: `NPC_66` (86×88, 5 кадров).
- Проверено: `the_voodoo_demon_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс не опубликован, дроп куклы не реализован.

## 2026-12-23 · M4: Red Devil

- Red Devil (оригинальный NPC 156): `NpcType::RedDevil = 216`, 28×48 (справочник), 600 HP, урон 50, defense 40, KB resist 0.50.
- `Ai::RedDevil { timer, attack_timer, shots, aiming }`: Bat AI через общий `update_bat`, залп из 5 трезубцев с интервалом 0.33 с и циклом 6 с после залпа.
- `ProjectileType::UnholyTrident = 45` (оригинальный projectile 115): hazard 16×16, 365 px/s, урон 160, без гравитации, сталкивается с тайлами, 5 с жизни.
- Спавн: подземный ростер; список id в тесте спавна дополнен.
- Спрайты: `NPC_156` (104×100, 5 кадров), `Projectile_115` (48×48, поворот +45°).
- Спека: docs/specs/npc_red_devil.md; снаряд внесён в docs/specs/projectiles.md.
- Проверено: `the_red_devil_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: разгон трезубца приближён постоянной скоростью, тайминги захватом не проверены.

## 2026-12-23 · M4: Hellbat

- Hellbat (оригинальный NPC 60): `NpcType::Hellbat = 217`, 22×18 (справочник), 46 HP, урон 35, defense 8, KB resist 0.20; общий `Ai::Bat`.
- Спавн: подземный ростер (Underworld не смоделирован); список id в тесте спавна дополнен.
- Спрайт: `NPC_60` (44×32, 5 кадров; используются 0–3).
- Спека: docs/specs/npc_hellbat.md.
- Проверено: `the_hellbat_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: точные скорости Bat AI не измерены, offset хитбокса не проверен, шанс баннера не подтверждён.

## 2026-12-23 · M4: Spiked Jungle Slime

- Spiked Jungle Slime (оригинальный NPC 204): `NpcType::SpikedJungleSlime = 218`, 24×18 (оригинальный хитбокс), 65 HP, урон 28, defense 8, KB resist 0.
- `Ai::SpikedSlime { jump_timer, attack_timer, aiming }`: движение через общий `update_slime`, стрельба при цели <400 px, на земле и в зоне видимости; кулдаун 65 тиков.
- `ProjectileType::JungleSpike = 46` (оригинальный projectile 176): hazard 6×6, 420 px/s, урон 26, сталкивается с тайлами; Poisoned 2/8 на 20 с, 3/8 на 5 с, иначе ничего.
- Спавн: подземный ростер; список id в тесте спавна дополнен. Спрайты: `NPC_204` (2 кадра), `Projectile_176` (10×20).
- Спека: docs/specs/npc_spiked_jungle_slime.md; снаряд внесён в docs/specs/projectiles.md.
- Проверено: `the_spiked_jungle_slime_shoots_spikes`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: гравитация шипа не подтверждена, Expert-веер не реализован, семантика кадров не подтверждена.

## 2026-12-23 · M4: Hardmode включается победой над Wall of Flesh

- В серверном тике при обработке погибшего NPC: если это Wall of Flesh (NPC 50), `hardmode` становится true. Ранее флаг ставился только через API.
- Тест `killing_the_wall_of_flesh_enters_hardmode`: мёртвый босс добавляется в мир, тик включает Hardmode.
- Спека docs/specs/hardmode_gating.md обновлена (переключение привязано к боссу).
- Проверено: полный `cargo test --workspace` зелёный, clippy зелёный.

## 2026-12-23 · M4: Lava Bat

- Lava Bat (оригинальный NPC 151): `NpcType::LavaBat = 219`, 22×18 (хитбокс не публикуется), 160 HP, урон 50, defense 16, KB resist 0.40; общий `Ai::Bat`.
- `requires_hardmode(LavaBat)` = true (список Hardmode-врагов дополнен).
- Спавн: подземный ростер (Underworld не смоделирован); список id в тесте спавна дополнен.
- Спрайт: `NPC_151` (52×48, 4 кадра).
- Спека: docs/specs/npc_lava_bat.md.
- Проверено: `the_lava_bat_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс не документирован, трактовка KB resist не унифицирована, условие «после механического босса» не моделируется.

## 2026-12-23 · M4: Ice Bat

- Ice Bat (оригинальный NPC 150): `NpcType::IceBat = 220`, 22×18 (хитбокс не публикуется), 30 HP, урон 18, defense 6, KB resist 0.20; общий `Ai::Bat`.
- Контакт: 50% Chilled (15 с) и отдельный ролл 1/35 на Frozen (1 с).
- Спавн: подземный ростер (Snow biome не смоделирован); список id в тесте спавна дополнен.
- Спрайт: `NPC_150` (52×48, 4 кадра; альфа совпадает с Lava Bat).
- Спека: docs/specs/npc_ice_bat.md.
- Проверено: `the_ice_bat_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс не публикуется, точный вес спавна и свет не подтверждены, семантика кадров не доказана.

## 2026-12-23 · M4: Jungle Bat

- Jungle Bat (оригинальный NPC 51): `NpcType::JungleBat = 221`, 22×18 (хитбокс не публикуется), 34 HP, урон 20, defense 4, KB resist 0.20; общий `Ai::Bat`.
- Feral Bite не добавлен (только Expert; проект моделирует Classic).
- Спавн: добавлен в `JUNGLE_DAY` и `JUNGLE_NIGHT` (длина таблиц увеличена).
- Спрайт: `NPC_51` (44×32, 5 кадров; кадр 4 не используется).
- Спека: docs/specs/npc_jungle_bat.md.
- Проверено: `the_jungle_bat_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс не публикуется, веса спавна и темп анимации не подтверждены.

## 2026-12-23 · M4: Spore Bat

- Spore Bat (оригинальный NPC 634): `NpcType::SporeBat = 222`, 22×18 (хитбокс не публикуется), 16 HP, урон 13, defense 2, KB resist 0.20; общий `Ai::Bat`.
- Feral Bite не добавлен (только Expert/Master).
- Спавн: подземный ростер (Glowing Mushroom не смоделирован); список id в тесте спавна дополнен.
- Спрайт: `NPC_634` (44×32, 5 кадров; альфа не совпадает с Cave/Jungle Bat).
- Спека: docs/specs/npc_spore_bat.md.
- Проверено: `the_spore_bat_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс не публикуется, свет и веса спавна не подтверждены, темп кадров не измерен.

## 2026-12-23 · M4: Undead Miner

- Undead Miner (оригинальный NPC 44): `NpcType::UndeadMiner = 223`, 18×40 (хитбокс не опубликован), 70 HP, урон 22, defense 9, KB resist 0.50; общий `Ai::Skeleton`.
- Свет от Mining Helmet не реализован.
- Спавн: подземный ростер; список id в тесте спавна дополнен.
- Спрайт: `NPC_44` (40×56, 15 кадров).
- Спека: docs/specs/npc_undead_miner.md.
- Проверено: `the_undead_miner_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс не опубликован, скорость/прыжок и тайминг кадров не подтверждены, свет не реализован.

## 2026-12-23 · M4: Werewolf

- Werewolf (оригинальный NPC 104): `NpcType::Werewolf = 224`, 38×52 (хитбокс не опубликован), 350 HP, урон 70, defense 38, KB resist 0.60; общий `Ai::Skeleton` (fighter с дверями).
- Контакт: шанс 1/5 наложить Bleeding (45 с); матч в `damage_player` объединён с Angler Fish.
- Спавн: добавлен в `FOREST_NIGHT`, `requires_hardmode(Werewolf)` = true; фаза луны не моделируется.
- Спрайт: `NPC_104` (40×56, 16 кадров).
- Спека: docs/specs/npc_werewolf.md.
- Проверено: `the_werewolf_matches_the_original`, полный `cargo test --workspace` зелёный (exit 0 по логу в файле), clippy зелёный.
- Ограничения: хитбокс не опубликован, ускорение/прыжок/выпад не подтверждены, полнолуние не моделируется.

## 2026-12-23 · M4: Possessed Armor

- Possessed Armor (оригинальный NPC 140): `NpcType::PossessedArmor = 225`, 32×48 (хитбокс не опубликован), 260 HP, урон 55, defense 28, KB resist 0.60; общий `Ai::Skeleton` (fighter с дверями).
- Спавн: добавлен в `FOREST_NIGHT` и подземный ростер, `requires_hardmode(PossessedArmor)` = true; список id в тесте спавна дополнен.
- Спрайт: `NPC_140` (40×56, 15 кадров).
- Спека: docs/specs/npc_possessed_armor.md.
- Проверено: `the_possessed_armor_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс не опубликован, тайминги для NPC отдельно не измерены, веса спавна не опубликованы.

## 2026-12-23 · M4: Armored Skeleton

- Armored Skeleton (оригинальный NPC 77): `NpcType::ArmoredSkeleton = 226`, 18×40 (конвенция скелетов), 260 HP, урон 40, defense 28, KB resist 0.60; общий `Ai::Skeleton`.
- Контакт: шанс 1/6 наложить `BuffKind::BrokenArmor` (id 18) на 120 с; эффект реализован в расчёте урона игрока (защита вдвое).
- Спавн: подземный ростер, `requires_hardmode(ArmoredSkeleton)` = true; список id в тесте спавна дополнен.
- Спрайт: `NPC_77` (40×56, 15 кадров).
- Спека: docs/specs/npc_armored_skeleton.md.
- Проверено: `the_armored_skeleton_matches_the_original`, `broken_armor_roundtrips`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс не опубликован, тайминги дверей не опубликованы, Heavy Skeleton (−15) не реализован.

## 2026-12-23 · M4: Wandering Eye

- Wandering Eye (оригинальный NPC 133): `NpcType::WanderingEye = 227`, 46×32 (хитбокс не опубликован), 300 HP, урон 40, defense 20, KB resist 0.20; общий `Ai::Flying` (Demon Eye AI).
- Вторая форма: `frame_override` отдаёт кадр 2 при жизни < 50% (ускорение второй формы не реализовано).
- Спавн: добавлен в `FOREST_NIGHT`, `requires_hardmode(WanderingEye)` = true.
- Спрайт: `NPC_133` (56×44, 4 кадра: 0–1 первая форма, 2–3 рот).
- Спека: docs/specs/npc_wandering_eye.md.
- Проверено: `the_wandering_eye_matches_the_original` (включая смену формы), полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс и AI-константы не опубликованы, ускорение второй формы не реализовано.

## 2026-12-23 · M4: Blood Squid

- Blood Squid (оригинальный NPC 619): `NpcType::BloodSquid = 228`, 40×60 (хитбокс не публичен), 750 HP, урон 60, defense 16, KB resist 1.0.
- `Ai::BloodSquid { attack_timer, aiming }`: Flying AI через общий `update_flying`, Blood Shot раз в 2 с при цели в 25 тайлах и зоне видимости; попадание уменьшает таймер на 0.17 с.
- `ProjectileType::BloodShot = 47` (оригинальный projectile 811): hazard 12×12, 300 px/s, урон 70, сталкивается с тайлами.
- Спавн не добавлен: в оригинале Blood Squid не спавнится естественно (призывается Dreadnautilus, которого пока нет).
- Спрайты: `NPC_619` (48×74, 6 кадров), `Projectile_811` (72×72).
- Спека: docs/specs/npc_blood_squid.md; снаряд внесён в docs/specs/projectiles.md.
- Проверено: `the_blood_squid_shoots_blood`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс и параметры снаряда не публичны, семантика кадров не подтверждена, Dreadnautilus не реализован.

## 2026-12-23 · M4: Blood Feeder

- Blood Feeder (оригинальный NPC 241): `NpcType::BloodFeeder = 229`, 32×24 (хитбокс не публичен), 150 HP, урон 50, defense 20, KB resist 0; общий `Ai::Swimmer`.
- Спавн: подземный ростер, `requires_hardmode(BloodFeeder)` = true; список id в тесте спавна дополнен.
- Спрайт: `NPC_241` (36×30, 6 кадров; кадры 0 и 2 идентичны).
- Спека: docs/specs/npc_blood_feeder.md.
- Проверено: `the_blood_feeder_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс не публичен, параметры Swimming AI не подтверждены, семантика кадров 4–5 не подтверждена.

## 2026-12-23 · M4: Nailhead

- Nailhead (оригинальный NPC 463): `NpcType::Nailhead = 230`, 18×40 (сторонний источник), 4000 HP, урон 100, defense 34, KB resist 0.90.
- `Ai::Nailhead { jump_timer, shots, attack_timer }`: медленная fighter-ходьба, при ударе с шансом 1/3 очередь 3–5 гвоздей (SplitMix64 от id/позиции/жизни), залп раз в 0.5 с.
- `ProjectileType::Nail = 48` (оригинальный projectile 498): hazard 6×6, 420 px/s, урон 30, сталкивается с тайлами, 3 с; по 3 гвоздя на залп с разбросом ±0.25 рад.
- Спавн: добавлен в `SOLAR_ECLIPSE`, `requires_hardmode(Nailhead)` = true; спрайты `NPC_463` (16 кадров), `Projectile_498` (6×14).
- Спека: docs/specs/npc_nailhead.md; снаряд внесён в docs/specs/projectiles.md.
- Проверено: `the_nailhead_shoots_nails_when_hit`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбоксы не публикуются, скорость и разброс гвоздей не подтверждены, гравитация приближена.

## 2026-12-23 · M4: Psycho

- Psycho (оригинальный NPC 466): `NpcType::Psycho = 231`, 18×40, 550 HP, урон 70, defense 40, KB resist 0.50.
- AI: общий `Ai::AntlionCharger` через `update_ground_fighter` (без дверей); стелс и отдельный хитбокс ножа (+75% урона) не реализованы.
- Спавн: добавлен в `SOLAR_ECLIPSE`, `requires_hardmode(Psycho)` = true; лимит «один экземпляр» не смоделирован.
- Спрайт: `NPC_466` (64×46, 18 кадров).
- Спека: docs/specs/npc_psycho.md.
- Проверено: `the_psycho_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: стелс, хитбокс ножа и точные константы AI не реализованы/не подтверждены.

## 2026-12-23 · M4: Reaper

- Reaper (оригинальный NPC 253): `NpcType::Reaper = 232`, 24×44 (сторонний источник), 700 HP, урон 80, defense 22, KB resist 0.40, `no_collision`.
- AI: общий `Ai::Wraith` (Hovering AI: парит над блоками, проходит сквозь них); скорость Wraith 120 px/s вместо оригинальных 240 px/s для Reaper.
- Спавн: добавлен в `SOLAR_ECLIPSE`, `requires_hardmode(Reaper)` = true; гейт «все три мех-босса» не смоделирован.
- Спрайт: `NPC_253` (34×78, 3 кадра).
- Спека: docs/specs/npc_reaper.md.
- Проверено: `the_reaper_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс не подтверждён, скорость не воспроизведена, тайминг кадров не подтверждён.

## 2026-12-23 · M4: Butcher

- Butcher (оригинальный NPC 460): `NpcType::Butcher = 233`, 18×40, 700 HP, урон 70, defense 30, KB resist 0.75.
- `Ai::Butcher { jump_timer }`: `update_fighter` с динамической спекой, `max_speed = 180 + 180·(1 − HP/max)` px/s (потолок скорости растёт по мере потери HP).
- Бонус бензопилы (+35%) и удар через 1-тайловую стену не реализованы.
- Спавн: добавлен в `SOLAR_ECLIPSE`, `requires_hardmode(Butcher)` = true.
- Спрайт: `NPC_460` (48×52, 16 кадров).
- Спека: docs/specs/npc_butcher.md.
- Проверено: `the_butcher_matches_the_original`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: точные константы AI и хитбокс бензопилы не публикуются, семантика кадров не подтверждена.

## 2026-12-23 · M4: Deadly Sphere

- Deadly Sphere (оригинальный NPC 467): `NpcType::DeadlySphere = 234`, 34×34 (хитбокс не публикуется), 350 HP, урон 100, defense 80, KB resist 0.30.
- `Ai::DeadlySphere { timer, dashing }`: фаза сближения сквозь блоки (100 px/s) и фаза рывка с коллизией тайлов (400 px/s, 0.5 с), переключение при дистанции <150 px, пауза 1.5 с; `no_collision` следует фазе.
- Спавн: добавлен в `SOLAR_ECLIPSE`, `requires_hardmode(DeadlySphere)` = true.
- Спрайт: `NPC_467` (46×46, 13 кадров; лист 46×598, 2×2-дублирование пикселей — измерено по `NPC_467.xnb`).
- Спека: docs/specs/npc_deadly_sphere.md.
- Проверено: `the_deadly_sphere_dashes_with_collision` (фаза сближения без коллизии сменяется рывком с коллизией), полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: хитбокс и AI-константы не публикуются, анимация не подтверждена.

## 2026-12-23 · M4: Dr. Man Fly

- Dr. Man Fly (оригинальный NPC 468, не 463): `NpcType::DrManFly = 235`, 18×40 (данные вики-модуля), 500 HP, урон 65, defense 24, KB resist 0.40.
- `Ai::DrManFly { jump_timer, attack_timer, aiming }`: медленный fighter (70 px/s); при цели в радиусе 400 px и прямой видимости останавливается, по таймеру 2 с бросает флакон.
- Снаряды: `ProjectileType::Flask` (гравитация 720 px/s², урон 100) при попадании в игрока, тайл или по истечении оставляет `ProjectileType::ToxicGas` (48×48, 2 с, урон 60).
- Спавн: добавлен в `SOLAR_ECLIPSE`, `requires_hardmode(DrManFly)` = true.
- Спрайты: `NPC_468` (40×52, 20 кадров; лист 40×1040, 2×2-дублирование), Flask `Projectile_501` (14×14), газ `Projectile_510` (18×18, гипотеза).
- Спека: docs/specs/npc_dr_man_fly.md.
- Проверено: `dr_man_fly_lobs_a_flask_and_plants_while_aiming`, полный `cargo test --workspace` зелёный, clippy зелёный.
- Ограничения: тайминги, скорость снаряда и урон газа не публикуются (проектные значения), id облака и дебафф не подтверждены.

## 2026-12-23 · M4: The Possessed

- The Possessed (оригинальный NPC 469): `NpcType::Possessed = 236`, 18×40 (провизорно, хитбокс не публикуется), 600 HP, урон 68, defense 28, KB resist 0.55.
- AI: общий `Ai::Climber` (Fighter AI на земле, лазание по фоновым стенам, как у пауков); для неё используется `POSSESSED_FIGHTER` (200 px/s), остальные climber'ы сохраняют `CLIMBER_FIGHTER`.
- Спавн: добавлена в `SOLAR_ECLIPSE`, `requires_hardmode(Possessed)` = true; гейт по mechanical bosses не смоделирован.
- Спрайт: `NPC_469` (52×60, 12 кадров; лист 52×720, 2×2-дублирование пикселей).
- Спека: docs/specs/npc_the_possessed.md.
- Проверено: `the_possessed_matches_the_original_and_climbs_walls`, полный `cargo test --workspace` зелёный (888 тестов), clippy зелёный.
- Ограничения: хитбокс не публикуется, скорости вторичны, семантика кадров не подтверждена, иммунитет к knockback на стене не реализован.

## 2026-12-23 · M4: Eyezor

- Eyezor (оригинальный NPC 251): `NpcType::Eyezor = 237`, 18×40 (вторичные данные), 1000 HP, урон 50, defense 30, KB resist 0.70.
- `Ai::Eyezor { jump_timer, attack_timer, aiming }`: fighter с `max_speed = 60 + 120·(1 − HP/max)` px/s (5→15 mph); стреляет Eye Laser (Projectile 83) при цели в радиусе 700 px, прямой видимости и `|vy| < 1`.
- Кулдаун `0.25 + 15.5·HP/max` с как приближение среднего случайного диапазона 1.25–30.23 с, сокращающегося с уроном.
- Снаряд: hazard `ProjectileType::EyeLaser` (уже существовал), урон 60, 480 px/s (проектное значение), хитбокс 6×6.
- Спавн: добавлен в `SOLAR_ECLIPSE`, `requires_hardmode(Eyezor)` = true.
- Спрайт: `NPC_251` (34×48, 3 кадра; лист 34×144).
- Спека: docs/specs/npc_eyezor.md.
- Проверено: `eyezor_matches_the_original_and_fires_a_laser`, полный `cargo test --workspace` зелёный (889 тестов), clippy зелёный.
- Ограничения: скорость лазера не публикуется, кулдаун детерминированный, семантика кадров не подтверждена.

## 2026-12-23 · M4: Fritz

- Fritz (оригинальный NPC 462): `NpcType::Fritz = 238`, 18×30 (провизорно, хитбокс не публикуется), 270 HP, урон 70, defense 14, KB resist 0.30.
- `Ai::Fritz { jump_timer }`: `update_ground_fighter` со спекой `FRITZ_FIGHTER` (240 px/s = 20 mph, ускорение 400); прыгает в игрока, снарядов нет.
- Спавн: добавлен в `SOLAR_ECLIPSE`, `requires_hardmode(Fritz)` = true.
- Спрайт: `NPC_462` (34×38, 9 кадров; лист 34×342, 2×2-дублирование).
- Спека: docs/specs/npc_fritz.md.
- Проверено: `fritz_matches_the_original_and_runs_fast`, полный `cargo test --workspace` зелёный (890 тестов), clippy зелёный.
- Ограничения: хитбокс не публикуется, скорость вторична, семантика кадров не подтверждена.

## 2026-12-23 · M4: Creature from the Deep

- Creature from the Deep (оригинальный NPC 461): `NpcType::CreatureFromTheDeep = 239`, 18×40 (провизорно, хитбокс не публикуется), 400 HP, урон 60, defense 22, KB resist 0.60 (вторичные источники дают 0.70).
- `Ai::DeepCreature { jump_timer }`: в воде плывёт к цели со скоростью 312 px/s (≈26 mph); на земле `update_ground_fighter` с `DEEP_FIGHTER` (120 px/s ≈ 10 mph).
- Спавн: добавлен в `SOLAR_ECLIPSE`, `requires_hardmode(CreatureFromTheDeep)` = true.
- Спрайт: `NPC_461` (46×50, 21 кадр; лист 46×1050, 2×2-дублирование).
- Спека: docs/specs/npc_creature_from_the_deep.md.
- Проверено: `the_creature_from_the_deep_swims_and_walks`, полный `cargo test --workspace` зелёный (891 тест), clippy зелёный.
- Ограничения: хитбокс не публикуется, KB resist расходится, иммунитет к knockback в воде не реализован, семантика кадров не подтверждена.
- Ростер Solar Eclipse полностью покрыт: Mothron, Vampire, Frankenstein, Swamp Thing, Nailhead, Psycho, Reaper, Butcher, Deadly Sphere, Dr. Man Fly, The Possessed, Eyezor, Fritz, Creature from the Deep.

## 2026-12-23 · M4: Blue Armored Bones

- Blue Armored Bones (оригинальный NPC 273): `NpcType::BlueArmoredBones = 240`, 18×40 (провизорно, хитбокс не публикуется), 500 HP, урон 45, defense 50, KB resist 0.85.
- `Ai::ArmoredBones { jump_timer }`: `update_fighter` с `CHARGER_FIGHTER`; открывает двери и Tall Gates общим fighter-кодом; снарядов нет, оружие в руках — только вариант спрайта.
- Контактный дебафф: Broken Armor, шанс 1/2, 10 с.
- Спавн: добавлен в `UNDERGROUND` (post-Plantera Dungeon в оригинале, гейт не смоделирован), `requires_hardmode(BlueArmoredBones)` = true.
- Спрайт: `NPC_273` (40×56, 15 кадров; лист 40×840, 2×2-дублирование).
- Спека: docs/specs/npc_blue_armored_bones.md.
- Проверено: `blue_armored_bones_matches_the_original_and_walks`, полный `cargo test --workspace` зелёный (892 теста), clippy зелёный.
- Семейство Arm Bones исследовано целиком (12 вариантов); реализован 1 из 12, остальные описаны в отчёте и ждут своих циклов.

## 2026-12-23 · M4: Mace Blue Armored Bones

- Mace Blue Armored Bones (оригинальный NPC 274): `NpcType::MaceBlueArmoredBones = 241`, 18×40 (провизорно, хитбокс не публикуется), 350 HP, урон 65, defense 34, KB resist 0.60.
- AI общий: `Ai::ArmoredBones { jump_timer }` (`update_fighter` с `CHARGER_FIGHTER`); контактный дебафф Broken Armor общий с Blue Armored Bones (шанс 1/2, 10 с).
- Спавн: добавлен в `UNDERGROUND`, `requires_hardmode(MaceBlueArmoredBones)` = true.
- Спрайт: `NPC_274` (40×58, 15 кадров; лист 40×872, 2×2-дублирование).
- Спека: docs/specs/npc_mace_blue_armored_bones.md.
- Проверено: `mace_blue_armored_bones_matches_the_original`, полный `cargo test --workspace` зелёный (893 теста), clippy зелёный.
- Семейство Armored Bones: реализованы 2 из 12 вариантов.

## 2026-12-23 · M4: Sword Blue Armored Bones

- Sword Blue Armored Bones (оригинальный NPC 276): `NpcType::SwordBlueArmoredBones = 242`, 18×40 (провизорно, хитбокс не публикуется), 500 HP, урон 85 (самый высокий среди Blue), defense 54, KB resist 0.80.
- AI общий: `Ai::ArmoredBones { jump_timer }`; контактный дебафф Broken Armor общий с остальными Blue-вариантами (шанс 1/2, 10 с).
- Спавн: добавлен в `UNDERGROUND`, `requires_hardmode(SwordBlueArmoredBones)` = true.
- Спрайт: `NPC_276` (50×56, 15 кадров; лист 50×840, 2×2-дублирование).
- Спека: docs/specs/npc_sword_blue_armored_bones.md.
- Проверено: `sword_blue_armored_bones_matches_the_original`, 3 теста Armored Bones проходят, полный `cargo test --workspace` зелёный (894 теста).
- Семейство Armored Bones: реализованы 3 из 12 вариантов.

## 2026-12-23 · M4: No Pants Blue Armored Bones

- No Pants Blue Armored Bones (оригинальный NPC 275): `NpcType::NoPantsBlueArmoredBones = 243`, 18×40 (провизорно), 550 HP (самый живучий Blue), урон 45, defense 50, KB resist 0.85.
- AI общий: `Ai::ArmoredBones { jump_timer }`; контактный дебафф Broken Armor общий с остальными Blue-вариантами.
- Спавн: добавлен в `UNDERGROUND`, `requires_hardmode(NoPantsBlueArmoredBones)` = true.
- Спрайт: `NPC_275` (46×62, 16 кадров; лист 46×992, 2×2-дублирование) — единственный Blue с 16 кадрами.
- Спека: docs/specs/npc_no_pants_blue_armored_bones.md.
- Проверено: `no_pants_blue_armored_bones_matches_the_original`, 4 теста Armored Bones проходят, полный `cargo test --workspace` зелёный (895 тестов), clippy зелёный.
- Семейство Armored Bones: реализованы 4 из 12 вариантов (все Blue).

## 2026-12-23 · M4: Dungeon Spirit

- Dungeon Spirit (оригинальный NPC 288): `NpcType::DungeonSpirit = 244`, 20×20 (вторичный источник), 200 HP, урон 70, defense 30, KB resist 0.80, `no_collision`.
- `Ai::DungeonSpirit`: преследование с инерцией (ускорение 360 px/s², максимум 240 px/s), сквозь блоки, ограничение только границами мира; параметры не публикуются (проектные значения).
- Естественного спавна нет (как у оригинала): появляется из останков убитых врагов Подземелья (1/13, Expert 1/9). Механика не смоделирована — в проекте нет определения биома Dungeon; NPC доступен через `--spawn-npc`.
- Спрайт: `NPC_288` (28×34, 3 кадра; лист 28×102, 2×2-дублирование).
- Спека: docs/specs/npc_dungeon_spirit.md.
- Проверено: `dungeon_spirit_matches_the_original_and_phases_through_blocks`, полный `cargo test --workspace` зелёный (896 тестов), clippy зелёный.
- Ограничения: AI-константы не публикуются, хитбокс вторичен, механика появления не смоделирована, дроп Ectoplasm не реализован.

## 2026-12-23 · M4: Axe Rusty Armored Bones

- Axe Rusty Armored Bones (оригинальный NPC 269): `NpcType::RustyArmoredBonesAxe = 245`, 18×40 (провизорно), 550 HP, урон 70, defense 34, KB resist 0.70.
- AI общий: `Ai::ArmoredBones { jump_timer }`.
- Контактный дебафф: Bleeding 1/3 (20 с), иначе Slow 2/9 (5 с) — одновременно только один.
- Спавн: добавлен в `UNDERGROUND`, `requires_hardmode(RustyArmoredBonesAxe)` = true.
- Спрайт: `NPC_269` (46×56, 15 кадров; лист 46×842, 2×2-дублирование).
- Спека: docs/specs/npc_rusty_armored_bones_axe.md.
- Проверено: `rusty_armored_bones_axe_matches_the_original`, полный `cargo test --workspace` зелёный (897 тестов), clippy зелёный.
- Семейство Armored Bones: реализованы 5 из 12 вариантов (4 Blue + 1 Rusty).

## 2026-12-23 · M4: Flail Rusty Armored Bones

- Flail Rusty Armored Bones (оригинальный NPC 270): `NpcType::RustyArmoredBonesFlail = 246`, 18×40 (провизорно), 400 HP, урон 55, defense 50, KB resist 0.80.
- AI общий: `Ai::ArmoredBones { jump_timer }`; контактный дебафф общий с Axe Rusty (Bleeding 1/3 20 с, иначе Slow 2/9 5 с).
- Спавн: добавлен в `UNDERGROUND`, `requires_hardmode(RustyArmoredBonesFlail)` = true.
- Спрайт: `NPC_270` (46×56, 15 кадров; лист 46×842, 2×2-дублирование).
- Спека: docs/specs/npc_rusty_armored_bones_flail.md.
- Проверено: `rusty_armored_bones_flail_matches_the_original`, полный `cargo test --workspace` зелёный (898 тестов), clippy зелёный.
- Семейство Armored Bones: реализованы 6 из 12 вариантов (4 Blue + 2 Rusty).

## 2026-12-23 · M4: Sword Rusty Armored Bones

- Sword Rusty Armored Bones (оригинальный NPC 271): `NpcType::RustyArmoredBonesSword = 247`, 18×40 (провизорно), 450 HP, урон 70, defense 40, KB resist 0.75.
- AI общий: `Ai::ArmoredBones { jump_timer }`; контактный дебафф общий с остальными Rusty-вариантами (Bleeding 1/3 20 с, иначе Slow 2/9 5 с).
- Спавн: добавлен в `UNDERGROUND`, `requires_hardmode(RustyArmoredBonesSword)` = true.
- Спрайт: `NPC_271` (40×58, 15 кадров; лист 40×872, 2×2-дублирование).
- Спека: docs/specs/npc_rusty_armored_bones_sword.md.
- Проверено: `rusty_armored_bones_sword_matches_the_original`, 3 теста Rusty проходят, полный `cargo test --workspace` зелёный (899 тестов), clippy зелёный.
- Семейство Armored Bones: реализованы 7 из 12 вариантов (4 Blue + 3 Rusty).

## 2026-12-23 · M4: Sword No Armor Rusty Armored Bones

- Sword No Armor Rusty Armored Bones (оригинальный NPC 272): `NpcType::RustyArmoredBonesNoArmor = 248`, 18×40 (провизорно), 400 HP, урон 75 (самый высокий среди Rusty), defense 28 (самый низкий), KB resist 0.65.
- AI общий: `Ai::ArmoredBones { jump_timer }`; контактный дебафф общий с остальными Rusty-вариантами.
- Спавн: добавлен в `UNDERGROUND`, `requires_hardmode(RustyArmoredBonesNoArmor)` = true.
- Спрайт: `NPC_272` (46×58, 15 кадров; лист 46×870, 2×2-дублирование).
- Спека: docs/specs/npc_rusty_armored_bones_no_armor.md.
- Проверено: `rusty_armored_bones_no_armor_matches_the_original`, 4 теста Rusty проходят, полный `cargo test --workspace` зелёный (900 тестов), clippy зелёный.
- Попутно: `damage_player` перевалил за 100 строк — добавлен `#[allow(clippy::too_many_lines)]` с обоснованием (одна ветка на вид NPC).
- Семейство Armored Bones: реализованы 8 из 12 вариантов (4 Blue + 4 Rusty).

## 2026-12-23 · M4: Hell Armored Bones

- Hell Armored Bones (оригинальный NPC 277): `NpcType::HellArmoredBones = 249`, 18×40 (провизорно), 400 HP, урон 70, defense 32, KB resist 0.60.
- AI общий: `Ai::ArmoredBones { jump_timer }`.
- Контактный дебафф: On Fire! гарантированно, 10 с (единственный вариант семейства с 100%-шансом).
- Спавн: добавлен в `UNDERGROUND`, `requires_hardmode(HellArmoredBones)` = true.
- Спрайт: `NPC_277` (50×56, 15 кадров; лист 50×842, 2×2-дублирование).
- Спека: docs/specs/npc_hell_armored_bones.md.
- Проверено: `hell_armored_bones_matches_the_original`, полный `cargo test --workspace` зелёный (901 тест), clippy зелёный.
- Семейство Armored Bones: реализованы 9 из 12 вариантов (4 Blue + 4 Rusty + 1 Hell).

## 2026-12-23 · M4: Spike Shield Hell Armored Bones

- Spike Shield Hell Armored Bones (оригинальный NPC 278): `NpcType::HellArmoredBonesSpikeShield = 250`, 18×40 (провизорно), 450 HP, урон 65, defense 48 (максимум среди Hell), KB resist 0.70.
- AI общий: `Ai::ArmoredBones { jump_timer }`; контактный дебафф On Fire! общий с Hell Armored Bones (100%, 10 с).
- Спавн: добавлен в `UNDERGROUND`, `requires_hardmode(HellArmoredBonesSpikeShield)` = true.
- Спрайт: `NPC_278` (46×58, 15 кадров; лист 46×870, 2×2-дублирование).
- Спека: docs/specs/npc_hell_armored_bones_spike_shield.md.
- Проверено: `hell_armored_bones_spike_shield_matches_the_original`, 2 теста Hell проходят, полный `cargo test --workspace` зелёный (902 теста), clippy зелёный.
- Семейство Armored Bones: реализованы 10 из 12 вариантов (4 Blue + 4 Rusty + 2 Hell).

## 2026-12-23 · M4: Mace Hell Armored Bones

- Mace Hell Armored Bones (оригинальный NPC 279): `NpcType::HellArmoredBonesMace = 251`, 18×40 (провизорно), 500 HP, урон 40 (минимум среди Hell), defense 54 (максимум в семействе), KB resist 0.80.
- AI общий: `Ai::ArmoredBones { jump_timer }`; контактный дебафф On Fire! общий с остальными Hell-вариантами.
- Спавн: добавлен в `UNDERGROUND`, `requires_hardmode(HellArmoredBonesMace)` = true.
- Спрайт: `NPC_279` (52×58, 15 кадров; лист 52×870, 2×2-дублирование).
- Спека: docs/specs/npc_hell_armored_bones_mace.md.
- Проверено: `hell_armored_bones_mace_matches_the_original`, 3 теста Hell проходят, полный `cargo test --workspace` зелёный (903 теста), clippy зелёный.
- Семейство Armored Bones: реализованы 11 из 12 вариантов (4 Blue + 4 Rusty + 3 Hell).

## 2026-12-23 · M4: Sword Hell Armored Bones

- Sword Hell Armored Bones (оригинальный NPC 280): `NpcType::HellArmoredBonesSword = 252`, 18×40 (провизорно), 500 HP, урон 75 (максимум среди Hell), defense 34, KB resist 0.60.
- AI общий: `Ai::ArmoredBones { jump_timer }`; контактный дебафф On Fire! общий с остальными Hell-вариантами.
- Спавн: добавлен в `UNDERGROUND`, `requires_hardmode(HellArmoredBonesSword)` = true.
- Спрайт: `NPC_280` (44×58, 15 кадров; лист 44×870, 2×2-дублирование).
- Спека: docs/specs/npc_hell_armored_bones_sword.md.
- Проверено: `hell_armored_bones_sword_matches_the_original`, 4 теста Hell проходят, полный `cargo test --workspace` зелёный (904 теста), clippy зелёный.
- **Семейство Armored Bones закрыто: все 12 вариантов реализованы (4 Blue + 4 Rusty + 4 Hell).**

## 2026-12-23 · M4: Angry Nimbus

- Angry Nimbus (оригинальный NPC 250): `NpcType::AngryNimbus = 253`, 40×24 (провизорно, хитбокс не публикуется), 300 HP, урон 50, defense 24, KB resist 0.70.
- `Ai::AngryNimbus { attack_timer, above }`: летит к точке на 160 px (≈10 тайлов) выше цели со скоростью 160 px/s; при `|dx| < 40` и таймере 0.5 с выпускает дождь.
- Снаряд: новый `ProjectileType::RainNimbus` (Terraria Projectile 264), hazard 2×12, урон 40, 360 px/s вниз.
- Спавн: добавляется в пул при дожде на поверхности (кроме Snow) в Hardmode — `enemy_type` учитывает погоду.
- Спрайты: `NPC_250` (48×42, 4 кадра, без 2×2-дублирования), `Projectile_264` (2×40).
- Спека: docs/specs/npc_angry_nimbus.md.
- Проверено: `angry_nimbus_matches_the_original_and_rains_from_above`, полный `cargo test --workspace` зелёный (905 тестов), clippy зелёный.
- Ограничения: хитбокс и AI-параметры не публикуются, лимит 2 особи не реализован, семантика кадров не подтверждена.

## 2026-12-23 · M4: Ichor Sticker

- Ichor Sticker (оригинальный NPC 268): `NpcType::IchorSticker = 254`, 30×30 (провизорно, хитбокс не публикуется), 340 HP, урон 55, defense 20, KB resist 0.40.
- `Ai::IchorSticker { attack_timer, aiming }`: Hovering AI (парит к игроку без гравитации, 120 px/s), кастует при цели ≤500 px и прямой видимости, интервал 2 с.
- Снаряд: `ProjectileType::GoldenShower` (Terraria Projectile 288), hazard 32×32, урон 80, дебафф Ichor 15 с, 360 px/s.
- Спавн: добавлен в `UNDERGROUND` (Underground Crimson в оригинале, биом не смоделирован), `requires_hardmode(IchorSticker)` = true.
- Спрайты: `NPC_268` (72×86, 4 кадра; 2×2-дублирование), `Projectile_288` (10×16).
- Спека: docs/specs/npc_ichor_sticker.md.
- Проверено: `ichor_sticker_matches_the_original_and_spews_ichor`, полный `cargo test --workspace` зелёный (906 тестов), clippy зелёный.
- Ограничения: хитбокс и скорость снаряда не публикуются, семантика кадров не подтверждена, дропы не реализованы.

## 2026-12-23 · M4: Floaty Gross

- Floaty Gross (оригинальный NPC 182): `NpcType::FloatyGross = 255`, 30×50 (провизорно, хитбокс не публикуется), 240 HP, урон 65, defense 18, KB resist 0.30, `no_collision`.
- AI: общий `Ai::Wraith` (Hovering AI, проходит сквозь блоки) — поведение совпадает с Wraith/Reaper.
- Контактный дебафф Weak (шанс 1/25, 120 с); добавлен `BuffKind::Weak` (id 19, эффект не подключён) и его имя в клиенте.
- Спавн: добавлен в `UNDERGROUND` (Underground Crimson в оригинале), `requires_hardmode(FloatyGross)` = true.
- Спрайт: `NPC_182` (34×88, 5 кадров; лист 34×440).
- Спека: docs/specs/npc_floaty_gross.md.
- Проверено: `floaty_gross_matches_the_original_and_phases_through_blocks`, полный `cargo test --workspace` зелёный (907 тестов), clippy зелёный.
- Ограничения: хитбокс и AI-параметры не публикуются, Weak без эффекта, семантика кадров не подтверждена.

## 2026-12-23 · M4: Fungi Bulb

- Fungi Bulb (оригинальный NPC 259): `NpcType::FungiBulb = 256`, 26×30 (провизорно), 90 HP, урон 24, defense 4, KB resist 1.0, `no_collision`.
- AI: общий `Ai::Plant` с якорем в нижнем центре (как Man Eater); точные диапазоны 6.2/8.1 тайла не воспроизведены.
- Важная поправка исследования: Fungi Bulb **не стреляет спорами** (это Giant Fungi Bulb, NPC 260).
- Спавн: добавлен в `UNDERGROUND` (Glowing Mushroom biome не смоделирован), без Hardmode-гейта (поверхностный грибной биом доступен до Hardmode).
- Спрайт: `NPC_259` (28×32, 4 кадра; лист 28×128).
- Спека: docs/specs/npc_fungi_bulb.md.
- Проверено: `fungi_bulb_matches_the_original_and_reaches`, полный `cargo test --workspace` зелёный (908 тестов), clippy зелёный.
- Ограничения: хитбокс не публикуется, точные диапазоны и тайминги не воспроизведены, семантика кадров не подтверждена.

## 2026-12-23 · M4: Corrupt Slime и Slimeling

- Corrupt Slime (оригинальный NPC 81): `NpcType::CorruptSlime = 257`, 44×33 (вторичные данные), 170 HP, урон 55, defense 20.
- Slimeling (дочерний NPC): `NpcType::Slimeling = 258`, 24×18, 90 HP, урон 45, defense 10; оба на общем `Ai::Slime`.
- Контактный дебафф Darkness (шанс 1/4, 15 с) для обоих.
- Разделение при смерти: 2–3 Slimeling; механизм «babies» в `game.rs` обобщён с жёсткой привязки к Baby Slime на `(NpcType, x, y)`.
- Спавн: Corrupt Slime добавлен в `UNDERGROUND` + `requires_hardmode`; Slimeling — только из родителя.
- Спрайты: оба используют `NPC_81` (44×34, 2 кадра; лист 44×68).
- Спека: docs/specs/npc_corrupt_slime.md.
- Проверено: `corrupt_slime_and_slimeling_match_the_original`, `a_corrupt_slime_sheds_slimelings_on_death`, полный `cargo test --workspace` зелёный (910 тестов), clippy зелёный.
- Ограничения: хитбоксы вторичны, распределение 2 vs 3 не публикуется, масштаб 0.6 Slimeling не применяется.

## 2026-12-23 · M4: Mushi Ladybug

- Mushi Ladybug (оригинальный NPC 258): `NpcType::MushiLadybug = 259`, 30×24 (провизорно), 220 HP, урон 60, defense 16, KB resist 0.70.
- `Ai::MushiLadybug { jump_timer }`: `update_fighter` с `MUSHI_FIGHTER` (150 px/s); короткий полёт не реализован отдельно.
- Спавн: добавлена в `UNDERGROUND` + `requires_hardmode` (подземный вариант в оригинале Hardmode; поверхностный pre-Hardmode не смоделирован).
- Спрайт: `NPC_258` (46×38, 6 кадров; лист 46×228).
- Спека: docs/specs/npc_mushi_ladybug.md.
- Ограничения: хитбокс, скорость и тайминги полёта не публикуются, семантика кадров не подтверждена.

## 2026-12-23 · M4: Golden-снимки реестра NPC (Phase 0)

- Oracle спроектировал data-driven реестр NPC: `macro_rules` как единственный источник истины (id, имя, конструктор, hardmode, контактный дебафф) плюс разбиение `npc.rs` по семействам; build.rs и proc-macro отвергнуты (в записях нужны Rust-выражения, лишние build-шаги и больший риск миграции).
- Ключевая находка: `from_id` и `requires_hardmode` заканчиваются `_ =>`, поэтому пропуск NPC там не ловит компилятор.
- Phase 0 выполнена: golden-снимок реестра (216 типов: id, имя, размеры, статы, loot, no_collision) и контактных дебаффов (19 типов) — `crates/terraria-entities/tests/golden/npc_registry.txt`; golden-список 70 Hardmode-врагов — `crates/terraria-server/tests/golden/hardmode_npcs.txt`.
- Регенерация: `UPDATE_GOLDEN=1 cargo test`.
- Проверено: clippy зелёный, полный `cargo test --workspace` зелёный (913 тестов).
- Дальше: Phase 1 — перенос `npc.rs` в `npc/mod.rs` и реестр всех записей с differential-тестами.

## 2026-12-23 · M4: Реестр NPC (Phase 1)

- `npc.rs` перенесён в `npc/mod.rs` (`git mv`, поведение не менялось).
- Новый `npc/registry.rs`: `macro_rules! npc_registry` генерирует `NpcType`, `id`, `name`, `from_id`, `spawn` из 216 записей; `mod.rs` реэкспортирует `NpcType`. Решение зафиксировано в ADR 0010.
- Записи извлечены скриптом из старого enum/name/spawn: 216 вариантов, 216 имён, 216 конструкторов (блочная ветка Pigron обработана отдельно); doc-комментарии вариантов сохранены.
- Differential-проверка: golden-снимок реестра из Phase 0 совпал без регенерации; все тесты entities и полный `cargo test --workspace` зелёные (913 тестов), clippy зелёный.
- Попутно: `#[allow(clippy::redundant_closure)]` на `spawn` — замыкания написаны единообразно намеренно.
- Дальше: Phase 2 — `requires_hardmode` в реестр (`NpcType::hardmode()`), затем разбиение поведения по семейным модулям.

## 2026-12-23 · M4: Реестр NPC (Phase 2)

- Каждая из 216 записей реестра получила явный флаг `hardmode: true/false` (из golden-списка `hardmode_npcs.txt`), макрос генерирует `NpcType::hardmode()`.
- `GameState::requires_hardmode` стал тонкой обёрткой `kind.hardmode()`; ручной список на 70 типов из `game.rs` удалён.
- Differential-проверка: golden-тест `hardmode_enemies_match_the_golden_list` совпал без регенерации; полный `cargo test --workspace` зелёный (913 тестов), clippy зелёный.
- Дальше: разбиение поведения по семейным модулям и реализация очереди отчётов (Anomura Fungus, Giant Fungi Bulb, Clinger, Goblin Warlock).

## 2026-12-23 · M4: Anomura Fungus

- Anomura Fungus (оригинальный NPC 257): `NpcType::AnomuraFungus = 260`, 32×22 (провизорно), 230 HP, урон 38, defense 24, KB resist 0.70.
- **Первый NPC, добавленный через реестр:** одна запись `AnomuraFungus = 260, "Anomura Fungus", ..., true;` вместо пяти match-веток; `Ai::AnomuraFungus { jump_timer }` — обычный fighter (`ANOMURA_FIGHTER`, 120 px/s).
- Спавн: добавлен в `UNDERGROUND`; Hardmode-флаг задан в записи реестра, а не в `game.rs`.
- Спрайт: `NPC_257` (54×42, 5 кадров; лист 54×210).
- Спека: docs/specs/npc_anomura_fungus.md.
- Проверено: `anomura_fungus_matches_the_original`, golden-снимки реестра и Hardmode-списка регенерированы и проверены диффом (только строка Anomura Fungus), полный `cargo test --workspace` зелёный (914 тестов), clippy зелёный.

## 2026-12-23 · M4: Giant Fungi Bulb и Fungi Spore

- Giant Fungi Bulb (оригинальный NPC 260): `NpcType::GiantFungiBulb = 261`, 36×36 (вторичные данные), 300 HP, урон 70, defense 20, KB resist 1.0, `no_collision`.
- `Ai::Plant` расширен полями `attack_timer` и `aiming` (общая база для стреляющих растений, пригодится Clinger); Man Eater, Angry Trapper и Fungi Bulb не стреляют.
- Стрельба: цель ≤448 px и прямая видимость → спора раз в 2 с; попадание по растению сбрасывает кулдаун через `take_ranged_attack`.
- Снаряд: `ProjectileType::FungiSpore` (оригинальный NPC 261), hazard 12×12, урон 80, 120 px/s к игроку и 180 px/s вниз; добавлен и маппинг `from_id`.
- Спавн: `UNDERGROUND` + `hardmode` в записи реестра.
- Спрайты: `NPC_260` (46×46, 2 кадра), спора `NPC_261` (12×18).
- Спека: docs/specs/npc_giant_fungi_bulb.md.
- Попутно найден и исправлен пропуск: у `ProjectileType::GoldenShower` не было маппинга в `from_id`.
- Проверено: `giant_fungi_bulb_matches_the_original_and_fires_spores`, golden-снимки регенерированы (диффом только строка Giant Fungi Bulb), полный `cargo test --workspace` зелёный (915 тестов), clippy зелёный.

## 2026-12-23 · M4: Clinger

- Clinger (оригинальный NPC 101): `NpcType::Clinger = 262`, 30×30 (провизорно, хитбокс не публикуется), 320 HP, урон 70, defense 30, KB resist 0.80, `no_collision`.
- `Ai::Plant` (уже с `attack_timer`/`aiming`) теперь стреляет и для Clinger: цель ≤448 px и прямая видимость → раз в 2 с.
- Снаряд: `ProjectileType::CursedFlame` (текстура Projectile_96), урон 44, 300 px/s, Cursed Inferno 2.5 с с шансом 11/16 (68.75%).
- Спавн: `UNDERGROUND` + `hardmode` в записи реестра.
- Спрайт: `NPC_101` (62×42, 5 кадров; лист 62×210, кадры 1≡3, 2≡4).
- Спека: docs/specs/npc_clinger.md.
- Проверено: `clinger_matches_the_original_and_fires_cursed_flame`, golden-снимки регенерированы (диффом только строка Clinger), полный `cargo test --workspace` зелёный (916 тестов), clippy зелёный.
- Ограничения: скорость снаряда и точные тайминги не публикуются, сбросы кулдауна 2 с/0.33 с не реализованы точно.

## 2026-12-23 · M4: Goblin Warlock и Shadowflame Apparition

- Goblin Warlock (оригинальный NPC 471): `NpcType::GoblinWarlock = 263`, 18×40 (провизорно), 2000 HP, урон 80, defense 26, KB resist 0.85, `no_collision`; `Ai::GoblinWarlock { attack_timer }` парит на 120 px выше игрока и стреляет раз в 0.5 с.
- Shadowflame Apparition (оригинальный NPC 472): `NpcType::ShadowflameApparition = 264`, 24×40, 180 HP, урон 50, defense 18, KB resist 1.0; переиспользует `Ai::DungeonSpirit`.
- Chaos Ball: hazard `ProjectileType::ChaosBall`, урон 20, 372 px/s. При атаке Warlock'а сервер поддерживает одного живого Apparition.
- Спавн: Warlock добавлен в `GOBLIN_ENEMIES`, Hardmode-флаг в реестре.
- **Найден и исправлен баг:** спавн вторжения выбирал врага без фильтра Hardmode (`allowed_spawns`), из-за чего Warlock мог появиться до Hardmode; это поймал тест `invasion_spawns_goblins`.
- Спрайты: `NPC_471` (44×56, 20 кадров), `NPC_472` (52×42, 6 кадров).
- Спека: docs/specs/npc_goblin_warlock.md.
- Проверено: `goblin_warlock_matches_the_original_and_casts`, `shadowflame_apparition_matches_the_original`, `invasion_spawns_goblins`, полный `cargo test --workspace` зелёный (918 тестов), clippy зелёный.
- Ограничения: тайминги и траектории не публикуются, Chaos Ball id не опубликован, лимит 1 Warlock не реализован.

## 2026-12-23 · M4: Spore Zombie

- Spore Zombie (оригинальные NPC 254 Mushroom Zombie и 255 Hat Mushroom Zombie): `NpcType::SporeZombie = 265` (180 HP, урон 40, defense 10, KB 0.60) и `NpcType::HatSporeZombie = 266` (220 HP, урон 38, defense 16, KB 0.70), оба 18×40 (провизорно).
- `Ai::SporeZombie { jump_timer }`: `update_fighter` со `SPORE_FIGHTER` (`WALK_SPEED`) — всегда открывает двери, спавнится в любое время суток.
- Спавн: оба в `UNDERGROUND` без Hardmode-гейта (Glowing Mushroom biome не смоделирован).
- Спрайты: `NPC_254` (42×46, 3 кадра), `NPC_255` (38×52, 3 кадра).
- Спека: docs/specs/npc_spore_zombie.md.
- Проверено: `spore_zombies_match_the_original`, golden-снимки регенерированы (диффом только две строки Spore Zombie), полный `cargo test --workspace` зелёный (919 тестов), clippy зелёный.

## 2026-12-23 · M4: Lihzahrd и Crawler Form

- Lihzahrd (оригинальный NPC 198): `NpcType::Lihzahrd = 267`, 18×40 (вторичные данные), 400 HP, урон 38, defense 20, KB 0.60; Crawler Form (NPC 199): `NpcType::LihzahrdCrawler = 268`, 42×30, 400 HP, урон 60, defense 30, KB 1.0.
- `Ai::Lihzahrd { jump_timer }`: fighter; при HP < 55% форма 198 превращается в Crawler (`transform`, жизнь сохраняется), Crawler быстрее (240 px/s против 96) и прыгает ниже.
- Спавн: оба в `UNDERGROUND` без Hardmode-гейта (Jungle Temple не смоделирован).
- Спрайты: `NPC_198` (40×56, 16 кадров), `NPC_199` (66×50, 8 кадров).
- Спека: docs/specs/npc_lihzahrd.md.
- Проверено: `lihzahrd_becomes_a_crawler_below_half_health`, golden-снимки регенерированы (диффом только две строки Lihzahrd), полный `cargo test --workspace` зелёный (920 тестов), clippy зелёный.

## 2026-12-23 · M4: Sand Shark

- Sand Shark (оригинальный NPC 542): `NpcType::SandShark = 269`, 100×24 (вторичные данные), 360 HP, урон 50, defense 20, KB resist 0.10.
- `Ai::SandShark { dash_timer, dashing }`: круиз 120 px/s, рывок 420 px/s на 0.4 с при дистанции <500 px, пауза 1.6 с; в песке (block 53) игнорирует коллизии, иначе обычные `move_x`/`move_y`.
- Спавн: добавлен в `DESERT_DAY` и `DESERT_NIGHT` (Sandstorm не смоделирован), Hardmode-флаг в реестре.
- Спрайт: `NPC_542` (120×74, 4 кадра; лист 120×296).
- Спека: docs/specs/npc_sand_shark.md.
- Проверено: `sand_shark_matches_the_original_and_moves`, golden-снимки регенерированы (диффом только строка Sand Shark), полный `cargo test --workspace` зелёный (921 тест), clippy зелёный.
- Ограничения: «плавание» распознаёт только обычный песок, Sandstorm не смоделирован, варианты 543–545 не реализованы.

## 2026-12-23 · M4: Dreadnautilus

- Dreadnautilus (оригинальный NPC 618): `NpcType::Dreadnautilus = 270`, 120×100 (провизорно, хитбокс не публикуется), 7000 HP, урон 55, defense 24, KB resist 1.0.
- `Ai::Dreadnautilus { phase, timer, fired }`: цикл заряд (1.5 с, 120 px/s) → рывок (1.0 с, 420 px/s) → спрей (1.5 с); в фазе спрея атака срабатывает один раз.
- Снаряд: `ProjectileType::BloodNautilusShot` (Projectile 814), веер из трёх, урон 60, 300 px/s, хитбокс 10×10, сквозь блоки; при спрее поддерживается до 3 Blood Squid (существующий `NpcType::BloodSquid`).
- Спавн: рыбалка в Blood Moon не смоделирована, NPC доступен через `--spawn-npc`; Hardmode-флаг в реестре.
- Спрайты: `NPC_618` (150×132, 4 кадра), `Projectile_814` (72×72).
- Спека: docs/specs/npc_dreadnautilus.md.
- Проверено: `dreadnautilus_matches_the_original_and_sprays`, golden-снимки регенерированы (диффом только строка Dreadnautilus), полный `cargo test --workspace` зелёный (922 теста), clippy зелёный.
- Ограничения: последовательность атак упрощена, отражение снарядов при заряде не реализовано, рыбалка не смоделирована.

## 2026-12-23 · M4: Blood Eel

- Blood Eel (оригинальные NPC 621/622/623): `NpcType::BloodEelHead = 271`, `BloodEelBody = 272`, `BloodEelTail = 273`; 28×28, KB resist 1.0, `no_collision`; head 6000 HP / 90 урона, body defense 30 / 60 урона, tail defense 40 / 50 урона.
- `GameState::add_blood_eel`: 15 тел и хвост (17 сегментов, общий пул головы) через существующий `add_worm_chain`.
- Спавн: рыбалка не смоделирована; червь доступен через `add_blood_eel`, записи реестра помечены Hardmode.
- Спрайты: `NPC_621`/`622`/`623` (38×74, один кадр).
- Спека: docs/specs/npc_blood_eel.md.
- Проверено: `blood_eel_segments_match_the_original`, `a_blood_eel_spawns_as_a_chain_with_a_tail`, golden-снимки регенерированы (диффом только три строки Blood Eel), полный `cargo test --workspace` зелёный (924 теста), clippy зелёный.

## 2026-12-23 · M4: Hemogoblin Shark

- Hemogoblin Shark (оригинальный NPC 620): `NpcType::HemogoblinShark = 274`, 80×50 (провизорно), 5000 HP, урон 70, defense 30, KB resist 1.0.
- `Ai::HemogoblinShark { jump_timer, attack_timer, shots, firing }`: быстрый ходок (480 px/s); при цели ≤600 px, прямой видимости и не в воде выпускает 7 Blood Shot за ≈1 с, затем 2.5 с кулдаун.
- Снаряд: `ProjectileType::BloodShot`, урон 80, 300 px/s.
- Спавн: рыбалка не смоделирована, NPC доступен через `--spawn-npc`, Hardmode-флаг в реестре.
- Спрайт: `NPC_620` (102×84, 21 кадр; лист 102×1764).
- Спека: docs/specs/npc_hemogoblin_shark.md.
- Проверено: `hemogoblin_shark_matches_the_original_and_fires`, golden-снимки регенерированы (диффом только строка Hemogoblin Shark), полный `cargo test --workspace` зелёный (925 тестов), clippy зелёный.

## 2026-12-23 · M4: Zombie Merman

- Zombie Merman (оригинальный NPC 586): `NpcType::ZombieMerman = 275`, 18×40 (провизорно), 400 HP, урон 40, defense 20, KB resist 1.0.
- `Ai::ZombieMerman { jump_timer }`: `update_fighter` с динамической спекой `96 + 240·(1 − HP/max)` px/s (≈8→28 mph); плавание отдельно не реализовано.
- Спавн: добавлен в `BLOOD_MOON` (рыбалка не смоделирована, таблица кровавой луны заменяет её); тест `blood_moon_spawns_its_own_enemies` расширен id 275.
- Спрайт: `NPC_586` (60×60, 14 кадров — гипотеза по листу 60×840).
- Спека: docs/specs/npc_zombie_merman.md.
- Проверено: `zombie_merman_matches_the_original_and_speeds_up_when_hurt`, `blood_moon_spawns_its_own_enemies`, golden-снимки регенерированы (диффом только строка Zombie Merman), полный `cargo test --workspace` зелёный (926 тестов), clippy зелёный.

## 2026-12-23 · M4: Granite Golem

- Granite Golem (оригинальный NPC 482): `NpcType::GraniteGolem = 276`, 28×48 (вторичные данные), 110 HP, урон 30, defense 18, KB resist 0.65.
- `Ai::GraniteGolem { jump_timer, shield_timer, shielded }`: fighter (96 px/s ≈ 8 mph) с щитом 2 с каждые 5 с (только на земле). `take_damage` игнорирует урон при щите и выставляет кулдаун 0.25 с при попадании; добавлен `Npc::shielded()`.
- Спавн: добавлен в `UNDERGROUND` (Granite Cave не смоделирован).
- Спрайт: `NPC_482` (48×56, 20 кадров — гипотеза по листу 48×1120).
- Спека: docs/specs/npc_granite_golem.md.
- Проверено: `granite_golem_shields_and_ignores_damage`, golden-снимки регенерированы (диффом только строка Granite Golem), полный `cargo test --workspace` зелёный (927 тестов), clippy зелёный.

## 2026-12-23 · M4: Gastropod

- Gastropod (оригинальный NPC 122): `NpcType::Gastropod = 277`, 20×20 (вторичные данные), 220 HP, урон 60, defense 22, KB resist 0.20.
- `Ai::Gastropod { attack_timer, aiming }`: Hovering AI (парение к игроку без гравитации, 90 px/s), стреляет раз в 2 с при цели ≤600 px и прямой видимости; попадание по NPC сбрасывает таймер.
- Снаряд: `ProjectileType::PinkLaser` (Projectile 84), урон 50, 360 px/s.
- Спавн: добавлен в `FOREST_NIGHT` (The Hallow не смоделирован), Hardmode-флаг в реестре; allow-list ночного теста расширен.
- Спрайты: `NPC_122` (48×42, 11 кадров), `Projectile_84` (2×42).
- Спека: docs/specs/npc_gastropod.md.
- Проверено: `gastropod_matches_the_original_and_fires_a_laser`, golden-снимки регенерированы (диффом только строка Gastropod), полный `cargo test --workspace` зелёный (928 тестов), clippy зелёный.

## 2026-12-23 · M4: Wandering Eye Fish

- Wandering Eye Fish (оригинальный NPC 587): `NpcType::WanderingEyeFish = 278`, 32×18 (вторичные данные), 300 HP, урон 35, defense 18, KB resist 1.0.
- AI: общий `Ai::Flying` (прямой полёт к цели с коллизией); ограниченный радиус разворота не реализован.
- Спавн: добавлен в `BLOOD_MOON` (рыбалка не смоделирована), тест кровавой луны расширен id 278.
- Спрайт: `NPC_587` (40×32, 4 кадра; лист 40×128).
- Спека: docs/specs/npc_wandering_eye_fish.md.
- Проверено: `wandering_eye_fish_matches_the_original`, golden-снимки регенерированы (диффом только строка Wandering Eye Fish), полный `cargo test --workspace` зелёный (929 тестов), clippy зелёный.

## 2026-12-23 · M4: Squid

- Squid (оригинальный NPC 221): `NpcType::Squid = 279`, 20×24 (провизорно), 30 HP, урон 20, defense 2; общий `Ai::Jellyfish { drift, vertical }`.
- Спавн: добавлен в `UNDERGROUND` (Ocean не смоделирован).
- Спрайт: `NPC_221` (40×44, 8 кадров; лист 40×352, разбиение выведено).
- Спека: docs/specs/npc_squid.md.
- Проверено: `squid_matches_the_original`, golden-снимки регенерированы (диффом только строка Squid), полный `cargo test --workspace` зелёный (930 тестов), clippy зелёный.

## 2026-12-23 · M4: Sea Snail

- Sea Snail (оригинальный NPC 220): `NpcType::SeaSnail = 280`, 20×16 (провизорно), 40 HP, урон 20, defense 10.
- `Ai::SeaSnail { jump_timer }`: `update_fighter` со `SEASNAIL_FIGHTER` (40 px/s, пониженный прыжок).
- Спавн: добавлена в `UNDERGROUND` (Ocean не смоделирован), без Hardmode-гейта (pre-Hardmode по текущей вики).
- Спрайт: `NPC_220` (46×28, 2 кадра; лист 46×56).
- Спека: docs/specs/npc_sea_snail.md.
- Проверено: `sea_snail_matches_the_original`, golden-снимки регенерированы (диффом только строка Sea Snail), полный `cargo test --workspace` зелёный (931 тест), clippy зелёный.

## 2026-12-23 · M4: Truffle (спека; реализация заблокирована)

- Truffle (оригинальный NPC 160) исследован: Town NPC, Hardmode, вселение только в дом в Glowing Mushroom biome, магазин (Mushroom Cap, Strange Glowing Mushroom, My Son, Dark Blue Solution, Mushroom Spear, Hammush, Autohammer, Pylon), защитная атака Truffle Spore (Projectile 590), текстура 23 кадра 32×60 (лист 32×1380).
- Спека: docs/specs/npc_truffle.md.
- Реализация заблокирована отсутствием системы городских NPC; oracle-агенту поручено спроектировать минимальную систему (passive AI, жильё/вселение, магазин, синхронизация) фазами с зелёными тестами.

## 2026-12-23 · M4: Рыбалка (спека)

- Clean-room исследование механики рыбалки сохранено в docs/specs/fishing.md: цикл поплавка, счётчик улова, Fishing Power (время/погода/луна/водоём/Chum Bucket/предметы), catch quality, ящики, Blood Moon fishing (1/6 → распределение врагов).
- Что уже есть: погода/дождь, приблизительные биомы, Blood Moon, зарегистрированные fishing-враги, `use_time`/`cooldown`.
- Чего нет: поплавок, водоёмы, Fishing Power, бейт, ящики, логика вылова.
- Реализация не начата: это система из нескольких фаз; oracle параллельно проектирует систему городских NPC для Truffle.

## 2026-12-23 · M4: Городские NPC, Phase 1 (Truffle)

- ADR 0011 (docs/adr/0011-town-npcs.md) зафиксировал архитектуру: переиспользование `Npc` с `Ai::TownNpc(TownState)` вместо отдельной сущности; фазы 0–5.
- Новый `npc/town.rs` (`TownState { home, wander, attack }`, проверка границ дома).
- `NpcType::Truffle = 281` (Hardmode), `Npc::truffle`: 24×40 (провизорно), 250 HP, 10 урона, def 15, KB 50%.
- Passive AI: ходьба 32 px/s с разворотом по таймеру/стене/границам дома, маленький прыжок через ступеньку, без преследования игрока.
- `is_town_npc()`, запрет контактного урона по игроку в `damage_player`, исключение городских NPC из `despawn_npcs`.
- Спрайт: `NPC_160` (32×60, 23 кадра).
- Проверено: `truffle_is_a_friendly_town_npc` (не преследует игрока и не наносит ему урон), golden регенерированы (диффом только строка Truffle), полный `cargo test --workspace` зелёный (932 теста), clippy зелёный.
- Дальше: Phase 2 (жильё, вселение, проброс Hardmode из сохранения), 3 (магазин), 4 (сеть), 5 (Truffle Spore).

## 2026-12-23 · M4: Городские NPC, Phase 2a (жильё)

- `npc/town.rs`: `House` (границы комнаты в тайлах, `rect()` в пикселях, пересечение), `find_house` (bounded flood fill: комната 60–750 тайлов, стены ≥50%, вход-дверь/платформа, прямоугольность, пропуск занятых домов), `mushroom_tiles` (подсчёт Mushroom Grass вокруг дома для Truffle).
- Исправлен баг: граничные тайлы больше не помечаются `seen` — иначе наружный обход «съедал» дверь комнаты и она отвергалась.
- Проверено: 5 unit-тестов (валидная комната с дверью; отказ без входа; отказ крошечной комнаты; пропуск занятого дома; подсчёт грибных тайлов), полный `cargo test --workspace` зелёный (937 тестов), clippy зелёный.
- Дальше: Phase 2b — move-in в `GameState` (таймер 5 с, спавн в доме, `set_hardmode` для проброса из сохранения).

## 2026-12-23 · M4: Городские NPC, Phase 2b (вселение)

- `GameState`: поле `town_timer`, проверка раз в 5 с (`update_town_npcs` в `tick`).
- Вселение: для каждого доступного town-вида (Hardmode-гейт по реестру, нет живого экземпляра) ищется дом в радиусе 100×70 тайлов вокруг игрока; занятые дома исключаются; Truffle требует ≥100 Mushroom Grass вокруг дома (margin 12).
- `Npc::set_town_home` / `Npc::town_home`; `npc::town` стал публичным модулем.
- `set_hardmode` уже существовал; проброс Hardmode из загруженного мира (`LoadedWorld` → host) ещё не сделан.
- Проверено: `a_truffle_moves_into_a_mushroom_house` (комната с дверью и грибным биомом → Truffle вселяется), 5 unit-тестов жилья, полный `cargo test --workspace` зелёный (938 тестов), clippy зелёный.

## 2026-12-23 · M4: Городские NPC, Phase 2c (проброс Hardmode)

- `LoadedWorld` получил `hard_mode` из `.wld` (`info.hard_mode()`), для сгенерированных миров — `false`.
- `EmbeddedServer::start` принимает `hard_mode`, host вызывает `GameState::set_hardmode`, а `app.rs` передаёт значение загруженного мира.
- Проверено: clippy зелёный, полный `cargo test --workspace` зелёный (938 тестов). Позитивный путь (реальное hardmode-сохранение) тестом не покрыт: в репозитории нет hardmode-образца `.wld`; парсинг флага покрыт тестами `terraria-saves`.
- Дальше: Phase 3 (магазин Truffle), Phase 4 (сеть), Phase 5 (Truffle Spore).

## 2026-12-23 · M4: Городские NPC, Phase 3a (данные магазина)

- `npc/town.rs`: модуль `items` (монеты и товары Truffle), номиналы монет (`COPPER`/`SILVER`/`GOLD`/`PLATINUM`), `ShopCondition`, `ShopEntry`, `ShopProgress`, `ShopOffer`, `TRUFFLE_SHOP` (7 строк: 4 всегда, 2 после мех-босса, 1 после Plantera; Pylon отложен), `shop_entries`, `resolve_shop`, `pay_coins` (оплата старшими номиналами со сдачей).
- `item.rs`: 11 новых `ItemDefinition` (id 119–129) — монеты (медь/серебро/золото/платина) и товары магазина.
- Проверено: 8 unit-тестов town (фильтр по прогрессу, оплата со сдачей, нехватка монет), полный `cargo test --workspace` зелёный (941 тест), clippy зелёный.
- Дальше: Phase 3b — локальный UI магазина (`shop.rs`, открытие по клику на NPC).

## 2026-12-23 · M4: Городские NPC, Phase 3b (UI магазина)

- Новый `crates/terraria-client/src/shop.rs`: раскладка панели, атомарная покупка (клон инвентаря → оплата → выдача), форматирование цены; 4 unit-теста.
- `app.rs`: состояние `open_shop` (net_id NPC), открытие правым кликом по городскому NPC с непустым магазином, автозакрытие при уходе NPC (30 тайлов), Escape, клик по строкам, панель и текст «Shop» с названиями и ценами; текст вынесен в `shop_text`, чтобы `hud_text` не превышал лимит сложности.
- Прогресс мира для строк магазина клиентом пока не отслеживается: показываются только всегда доступные строки (`ShopProgress::default()`).
- Попутно найдена причина зависаний фоновых сборок: накопившиеся процессы cargo/rustc конкурировали за блокировку target-каталога; процессы остановлены.
- Проверено: 4 теста магазина, полный `cargo test --workspace` зелёный (945 тестов), clippy зелёный.

## 2026-12-23 · M4: Городские NPC, Phase 5 (Truffle Spore)

- `Npc::take_town_attack` (кулдаун 2.5 с в `TownState`) и поля `Hazard { friendly, owner_npc }`: дружественные hazard'ы бьют враждебных NPC, но не игроков, не городских NPC и не владельца.
- `ProjectileType::TruffleSpore` (Projectile 590, 96×20) и серверный спавн: раз в 2.5 с Truffle ищет ближайшего враждебного NPC в 40 тайлах и выпускает спору (урон 20 — проектное значение, 240 px/s).
- Спрайт: `Projectile_590` (96×20, измерено).
- Проверено: `the_truffle_defends_itself_with_spores` (слизень получает урон), полный `cargo test --workspace` зелёный (946 тестов), clippy зелёный.
- Осталось по ADR 0011: Phase 4 (сетевой магазин).

## 2026-12-23 · M4: Flying Snake

- Flying Snake (оригинальный NPC 226): `NpcType::FlyingSnake = 282`, 32×20 (провизорно, хитбокс не публикуется), 260 HP, урон 85, defense 28, KB resist 0.35.
- AI: общий `Ai::Bat { timer }` (Bat AI, «судорожный» полёт к игроку) — совпадает с оригинальным aiStyle 14.
- Спавн: добавлена в `UNDERGROUND` (Jungle Temple не смоделирован), без Hardmode-гейта.
- Спрайт: `NPC_226` (64×62, 4 кадра; лист 64×248).
- Спека: docs/specs/npc_flying_snake.md.
- Проверено: `flying_snake_matches_the_original`, golden-снимки регенерированы (диффом только строка Flying Snake), полный `cargo test --workspace` зелёный (947 тестов), clippy зелёный.

## 2026-12-23 · M4: Antlion Larva

- Antlion Larva (оригинальный NPC 582): `NpcType::AntlionLarva = 283`, 18×14 (провизорно, хитбокс не публикуется), 30 HP, урон 10, defense 2, KB resist 0.25.
- `Ai::AntlionLarva { jump_timer }`: `update_fighter` со `LARVA_FIGHTER` (180 px/s, высокий прыжок).
- Спавн: в таблицы не добавлена (в оригинале только из Antlion Eggs), доступна через `--spawn-npc`; hardmode-флаг в реестре `false`.
- Спрайт: `NPC_582` (34×36, 4 кадра; лист 34×144).
- Спека: docs/specs/npc_antlion_larva.md.
- Проверено: `antlion_larva_matches_the_original`, golden-снимки регенерированы (диффом только строка Antlion Larva), полный `cargo test --workspace` зелёный (948 тестов), clippy зелёный.

## 2026-12-23 · M4: Angry Dandelion

- Angry Dandelion (оригинальный NPC 628): `NpcType::AngryDandelion = 284`, 22×40 (вторичные данные), 50 HP, урон 15, defense 0, KB resist 1.0; неподвижен.
- `Ai::AngryDandelion { attack_timer, aiming }`: целится в прямоугольнике 62.5×12.5 тайла при прямой видимости и стреляет раз в 0.67 с (одно семя; оригинал выпускает 1–3).
- Снаряд: `ProjectileType::DandelionSeed` (Projectile 836, 4×4), урон 14, 240 px/s, только если ветер не против цели.
- Спавн: добавлен в `FOREST_DAY` (Windy Day не смоделирован), allow-list дневного теста расширен.
- Спрайты: `NPC_628` (70×46, 17 кадров), `Projectile_836` (14×20).
- Спека: docs/specs/npc_angry_dandelion.md.
- Проверено: `angry_dandelion_matches_the_original_and_fires_seeds`, golden-снимки регенерированы (диффом только строка Angry Dandelion), полный `cargo test --workspace` зелёный (949 тестов), clippy зелёный.

## 2026-12-23 · M4: Жуки (Cochineal/Cyan/Lac Beetle)

- Семейство жуков (оригинальные NPC 217/218/219): `NpcType::CochinealBeetle = 285`, `CyanBeetle = 286`, `LacBeetle = 287`; все 28×20 (вторичные данные), 40 HP, урон 20, defense 10.
- Общий `Ai::Beetle { jump_timer }`: `update_fighter` со `BEETLE_FIGHTER` (100 px/s).
- Спавн: все три в `UNDERGROUND` (Cavern/Ice/Jungle не смоделированы), Hardmode-флаг `false`.
- Спрайты: `NPC_217` (34×24, 2 кадра), `NPC_218` (34×22, 2), `NPC_219` (32×28, 2).
- Спека: docs/specs/npc_beetles.md.
- Проверено: `beetles_match_the_original`, golden-снимки регенерированы (диффом только три строки жуков), полный `cargo test --workspace` зелёный (950 тестов), clippy зелёный.

## 2026-12-23 · M4: Yeti

- Yeti (оригинальный NPC 343): `NpcType::Yeti = 288`, 38×48 (провизорно), 3500 HP, урон 140, defense 50, KB resist 100%.
- `Ai::Yeti { jump_timer }`: `update_fighter` со `YETI_FIGHTER` (120 px/s).
- Спавн: добавлен в `FROST_MOON_ENEMIES`, Hardmode-флаг в реестре.
- Спрайт: `NPC_343` (82×90, 10 кадров; лист 82×900).
- Спека: docs/specs/npc_yeti.md.
- Проверено: `yeti_matches_the_original`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (951 тест), clippy зелёный.

## 2026-12-23 · M4: Nutcracker

- Nutcracker (оригинальные NPC 348/349): `NpcType::Nutcracker = 289` (1800 HP, урон 80, defense 26, KB 0.60) и `NpcType::SpinningNutcracker = 290` (1800 HP, урон 100, defense 42, KB 0.90), оба 24×56 (провизорно).
- `Ai::Nutcracker { jump_timer }`: при HP < 55% форма 348 превращается в 349 (`transform`, жизнь сохраняется); спеки 120 и 372 px/s.
- Спавн: добавлен в `FROST_MOON_ENEMIES`, Hardmode-флаг в реестре.
- Спрайты: `NPC_348` (9 кадров 66×98), `NPC_349` (8 кадров 66×98).
- Спека: docs/specs/npc_nutcracker.md.
- Проверено: `nutcracker_becomes_a_spinning_form_below_half_health`, полный `cargo test --workspace` зелёный (952 теста), clippy зелёный.

## 2026-12-23 · M4: Krampus

- Krampus (оригинальный NPC 351): `NpcType::Krampus = 291`, 18×90 (вторичные данные), 2500 HP, урон 100, defense 40, KB resist 0.90.
- `Ai::Krampus { jump_timer }`: `update_fighter` со `KRAMPUS_FIGHTER` (120 px/s).
- Спавн: добавлен в `FROST_MOON_ENEMIES` (5 записей), Hardmode-флаг в реестре.
- Спрайт: `NPC_351` (82×134, 10 кадров; лист 82×1340).
- Спека: docs/specs/npc_krampus.md.
- Проверено: `krampus_matches_the_original`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (953 теста), clippy зелёный.

## 2026-12-23 · M4: Elf Archer

- Elf Archer (оригинальный NPC 350): `NpcType::ElfArcher = 292`, 18×40 (провизорно), 900 HP, урон 70, defense 30, KB resist 0.55.
- AI: переиспользован `Ai::SkeletonArcher { jump_timer, attack_timer, aiming }` (fighter-стрелок).
- Снаряд: серверная ветка Elf Archer выпускает `ProjectileType::Arrow`, урон 90, 480 px/s (проектное), On Fire! 7 с в 1/3 случаев.
- Спавн: добавлен в `FROST_MOON_ENEMIES` (6 записей), Hardmode-флаг в реестре.
- Спрайты: `NPC_350` (46×48, 20 кадров), `Projectile_82` (14×32, в спрайте уже общий Arrow-маппинг).
- Спека: docs/specs/npc_elf_archer.md.
- Проверено: `elf_archer_matches_the_original_and_fires`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (954 теста), clippy зелёный.

## 2026-12-23 · M4: Present Mimic

- Present Mimic (оригинальный NPC 341): `NpcType::PresentMimic = 293`, 24×24 (вторичные данные), 900 HP, урон 100, defense 32, KB resist 0.75; переиспользует `Ai::Mimic`.
- `frame_override` учитывает тип: Present Mimic показывает кадр 0 в маскировке и кадры 1–5 при раскрытии; обычный Mimic не изменился.
- Спавн: добавлен в `FROST_MOON_ENEMIES` (7 записей), Hardmode-флаг в реестре.
- Спрайт: `NPC_341` (32×32, 9 кадров; лист 32×288).
- Спека: docs/specs/npc_present_mimic.md.
- Проверено: `present_mimic_matches_the_original`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (955 тестов), clippy зелёный.

## 2026-12-23 · M4: Santa-NK1

- Santa-NK1 (оригинальный NPC 346): `NpcType::SantaNK1 = 294`, 112×140 (вторичные данные), 18000 HP, урон 120, defense 56, KB resist 1.0.
- `Ai::SantaNK1 { attack_timer }`: парит к игроку (80 px/s), интервал атаки `0.13 + 0.14·HP/max` с.
- Сервер: взвешенный выбор одного из четырёх оружий на атаку (пуля/ракета/подарок/шип) с уроном 72/84/100/160, 360 px/s. Новые `ProjectileType::Missile` (58), `Present` (59), `Spike` (60); `DeadeyeBullet` уже использует `Projectile_180`.
- Спавн: `FROST_MOON_ENEMIES` (8 записей), Hardmode-флаг в реестре.
- Спрайты: `NPC_346` (гипотеза 8 кадров по 126×180), `Projectile_350` (16×32), `351` (46×58, 2 кадра), `352` (30×30).
- Спека: docs/specs/npc_santa_nk1.md.
- Проверено: `santa_nk1_matches_the_original_and_attacks`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (956 тестов), clippy зелёный.

## 2026-12-23 · M4: Flocko

- Flocko (оригинальный NPC 352): `NpcType::Flocko = 295`, 24×24 (провизорно), 450 HP, урон 75, defense 8, KB resist 0.60.
- AI: общий `Ai::Flying` (прямой полёт к цели с коллизией).
- Спавн: добавлен в `FROST_MOON_ENEMIES` (9 записей), Hardmode-флаг в реестре.
- Спрайт: `NPC_352` (58×58, 6 кадров; лист 58×348).
- Спека: docs/specs/npc_flocko.md.
- Проверено: `flocko_matches_the_original`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (957 тестов), clippy зелёный.

## 2026-12-23 · M4: Mourning Wood

- Mourning Wood (оригинальный NPC 325): `NpcType::MourningWood = 296`, 60×80 (провизорно), 14000 HP, урон 120, defense 34, KB resist 1.0.
- `Ai::MourningWood { attack_timer }`: ходит 60 px/s с гравитацией без прыжков, атака раз в 1.5 с.
- Снаряды: новые `ProjectileType::FlamingWood` (61) и `GreekFire` (62); сервер выбирает 50/50, урон 100/80, 300 px/s, у Greek Fire гравитация 720.
- Спавн: `PUMPKIN_MOON_ENEMIES` (4 записи), Hardmode-флаг в реестре.
- Спрайт: `NPC_325` (гипотеза 8 кадров по 248×235; лист 248×1880).
- Спека: docs/specs/npc_mourning_wood.md.
- Проверено: `mourning_wood_matches_the_original_and_attacks`, полный `cargo test --workspace` зелёный (958 тестов), clippy зелёный.

## 2026-12-23 · M4: Headless Horseman

- Headless Horseman (оригинальный NPC 315): `NpcType::HeadlessHorseman = 297`, 60×50 (провизорно), 5000 HP, урон 130, defense 40, KB resist 1.0.
- `Ai::HeadlessHorseman { jump_timer, attack_timer }`: Unicorn AI через `update_ground_fighter` со `HORSEMAN_FIGHTER` (300 px/s); атака раз в 3 с.
- Снаряд: `ProjectileType::PumpkinHead` (Projectile 1001, 26×28), урон 80, 240 px/s; самонаведение и волновая траектория не реализованы.
- Спавн: `PUMPKIN_MOON_ENEMIES` (5 записей), Hardmode-флаг в реестре.
- Спрайт: `NPC_315` (116×90, 11 кадров; лист 116×990).
- Спека: docs/specs/npc_headless_horseman.md.
- Проверено: `headless_horseman_matches_the_original`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (959 тестов), clippy зелёный.

## 2026-12-23 · M4: Elf Copter

- Elf Copter (оригинальный NPC 347): 50×50 (вторичные данные), 1200 HP, урон 60, defense 28, KB resist 0.60, `no_collision`.
- `Ai::ElfCopter { attack_timer, aiming }`: летит к игроку сквозь блоки (140 px/s), стреляет раз в 0.6 с при цели ≤700 px и прямой видимости.
- Снаряд: `ProjectileType::DeadeyeBullet` (Projectile 180), урон 64, 480 px/s.
- Спавн: `FROST_MOON_ENEMIES` (10 записей), Hardmode-флаг в реестре.
- Спрайт: `NPC_347` (84×60, 8 кадров; лист 84×480).
- Спека: docs/specs/npc_elf_copter.md.
- Проверено: `elf_copter_matches_the_original_and_fires`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (960 тестов), clippy зелёный.

## 2026-12-23 · M4: Pirate Captain и Parrot

- Pirate Captain (оригинальный NPC 216): `NpcType::PirateCaptain = 299`, 18×40 (провизорно), 3000 HP, урон 70, defense 30, KB resist 1.0.
- `Ai::PirateCaptain { jump_timer, attack_timer }`: fighter + атака раз в 1 с; сервер чередует Deadeye Bullet (урон 30, 480 px/s) и Cannonball (урон 200, 300 px/s).
- Parrot (оригинальный NPC 252): `NpcType::Parrot = 300`, 32×32 (вторичные данные), 100 HP, урон 80, defense 12, KB resist 0.30; общий `Ai::Flying`.
- Спавн: оба добавлены в `PIRATE_ENEMIES` (4 записи), Hardmode-флаг в реестре.
- Спрайты: `NPC_216` (60×60, 20 кадров), `NPC_252` (44×44, 5 кадров).
- Спеки: docs/specs/npc_pirate_captain.md, docs/specs/npc_parrot.md.
- Проверено: `pirate_captain_matches_the_original`, `parrot_matches_the_original`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (962 теста), clippy зелёный.

## 2026-12-23 · M4: Городские NPC, Phase 4a (протокол магазина)

- Новый `crates/terraria-net/src/shop_sync.rs`: extension-сообщение `SHOP_SYNC` (id 255; 254 занят сундуками) с видами OPEN/CONTENTS/BUY/CLOSE, `ShopRow { item, price }` (цена в меди, `u32`), лимит 64 строки, валидация вида и строк с ценой без предмета; 7 unit-тестов.
- Зарегистрирован в `terraria-net/src/lib.rs`.
- Проверено: `cargo test -p terraria-net shop_sync` (7 тестов), полный `cargo test --workspace` зелёный (969 тестов), clippy зелёный.
- Дальше: серверная обработка SHOP_OPEN/BUY и клиентский магазин в connected-режиме.

## 2026-12-23 · M4: Crimslime, Toxic Sludge и Umbrella Slime

- Crimslime (оригинальный NPC 183): `NpcType::Crimslime = 301`, 44×33 (вторичные данные), 200 HP, урон 60, defense 26, KB resist 0.
- Toxic Sludge (оригинальный NPC 141): `NpcType::ToxicSludge = 302`, 37×30 (вторичные данные, scale 1.1), 150 HP, урон 50, defense 18, KB resist 0.20.
- Umbrella Slime (оригинальный NPC 225): `NpcType::UmbrellaSlime = 303`, 24×18 (провизорно), 35 HP, урон 10, defense 5, KB resist 0.25.
- Все три используют общий `Ai::Slime`; контактные дебаффы: Crimslime — Darkness 25% на 15 с, Toxic Sludge — Poisoned 50% на 10 с, Umbrella Slime — без дебаффа.
- Спавн: Crimslime и Toxic Sludge добавлены в `UNDERGROUND` (142 записи; Crimson/Corruption не моделируются), Umbrella Slime добавляется в пул при дожде на поверхности. Hardmode-флаги: Crimslime и Toxic Sludge — true, Umbrella Slime — false.
- Спрайты: `NPC_183` (44×34, 2 кадра), `NPC_141` (60×36, 3 кадра), `NPC_225` (24×30, сетка 2×4 — вывод по аналогии).
- Спеки: docs/specs/npc_crimslime.md, docs/specs/npc_toxic_sludge.md, docs/specs/npc_umbrella_slime.md.
- Проверено: `crimslime_matches_the_original`, `toxic_sludge_matches_the_original`, `umbrella_slime_matches_the_original`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (972 теста), clippy зелёный.

## 2026-12-23 · M4: Городские NPC, Phase 4b (серверный магазин)

- `terraria-net`: очередь `SHOP_SYNC` от клиентов (`take_pending_shops`, лимит 1024), `ServerMessage::Shop`, `send_shop` у клиента и сплит-отправителя.
- `terraria-entities`: общая `town::buy` (атомарная покупка через клон инвентаря); клиентский `shop::buy` делегирует ей.
- `terraria-server`: `apply_shop_sync` — SHOP_OPEN отвечает SHOP_CONTENTS строками из серверной таблицы `shop_entries`/`resolve_shop`; SHOP_BUY проверяет NPC по net_id, берёт цену только с сервера, списывает монеты и выдаёт предмет, затем отправляет клиенту обновлённый инвентарь с новым sequence.
- Клиент: connected-режим открывает магазин через SHOP_OPEN, показывает строки сервера, покупает через SHOP_BUY и закрывает через SHOP_CLOSE; локальная покупка остаётся для одиночной игры.
- Ограничение: проверки дистанции до NPC нет (как и у сундуков), прогресс мира для строк магазина не моделируется.
- Проверено: TCP-тест `shop_rows_are_requested_and_bought` (сервер отдаёт строки Truffle, покупка Mushroom Cap за 2 золота списывает монеты и выдаёт предмет), полный `cargo test --workspace` зелёный (973 теста), clippy зелёный.

## 2026-12-23 · M4: Goblin Archer и Frost Legion (Snowman Gangsta, Mister Stabby, Snow Balla)

- Goblin Archer (оригинальный NPC 111): `NpcType::GoblinArcher = 304`, 17×36 (вторичные данные), 80 HP, урон 20, defense 6, KB resist 0.30; переиспользован `Ai::SkeletonArcher`; сервер стреляет деревянной стрелой (`ProjectileType::Arrow`, урон 22, 360 px/s).
- Snowman Gangsta (NPC 143): `NpcType::SnowmanGangsta = 305`, 26×40 (провизорно), 200 HP, урон 50, defense 20, KB resist 0.40; пуля `ProjectileType::SnowmanBullet` (65) летит строго горизонтально, урон 50 (не публикуется), 360 px/s.
- Mister Stabby (NPC 144): `NpcType::MisterStabby = 306`, 26×40 (провизорно), 240 HP, урон 65, defense 26, KB resist 0.40; общий `Ai::Skeleton`.
- Snow Balla (NPC 145): `NpcType::SnowBalla = 307`, 26×40 (вторичные данные), 220 HP, урон 55, defense 22, KB resist 0.40; снежок `ProjectileType::SnowBall` (64), урон 70, 300 px/s, гравитация 720.
- Frost Legion как событие не реализован: снеговики пока без естественного спавна (задокументировано в спеках). Goblin Archer добавлен в `GOBLIN_ENEMIES` (4 записи); тест `invasion_spawns_goblins` обобщён на любой гоблинский вид.
- Спрайты: `NPC_111` (56×56, 21 кадр), `NPC_143` (32×58, 8), `NPC_144` (70×58, 5), `NPC_145` (28×58, 14), `Projectile_109` (14×14), `Projectile_110` (2×20).
- Спеки: docs/specs/npc_goblin_archer.md, npc_snowman_gangsta.md, npc_mister_stabby.md, npc_snow_balla.md.
- Проверено: полный `cargo test --workspace` зелёный (980 тестов), clippy зелёный.

## 2026-12-23 · M4: Martian Officer, Gigazapper и Martian Walker

- Martian Officer (оригинальный NPC 383): `NpcType::MartianOfficer = 308`, 28×42 (провизорно), 300 HP, урон 75, defense 50, KB resist 0.75; `Ai::MartianOfficer` с Bubble Shield (1000 HP, defense 20, восстановление через 3 с после разрушения; пока щит цел, офицер неуязвим).
- Gigazapper (NPC 389): `NpcType::Gigazapper = 309`, 30×44 (провизорно), 600 HP, урон 75, defense 38, KB resist 0.70; общий `Ai::SkeletonArcher`; копьё `ProjectileType::GigazapperSpear` (66) по `Projectile_437` (14×16), урон 50, 360 px/s, Electrified 6 с.
- Martian Walker (NPC 520): `NpcType::MartianWalker = 310`, 60×90 (провизорно), 2000 HP, урон 60, defense 40, KB resist 1.0; `Ai::MartianWalker` — fighter 240 px/s и лазер раз в 0.25 с при цели ≤700 px, прямой видимости и на земле; `ProjectileType::MartianWalkerLaser` (67) по `Projectile_592` (6×46), урон 70, 600 px/s.
- `BuffKind::Electrified` добавлен (id 20); эффект «движение ранит» не подключён.
- Спавн: все трое в `MARTIAN_MADNESS_ENEMIES` (4 записи), Hardmode-флаги в реестре.
- Спрайты: `NPC_383` (32×46, 9 кадров), `NPC_389` (42×46, 9), `NPC_520` (100×114, 8), `Projectile_437` (14×16), `Projectile_592` (6×46).
- Спеки: docs/specs/npc_martian_officer.md, npc_gigazapper.md, npc_martian_walker.md.
- Проверено: полный `cargo test --workspace` зелёный (983 теста), clippy зелёный.

## 2026-12-23 · M4: Scutlix и Scutlix Gunner (пара «скакун + наездник»)

- Scutlix (оригинальный NPC 391): `NpcType::Scutlix = 311`, 60×40 (вторичные данные), 600 HP, урон 85, defense 30, KB resist 0.90; `Ai::ScutlixMount` (fighter).
- Scutlix Gunner (NPC 390): `NpcType::ScutlixGunner = 312`, 18×40 (вторичные данные), 350 HP, урон 65, defense 30, KB resist 0; `Ai::ScutlixGunner` с лазером (`ProjectileType::ScutlixLaser` (68) по `Projectile_438`, 6×46), урон 60, 600 px/s, интервал 0.67 с (экстраполяция с Ray Gunner).
- Связь по ADR-решению oracle: `MountPair { mount, rider }` в `GameState` по образцу `prime_arms`; `add_npc` при спавне Scutlix создаёт наездника, `update_mounts` пиннит его к скакуну и снимает пару при смерти любой стороны (`dismount()` оставляет выжившего самостоятельным). Сеть не менялась: каждая половина синхронизируется своим `NpcSync`.
- Спавн: `Scutlix` в `MARTIAN_MADNESS_ENEMIES` (5 записей); наездник создаётся связью и не даёт отдельного очка события.
- Спрайты: `NPC_391` (90×81, 4 кадра), `NPC_390` (32×52, 5 кадров).
- Спека: docs/specs/npc_scutlix.md.
- Проверено: `scutlix_pair_matches_the_original`, `a_rider_sits_on_its_mount`, `a_scutlix_spawns_with_its_gunner_and_stays_mounted`, `killing_a_mount_frees_its_gunner`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (987 тестов), clippy зелёный.

## 2026-12-23 · M4: Tesla Turret и Gray Grunt

- Tesla Turret (оригинальный NPC 387): `NpcType::TeslaTurret = 313`, 20×50 (вторичные данные), 200 HP, урон 10, defense 40, KB resist 1.0; `Ai::TeslaTurret` — неподвижна, 2 с развёртывания с неуязвимостью, болт раз в 3 с; удар ставит следующий болт через 1.5 с.
- Electric Bolt: `ProjectileType::ElectricBolt` (69) по `Projectile_435` (34×64), урон 70, 360 px/s, Electrified 5 с с шансом 2/3.
- Gray Grunt (NPC 385): `NpcType::GrayGrunt = 314`, 26×44 (провизорно), 750 HP, урон 80, defense 30, KB resist 1.0; общий `Ai::Skeleton`.
- Спавн: Gray Grunt добавлен в `MARTIAN_MADNESS_ENEMIES` (6 записей); Tesla Turret не спавнится событием (в оригинале строится инженером), Hardmode-флаг в реестре.
- Спрайты: `NPC_387` (32×52, 2 кадра), `NPC_385` (28×44, 9 кадров), `Projectile_435` (34×64).
- Спеки: docs/specs/npc_tesla_turret.md, docs/specs/npc_gray_grunt.md.
- Проверено: полный `cargo test --workspace` зелёный (989 тестов), clippy зелёный.

## 2026-12-23 · M4: Martian Engineer

- Martian Engineer (оригинальный NPC 386): `NpcType::MartianEngineer = 315`, 18×40 (вторичные данные), 400 HP, урон 40, defense 34, KB resist 0.60.
- `Ai::MartianEngineer { jump_timer, build_timer }`: fighter; раз в 3 с ищет место под туррель (3×4 свободно и без лавы над solid-полом в прямоугольнике 5×5) и оставляет `turret_request`; удар ставит таймер 1 с.
- `GameState::build_engineer_turrets` создаёт Tesla Turret с лимитом `TURRETS_PER_ENGINEER = 4` на каждого живого инженера.
- Спавн: `MARTIAN_MADNESS_ENEMIES` (7 записей), Hardmode-флаг в реестре.
- Спрайт: `NPC_386` (32×46, 11 кадров).
- Спека: docs/specs/npc_martian_engineer.md.
- Ограничение: у NPC нет дебаффов, поэтому правила Confused задокументированы, но не смоделированы.
- Проверено: `martian_engineer_matches_the_original`, `a_martian_engineer_builds_a_tesla_turret`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (991 тест), clippy зелёный.

## 2026-12-23 · M4: Martian Probe и Ray Gunner

- Martian Probe (оригинальный NPC 399): `NpcType::MartianProbe = 316`, 30×30 (провизорно), 500 HP, урон 5, defense 5, KB resist 1.0.
- `Ai::MartianProbe { escape_timer, detected }`: летит; при игроке в 800 px (радиус не публикуется) и прямой видимости переходит в побег — `no_collision`, подъём 240 px/s, таймер 3 с или верх мира → `probe_escape`. `GameState::apply_probe_escapes` запускает Martian Madness (если события нет), щуп исчезает.
- Ray Gunner (NPC 382): `NpcType::RayGunner = 317`, 18×40 (вторичные данные), 350 HP, урон 50, defense 25, KB resist 0.65; переиспользован `Ai::ScutlixGunner` в пешем режиме (лазер раз в 0.67 с) — в оригинале наездник Scutlix буквально превращается в Ray Gunner.
- Спавн: Ray Gunner в `MARTIAN_MADNESS_ENEMIES` (8 записей); естественный спавн щупа не подключён (его условия Space/внешние трети не моделируются), Hardmode-флаги в реестре.
- Спрайты: `NPC_399` (42×80, 8 кадров), `NPC_382` (40×46, 9 кадров).
- Спеки: docs/specs/npc_martian_probe.md, docs/specs/npc_ray_gunner.md.
- Проверено: `martian_probe_matches_the_original`, `a_martian_probe_escape_starts_martian_madness`, `ray_gunner_matches_the_original_and_fires`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (994 теста), clippy зелёный.

## 2026-12-23 · M4: Brain Scrambler

- Brain Scrambler (оригинальный NPC 381): `NpcType::BrainScrambler = 318`, 18×40 (вторичные данные), 350 HP, урон 50, defense 25, KB resist 0.65; переиспользован пеший `Ai::ScutlixGunner` (болт раз в 0.67 с).
- Brain Scrambling Bolt: `ProjectileType::BrainScramblingBolt` (70) по `Projectile_436` (26×56), урон 48, 360 px/s (скорость не публикуется), Confused 5 с с шансом 3/5.
- Спавн: `MARTIAN_MADNESS_ENEMIES` (9 записей), Hardmode-флаг в реестре.
- Спрайт: `NPC_381` (40×48, 9 кадров).
- Спека: docs/specs/npc_brain_scrambler.md.
- Проверено: `brain_scrambler_matches_the_original_and_fires`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (995 тестов), clippy зелёный.

## 2026-12-23 · M4: Рыбалка, фундамент (Fishing Power и математика поклёвки)

- Новый `terraria-entities::fishing`: `FishingGear { rod, bait, item_bonus, chum }`, `FishingContext { time, raining, cloudy, moon, blood_moon, water_tiles, liquid }`, `MoonPhase` (8-ночный цикл, множители ×1.1/×1.05/×1.0/×0.95/×0.9).
- `clock_hour` раскладывает сжатый цикл проекта на часы оригинала (день 4:30–19:30, ночь 19:30–4:30); `time_multiplier` повторяет окна вики (×1.3 утром/вечером, ×0.8 днём и глубокой ночью).
- `weather_multiplier` (Cloudy ×1.1, Rain ×1.2 складываются), `size_factor` (линейный штраф: 75 тайлов → 0.25, 300+ → 1.0 для воды; 50/200 для мёда), `can_fish` (минимум 75/50; Shimmer и лава отменяют).
- `fishing_power` = снаряжение × время × погода × луна (Blood Moon заменяет фазу) × размер + Chum Bucket × размер.
- `catch_counter_gain`, `bite_chance` (clamp 100), `reel_time`, `bait_loss_chance` (Tackle Box), `line_break_chance` (High Test Fishing Line), `water_body_tiles` (flood fill связной жидкости, кап 4096).
- 10 unit-тестов; `docs/specs/fishing.md` переведена в статус «частично».
- Проверено: `cargo test -p terraria-entities fishing` (10 тестов), полный `cargo test --workspace` зелёный (1005 тестов), clippy зелёный.

## 2026-12-23 · M4: Рыбалка, автомат поплавка и категории улова

- `Bobber` (power, high_test_line, seed) в `terraria-entities::fishing`: состояния Idle/Waiting/Biting/Caught/Lost; счётчик растёт на `2.5 + 23·FP/600`, при >660 выполняется проверка `(75+FP)/2 %` со сбросом счётчика.
- Поклёвка: 2–3 «дёргания», окно `reel_timer = FP + 91..240`, уменьшается на 1–3 за тик; пропуск окна → Lost. `reel()` во время поклёвки → Caught, но без High Test Fishing Line 1/7 шанс обрыва.
- `CatchQuality` (Ord) и `CatchKind { Junk, Crate, Fish(quality) }`; `junk_chance` = ((49−FP)/50)² только при штрафе размера и FP < 49; `quality_denominator` (150/300/1050/2250/4500, делённые на FP), `crate_denominator` (10 или 4 с Crate Potion); `catch_kind` проверяет мусор → ящик → качества от редчайшего к обычному.
- 7 новых unit-тестов (17 в модуле).
- Проверено: полный `cargo test --workspace` зелёный (1012 тестов), clippy зелёный.

## 2026-12-23 · M4: Рыбалка, ящики и Blood Moon

- `CatchBiome` (12 групп) и `CrateType` (11 семейств): `crate_type` выбирает биомное семейство ящика (Jungle, Corrupt, Crimson, Hallowed, Dungeon, Frozen, Oasis, Ocean, Obsidian, Wooden по умолчанию); стандартные тиры Wooden/Iron/Golden не моделируются.
- `BloodMoonCatch` и `blood_moon_catch(rng, hardmode, chum_caster)`: 1/6 шанс врага (1/3 с Chum Caster); Pre-Hardmode — Zombie Merman или Wandering Eye Fish (50/50); Hardmode — Dreadnautilus 1/10, иначе четыре врага поровну.
- `docs/specs/fishing.md` дополнена чисто-комнатными таблицами: 11 удочек с power, 46 приманок (ключевые с power), аксессуары и бонусы, рыба по биомам, ящики, квест-рыба, мусор и Blood Moon-подмена.
- 2 новых unit-теста (19 в модуле).
- Проверено: полный `cargo test --workspace` зелёный (1014 тестов), clippy зелёный.

## 2026-12-23 · M4: Рыбалка, срез в клиент (предметы и сессия)

- Item-пространство: `Wood Fishing Pole` (130), `Worm` (131), рыбы Bass/Trout/Salmon/Neon Tetra/Ebonkoi/Princess Fish (132–137), `Wooden Crate` (138), `Old Shoe` (139) в общем `ItemRegistry::prototype`.
- `terraria-entities::fishing`: `pole_power` (Wood 5), `bait_power` (Worm 25), `catch_item` (качество → рыба, ящик/мусор).
- Новый `terraria-client::fishing::FishingSession`: power из удочки/бейта/времени/размера водоёма, `can_cast_at`, продвижение поплавка, `reel` → `Catch { item, bait_consumed }`.
- `app.rs`: состояние `fishing`; ПКМ удочкой у воды забрасывает поплавок в тайл курсора (нужно ≥75 связных тайлов), повторный ПКМ во время поклёвки вытягивает улов в инвентарь и с шансом списывает бейт; поплавок рисуется overlay-ом (красный при поклёвке); в стартовый инвентарь добавлены удочка и 20 червей; в connected-режиме рыбалка пока отключена (нет сетевого протокола).
- `docs/specs/fishing.md`: добавлены снасти (11 удочек, приманки, аксессуары) и таблица рыб по биомам.
- Проверено: `a_cast_in_water_builds_power`, `small_water_cannot_be_fished`, `a_bite_can_be_reeled_into_a_catch`, `fishing_items_are_known`, полный `cargo test --workspace` зелёный (1018 тестов), clippy зелёный.

## 2026-12-23 · M4: Рыбалка, квесты Angler (данные)

- `terraria-entities::fishing`: `QuestPlace` (18 мест ловли), `QuestFish { name, place }`, `QUEST_FISH` (все 41 квестовая рыба в порядке таблицы оригинала) и `daily_quest(rng, corruption)` — выбор квеста дня, который никогда не выдаёт рыбу отсутствующего «злого» биома (Corruption ↔ Crimson).
- `docs/specs/fishing.md`: раздел об Angler (спасение и заселение, ежедневный квест в 4:30, ограничение на удержание рыбы, фиксированные и случайные награды, аксессуары, монетная формула, bait).
- 2 новых unit-теста (22 в модуле рыбалки).
- Проверено: `every_quest_fish_is_listed`, `daily_quests_skip_the_absent_evil_biome`, полный `cargo test --workspace` зелёный (1020 тестов), clippy зелёный.

## 2026-12-23 · M4: Рыбалка, состояние квеста Angler

- `QuestState { day, fish, delivered }`: `new` (первый квест), `advance` (переролл только при смене дня), `can_catch` (квест не сдан и рыба ещё не в инвентаре), `deliver` (сдача строго однократная).
- 2 новых unit-теста (24 в модуле рыбалки).
- Проверено: `quests_advance_once_per_day`, `a_quest_fish_is_delivered_once`, полный `cargo test --workspace` зелёный (1022 теста), clippy зелёный.

## 2026-12-23 · M4: Angler как городской NPC

- Angler (оригинальный NPC 369): `NpcType::Angler = 319`, 24×40 (провизорно), 250 HP, урон 10, defense 15, KB resist 0.50, `Ai::TownNpc`, pre-Hardmode.
- `update_town_npcs` теперь перебирает `[Truffle, Angler]`; попутно исправлен баг: занятый дом сразу добавляется в `occupied`, иначе два NPC могли получить один дом.
- Спрайт: `NPC_369` (40×58, 23 кадра по арифметике листа 40×1334; сетка не публикуется).
- Спека: docs/specs/npc_angler.md; Sleeping Angler, спасение из Ocean и метание Frost Daggerfish не реализованы.
- Проверено: `an_angler_moves_into_a_house`, `a_truffle_moves_into_a_mushroom_house`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1023 теста), clippy зелёный.

## 2026-12-23 · M4: Рыбалка, награды Angler

- `FixedReward`/`fixed_reward`: вехи 5 (Fuzzy Carrot), 10 (Angler Hat), 15 (Angler Vest), 20 (Angler Pants), 25 (Bottomless Water Bucket), 30 (Golden Fishing Rod).
- `coin_units`/`coin_reward`: точная формула вики `floor(floor(floor((Quests+50)/2) · R · 0.0015) · 1.5)` с R = 50–200, ×2 в Hardmode, ×2 в Expert. Конверсия «единиц» в медь не публикуется: в проекте 1 единица = 1 серебро, кап 99 серебра ниже 100 единиц и 10 золота выше.
- `QuestBait`/`bait_reward`: Master Bait 1/15, иначе Journeyman 1/5, иначе Apprentice; 1–7 штук.
- 3 новых unit-теста (27 в модуле рыбалки).
- Проверено: `fixed_rewards_land_on_milestones`, `coin_rewards_grow_and_scale`, `bait_rewards_cover_every_kind`, полный `cargo test --workspace` зелёный (1026 тестов), clippy зелёный.

## 2026-12-23 · M4: Рыбалка, пулы наград Angler и панель квеста

- Item-пространство: 24 новые записи 140–163 (Golden Fishing Rod, Hotline Fishing Hook, Fin Wings, Bottomless Water Bucket, Super Absorbant Sponge, Golden Bug Net, Fish Hook, Minecarp, наборы Mermaid и Fish Costume, 7 аксессуаров, Fishing/Sonar/Crate Potion); `pole_power`: Golden 50, Hotline 45.
- `ACCESSORY_POOL` (7 предметов) и `MainReward { Item, Set, Potions }` с `main_reward`: условные награды по базовым шансам вики в её порядке; аксессуары одной веткой 1/35 с равномерным выбором среди не имеющихся; иначе зелья по 2–5. Точные шансы отдельных аксессуаров не публикуются.
- Клиент: панель квеста Angler по клику на NPC (рыба дня и место ловли, детерминированно по дню мира), закрывается кликом или Escape, фон через `quest_hud`.
- 3 новых unit-теста (30 в модуле рыбалки).
- Проверено: `angler_main_rewards_respect_conditions`, `owned_accessories_are_never_rewarded`, `potion_fallback_comes_in_twos_to_fives`, полный `cargo test --workspace` зелёный (1029 тестов), clippy зелёный.

## 2026-12-23 · M4: Рыбалка, квестовые рыбы и доставка квеста

- Item-пространство: 48 новых записей 164–211 (41 квестовая рыба, Apprentice/Journeyman/Master Bait, Fuzzy Carrot и три части Angler-армора) через helper `simple`.
- `terraria-entities::fishing`: `QUEST_FISH_ITEMS` (параллельно `QUEST_FISH`) и `quest_fish_item`; `bait_power` для трёх приманок Angler; `QuestBait::item`, `FixedReward::item`; `QuestState::can_catch`/`deliver` теперь работают по item id.
- `terraria-client::fishing::quest_reward_items`: веха `fixed_reward`, main-награда `main_reward`, монеты `coin_reward` в монетных предметах и bait `bait_reward`.
- `app.rs`: панель Angler доставляет рыбу из инвентаря строго через `QuestState`, считает выполненные квесты и выдаёт награды в инвентарь; панель показывает статус сдачи на сегодня.
- 2 новых unit-теста в entities (31 в модуле рыбалки) и 1 в клиенте (149 в клиентской библиотеке).
- Проверено: `quest_items_and_rewards_are_mapped`, `a_delivered_quest_grants_rewards`, полный `cargo test --workspace` зелёный (1031 тест), clippy зелёный.

## 2026-12-23 · M4: Рыбалка, таблица улова чистого биома

- `CatchLayer` (Any/Underground), `CatchEntry { item, quality, chance, layer }`, `catch_table` и `pick_catch`: слоты качества проверяются независимо от редчайшего к обычному, строки группы — в порядке таблицы, подземные строки работают только под землёй.
- `PURE_CATCHES`: в подземелье Specular Fish (Plentiful 33%, Uncommon 25%), Armored Cavefish (Uncommon 75%), Stinkfish (Rare 100%), Rockfish (Very Rare 50%), Golden Carp (Extremely Rare 67%); везде Bass (Plentiful 100%) и Salmon (Common 50%).
- Item-пространство: 6 новых рыб 212–217 (Specular Fish, Armored Cavefish, Rockfish, Stinkfish, Golden Carp, Green Jellyfish).
- 3 новых unit-теста (34 в модуле рыбалки).
- Проверено: `pure_catches_always_land_something`, `underground_rows_need_the_underground_layer`, `catch_tables_have_a_plentiful_row`, полный `cargo test --workspace` зелёный (1034 теста), clippy зелёный.

## 2026-12-23 · M4: Рыбалка, таблицы остальных биомов

- `SNOW_CATCHES`, `JUNGLE_CATCHES`, `OCEAN_CATCHES`, `CORRUPTION_CATCHES`, `CRIMSON_CATCHES`, `HALLOW_CATCHES`, `HONEY_CATCHES`, `DUNGEON_CATCHES`; `catch_table` теперь покрывает все группы, кроме Desert/Mushroom/Lava (пусто).
- Item-пространство: 24 новых предмета 218–241 (рыбы, розовая медуза-приманка, мебель Dungeon).
- Исправление из отчёта: `quality_denominator` применяет потолки оригинала (Common 1/2, Uncommon 1/3, Rare 1/4, Very Rare 1/5, Extremely Rare 1/6) вместо деления до нуля при высоком Fishing Power.
- 1 новый unit-тест и расширенный тест знаменателей (35 в модуле рыбалки).
- Проверено: `biome_tables_only_yield_their_rows`, полный `cargo test --workspace` зелёный (1035 тестов), clippy зелёный.

## 2026-12-23 · M4: Рыбалка, сетевая синхронизация

- Новый `terraria-net::fishing_sync`: extension-сообщение `FISHING_SYNC` (id 237) с видами CAST/REEL/BITE/CAUGHT/LOST и валидацией вида, конечной позиции и удочки у заброса; 5 unit-тестов.
- Плюмбинг: очередь клиентских сообщений в `terraria-net::server` (`take_pending_fishing`), `ServerMessage::Fishing`, `send_fishing` у клиента и сплит-отправителя, обёртка в `Multiplayer`.
- Сервер авторитетен: `ServerFishing` на слот (Bobber, позиция, power, bait); `cast_fishing` проверяет удочку и бейт в инвентаре, воду в точке заброса и считает Fishing Power из времени/погоды/луны/размера водоёма; `reel_fishing` сам выбирает улов, выдаёт предмет, с шансом списывает бейт и отправляет обновлённый инвентарь; `tick_fishing` рассылает BITE/LOST. High Test Fishing Line в инвентаре отключает обрыв.
- Клиент в connected-режиме шлёт CAST/REEL и отображает удалённый поплавок по событиям сервера.
- TCP-тест `a_cast_bites_and_reels_a_catch` (заброс в водоём 300 тайлов, поклёвка, вытягивание предмета).
- Проверено: полный `cargo test --workspace` зелёный (1041 тест), clippy зелёный.

## 2026-12-23 · M4: Гоблины (Thief, Scout, Warrior)

- Goblin Thief (оригинальный NPC 27): `NpcType::GoblinThief = 320`, 17×36 (неофициальные данные), 80 HP, урон 20, defense 6, KB resist 0.30; общий `Ai::Skeleton`.
- Goblin Scout (NPC 73): `NpcType::GoblinScout = 321`, 17×36 (провизорно), 80 HP, урон 20, defense 6, KB resist 0.30; условия спавна (края мира, день, поверхность) не моделируются.
- Goblin Warrior (NPC 28): `NpcType::GoblinWarrior = 322`, 17×36 (провизорно), 110 HP, урон 25, defense 8, KB resist 0.50.
- Спавн: Thief и Warrior добавлены в `GOBLIN_ENEMIES` (6 записей), Hardmode-флаги false.
- Спрайты: `NPC_27` (40×56, 16 кадров), `NPC_73` (40×56, 16), `NPC_28` (40×56, 16).
- Спеки: docs/specs/npc_goblin_thief.md, npc_goblin_scout.md, npc_goblin_warrior.md.
- Проверено: `goblin_thief_matches_the_original`, `goblin_scout_matches_the_original`, `goblin_warrior_matches_the_original`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1044 теста), clippy зелёный.

## 2026-12-23 · M4: Пираты (Crossbower, Deadeye, Pirate's Curse)

- Pirate Crossbower (оригинальный NPC 215): `NpcType::PirateCrossbower = 324`, 18×40 (провизорно), 350 HP, урон 35, defense 20, KB resist 0.65; общий `Ai::SkeletonArcher`; огненная стрела через `Arrow` (урон 70, 360 px/s, On Fire! 7 с с шансом 1/3).
- Pirate Deadeye (NPC 214): `NpcType::PirateDeadeye = 325`, 18×40 (провизорно), 225 HP, урон 30, defense 14, KB resist 0.70; пуля `DeadeyeBullet` (урон 50, 360 px/s).
- Pirate's Curse (NPC 662): `NpcType::PiratesCurse = 323`, 24×40 (провизорно), 500 HP, урон 75, defense 22, KB resist 0.80, без коллизии, AI `Flying`; при смерти Pirate Captain добавляется в `babies` и спавнится.
- «Pirate Mate» в оригинале не существует (это Pirate Deckhand, уже покрытый); отчёт это подтвердил.
- Спавн: Crossbower и Deadeye в `PIRATE_ENEMIES` (6 записей), Hardmode-флаги в реестре.
- Спрайты: `NPC_215` (60×60, 20 кадров), `NPC_214` (60×60, 20), `NPC_662` (50×58, 4).
- Спеки: docs/specs/npc_pirate_crossbower.md, npc_pirate_deadeye.md, npc_pirates_curse.md.
- Проверено: `pirate_crossbower_matches_the_original_and_fires`, `pirate_deadeye_matches_the_original_and_fires`, `pirates_curse_matches_the_original`, `a_dead_pirate_captain_leaves_a_curse`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1048 тестов), clippy зелёный.

## 2026-12-23 · M4: Снежный батч (Spiked Ice Slime, Wolf, Snow Flinx, Ice Mimic)

- Spiked Ice Slime (оригинальный NPC 184): `NpcType::SpikedIceSlime = 326`, 24×18 (провизорно), 60 HP, урон 12, defense 8, KB resist 0; общий `Ai::SpikedSlime`; шип `IceSpike` (урон 18, 240 px/s); контакт Chilled 20 с и Frozen 1 с с шансом 1/15.
- Wolf (NPC 155): `NpcType::Wolf = 327`, 60×40 (провизорно), 300 HP, урон 65, defense 30, KB resist 0.70; общий `Ai::Skeleton` (рывок Unicorn AI не смоделирован).
- Snow Flinx (NPC 185): `NpcType::SnowFlinx = 328`, 24×16 (провизорно), 70 HP, урон 26, defense 12, KB resist −0.10 (получает 110% отбрасывания).
- Ice Mimic (NPC 629): `NpcType::IceMimic = 329`, использует Mimic-статы и AI (500 HP, урон 80, defense 30, KB resist 0.70), отличается только листом.
- Спавн: Spiked Ice Slime и Snow Flinx в `UNDERGROUND` (144 записи; Snow-биом не моделируется), Wolf в `SNOW_NIGHT` (5 записей); редкий спавн Ice Mimic (1/75) не моделируется.
- Спрайты: `NPC_184` (48×32, 2), `NPC_155` (90×52, 13), `NPC_185` (34×36, 12), `NPC_629` (32×46, 6).
- Спеки: docs/specs/npc_spiked_ice_slime.md, npc_wolf.md, npc_snow_flinx.md, npc_ice_mimic.md.
- Проверено: `the_spiked_ice_slime_shoots_ice_spikes`, `wolf_matches_the_original`, `snow_flinx_takes_extra_knockback`, `ice_mimic_matches_the_mimic`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1052 теста), clippy зелёный.

## 2026-12-23 · M4: Hallow-батч (Pixie, Chaos Elemental, Unicorn, Rainbow Slime)

- Pixie (оригинальный NPC 75): `NpcType::Pixie = 330`, 20×20 (провизорно), 150 HP, урон 55, defense 20, KB resist 0.40; общий `Ai::Flying`; контакт Silenced 7 с (1/10) и Slow 15 с (1/8).
- Chaos Elemental (NPC 120): `NpcType::ChaosElemental = 331`, 18×40 (провизорно), 370 HP, урон 40, defense 30, KB resist 0.60; `Ai::ChaosElemental { jump_timer, teleport_timer }` — раз в 5 с, если стоит или застрял, ищет свободное место 3×4 в 10–30 тайлах от игрока и телепортируется.
- Unicorn (NPC 86): `NpcType::Unicorn = 332`, 46×42 (вторичные данные), 400 HP, урон 65, defense 30, KB resist 0.70; общий `Ai::Skeleton`.
- Rainbow Slime (NPC 244): `NpcType::RainbowSlime = 333`, 24×18 (провизорно), 400 HP, урон 85, defense 26, KB resist 0.70; общий `Ai::Slime`.
- Спавн: Hallow-биом не моделируется, таблицы спавна не менялись; Hardmode-флаги в реестре.
- Спрайты: `NPC_75` (54×34, 4), `NPC_120` (38×48, 15), `NPC_86` (126×82, 16), `NPC_244` (74×52, 4).
- Спеки: docs/specs/npc_pixie.md, npc_chaos_elemental.md, npc_unicorn.md, npc_rainbow_slime.md.
- Проверено: `pixie_matches_the_original`, `chaos_elemental_teleports_toward_the_player`, `unicorn_matches_the_original`, `rainbow_slime_matches_the_original`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1056 тестов), clippy зелёный.

## 2026-12-23 · M4: Graveyard-батч (Ghost, Raven, Hoppin' Jack, Maggot Zombie)

- Ghost (оригинальный NPC 316): `NpcType::Ghost = 334`, 24×36 (провизорно), 50 HP, урон 15, defense 4, KB resist 0.50, без коллизии; `Ai::Wraith` (как в оригинале).
- Raven (NPC 301): `NpcType::Raven = 335`, 30×24 (провизорно), 35 HP, урон 12, defense 2, KB resist 0.15; переиспользован `Ai::Vulture` (сидит → летит → пикирует).
- Hoppin' Jack (NPC 304): `NpcType::HoppinJack = 336`, 37×30 (вторичные данные), 175 HP, урон 80, defense 20, KB resist 0.50; общий `Ai::Slime`.
- Maggot Zombie (NPC 632): `NpcType::MaggotZombie = 337`, 18×40 (провизорно), 45 HP, урон 14, defense 6, KB resist 0.50.
- Спавн: Graveyard-биом не моделируется, таблицы спавна не менялись; Hardmode-флаги в реестре (Hoppin' Jack true).
- Спрайты: `NPC_316` (40×56, 4), `NPC_301` (44×54, 5), `NPC_304` (48×40, 2), `NPC_632` (36×50, 16).
- Спеки: docs/specs/npc_ghost.md, npc_raven.md, npc_hoppin_jack.md, npc_maggot_zombie.md.
- Проверено: `ghost_matches_the_original`, `raven_matches_the_original`, `hoppin_jack_matches_the_original`, `maggot_zombie_matches_the_original`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1060 тестов), clippy зелёный.

## 2026-12-23 · M4: Городские NPC, батч 1 (Guide, Merchant, Nurse, Demolitionist)

- Guide (оригинальный NPC 22): `NpcType::Guide = 341`, 24×40 (провизорно), 250 HP, урон 8, defense 30 (1.4.5+), KB resist 0.50; без магазина.
- Merchant (NPC 17): `NpcType::Merchant = 338`, 250 HP, урон 12, defense 15, KB resist 0.50; магазин `MERCHANT_SHOP` (Torch 50C, Lesser Healing Potion 3S, Copper Pickaxe 5S).
- Nurse (NPC 18): `NpcType::Nurse = 339`, 250 HP, урон 8, defense 15; вселяется при max HP игрока > 100 и живом Merchant; услуга лечения не реализована.
- Demolitionist (NPC 38): `NpcType::Demolitionist = 340`, 250 HP, урон 20, defense 15; вселяется при Merchant (взрывчатка как предмет не смоделирована).
- Все через `Ai::TownNpc`; список move-in: `[Truffle, Angler, Merchant, Nurse, Demolitionist, Guide]`.
- Спрайты: `NPC_22` (26 кадров), `NPC_17` (25), `NPC_18` (23), `NPC_38` (25), все 56 px по высоте.
- Спеки: docs/specs/npc_guide.md, npc_merchant.md, npc_nurse.md, npc_demolitionist.md.
- Проверено: `the_merchant_sells_basic_goods`, town-тесты (9), серверные тесты (131), golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1061 тест), clippy зелёный.

## 2026-12-23 · M4: Городские NPC, батч 2 (Arms Dealer, Dryad, Wizard, Mechanic)

- Arms Dealer (оригинальный NPC 19): `NpcType::ArmsDealer = 342`, 250 HP, урон 24, defense 15, KB resist 0.50; магазин оружия не заведён (нет item-записей).
- Dryad (NPC 20): `NpcType::Dryad = 343`, 250 HP, урон 0, defense 15, KB resist 0.50; статус мира/Ward не реализованы.
- Wizard (NPC 108): `NpcType::Wizard = 344`, Hardmode, 250 HP, урон 18, defense 15, KB resist 0.50; Bound Wizard не реализован.
- Mechanic (NPC 124): `NpcType::Mechanic = 345`, 250 HP, урон 11, defense 15, KB resist 0.50; `MECHANIC_SHOP` (Red/Blue/Green/Yellow Wrench 2G, Lever 30S, 1 Second Timer 1G).
- Сетки спрайтов проверены по альфа-каналу через System.Drawing: Wizard `NPC_108` 40×64 × 23 кадра, Mechanic `NPC_124` 40×58 × 23 кадра (арифметические догадки отчётов были неверны).
- Все через `Ai::TownNpc`; список move-in расширен (Nurse/Demolitionist/Arms Dealer/Dryad/Wizard/Mechanic).
- Спрайты: `NPC_19` (25), `NPC_20` (21), `NPC_108` (23), `NPC_124` (23).
- Спеки: docs/specs/npc_arms_dealer.md, npc_dryad.md, npc_wizard.md, npc_mechanic.md.
- Проверено: town-тесты (9), golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1061 тест), clippy зелёный.

## 2026-12-23 · M4: Городские NPC, батч 3 (Steampunker, Party Girl, Tavernkeep, Witch Doctor)

- Steampunker (оригинальный NPC 178): `NpcType::Steampunker = 346`, Hardmode, 250 HP, урон 10, defense 15, KB resist 0.50.
- Party Girl (NPC 208): `NpcType::PartyGirl = 347`, 250 HP, урон 30, defense 15, KB resist 0.50.
- Tavernkeep (NPC 550): `NpcType::Tavernkeep = 348`, 250 HP, урон 24, defense 15, KB resist 0.50.
- Witch Doctor (NPC 228): `NpcType::WitchDoctor = 349`, 250 HP, урон 20, defense 15, KB resist 0.50.
- Магазины этих NPC пусты: их товаров нет в item-пространстве проекта (кроме уже заведённых единиц).
- Сетка Witch Doctor проверена по альфа-каналу через System.Drawing: `NPC_228` 50×56 × 26 кадров (не 23/56 из арифметики отчёта).
- Все через `Ai::TownNpc`; список move-in расширен.
- Спрайты: `NPC_178` (23), `NPC_208` (23), `NPC_550` (25), `NPC_228` (26).
- Спеки: docs/specs/npc_steampunker.md, npc_party_girl.md, npc_tavernkeep.md, npc_witch_doctor.md.
- Проверено: town-тесты (9), golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1061 тест), clippy зелёный.

## 2026-12-23 · M4: Городские NPC, батч 4 (Clothier, Painter, Stylist, Dye Trader)

- Clothier (оригинальный NPC 54): `NpcType::Clothier = 350`, 250 HP, урон 16, defense 15, KB resist 0.50.
- Painter (NPC 227): `NpcType::Painter = 351`, 250 HP, урон 8, defense 15, KB resist 0.50.
- Stylist (NPC 353): `NpcType::Stylist = 352`, 250 HP, урон 10, defense 15, KB resist 0.50.
- Dye Trader (NPC 207): `NpcType::DyeTrader = 353`, 250 HP, урон 11, defense 15, KB resist 0.50.
- Магазины пусты: товаров этих NPC (одежда, краски, красители, hair dye) нет в item-пространстве; условия вселения (Skeletron, 8/N горожан, краситель + 4 горожан) не моделируются.
- Все через `Ai::TownNpc`; список move-in расширен.
- Спрайты: `NPC_54` (23), `NPC_227` (25), `NPC_353` (23), `NPC_207` (25).
- Спеки: docs/specs/npc_clothier.md, npc_painter.md, npc_stylist.md, npc_dye_trader.md.
- Проверено: town-тесты (9), golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1061 тест), clippy зелёный.

## 2026-12-23 · M4: Городские NPC, батч 5 (Princess, Golfer, Cyborg, Zoologist)

- Princess (оригинальный NPC 663): `NpcType::Princess = 354`, Hardmode, 250 HP, урон 10, defense 15, KB resist 0.50.
- Golfer (NPC 588): `NpcType::Golfer = 355`, 250 HP, урон 10, defense 15, KB resist 0.50; хитбокс 18×40 опубликован.
- Cyborg (NPC 209): `NpcType::Cyborg = 356`, Hardmode, 500 HP и defense 30, KB resist 0.75 (значения 1.4.5+), хитбокс 18×40.
- Zoologist (NPC 633): `NpcType::Zoologist = 357`, 250 HP, урон 15, defense 15, KB resist 0.50.
- Сетки спрайтов проверены по альфа-каналу System.Drawing: Princess `NPC_663` 40×56 × 23, Golfer `NPC_588` 42×56 × 25 (отчёт предполагал 35 кадров по 40 px).
- Все через `Ai::TownNpc`; список move-in расширен.
- Спрайты: `NPC_663` (23), `NPC_588` (25), `NPC_209` (26), `NPC_633` (23).
- Спеки: docs/specs/npc_princess.md, npc_golfer.md, npc_cyborg.md, npc_zoologist.md.
- Проверено: town-тесты (9), golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1061 тест), clippy зелёный.

## 2026-12-23 · M4: Городские NPC, батч 6 (Santa Claus, Tax Collector, Traveling Merchant, Skeleton Merchant)

- Santa Claus (оригинальный NPC 142): `NpcType::SantaClaus = 358`, Hardmode, 250 HP, урон 10, defense 15, KB resist 0.50; Christmas-сезон и Frost Legion не моделируются.
- Tax Collector (NPC 441): `NpcType::TaxCollector = 359`, Hardmode, 250 HP, урон 10, defense 15, KB resist 0.50, хитбокс 18×40; сбор налогов не реализован.
- Traveling Merchant (NPC 368): `NpcType::TravelingMerchant = 360`, 250 HP, урон 10, defense 15, KB resist 0.50, хитбокс 18×40; в move-in не входит (гость без дома).
- Skeleton Merchant (NPC 453): `NpcType::SkeletonMerchant = 361`, 250 HP, урон 10, defense 30, KB resist 0.50; он не town NPC и в move-in не входит.
- Сетка Santa проверена по альфа-каналу System.Drawing: `NPC_142` 42×56 × 25.
- Спрайты: `NPC_142` (25), `NPC_441` (25), `NPC_368` (26), `NPC_453` (26).
- Спеки: docs/specs/npc_santa_claus.md, npc_tax_collector.md, npc_traveling_merchant.md, npc_skeleton_merchant.md.
- Проверено: town-тесты (9), golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1061 тест), clippy зелёный.

## 2026-12-23 · M4: Криттеры (Bird, Squirrel, Mouse, Frog)

- Новый `Ai::Bird { timer }`: парит с покачиванием, а при игроке в радиусе 10 тайлов улетает вверх в сторону от него.
- Bird (оригинальный NPC 74): `NpcType::Bird = 362`, 20×20 (провизорно), 5 HP, урон 0, defense 0, KB resist 0.20; спавн в `FOREST_DAY` (4 записи).
- Squirrel (NPC 299): `NpcType::Squirrel = 363`, 20×16 (провизорно), 5 HP, 0, 0; `FOREST_DAY`, общий `Ai::Critter`.
- Mouse (NPC 300): `NpcType::Mouse = 364`, 16×12 (провизорно), 5 HP, 0, 0.
- Frog (NPC 361): `NpcType::Frog = 365`, 20×16 (провизорно), 5 HP, 0, 0.
- Спрайты: `NPC_74` (30×30, 4), `NPC_299` (50×32, 6), `NPC_300` (20×16, 6), `NPC_361` (26×22, 13).
- Спеки: docs/specs/npc_bird.md, npc_squirrel.md, npc_mouse.md, npc_frog.md.
- Проверено: `critters_are_harmless`, `a_bird_flees_upward_from_the_player`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1063 теста), clippy зелёный.

## 2026-12-23 · M4: Особые зомби (The Groom, Doctor Bones, The Bride, Raincoat Zombie)

- The Groom (оригинальный NPC 53): `NpcType::TheGroom = 366`, 18×40 (провизорно), 200 HP, урон 14, defense 8, KB resist 0.50.
- Doctor Bones (NPC 52): `NpcType::DoctorBones = 367`, 18×40 (провизорно), 500 HP, урон 20, defense 10, KB resist 0.50.
- The Bride (NPC 536): `NpcType::TheBride = 368`, 18×40 (вторичные данные), 200 HP, урон 14, defense 8, KB resist 0.50.
- Raincoat Zombie (NPC 223): `NpcType::RaincoatZombie = 369`, 18×40 (провизорно), 50 HP, урон 16, defense 8, KB resist 0.55.
- Все на общем `Ai::Skeleton`; редкие варианты не добавлены в таблицы спавна.
- Сетки листов проверены по альфа-каналу System.Drawing: `NPC_53` 34×54 × 3, `NPC_52` 34×52 × 3, `NPC_536` 34×52 × 3, `NPC_223` 34×48 × 3 (арифметические догадки отчётов были иными).
- Спрайты: `NPC_53`, `NPC_52`, `NPC_536`, `NPC_223`.
- Спеки: docs/specs/npc_the_groom.md, npc_doctor_bones.md, npc_the_bride.md, npc_raincoat_zombie.md.
- Проверено: `special_zombies_match_the_original`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1064 теста), clippy зелёный.

## 2026-12-23 · M4: Океан (Sea Turtle, Dolphin, Crab, Seahorse)

- Sea Turtle (оригинальный NPC 625): `NpcType::SeaTurtle = 370`, 30×18 (провизорно), 5 HP, урон 0, defense 0, KB resist 0.50; `Ai::Swimmer`; в оригинале не ловится сачком.
- Dolphin (NPC 615): `NpcType::Dolphin = 371`, 40×20 (провизорно), 5 HP, 0, 0, KB resist 0.50; `Ai::Swimmer`; в оригинале не ловится.
- Crab (NPC 67): `NpcType::Crab = 372`, 28×20 (неофициальные данные), 40 HP, урон 20, defense 10, KB resist 0; это враг, а не криттер; `Ai::Skeleton`; спавн в океане не моделируется.
- Seahorse (NPC 626): `NpcType::Seahorse = 373`, 14×18 (провизорно), 5 HP, 0, 0, KB resist 0; `Ai::Swimmer`.
- Спрайты: `NPC_625` (56×30, 12), `NPC_615` (66×42, 5), `NPC_67` (44×34, 8), `NPC_626` (20×22, 6).
- Спеки: docs/specs/npc_sea_turtle.md, npc_dolphin.md, npc_crab.md, npc_seahorse.md.
- Проверено: `critters_are_harmless` (расширен), `crab_matches_the_original`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1065 тестов), clippy зелёный.

## 2026-12-23 · M4: Летающее оружие и Blazing Wheel (Enchanted Sword, Blazing Wheel, Crimson Axe, Cursed Hammer)

- Enchanted Sword (оригинальный NPC 84): `NpcType::EnchantedSword = 374`, 40×40 (провизорно), 200 HP, урон 80, defense 18, KB resist 0.60, без коллизии, `Ai::Flying`; контакт Cursed 4 с с шансом 1/3.
- Blazing Wheel (NPC 72): `NpcType::BlazingWheel = 375`, 40×40 (вторичные данные), 100 HP, урон 24, defense 100 (моделирует неуязвимость), KB resist 1.0, `Ai::Climber`.
- Crimson Axe (NPC 179): `NpcType::CrimsonAxe = 376`, 40×40 (провизорно), 200 HP, урон 80, defense 18, KB resist 0.60, без коллизии.
- Cursed Hammer (NPC 83): `NpcType::CursedHammer = 377`, 40×40 (провизорно), 200 HP, урон 80, defense 18, KB resist 0.60, без коллизии.
- Общая ветка контактного Cursed (1/3, 4 с) для Enchanted Sword, Crimson Axe и Cursed Hammer.
- Спрайты: `NPC_84` (82×82, 6), `NPC_72` (34×36, 4), `NPC_179` (68×66, 5), `NPC_83` (82×82, 6).
- Спеки: docs/specs/npc_enchanted_sword.md, npc_blazing_wheel.md, npc_crimson_axe.md, npc_cursed_hammer.md.
- Проверено: `hallow_and_dungeon_weapons_match_the_original`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1066 тестов), clippy зелёный.

## 2026-12-23 · M4: Адские криттеры (Hell Butterfly, Truffle Worm, Magma Snail, Lavafly)

- Hell Butterfly (оригинальный NPC 653): `NpcType::HellButterfly = 378`, 16×16 (провизорно), 5 HP, урон 0, defense 0; `Ai::Bird`.
- Truffle Worm (NPC 374): `NpcType::TruffleWorm = 379`, 24×12 (провизорно), 5 HP, 0, 0; без коллизии (зарывается), `Ai::Critter`; как приманка 666 работает только для Duke Fishron в океане (не реализовано).
- Magma Snail (NPC 655): `NpcType::MagmaSnail = 380`, 20×14 (провизорно), 5 HP, 0, 0; `Ai::Critter`.
- Lavafly (NPC 654): `NpcType::Lavafly = 381`, 14×14 (провизорно), 5 HP, 0, 0; `Ai::Bird`.
- Спрайты: `NPC_653` (24×24, 3), `NPC_374` (38×36, 4), `NPC_655` (42×24, 6), `NPC_654` (14×16, 4).
- Спеки: docs/specs/npc_hell_butterfly.md, npc_truffle_worm.md, npc_magma_snail.md, npc_lavafly.md.
- Проверено: `critters_are_harmless` (расширен), golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1066 тестов), clippy зелёный.

## 2026-12-23 · M4: Lunar Events (Nebula Floater, Alien Queen, Crawltipede, Star Cell)

- Новый общий `Ai::FlyingShooter { attack_timer, aiming }`: полёт к игроку без своей коллизии у NPC, выстрел раз в 1 с при цели в дальности лучника и прямой видимости.
- Nebula Floater (оригинальный NPC 420): `NpcType::NebulaFloater = 382`, 40×40 (провизорно), 1300 HP, урон 75, defense 20, KB resist 0.50, без коллизии; лазер `ProjectileType::NebulaLaser` (71) по `Projectile_576` (2×42), урон 130, 600 px/s.
- Alien Queen (NPC 426): `NpcType::AlienQueen = 383`, 60×60 (провизорно), 1000 HP, урон 100, defense 44, KB resist 0.70; goop `ProjectileType::AlienGoop` (72) по `Projectile_581` (16×16), урон 120, 480 px/s (Distorted не заведён).
- Crawltipede Head/Body/Tail (NPC 412–414): `NpcType::CrawltipedeHead/Body/Tail = 384–386`, 20×20, 10000 HP, урон 120/80/50, defense 1000/1000/0; хвост получает ×10 урона в `take_damage`; спавнится через `add_worm_chain`.
- Star Cell / Mini Star Cell (NPC 405/406): `NpcType::StarCell/MiniStarCell = 387/388`, 40×40 и 20×20 (провизорно), 300 HP, урон 120/70, defense 50/0, KB resist 0.70/0.60; при смерти Star Cell сервер спавнит 2 мини-клетки (рост обратно не реализован).
- Спрайты: `NPC_420` (44×52, 6), `NPC_426` (66×70, 15), `NPC_412/413/414` (44×60, 1), `NPC_405` (52×54, 4), `NPC_406` (30×30, 2).
- Спеки: docs/specs/npc_nebula_floater.md, npc_alien_queen.md, npc_crawltipede.md, npc_star_cell.md.
- Проверено: `nebula_floater_matches_the_original_and_fires`, `the_crawltipede_tail_takes_tenfold_damage`, `a_star_cell_splits_into_minis`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1069 тестов), clippy зелёный.

## 2026-12-23 · M4: Lunar Events, батч 2 (Stargazer, Selenian, Drakanian, Corite)

- Stargazer (оригинальный NPC 411): `NpcType::Stargazer = 389`, 18×40 (провизорно), 700 HP, урон 80, defense 34, KB resist 0.60; `Ai::SkeletonArcher`; луч `ProjectileType::StardustLaser` (73) по `Projectile_537` (26×78), урон 90, 600 px/s.
- Selenian (NPC 419): `NpcType::Selenian = 390`, 18×40 (провизорно), 800 HP, урон 90, defense 30, KB resist 0.60.
- Drakanian (NPC 518): `NpcType::Drakanian = 391`, 18×40 (провизорно), 1000 HP, урон 80, defense 28, KB resist 0.60.
- Corite (NPC 418): `NpcType::Corite = 392`, 38×38 (вторичные данные), 600 HP, урон 70, defense 26, KB resist 0.80, без коллизии, `Ai::Flying`.
- Сетки спрайтов проверены по альфа-каналу System.Drawing: `NPC_411` 46×66 × 11, `NPC_419` 76×72 × 17 (отчёт предполагал 18×68), `NPC_518` 128×68 × 10.
- Спрайты: `NPC_411`, `NPC_419`, `NPC_518`, `NPC_418` (52×52, 8).
- Спеки: docs/specs/npc_stargazer.md, npc_selenian.md, npc_drakanian.md, npc_corite.md.
- Проверено: `stargazer_matches_the_original_and_fires`, `solar_warriors_match_the_original`, `corite_matches_the_original`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1072 теста), clippy зелёный.

## 2026-12-23 · M4: Пустыня (Sand Slime, Angry Tumbler, Flesh Reaver)

- Sand Slime (оригинальный NPC 537): `NpcType::SandSlime = 426`, 24×18 (провизорно), 50 HP, урон 15, defense 5, KB resist 0.30; `Ai::Slime`.
- Angry Tumbler (NPC 546): `NpcType::AngryTumbler = 427`, 30×30 (неофициальные данные), 50 HP, урон 30, defense 6, KB resist 0.20; `Ai::Skeleton` (разгон по ветру не смоделирован).
- Flesh Reaver (NPC 544): `NpcType::FleshReaver = 428`, 100×24 (вторичные данные), 400 HP, урон 64, defense 22, KB resist 0.20; общий `Ai::SandShark`.
- Спрайты: `NPC_537` (38×42, 2), `NPC_546` (42×42, 1), `NPC_544` (120×74, 4).
- Спеки: docs/specs/npc_sand_slime.md, npc_angry_tumbler.md, npc_flesh_reaver.md.
- Проверено: `sand_slime_matches_the_original`, `desert_dwellers_match_the_original`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1090 тестов), clippy зелёный.

## 2026-12-23 · M4: Old One's Army (Eternia Crystal, Dark Mage, Ogre, Betsy)

- Eternia Crystal (оригинальный NPC 548): `NpcType::EterniaCrystal = 429`, Tier 1: 1000 HP, урон 0, defense 14, KB resist 1.0, 40×30 (провизорно), стационарен (`Ai::Pillar`).
- Dark Mage T1/T3 (NPC 564/565): `NpcType::DarkMageT1/T3 = 431/432`, 800/4000 HP, урон 40/90, defense 18/38, KB resist 1.0, `Ai::Flying`.
- Ogre T2/T3 (NPC 576/577): `NpcType::OgreT2/T3 = 433/434`, 5000/13000 HP, урон 70/90, defense 34/40, KB resist 1.0, `Ai::Skeleton`.
- Betsy (NPC 551): `NpcType::Betsy = 430`, 150×100 (провизорно), 50000 HP, урон 80, defense 38, KB resist 1.0, `Ai::Flying`.
- Спрайты: `NPC_548` (58×44, 1), `NPC_564/565` (120×108, 5×9 сетка выведена), `NPC_576/577` (232×174, 5 столбцов × 10 строк), `NPC_551` (302×170, 11).
- Спека: docs/specs/npc_old_ones_army.md (семейная).
- Проверено: `eternia_crystal_is_stationary`, `bets_army_boss_matches_the_original`, `dark_mages_match_the_original`, `ogres_match_the_original`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1094 теста), clippy зелёный.

## 2026-12-23 · M4: Криттеры, батч 3 (Penguin, Duck, Owl, Turtle)

- Penguin (оригинальные NPC 148/149): `NpcType::Penguin = 435`, 16×20 (провизорно), 5 HP, 0, 0, KB resist 0; `Ai::Critter`; спрайт Blue-варианта `NPC_148` (28×28, 18 кадров).
- Duck (NPC 362–365): `NpcType::Duck = 436`, 22×26 (вторичные данные), 5 HP, 0, 0; `Ai::Critter`; спрайт `NPC_362` (52×40, 15 кадров).
- Owl (NPC 611): `NpcType::Owl = 437`, 18×34 (вторичные данные), 5 HP, 0, 0, KB resist 0.20; `Ai::Critter`; спрайт `NPC_611` (40×40, 13 кадров).
- Turtle (NPC 616): `NpcType::Turtle = 438`, 22×20 (вторичные данные), 5 HP, 0, 0, KB resist 0.50; `Ai::Critter`; спрайт `NPC_616` (50×26, 14 кадров).
- Спеки: docs/specs/npc_penguin.md, npc_duck.md, npc_owl.md, npc_turtle.md.
- Проверено: `critters_are_harmless` (расширен), golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1094 теста), clippy зелёный.

## 2026-12-23 · M4: Особые слизни и Torch God (Golden Slime, Torch God, Slimer, Pinky)

- Golden Slime (оригинальный NPC 667): `NpcType::GoldenSlime = 439`, 24×18 (провизорно), 300 HP, урон 5, defense 5, KB resist −0.40; `Ai::Slime`; спрайт `NPC_667` (32×26, 2 кадра).
- Torch God (NPC 664): `NpcType::TorchGod = 440`, 14×18 (провизорно), 20 HP, урон 0, defense 0; dummy `Ai::Pillar`; спрайт `NPC_664` (14×18, 10 кадров — сетка не публикуется).
- Slimer (NPC 121): `NpcType::Slimer = 441`, 40×24 (провизорно), 60 HP, урон 45, defense 20, KB resist 0.20; `Ai::Bat`; спрайт `NPC_121` (90×42, 4 кадра).
- Pinky (NPC «−4»): `NpcType::Pinky = 442`, 14×10 (вторичные данные), 150 HP, урон 5, defense 5, KB resist −0.40; `Ai::Slime`; общий лист `NPC_1`.
- Спеки: docs/specs/npc_golden_slime.md, npc_torch_god.md, npc_slimer.md, npc_pinky.md.
- Проверено: `special_slimes_match_the_original`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1095 тестов), clippy зелёный.

## 2026-12-23 · M4: Части боссов (Servant of Cthulhu, Golem Fist, Skeletron Hand)

- Servant of Cthulhu (оригинальный NPC 5): `NpcType::ServantOfCthulhu = 443`, 20×20 (вторичные данные), 8 HP, урон 12, defense 0, KB resist 0, без коллизии, `Ai::Flying`; спрайт `NPC_5` (20×32, 2 кадра).
- Golem Fist Left/Right (NPC 247/248): `NpcType::GolemFistLeft/Right = 444/445`, 50×40 (провизорно), 10000 HP, урон 59, defense 28, KB resist 1.0, без коллизии; спрайты по 50×40, 1 кадр.
- Skeletron Hand (NPC 36): `NpcType::SkeletronHand = 446`, 40×40 (провизорно), 600 HP, урон 20, defense 14, KB resist 1.0, без коллизии; спрайт `NPC_36` (58×78, 2 кадра).
- Отдельно исследованы Phantasmal Eye/Sphere/Deathray/Bolt: это снаряды Moon Lord (урон 60/80/150, бесконечное пробитие), а не NPC; Moon Lord в проекте уже реализован, отдельных снарядов не добавлялось.
- Спека: docs/specs/npc_boss_parts.md (семейная).
- Проверено: `boss_parts_match_the_original`, `skeletron_hand_matches_the_original`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1097 тестов), clippy зелёный.

## 2026-12-23 · M4: Lunar Events, батч 3 (Predictor, Vortexian, Storm Diver, Twinkle Popper, Twinkle)

- Predictor (оригинальный NPC 424): `NpcType::Predictor = 393`, 18×40 (провизорно), 700 HP, урон 80, defense 30, KB resist 0.40; `Ai::SkeletonArcher`; снаряд `ProjectileType::NebulaPiercer` (74) по `Projectile_573` (14×26), урон 120, 480 px/s.
- Vortexian (NPC 429): `NpcType::Vortexian = 394`, 22×56 (вторичные данные), 700 HP, урон 90, defense 34, KB resist 0.40; посмертная молния-портал не реализована.
- Storm Diver (NPC 425): `NpcType::StormDiver = 395`, 18×40 (провизорно), 800 HP, урон 100, defense 40, KB resist 0.60; `ProjectileType::VortexLaser` (75) по `Projectile_577` (2×42), урон 150, 600 px/s.
- Twinkle Popper (NPC 409) и Twinkle (NPC 410): `NpcType::TwinklePopper = 396` (34×42, 800 HP, урон 70, defense 40, KB 0.60) и `NpcType::Twinkle = 397` (22×22, 200 HP, урон 80, defense 10, KB 0.70); спавн потомства и взрыв с искрами не реализованы.
- Сетки спрайтов проверены по альфа-каналу System.Drawing: `NPC_425` 52×70 × 13, `NPC_409` 46×38 × 11, `NPC_410` 26×20 × 5.
- Спрайты: `NPC_424` (50×66, 12), `NPC_429` (46×66, 10), `NPC_425`, `NPC_409`, `NPC_410`.
- Спеки: docs/specs/npc_predictor.md, npc_vortexian.md, npc_storm_diver.md, npc_twinkle_popper.md.
- Проверено: `pillar_soldiers_match_the_original`, `stardust_spiders_match_the_original`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1074 теста), clippy зелёный.

## 2026-12-23 · M4: Lunar Events, батч 4 (Alien Larva, Alien Hornet, Brain Suckler, Evolution Beast)

- Alien Larva (оригинальный NPC 428): `NpcType::AlienLarva = 398`, 20×14 (провизорно), 200 HP, урон 50, defense 6, KB resist 0; `Ai::Skeleton`.
- Alien Hornet (NPC 427): `NpcType::AlienHornet = 399`, 24×20 (провизорно), 500 HP, урон 75, defense 20, KB resist 0.50; `Ai::Flying`.
- Brain Suckler (NPC 421): `NpcType::BrainSuckler = 400`, 26×22 (провизорно), 330 HP, урон 70, defense 34, KB resist 0.50, без коллизии; контакт накладывает новый `BuffKind::Obstructed` (id 21) на 15 с (эффект затемнения не подключён).
- Evolution Beast (NPC 423): `NpcType::EvolutionBeast = 401`, 50×44 (вторичные данные), 850 HP, урон 90, defense 46, KB resist 0.80; `Ai::SkeletonArcher`; сфера `ProjectileType::NebulaSphere` (76) по `Projectile_575` (36×36, 4 кадра), урон 100, 300 px/s (самонаведение не реализовано).
- Сетка `NPC_423` проверена по альфа-каналу: 68×54 × 12 кадров.
- Спрайты: `NPC_428` (5), `NPC_427` (9), `NPC_421` (6), `NPC_423` (12).
- Спеки: docs/specs/npc_alien_larva.md, npc_alien_hornet.md, npc_brain_suckler.md, npc_evolution_beast.md.
- Проверено: `vortex_and_nebula_insects_match_the_original`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1075 тестов), clippy зелёный.

## 2026-12-23 · M4: Cavern/Lunar батч (Rock Golem, Flow Invader, Gnome, Milkyway Weaver)

- Rock Golem (оригинальный NPC 631): `NpcType::RockGolem = 402`, 40×50 (провизорно), 1000 HP, урон 85, defense 35, KB resist 0.90; `Ai::SkeletonArcher`; камень `ProjectileType::Rock` (77) по `Projectile_909` (22×22, 6 кадров), урон 40, 300 px/s.
- Flow Invader (NPC 407): `NpcType::FlowInvader = 403`, 30×30 (провизорно), 1500 HP, урон 70, defense 38, KB resist 0.97, без коллизии, `Ai::Flying`.
- Gnome (NPC 624): `NpcType::Gnome = 404`, 16×24 (провизорно), 25 HP, урон 10, defense 0, KB resist 0; `Ai::Skeleton`.
- Milkyway Weaver Head/Body/Tail (NPC 402–404): `NpcType::MilkywayWeaverHead/Body/Tail = 405–407`, 20×18/20×18/20×22, 1200 HP, урон 80/0/0, defense 10/0/0; через `add_worm_chain`.
- Спрайты: `NPC_631` (21), `NPC_407` (5), `NPC_624` (14), `NPC_402/403/404` (по 1 кадру).
- Спеки: docs/specs/npc_rock_golem.md, npc_flow_invader.md, npc_gnome.md, npc_milkyway_weaver.md.
- Проверено: `cavern_and_lunar_oddities_match_the_original`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1076 тестов), clippy зелёный.

## 2026-12-23 · M4: Celestial Pillars (Solar, Nebula, Vortex, Stardust)

- Новый `Ai::Pillar`: столп никогда не двигается (ветка объединена с `WormSegment`/`PrimeArm`).
- Solar Pillar (оригинальный NPC 517): `NpcType::SolarPillar = 408`; Nebula Pillar (507): `NebulaPillar = 409`; Vortex Pillar (422): `VortexPillar = 410`; Stardust Pillar (493): `StardustPillar = 411`.
- Все: 130×270 (вторичные данные), 20000 HP, урон 0, defense 20, KB resist 1.0, без коллизии, `Ai::Pillar`.
- Спрайты: `NPC_517`, `NPC_507`, `NPC_422`, `NPC_493` — по 174×364, 1 кадр.
- Спеки: docs/specs/npc_solar_pillar.md, npc_nebula_pillar.md, npc_vortex_pillar.md, npc_stardust_pillar.md.
- Ограничение: щит (100 убийств, 50 после Moon Lord), собственные атаки столпов и спавн ростеров задокументированы, но не реализованы.
- Проверено: `celestial_pillars_are_stationary`, golden-снимки регенерированы, `cargo test --workspace` зелёный (1077 тестов), clippy зелёный.

## 2026-12-23 · M4: Криттеры, батч 2 (Firefly, Lightning Bug, Glowing Snail, Jungle Turtle)

- Firefly (оригинальный NPC 355): `NpcType::Firefly = 415`, 10×10 (вторичные данные), 5 HP, урон 0, defense 0, KB resist 0; `Ai::Bird`.
- Lightning Bug (NPC 358): `NpcType::LightningBug = 412`, 12×12 (вторичные данные), 5 HP, 0, 0; `Ai::Bird`.
- Glowing Snail (NPC 360): `NpcType::GlowingSnail = 413`, 20×14 (провизорно), 5 HP, 0, 0; `Ai::Critter`.
- Jungle Turtle (NPC 617): `NpcType::JungleTurtle = 414`, 22×20 (вторичные данные), 5 HP, 0, 0, KB resist 0.50; `Ai::Critter`.
- Спрайты: `NPC_355` (10×8, 4), `NPC_358` (14×16, 4), `NPC_360` (42×24, 6), `NPC_617` (50×52, 7).
- Спеки: docs/specs/npc_firefly.md, npc_lightning_bug.md, npc_glowing_snail.md, npc_jungle_turtle.md.
- Проверено: `critters_are_harmless` (расширен), golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1077 тестов), clippy зелёный.

## 2026-12-23 · M4: Biome Mimics (Corrupt, Crimson, Hallowed, Jungle)

- Hallowed Mimic (оригинальный NPC 475): `NpcType::HallowedMimic = 416`.
- Crimson Mimic (NPC 474): `NpcType::CrimsonMimic = 417`.
- Corrupt Mimic (NPC 473): `NpcType::CorruptMimic = 418`.
- Jungle Mimic (NPC 476): `NpcType::JungleMimic = 419`.
- Все четыре: 28×44 (провизорно/вторичные данные), 3500 HP, урон 90, defense 34, KB resist 0.90, `Ai::Mimic`; спрайты `NPC_473/474/475/476` (60×60, 14 кадров).
- Спека: docs/specs/npc_biome_mimics.md (общая на семейство).
- Ограничение: фазы рывка/pound/закрытия, отражение снарядов и «stuff cannon» Jungle Mimic не смоделированы.
- Проверено: тесты на статы четырёх Mimic-ов, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1081 тест), clippy зелёный.

## 2026-12-23 · M4: Solar riders (Sroller, Drakomire, Drakomire Rider)

- Sroller (оригинальный NPC 417): `NpcType::Sroller = 420`, 40×40 (провизорно), 700 HP, урон 80, defense 34, KB resist 1.0; Tortoise AI (сворачивание и вращение разделяют общий AI с Giant/Ice Tortoise).
- Drakomire (NPC 415): `NpcType::Drakomire = 421`, 60×40 (провизорно), 800 HP, урон 55, defense 32, KB resist 0.80; лучниковый AI; Solar Flare как отдельный hazard не заведён.
- Drakomire Rider (NPC 416): `NpcType::DrakomireRider = 422`, 60×40 (провизорно), 800 HP, урон 80, defense 28, KB resist 0.80; связка наездника и лечение Drakanian не реализованы.
- Спрайты: `NPC_417` (56×72, 15), `NPC_415` (102×56, 10), `NPC_416` (138×80, 10).
- Спека: docs/specs/npc_solar_riders.md.
- Попутно завершено clean-room исследование `.plr`: формат AES-128-CBC с публично известным ключом `h3y_gUyZ` (UTF-16LE), официальной спецификации нет; это основа для следующего шага в `terraria-saves`.
- Проверено: `solar_riders_match_the_original`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1082 теста), clippy зелёный.

## 2026-12-23 · M4: Джунгли (Snatcher, Jungle Slime, Dragonfly)

- Snatcher (оригинальный NPC 56): `NpcType::Snatcher = 423`, 30×30 (провизорно), 60 HP, урон 25, defense 10, KB resist 1.0; общий `Ai::Plant` с якорем.
- Jungle Slime (оригинальный вариант «-10»): `NpcType::JungleSlime = 425`, 24×18 (провизорно), 60 HP, урон 18, defense 6; `Ai::Slime`; общий лист `NPC_1` (тинт варианта не реализован).
- Dragonfly (NPC 595–601): `NpcType::Dragonfly = 424`, 12×12 (провизорно), 5 HP, урон 0, defense 0; `Ai::Bird`; спрайт `NPC_597` (зелёный вариант, 20×12, 4 кадра).
- Спрайты: `NPC_56` (52×36, 3), `NPC_1` (как у Slime), `NPC_597` (20×12, 4).
- Спеки: docs/specs/npc_snatcher.md, npc_jungle_slime.md, npc_dragonfly.md.
- Проверено: `snatcher_matches_the_original`, `jungle_plants_and_critters_match_the_original`, golden-снимки регенерированы, полный `cargo test --workspace` зелёный (1084 теста), clippy зелёный.

## 2026-12-23 · M2: .plr, заголовок и метаданные

- Новый `terraria-saves::plr`: публичный ключ/IV `h3y_gUyZ` в UTF-16 LE, `decrypt`/`encrypt` на AES-128-CBC с PKCS7, `parse` → `PlrHeader { version, file_type, revision, favorite }`.
- Для `version >= 135` читается блок метаданных: magic `relogic` (проверяется), тип файла (3 для игрока, проверяется), `revision` u32, `favorite` bool; для старых версий метаданных нет.
- Добавлены зависимости `aes` и `cbc` (обновлён `Cargo.lock`).
- `SaveError`: `BadPlayerMagic`, `BadPlayerFileType`, `BadPadding`.
- 4 unit-теста: roundtrip современного заголовка, старый формат, не-игрок, мусор.
- Спека: docs/specs/player_save.md; ROADMAP: `.plr` переведён в частичный статус (заголовок готов, секции персонажа и запись ещё нет).
- Проверено: `cargo test -p terraria-saves plr` (4 теста), полный `cargo test --workspace` зелёный (1088 тестов), clippy зелёный.

## 2026-12-23 · M2: .plr, ядро персонажа

- `plr::parse` теперь возвращает `PlrFile`: имя, сложность (byte для v≥17, bool раньше), время игры (v≥138), hair/hairDye/team/skin, четыре стата, флаги (extra accessory, biome torches, aegis-фрукты и др.), семь цветов и для v≥124: 20 слотов экипировки (favorite с v≥322), 10 красителей и 58 слотов инвентаря (stack, favorite с v≥114).
- Layout сверен с публичным community-парсером TEdit (`PlayerFile.cs`, `PlayerConstants.cs`): padding нулевой (`NoPadding`), а `favorite` — бит 0 u64-флагов; прежняя PKCS7-реализация заменена.
- Тесты: `character_core_roundtrips` (синтетический payload v326 с проверкой всех полей), не-игрок, мусор и старый формат v40.
- Спека docs/specs/player_save.md и ROADMAP обновлены.
- Проверено: `cargo test -p terraria-saves plr` (4 теста), полный `cargo test --workspace` зелёный (1088 тестов), clippy зелёный.

## 2026-12-23 · M2: .plr, банки, баффы, spawn points

- `PlrFile` расширен: misc-экипировка и красители (5 слотов, favorite с v≥322; слот 1 пропускается до v136), банки 1–4 по 40 слотов (favorite только в банке 4 с v≥255), Void Vault (v≥199), баффы (44/22/10 слотов по версии) и spawn points (до 200, терминатор -1).
- Misc-состояние пропускается с точными гейтами: hbLocked, hide info (13), angler quests, dpad (4), builder-аксессуары (8/10/11/12), bartender, dead + respawn, last save time, golfer score.
- Layout сверен с публичным парсером TEdit (`PlayerFile.cs`, `PlayerConstants.cs`); добавлен `PlrSpawnPoint`.
- Тесты: payload v326 расширен банками/баффами/spawn points/misc, старый формат v40 дополнен баффами и терминаторами.
- Ограничение: Journey powers, super cart, loadouts, voice, crafting refunds и one-time dialogues не разобраны (кодировка Journey публично не подтверждена).
- Проверено: `cargo test -p terraria-saves plr` (4 теста), полный `cargo test --workspace` зелёный (1088 тестов), clippy зелёный.

## 2026-12-23 · M2: .plr, Journey powers, loadouts и хвост файла

- Новые `PlrPower { id, value }` (булевы силы как 0/1) и `PlrLoadout { armor, dye, hide }`; `PlrFile` дополнен полями `powers`, `super_cart`, `loadouts`, `crafting_refunds`, `dialogues`.
- Кодировка Journey powers взята из публичного `CreativePowers.cs` TEdit: цикл `bool present → u16 id → значение` (f32 для id 8/12/14, bool для 0/5/9/10/11/13), терминатор — `false`; неизвестный id даёт `SaveError::UnsupportedCreativePower`.
- После Journey читаются super cart (v≥253), текущий и три loadout-а (v≥262), voice variant/pitch (v≥280/281, пропускаются), crafting refunds (v≥300) и one-time dialogues (v≥310).
- `PlrFile` теперь `PartialEq` без `Eq` (в Journey powers есть f32). Тестовый payload расширен соответствующими секциями и проверками.
- Ограничение: запись (round-trip) ещё не реализована; чтение покрывает весь документированный файл.
- Проверено: `cargo test -p terraria-saves plr` (4 теста), полный `cargo test --workspace` зелёный (1088 тестов), clippy зелёный.

## 2026-12-23 · M2: .plr, запись round-trip

- Новый `plr::write(&PlrFile) -> Vec<u8>` зеркалит `parse` по полям и версионным гейтам.
- Чтобы запись была настоящей, в `PlrFile` сохранены все ранее пропускаемые поля: team, hide_visual/hide_misc, extra_accessory, биомные фонарики, artisan-bread, reserved, crystals, DD2, налоговые деньги, смерти PvE/PvP, hotbar-locked, hide_info, angler-квесты, dpad, builder-статусы, bartender, dead/respawn, last save, golf score, current loadout, voice variant и pitch.
- Тест `character_core_roundtrips` дополнительно проверяет побайтовое равенство `write(parse(x)) == x` для payload v326.
- `PlrFile` теперь `PartialEq` без `Eq` (f32 в Journey powers); для скопления bool добавлен `#[allow(clippy::struct_excessive_bools)]`.
- Ограничение: запись полностью поддержана для v≥124 (старые layout'ы не разбираются); сверка с реальным файлом сохранения ещё не выполнена.
- Проверено: `cargo test -p terraria-saves plr` (4 теста), полный `cargo test --workspace` зелёный (1088 тестов), clippy зелёный.
