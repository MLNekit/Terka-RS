# Рыбалка

Статус: research (публичная вики). Реализация: **частично**.
`terraria-entities::fishing`: Fishing Power, счётчик улова, поклёвка, бейт,
обрыв, размер водоёма, автомат поплавка, категории улова, ящики по биомам,
Blood Moon-подмена, таблицы улова по биомам, квесты Angler (41 рыба,
дневной выбор, состояние, награды).
Клиент: сессия поплавка (заброс, поклёвка, улов в инвентарь), панель квеста
Angler с доставкой и наградами, сетевая рыбалка `FISHING_SYNC` (сервер
владеет поплавком, проверяет инвентарь и воду и выдаёт улов).
Нет: полных весов внутри групп рыб, критеров-приманок и сетевых квестов
Angler.
Источники: terraria.wiki.gg (Fishing, Fishing catches, Bait, Crates).

## Цикл заброса

- Нужны fishing pole и хотя бы один bait.
- Use/Attack выбрасывает bobber; поклёвки нет, если поплавок не в жидкости.
- Минимум жидкости: 75 связанных тайлов (Ocean 1001, honey 50),
  оптимально 300+ (Ocean 1001, honey 200). Считается ширина верхнего ряда
  под поплавком и глубина под ней.
- В Shimmer рыбалка отменяется с дебаффом Shimmering.

## Счётчик улова и поклёвка

- Catch counter растёт каждый тик в среднем на `2.5 + 23 · FP / 600`.
- Когда счётчик > 660, выполняется bite check с шансом
  `(75 + FP) / 2` процентов (100% при FP 123); счётчик сбрасывается.
- При поклёвке поплавок дёргается 2–3 раза; в это окно надо нажать
  Use/Attack.
- Reel-in time: `FP + random(91..240)` тиков, каждый тик уменьшается на
  `random(1..4)`; опоздание сбрасывает поклёвку.
- Bait расходуется при успешном вытаскивании с шансом
  `1 / (1 + bait power / 6)` (Tackle Box: `1 / (2 + bait power / 6)`).
- Без High Test Fishing Line и аналогов: 1/7 шанс обрыва лески.

## Fishing Power

`FP = мощность удочки + bait power + бонусы предметов/зелий`, затем
множители и плоские бонусы:

- Время: 4:30–6:00 ×1.3; 9:00–15:00 ×0.8; 18:00–19:30 ×1.3;
  21:18–2:42 ×0.8.
- Погода: Cloudy ×1.1, Rain ×1.2 (складываются).
- Луна: Full ×1.1, Gibbous ×1.05, Crescent ×0.95, New ×0.9, Blood Moon ×1.1.
- Размер водоёма: штраф от −75% (75 тайлов) до 0 (300+); формула вики
  `(tiles / (n · atmo)) · FP`, n = 300 (вода) / 200 (honey), atmo учитывает
  высоту над поверхностью.
- Chum Bucket: +11 / +17 / +20 (1/2/3), не умножается на время/погоду/луну,
  но зависит от размера водоёма.
- Предметы: Angler Tackle Bag +10, Lavaproof Tackle Bag +10, Angler Earring
  +10, Angler/Captain armor +5 за часть, Fishing Potion +15, Fishing Bobber
  +10, Gummy Worm +3, Inner Tube/Mollusk Whistle +5 в жидкости, Tipsy +5,
  сидение +5.
- Sonar и Crate Potion не дают FP (Sonar показывает улов, Crate меняет шанс
  ящика 1/10 → 1/4).
- Luck скрыто меняет FP на ±10–40%.
- Максимальный FP по вики: 374.

## Снасти

### Удочки

У всех удочек Use time 8 (Insanely fast). Без приманки поклёвок нет.

| Удочка | Power | Источник |
|---|---|---|
| Wood Fishing Pole | 5 | крафт: 8 Wood |
| Reinforced Fishing Pole | 15 | крафт: 8 Iron/Lead Bar |
| Fisher of Souls | 20 | крафт: 8 Demonite Bar |
| Fleshcatcher | 22 | крафт: 8 Crimtane Bar |
| Chum Caster | 25 | 1/8 с Wandering Eye Fish/Zombie Merman |
| Scarab Fishing Rod | 30 | 1/8 из Oasis/Mirage Crate |
| Fiberglass Fishing Pole | 30 | 1/15 Ivy Chest; 19% Jungle/Bramble Crate |
| Mechanic's Rod | 35 | продаёт Mechanic за 20 Gold |
| Sitting Duck's Fishing Pole | 40 | Traveling Merchant за 35 Gold |
| Hotline Fishing Hook | 45 | 1% от Angler (Hardmode, 25 квестов) |
| Golden Fishing Rod | 50 | Angler: 30 квестов или 1/250 после 75 |

Hotline Fishing Hook единственная ловит в лаве без Lavaproof Fishing Hook.
Chum Caster удваивает шанс врага в Blood Moon (1/6 → 1/3).

### Приманки

