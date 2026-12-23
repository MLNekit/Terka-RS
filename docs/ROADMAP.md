# План

Статусы: `[ ]` не начато, `[~]` в работе, `[x]` выполнено и проверено.

## M0. Фундамент репозитория

- [x] git-репозиторий, workspace, единые линты
- [x] документация: цель, архитектура, план, юридическая политика, разработка, ADR
- [x] CLI-каркас `terraria-tools`
- Критерий выхода: `cargo test --workspace` проходит, документация описывает границы и план.

## M1. Конвейер ассетов

- [x] проверка установки и лицензии (`TerrariaInstall`)
- [x] XNB-контейнер: заголовок, LZX-декомпрессия, таблица ридеров
- [x] `Texture2D`: Color, Bgr565, Bgra5551, Bgra4444, DXT1/3/5, Alpha8 → RGBA8
- [x] `DynamicSpriteFont` (Terraria), `SoundEffect`, `Effect` ридеры
- [x] XACT: `TerrariaMusic.xgs`, `Sound Bank.xsb`, `Wave Bank.xwb` (музыка и звуки)
  — проверено `cargo test -p terraria-audio` на установке: 22 unit + интеграционные
  тесты, включая чтение всех трёх банков
- [x] каталог ассетов с ленивой загрузкой и кэшем (`AssetCatalog`, `AssetCache`)
- [x] извлечение в PNG/WAV как инструмент (`assets texture|font|sound|effect`)
- Критерий выхода: все XNB установки декодируются без ошибок
  (`terraria-tools assets check --all`), извлечённые текстуры открываются.
  XNB-часть выполнена: 16 005 из 16 005 файлов, 0 ошибок.

## M2. Совместимость сохранений

- [~] `.plr` (игрок): все версии формата, чтение и запись
  - [x] AES-128-CBC (публичный ключ `h3y_gUyZ` UTF-16LE), версия int32
  - [x] метаданные v≥135: magic `relogic`, тип файла 3, revision, favorite (бит u64)
  - [x] ядро персонажа v≥124: имя, сложность, время игры, внешность, статы, цвета, 20 слотов экипировки, 10 красителей, 58 слотов инвентаря
  - [x] misc-экипировка (5), банки 1–4 (40), Void Vault, баффы, spawn points
  - [x] Journey powers, super cart, loadouts, voice, crafting refunds, диалоги
  - [x] запись круглого прохода для v≥124 (`write`, побайтовое равенство в тесте)
- [~] `.wld` (мир): все версии, чтение и запись
  - [x] v329: file header, таблица секций, имя/seed/размеры, декодирование тайлов
  - [x] полное чтение полей world-header секции v329
  - [x] round-trip неизменённого реального мира 1.4.6.2 побайтово
  - [x] перекодирование тайлов; переписанный мир открывается оригиналом
  - [x] chests, signs, footer
  - [x] NPCs, pressure plates, town manager, bestiary, journey powers
  - [~] tile entities, API редактирования тайлов/сундуков и запись правок при выходе (`--save-edits`), старые версии
- [~] `.map` (карта исследования): чтение/запись в `terraria-saves::map` и рендер RGBA-пикселей в `terraria-client::minimap`; проверено на синтетике, реального образца 1.4.6.2 нет
- [ ] миграция: старые версии → актуальная, с резервными копиями
- [x] round-trip и fuzz-тесты на реальных сохранениях
  - [x] побайтовый round-trip реального мира
  - [x] детерминированные мутации (32 раунда) декодируются/перекодируются без паники; усечения отклоняются при полном декодировании (`crates/terraria-saves/tests/robustness.rs`)
  - [ ] cargo-fuzz с покрытием
- Критерий выхода: мир, сохранённый оригиналом, открывается и пересохраняется без
  потери данных; обратная совместимость подтверждена оригинальной игрой.

## M3. Ядро мира

- [~] модель чанков, плитки, стены, жидкости (чанки 64×64, общий `Tile` и детерминированная симуляция жидкостей готовы)
- [~] освещение (цветовое, как в оригинале) (первый BFS-проход: небо, блоки/стены, факелы, лава; инкрементальный пересчёт колонок после правок)
- [ ] время, погода, события, спавн NPC
- [~] генерация мира, совместимая по seed (first-pass: рельеф, слои, пещеры, spawn, пустынные края, руды, руины, деревья, вода, сундуки в руинах, `--generate` в клиенте; паритет с Terraria worldgen ещё нет)
- Критерий выхода: сгенерированный мир совместим с сохранением оригинала.

## M4. Сущности и игрок

