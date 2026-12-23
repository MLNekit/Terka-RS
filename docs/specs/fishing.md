# Рыбалка

Статус: research (публичная вики). Реализация: **частично** —
`terraria-entities::fishing` (Fishing Power, счётчик улова, поклёвка, бейт,
обрыв, размер водоёма, автомат поплавка, категории улова); предметов-удочек,
конкретных рыб и ящиков ещё нет.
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
  (Idle/Waiting/Biting/Caught/Lost, 2–3 shakes, окно вытаскивания) и
  `catch_kind`/`CatchQuality`/`CatchKind` в `terraria-entities::fishing`.
  Нет предметов-удочек, конкретных рыб, ящиков и интеграции в клиент.

## Не опубликовано

- Точный use time/cooldown удочек и физика поплавка.
- Полная таблица типов ящиков и весов.
- Детали RNG счётчика улова.
- Сетевая синхронизация рыбалки.
- Параметры анимации поплавка (текстура `Projectile_360` измерена: 30×30).