46 видов. Bait power складывается с Fishing Power и снижает расход.
Примеры: Monarch Butterfly 5; Grasshopper/Scorpion/Snail/Stinkbug/Sulphur
Butterfly 10; Apprentice Bait 15; Ladybug/Water Strider 17; Firefly/Dragonfly
20; Maggot 22; Julia Butterfly 25; Worm/Sluggy 25; Journeyman Bait 30;
Purple Emperor/Lightning Bug/Enchanted Nightcrawler 35; Buggy 40;
Master Bait и золотые критеры 50; Truffle Worm 666 (только Duke Fishron,
всегда расходуется).

- Расход: `1/(1 + bp/6)`; с Tackle Box `1/(2 + bp/6)`.
- Исключения: Truffle Worm всегда; Gold Worm 1/20 без влияния Tackle Box.

### Аксессуары и бонусы

| Item | Эффект |
|---|---|
| Angler Earring | +10 FP |
| Angler Tackle Bag | +10 FP + High Test Fishing Line + Earring + Tackle Box |
| Lavaproof Tackle Bag | то же + Lavaproof Fishing Hook |
| Tackle Box | расход bait `1/(2 + bp/6)` |
| High Test Fishing Line | леска не рвётся |
| Fishing Bobber | +10 FP |
| Angler/Captain armor | +5 FP за элемент |
| Fishing Potion | +15 FP |
| Gummy Worm | +3 FP (навсегда) |
| Inner Tube/Mollusk Whistle | +5 FP в жидкости |
| Tipsy | +5 FP |
| Сидение (стул/трон/…) | +5 FP |
| Crate Potion | шанс ящика 1/10 → 1/4 |
| Sonar Potion | показывает улов до вытягивания |

Три предмета (Earring, Angler Tackle Bag, Lavaproof Tackle Bag) стакаются:
+30 FP суммарно.

## Улов

- Catch quality-слоты (проверяются независимо): Plentiful 100%,
  Common `1/floor(150/FP)`, Uncommon `1/floor(300/FP)`,
  Rare `1/floor(1050/FP)`, Very Rare `1/floor(2250/FP)`,
  Extremely Rare `1/floor(4500/FP)`.
- Junk возможен только при штрафе размера и FP < 49:
  шанс `((49 − FP) / 50)^2`.
- Ящик: 1/10 (1/4 под Crate Potion); тип зависит от FP и биома.
- Blood Moon: в воде 1/6 шанс врага вместо рыбы (Chum Caster 1/3),
  затем:
  - Pre-Hardmode: Zombie Merman 1/2, Wandering Eye Fish 1/2;
  - Hardmode: Dreadnautilus 1/10, остальные четыре по 9/40
    (Hemogoblin Shark, Blood Eel, Zombie Merman, Wandering Eye Fish).
- Враг спавнится в точке поплавка.

### Рыба по биомам (слот качества)

| Биом | Улов |
|---|---|
| Forest/Pure | Bass (Plentiful), Trout (Plentiful), Salmon (Common, только ≥1000 тайлов) |
| Underground/Cavern | Specular Fish (Plentiful + Uncommon), Armored Cavefish (Uncommon), Stinkfish (Rare), Rockfish (Very Rare), Golden Carp (Extremely Rare, Pre-HM), Green/Blue Jellyfish (Rare, HM) |
| Desert | Rock Lobster/Flounder (Plentiful), Oyster (Uncommon), Brasilian Skies (Extremely Rare; 1/1 в Hallowed Desert) |
| Snow | Atlantic Cod (Common), Frost Daggerfish (Common + Uncommon), Frost Minnow (Uncommon) |
| Jungle | Neon Tetra (Common), Double Cod/Variegated Lardfish (Uncommon), Barnacle Staff (Extremely Rare, HM) |
| Ocean | Trout (Plentiful), Tuna (Common), Red Snapper (Common), Shrimp (Uncommon), Swordfish (Rare), Reaver/Sawtooth Shark (Very Rare), Pink Jellyfish (Rare) |
| Corruption | Ebonkoi (Uncommon), Purple Clubberfish (Rare), Toxikarp (Extremely Rare, HM) |
| Crimson | Crimson Tigerfish (Common), Hemopiranha (Uncommon), Bladetongue (Extremely Rare, HM) |
| Hallow | Princess Fish (Uncommon), Prismite (Rare), Chaos Fish (Very Rare), Crystal Serpent/Lady of the Lake (Extremely Rare, HM) |
| Glowing Mushroom | Amanita Fungifin (Uncommon, quest) |
| Dungeon | Alchemy Table / Bewitching Table (Very Rare) |
| Honey | Honeyfin (Rare 100% / Uncommon 50%), Bumblebee Tuna (quest) |
| Lava | Obsidian/Hellstone Crate (Plentiful), Obsidifish (Rare), Flarefin Koi (Very Rare), Obsidian Swordfish и консулы (Extremely Rare) |

Квест-рыба ловится в слоте Uncommon, только в нужном биоме/слое, когда
Angler жив и это сегодняшний квест. Мусор: Joja Cola 1/8, Old Shoe/Seaweed/
Tin Can поровну.

## Angler и квесты