- [~] физика игрока/NPC/снарядов, коллизии (игрок: гравитация, прыжок, стены/пол/потолок, substeps, one-way платформы, склоны, step-up, смерть и респавн; серверный респавн по точке спавна; NPC-ходок; снаряд с коллизией)
- [~] предметы, инвентарь, экипировка (3 сета брони с set-бонусом, аксессуары с эффектами, защита, сетевой Equip Sync и панель слотов по E), крафт, баффы, урон (урон, i-frames, отбрасывание, инвентарь, cooldown оружия, подбор, hotbar, добыча и установка блоков и стен, двери (открытие/закрытие по кадрам сейва), сундуки, крафт с рецептами/станциями и UI, предметы призыва боссов, баффы/дебаффы (огонь, яд, регенерация), зелья лечения с серверной проверкой)
- [~] AI всех NPC (по этапам) (walker, slime, flying eye, зомби-преследователь, пещерная мышь, Harpy с дальним боем, Vulture с пикированием, Hornet с жалом, Eye of Cthulhu, King Slime, Queen Bee, Skeletron, Eater of Worlds с сегментами, общим пулом здоровья и разделением, Brain of Cthulhu с криперами на общем пуле, Wall of Flesh, Duke Fishron, Queen Slime, The Destroyer (обобщённый червь), Plantera, Golem, Moon Lord, Empress of Light, Skeletron Prime (фаза вращения вокруг цели, 4 руки-НПС на орбите), The Twins (Retinazer с парными лазерами и Spazmatism с веером пламени), Lunatic Cultist (телепортация после рывка), Deerclops (наземный босс с прыжком-топотом), Martian Saucer (страйф без рывков с бомбами), Pumpking (спиральные залпы), Pumpkin Moon (волновое событие со Scarecrow, Hellhound, Poltergeist и Pumpking, предмет-триггер), Frost Moon (Zombie Elf, Gingerbread Man, Ice Queen, Everscream, предмет-триггер), Pirate Invasion (Pirate Deckhand/Corsair, Flying Dutchman, предмет-триггер), Martian Madness (Martian Drone, Martian Saucer, предмет-триггер); реестр типов `NpcType`, сегменты и слуги адресуются по `net_id`, естественный спавн врагов через реестр с проверкой земли и биомно-временными таблицами (лес, пустыня, снег, джунгли, подземелье), Wraith (парение сквозь блоки), Giant Worm (сегменты с общим пулом), Face Monster (общий fighter-AI), Antlion (стационарный стрелок), Wall Creeper/Blood Crawler (лазание по стенам), Devourer (червь Corruption), Eater of Souls (летун Corruption), World Feeder (длинный червь Hardmode), Corruptor (летающий стрелок), Mother Slime/Baby Slime (деление при смерти), Piranha (плавание в воде), Crimera (Crimson-летун), Lost Girl/Nymph (превращение NPC), Giant/Ice Tortoise (рывок из панциря), Mimic (маскировка сундука), Jellyfish (водный рывок), Fire Imp (телепорт и залп), Shark (быстрый пловец), Giant Bat/Flying Fox, Lava Slime, Medusa (окаменение), Wyvern (небесный червь), Bunny (мирный криттер), Goblin Sorcerer (кастер вторжения), Clown (Blood Moon, бросает взрывающиеся бомбы), Necromancer (Shadow Beam с рикошетом), Hoplite (бросок Javelin), Granite Elemental (парение с отскоками), Cursed Skull (сквозь блоки), Ice Elemental (парит и стреляет Frost Blast), Pigron (фазирование сквозь блоки), Paladin (бросок молота), Bone Lee (быстрый fighter), Giant Shelly (качение с усиленной защитой), Diabolist (Inferno Bolt), Angry Bones (4 варианта Dungeon-скелетов), Desert Spirit (самонаводящееся проклятие), Lamia (Light/Dark fighter), Ghoul (4 биомных варианта с дебаффами), Meteor Head (сквозь блоки, On Fire!), Mummy (4 варианта с дебаффами), Ice Golem (Frost Beam, Chilled/Frozen), Crawdad (клешнёвая атака), Sand Poacher (земля/стена, Acid Venom), Sand Elemental (3 Ancient Storm), Ragged Caster (залпы Lost Soul), Skeleton Commando (ракета), Skeleton Sniper (снайперская пуля), Tactical Skeleton (веер 4 пуль), Antlion Charger (2 варианта, разгон в рывок), Salamander (Poison Spit), Giant Cursed Skull (Shadowflames), Basilisk (рывок), Dune Splicer (червь с общим пулом), Antlion Swarmer (2 летающих варианта), Tomb Crawler (червь), Derpling (прыгун джунглей), Herpling (Crimson-прыгун), Moth (летун джунглей), Bee/Small Bee (крошечные летуны), Black Recluse (паук-лазун), Jungle Creeper (паук джунглей), Moss Hornet (оса с жалом), Angry Trapper (растение с дальней лозой), Arapaima (водная рыба), Goldfish (криттер и злые варианты), Rune Wizard (редкий кастер), Tim (редкий кастер pre-HM), Pufferfish (водный криттер), Angler Fish (водный хищник, Bleeding), Pink Jellyfish (океанский дрейф), Fungo Fish (медуза грибного биома), Blood Jelly (медуза Crimson), Orca (водный хищник), Demon (залп Demon Sickle), Red Devil (очередь трезубцев), Hellbat (летучая мышь Ада), Spiked Jungle Slime (шипы), Lava Bat (мышь Ада Hardmode), Ice Bat (снежная мышь, Chilled/Frozen), Jungle Bat (мышь джунглей), Spore Bat (мышь грибного биома), Undead Miner (Cavern-fighter), Werewolf (ночной fighter), Possessed Armor (Hardmode walker), Armored Skeleton (Broken Armor), Wandering Eye (вторая форма), Blood Squid (Blood Shot), Blood Feeder (водный хищник Crimson), Nailhead (гвозди при уроне), Psycho (быстрый fighter со стелсом), Reaper (парит сквозь блоки), Butcher (скорость растёт с уроном), Deadly Sphere (рывок с фазами), Dr. Man Fly (бросок флакона), The Possessed (лазание по стенам), Eyezor (лазер с ростом темпа), Fritz (быстрый прыгун), Creature from the Deep (плавание), Blue Armored Bones (Broken Armor), Mace Blue Armored Bones, Sword Blue Armored Bones, No Pants Blue Armored Bones, Dungeon Spirit (сквозь блоки), Axe Rusty Armored Bones (Bleeding/Slow), Flail Rusty Armored Bones, Sword Rusty Armored Bones, Sword No Armor Rusty Armored Bones, Hell Armored Bones (On Fire!), Spike Shield Hell Armored Bones, Mace Hell Armored Bones, Sword Hell Armored Bones (семейство закрыто), Angry Nimbus (дождь сверху), Ichor Sticker (Golden Shower), Floaty Gross (сквозь блоки + Weak), Fungi Bulb (растение), Corrupt Slime (разделение), Mushi Ladybug (грибной fighter), Anomura Fungus, Giant Fungi Bulb (споры), Clinger (Cursed Flame), Goblin Warlock (призыв + Chaos Ball), Spore Zombie, Lihzahrd (превращение в Crawler), Sand Shark (в песке), Dreadnautilus (фазы + Blood Squid), Blood Eel (червь), Hemogoblin Shark (залпы), Zombie Merman (рост скорости), Granite Golem (щит), Gastropod (розовый лазер), Wandering Eye Fish, Squid (медуза-стиль), Sea Snail (ползун), Flying Snake, Antlion Larva, Angry Dandelion, Beetles, Yeti, Nutcracker, Krampus, Elf Archer, Present Mimic, Santa-NK1, Flocko, Mourning Wood, Headless Horseman, Elf Copter, Pirate Captain, Parrot, Crimslime, Toxic Sludge, Umbrella Slime, Goblin Archer, Snowman Gangsta, Mister Stabby, Snow Balla, Martian Officer (Bubble Shield), Gigazapper (электрическое копьё), Martian Walker (быстрый лазер), Scutlix + Scutlix Gunner (скакун и наездник), Tesla Turret (развёртывание и болт), Gray Grunt, Martian Engineer (строит туррели с лимитом), Martian Probe (побег запускает вторжение), Ray Gunner, Brain Scrambler (болт с Confused), Goblin Thief, Goblin Scout, Goblin Warrior, Pirate Crossbower, Pirate Deadeye, Pirate's Curse (призрак капитана), Spiked Ice Slime (шипы), Wolf, Snow Flinx (слабый к отбрасыванию), Ice Mimic, Pixie (дебаффы), Chaos Elemental (телепорт), Unicorn, Rainbow Slime, Ghost (сквозь блоки), Raven (Vulture AI), Hoppin' Jack, Maggot Zombie, Guide, Merchant (магазин), Nurse (условия вселения), Demolitionist, Arms Dealer, Dryad, Wizard, Mechanic (магазин проводки), Steampunker, Party Girl, Tavernkeep, Witch Doctor, Clothier, Painter, Stylist, Dye Trader, Princess, Golfer, Cyborg, Zoologist, Santa Claus, Tax Collector, Traveling Merchant, Skeleton Merchant, Bird (улетает от игрока), Squirrel, Mouse, Frog, The Groom, Doctor Bones, The Bride, Raincoat Zombie, Sea Turtle, Dolphin, Crab, Seahorse, Enchanted Sword (Cursed), Blazing Wheel, Crimson Axe, Cursed Hammer, Hell Butterfly, Truffle Worm, Magma Snail, Lavafly, Nebula Floater (лазер), Alien Queen (goop), Crawltipede (хвост ×10), Star Cell (деление), Stargazer (луч), Selenian, Drakanian, Corite, Predictor (Piercer), Vortexian, Storm Diver (Vortex Laser), Twinkle Popper, Twinkle, Alien Hornet, Alien Larva, Brain Suckler (Obstructed), Evolution Beast (Nebula Sphere), Rock Golem (камень), Flow Invader, Gnome, Milkyway Weaver (червь), Solar/Nebula/Vortex/Stardust Pillar (стационарные, 20000 HP), Firefly, Lightning Bug, Glowing Snail, Jungle Turtle, Biome Mimics (Corrupt, Crimson, Hallowed, Jungle), Sroller (Tortoise AI), Drakomire, Drakomire Rider, Snatcher, Jungle Slime, Dragonfly, Sand Slime, Angry Tumbler, Flesh Reaver, Eternia Crystal (стационарный), Dark Mage (T1/T3), Ogre (T2/T3), Betsy, Owl, Penguin, Duck, Turtle, Golden Slime, Torch God (dummy), Slimer (Bat AI), Pinky, Servant of Cthulhu, Golem Fist (L/R), Skeletron Hand; остальные AI ещё нет)
- Критерий выхода: основные механики совпадают с оригиналом в сценарных тестах.

## M5. Клиент

- [~] окно, ввод, конфигурация (winit 0.30, WASD/стрелки, зум)
- [~] wgpu-рендерер, батчинг, освещение, шейдеры (текстурный проход тайлов/стен, цвет неба по времени суток, спрайты сущностей: NPC, игрок, предметы в мире; батчинг и освещение дальше)
- [~] аудио и музыка (XNB-звуки, миксер, cpal, XWB/ADPCM, XSB cues/variations, loop, XGS categories/variables/RPC/DSP с runtime-оценкой; применение DSP-эффектов ещё нет)
- [~] UI: меню, инвентарь, карта (hotbar, текстовая HUD, иконки предметов, мини-карта и полноэкранная карта с зумом/панорамой; меню нет)
- Критерий выхода: играбельный клиент на 60+ FPS.

## M6. Мультиплеер

- [~] протокол Terraria (сообщения, сериализация) (framing, 7-bit строки, handshake, World Info, Tile Section, rate limiter готовы)
- [~] выделенный сервер (авторитетный `GameState::tick`, спавн NPC, loot drops и multi-client публикация; полного серверного цикла ещё нет)
- [~] клиент-серверная синхронизация, предсказание (PlayerSync, reconnect-сессии, multi-client session loop; клиент `--connect`/`--host` (встроенный сервер) принимает мир (World Info/Tile Sections/frame bitset) и NPC/item/HP; серверная симуляция вводов игроков, предсказание с реплеем, интерполяция чужих игроков, синхронизация времени суток, синхронизация выстрелов (трансляция, периодические снапшоты и удаление), подбора, правок тайлов, содержимого сундуков и инвентаря в обе стороны при подключении, удаление мёртвых NPC по уникальным сетевым id; bitset из загрузчика передаётся хосту)
- [ ] Steam P2P (опционально)
- Критерий выхода: совместная игра без рассинхронизации, fuzz-устойчивость.