- Angler (NPC 369) и Sleeping Angler (NPC 376) — дружественный городской NPC,
  спасается в Ocean, заселяется в любой валидный дом. 250 HP, defense 15,
  KB resist 50%; метает Frost Daggerfish (урон 10).
- Один квест в день, новый в 4:30; рыба ловится только пока квест активен
  и сдаётся разговором. Не ловится, если такая же рыба уже в инвентаре
  (кроме слота trash).
- Квест никогда не выдаётся на отсутствующий «злой» биом (Corruption или
  Crimson).
- Награды четырёх категорий: main, decoration, coins, bait.
  - Фиксированные main: 5-й квест Fuzzy Carrot, 10-й Angler Hat, 15-й
    Angler Vest, 20-й Angler Pants, 25-й Bottomless Water Bucket, 30-й
    Golden Fishing Rod (power 50), за Bumblebee Tuna — Bottomless Honey
    Bucket или Honey Absorbant Sponge.
  - Случайные: Golden Fishing Rod 1/250 после 76, Hotline Fishing Hook
    1/100 после 26 (Hardmode), Fin Wings 1/70 после 11, Bottomless Water
    Bucket/Super Absorbant Sponge по 1/70 после 11, Golden Bug Net 1/80,
    Fish Hook 1/60, Minecarp 1/60, наборы Mermaid и Fish Costume по 1/80;
    иначе зелья (Fishing/Sonar/Crate Potion, 2–5).
  - Аксессуары: High Test Fishing Line, Angler Earring, Tackle Box,
    Fisherman's Pocket Guide, Weather Radio, Sextant, Fishing Bobber.
  - Монеты всегда: `floor(floor(floor((Quests + 50)/2) * R * 0.0015) * 1.5)`,
    R = 50–200; ×2 Hardmode, ×2 Expert, кап 10 Gold.
  - Bait: шанс `51 / floor(100 * multiplier)`, 1–7 штук; Master Bait 1/15,
    иначе Journeyman 1/5, иначе Apprentice.
- Всего 41 квестовая рыба; таблица мест ловли — `QuestFish`/`QuestPlace`
  в `terraria-entities::fishing`.

## Состояние, которое нужно отслеживать

Позиция/скорость поплавка, тип жидкости и координаты; размер водоёма
(ширина верхнего ряда + глубина); биом и слой в точке поплавка; время,
фаза луны, погода, Blood Moon, Hardmode; компоненты FP; счётчик улова
и таймер окна вытаскивания; запас/тип бейта; активные зелья; флаги
quest fish / Angler / Duke Fishron / Surly Slime; шанс обрыва.

## Что уже есть в проекте

- Погода/дождь: `Weather::is_raining()`, `set_rain`, отрисовка дождя.
- Биомы: `Biome` (Forest/Underground/Desert/Snow/Jungle) — приблизительно,
  без Ocean/Corruption/Crimson/Hallow/Mushroom/Dungeon.
- Blood Moon как событие; Blood Moon fishing враги уже зарегистрированы
  (Dreadnautilus, Blood Eel, Hemogoblin Shark, Zombie Merman,
  Wandering Eye Fish) и стоят заглушкой в `BLOOD_MOON`.
- Предметы/оружие: `use_time`, `cooldown`.
- Рыбалка частично: `FishingGear`, `FishingContext`, `fishing_power`,
  `catch_counter_gain`, `bite_chance`, `reel_time`, `bait_loss_chance`,
  `line_break_chance`, `water_body_tiles` (flood fill), `Bobber`
  (Idle/Waiting/Biting/Caught/Lost, 2–3 shakes, окно вытаскивания),
  `catch_kind`/`CatchQuality`/`CatchKind`, `crate_type`/`CrateType`/
  `CatchBiome`, `blood_moon_catch` и таблицы предметов (`pole_power`,
  `bait_power`, `catch_item`), таблица 41 квестовой рыбы Angler
  (`QUEST_FISH`, `QuestFish`, `QuestPlace`, `daily_quest`, `QuestState`,
  `fixed_reward`, `coin_reward`, `bait_reward`, `MainReward`/`main_reward`,
  `ACCESSORY_POOL`), `CatchEntry`/`CatchLayer`/`catch_table`/`pick_catch`
  с таблицами Pure, Snow, Jungle, Ocean, Corruption, Crimson, Hallow,
  Honey и Dungeon в `terraria-entities::fishing`;
  `terraria-client::fishing::FishingSession` (заброс у курсора в воду,
  поклёвка, вытягивание улова в инвентарь, расход бейта) в одиночной игре,
  панель квеста Angler и сетевая рыбалка `FISHING_SYNC` (cast/reel/bite/
  caught/lost; сервер владеет поплавком, проверяет инвентарь и воду и выдаёт
  улов).
  Нет полных весов рыб по биомам и сетевой рыбалки.

## Не опубликовано

- Точный use time/cooldown удочек и физика поплавка.
- Полная таблица типов ящиков и весов.
- Детали RNG счётчика улова.
- Сетевая синхронизация рыбалки.
- Параметры анимации поплавка (текстура `Projectile_360` измерена: 30×30).