## M7. Полнота контента

- [ ] все предметы, NPC, снаряды, баффы, плитки
- [~] все события, боссы, биомы (вторжение гоблинов с волнами, HUD-статусом, предметом-триггером и наградой, Blood Moon с ночным триггером, усиленным спавном и своими врагами (Blood Zombie, Drippler, Clown с взрывающимися бомбами), Solar Eclipse с дневным триггером и врагами (Mothron, Vampire, Frankenstein, Swamp Thing); прочие события нет)
- [ ] достижения, сложности, seed-функции
- Критерий выхода: прохождение игры от создания мира до финала.

## M8. Полировка и производительность

- [ ] профилирование, многопоточность, SIMD
- [ ] паритет ощущений: анимации, звук, тайминги
- Критерий выхода: производительность не ниже оригинала.

## M9. tModLoader-совместимость

- [ ] чтение `.tmod` (zip: Info, ассеты, сборки)
- [ ] контентные моды — нативно
- [ ] кодовые моды — мост к .NET (опционально, за фич-флагом)
- [ ] API хуков, совместимого с популярными модами
- Критерий выхода: ключевые моды загружаются и играются; ограничения задокументированы.

## Ближайший фокус

Визуальный паритет мира против статичных эталонов оригинала (оригинал
запускается только для захвата эталона, не для каждой итерации). Ночная
калибровка неба сделана: world-only mean 4.195 при явно исключённой области
игрока; дневной базлайн 13.338. Следующее: стили деревьев и слой облаков/звёзд,
затем постепенное добавление сущностей (игрок, NPC) с явными масками.

Отдельно для M1 остаются XACT-банки (`TerrariaMusic.xgs`, `Sound Bank.xsb`,
`Wave Bank.xwb`).
