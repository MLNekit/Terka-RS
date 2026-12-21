# NPC-спрайты: маппинг id и сетки кадров

Статус: research (публичные источники + установка игры только на чтение).
Реализация: `crates/terraria-client/src/npc_sprites.rs`.

Внутренние id `NpcType` (например `Slime = 2`, `Zombie = 41`, `CaveBat = 7`)
не совпадают с id Terraria (`Blue Slime = 1`, `Zombie = 3`, `Cave Bat = 49`),
поэтому маппинг идёт по имени типа.

## Маппинг NpcType → Terraria NPC

Размеры текстур получены декодированием `Content/Images/NPC_<id>.xnb` из
установки; id сверены со списком NPC IDs на terraria.wiki.gg.

| NpcType | Terraria id | Текстура | Размер | Уверенность |
|---|---|---|---|---|
| Slime | 1 (Blue Slime) | NPC_1 | 32×52 | id verified, representative |
| DemonEye | 2 | NPC_2 | 38×48 | verified |
| EyeOfCthulhu | 4 | NPC_4 | 110×996 | verified |
| KingSlime | 50 | NPC_50 | 174×720 | verified |
| QueenBee | 222 | NPC_222 | 172×1824 | verified |
| CaveBat | 49 | NPC_49 | 44×160 | verified |
| Skeletron | 35 (head) | NPC_35 | 114×264 | verified (arms 36) |
| EaterOfWorlds | 13 (head) | NPC_13 | 46×90 | verified (body 14, tail 15) |
| EaterOfWorldsSegment | 14 (body) | NPC_14 | 46×90 | verified |
| BrainOfCthulhu | 266 | NPC_266 | 200×1456 | verified |
| Creeper | 267 | NPC_267 | 34×34 | verified |
| Harpy | 48 | NPC_48 | 100×516 | verified |
| Zombie | 3 | NPC_3 | 38×144 | verified |
| Vulture | 61 | NPC_61 | 78×360 | verified |
| Hornet | 42 | NPC_42 | 48×120 | verified |
| WallOfFlesh | 113 (mouth) | NPC_113 | 142×212 | verified (eye 114) |
| DukeFishron | 370 | NPC_370 | 202×1298 | verified |
| QueenSlime | 657 | NPC_657 | 360×1952 | verified |
| TheDestroyer | 134 (head) | NPC_134 | 50×102 | verified (body 135, tail 136) |
| Plantera | 262 | NPC_262 | 116×1232 | verified |
| Golem | 245 (body) | NPC_245 | 186×1218 | verified (head 246, fists 247/248) |
| MoonLord | 398 (core) | NPC_398 | 60×410 | verified, representative (head 396, hand 397) |
| EmpressOfLight | 636 | NPC_636 | 166×352 | verified |
| SkeletronPrime | 127 | NPC_127 | 140×940 | verified |
| Retinazer | 125 | NPC_125 | 110×1200 | verified |
| Spazmatism | 126 | NPC_126 | 110×1200 | verified |
| LunaticCultist | 439 | NPC_439 | 46×1024 | verified (clone 440) |
| Deerclops | 668 | NPC_668 | 1090×1200 | verified |
| MartianSaucer | 392 | NPC_392 | 210×384 | verified (turret 393, cannon 394, core 395) |
| PrimeArm | 128 (cannon) | NPC_128 | 38×76 | guess (arms 128–131) |
| Goblin | 26 (Peon) | NPC_26 | 40×896 | guess (goblins 26–29, 471) |
| BloodZombie | 489 | NPC_489 | 40×414 | verified |
| Drippler | 490 | NPC_490 | 34×352 | verified |
| Mothron | 477 | NPC_477 | 156×720 | verified |
| Vampire | 159 | NPC_159 | 40×840 | verified (bat form 158) |
| Pumpking | 327 | NPC_327 | 102×1368 | verified (blade 328) |
| Scarecrow | 305 | NPC_305 | 44×420 | verified, representative (305–314) |
| Hellhound | 329 | NPC_329 | 68×440 | verified |
| Poltergeist | 330 | NPC_330 | 72×656 | verified |
| ZombieElf | 338 | NPC_338 | 46×720 | verified (339/340 variants) |
| IceQueen | 345 | NPC_345 | 250×1260 | verified |
| GingerbreadMan | 342 | NPC_342 | 36×144 | verified |
| PirateDeckhand | 212 | NPC_212 | 40×896 | verified |
| PirateCorsair | 213 | NPC_213 | 60×896 | verified |
| FlyingDutchman | 491 | NPC_491 | 590×534 | verified (cannon 492) |
| MartianDrone | 388 | NPC_388 | 66×72 | verified |
| Everscream | 344 | NPC_344 | 240×1900 | verified |
| IceSlime | 147 | NPC_147 | 32×52 | verified |
| Frankenstein | 162 | NPC_162 | 40×840 | verified |
| SwampThing | 166 | NPC_166 | 40×650 | verified |
| Skeleton | 21 | NPC_21 | 40×840 | verified |
| SkeletonArcher | 110 | NPC_110 | 60×1200 | verified |
| DarkCaster | 32 | NPC_32 | 40×336 | verified |

## Разметка кадров приоритетных NPC

Метод: кадр определён по периодам полностью прозрачных строк в реальной
текстуре. Все листы — одна колонка кадров: кадр `n` = строка `n`,
`frameY = n × frameHeight`. Назначение кадров (покой/ходьба/атака) источником
не подтверждается.

| NpcType | Кадр w×h | Рядов | Оценка анимации | Отражение |
|---|---|---|---|---|
| Slime | 32×26 | 2 | 0 сжатие, 1 прыжок | по направлению |
| DemonEye | 38×24 | 2 | моргание | по направлению |
| Zombie | 38×48 | 3 | цикл ходьбы | по направлению |
| CaveBat | 44×40 | 4 | взмах крыльев | по направлению |
| Harpy | 100×86 | 6 | полёт + бросок пера | по направлению |
| Hornet | 48×40 | 3 | полёт | по направлению |
| Skeleton | 40×56 | 15 | ~12 ходьба + 3 замах | по направлению |
| SkeletonArcher | 60×60 | 20 | ходьба + лук | по направлению |
| DarkCaster | 40×56 | 6 | ходьба + каст | по направлению |
| EyeOfCthulhu | 110×166 | 6 | 2 фазы × 3 кадра | по направлению |
| KingSlime | 174×120 | 6 | прыжок/приземление/телепорт | по направлению |
| QueenBee | 172×152 | 12 | полёт + рывок | по направлению |

## Открытые вопросы

- Точные frame-индексы анимаций и тайминги не подтверждены; нужен
  поведенческий источник или покадровый захват оригинала.
- Вертикального отражения нет; листы нарисованы «лицом вправо».
- Освещение к спрайтам пока не применяется.

## Разметка кадров остальных NPC

Продолжение таблицы 2 (метод тот же: периоды прозрачных строк/столбцов в реальной текстуре, с проверкой силуэтов соседних ячеек).

| NpcType | текстура | кадр w×h | колонок × рядов | всего | уверенность |
|---|---|---|---|---|---|
| Skeletron | NPC_35 | 114×132 | 1×2 | 2 | verified |
| EaterOfWorlds | NPC_13 | 46×90 | 1×1 | 1 | verified |
| EaterOfWorldsSegment | NPC_14 | 46×90 | 1×1 | 1 | verified |
| BrainOfCthulhu | NPC_266 | 200×182 | 1×8 | 8 | verified |
| Creeper | NPC_267 | 34×34 | 1×1 | 1 | verified |
| Vulture | NPC_61 | 78×60 | 1×6 | 6 | verified |
| WallOfFlesh | NPC_113 | 142×106 | 1×2 | 2 | verified |
| DukeFishron | NPC_370 | 202×162 | 1×8 | 8 | verified |
| QueenSlime | NPC_657 | 180×122 | 2×16 | 24 из 32 | verified; порядок колонок не подтверждён |
| TheDestroyer | NPC_134 | 50×102 | 1×1 | 1 | verified |
| Plantera | NPC_262 | 116×154 | 1×8 | 8 | verified |
| Golem | NPC_245 | 186×174 | 1×7 | 7 | verified |
| MoonLord | NPC_398 | 60×82 | 1×5 | 5 | verified (ядро) |
| EmpressOfLight | NPC_636 | 166×176 | 1×2 | 2 | verified |
| SkeletronPrime | NPC_127 | 140×156 | 1×6 | 6 | guess (940 = 6×156 + 4) |
| Retinazer | NPC_125 | 110×200 | 1×6 | 6 | verified |
| Spazmatism | NPC_126 | 110×200 | 1×6 | 6 | verified |
| LunaticCultist | NPC_439 | 46×64 | 1×16 | 16 | verified |
| Deerclops | NPC_668 | 218×240 | 5×5 | 25 | verified |
| MartianSaucer | NPC_392 | 210×96 | 1×4 | 4 | verified |
| PrimeArm | NPC_128 | 38×76 | 1×1 | 1 | guess |
| Goblin | NPC_26 | 40×56 | 1×16 | 16 | verified |
| BloodZombie | NPC_489 | 40×46 | 1×9 | 9 | verified |
| Drippler | NPC_490 | 34×44 | 1×8 | 8 | verified |
| Mothron | NPC_477 | 156×120 | 1×6 | 6 | verified |
| Vampire | NPC_159 | 40×56 | 1×15 | 15 | verified |
| Pumpking | NPC_327 | 102×114 | 1×12 | 12 | verified |
| Scarecrow | NPC_305 | 44×70 | 1×6 | 6 | verified |
| Hellhound | NPC_329 | 68×44 | 1×10 | 10 | verified |
| Poltergeist | NPC_330 | 72×82 | 1×8 | 8 | verified |
| ZombieElf | NPC_338 | 46×48 | 1×15 | 15 | verified |
| IceQueen | NPC_345 | 250×210 | 1×6 | 6 | verified |
| GingerbreadMan | NPC_342 | 36×48 | 1×3 | 3 | verified |
| PirateDeckhand | NPC_212 | 40×56 | 1×16 | 16 | verified |
| PirateCorsair | NPC_213 | 60×56 | 1×16 | 16 | verified |
| FlyingDutchman | NPC_491 | 590×534 | 1×1 | 1 | verified (цельный спрайт) |
| MartianDrone | NPC_388 | 66×36 | 1×2 | 2 | verified |
| Everscream | NPC_344 | 240×190 | 1×10 | 10 | verified |
| IceSlime | NPC_147 | 32×26 | 1×2 | 2 | verified |
| Frankenstein | NPC_162 | 40×56 | 1×15 | 15 | verified |
| SwampThing | NPC_166 | 40×50 | 1×13 | 13 | verified |

### Спорные листы

- **SkeletronPrime**: лист не делится нацело (6 голов × 2 цветовых варианта, альфа повторяется через 470); нарезка 156 — лучшая, но не точная.
- **QueenSlime**: две колонки по 180; правая заполнена только 8 рядов.
- **Deerclops**: полноценная сетка 5×5.
- **FlyingDutchman**: не сетка, одна цельная картинка.
- **DukeFishron**: 8×162 плюс 2 строки запаса.
- **Scarecrow**: период рваный (66–72), принято 70 по монотонности кивка.

Порядок кадров в многоколоночных листах (QueenSlime, Deerclops) в реализации пока row-major; это не подтверждено.

## Семантика кадров (1.4.6.2)

Источник: декомпилированный справочник 1.4.6.2 (только поведенческие факты, без кода) и массив `npcFrameCount`, сверка с декодированными текстурами. Публичная вики новых фактов не добавила.

### Общие правила

1. Для одноколоночных листов `frameY = индекс × высота кадра`. У многоколоночных боссов (QueenSlime 2×16, Deerclops 5×5) индекс глобальный и раскладывается по сетке.
2. Отдельных кадров смерти и hurt нет: смерть удаляет NPC, урон показывается вспышкой.
3. Направление: наземные NPC переворачиваются по горизонтали; часть летающих поворачивается по вектору скорости.
4. У большинства обычных врагов нет отдельной анимации атаки.
5. Темп задаёт `frameCounter`: порог в тиках, иногда зависит от `|vx|`, скорости или AI-состояния.

### Правила по семействам

- **Slime / IceSlime**: один непрерывный цикл, 8 тиков на кадр, ускоряется при движении и прыжке.
- **Fighter**: покой 0, воздух 1, ходьба 2…N−1; порог 6, счётчик `2·|vx|+1`. У Skeleton, Vampire, BloodZombie прыжковый кадр принудительно 0. Zombie и GingerbreadMan: 0→1→2→1 с порогами 8/16/24/32.
- **Flying / flap**: DemonEye, CaveBat, Harpy, Poltergeist, Drippler — непрерывный цикл; Hornet — пинг-понг 0→1→2→1; Vulture: 0 — покой, 1–5 — полёт.
- **CaveBat**: `npcFrameCount[49] = 5`, кадр 44×32, цикл 0–3, кадр 4 не используется (исправлено в реализации).
- **Harpy**: 6 кадров, 5 тиков; отдельного «броска пера» в кадрах нет.
- **Hornet**: 3 кадра, пинг-понг, 2 тика на позу.
- **Vulture**: 6 кадров, 5 тиков.
- **Worm / segment**: голова/тело/хвост у Eater и Destroyer, Creeper, PrimeArm статичны, ориентация поворотом; тело Destroyer переключает 0–1 по AI-состоянию.
- **Boss-серии**: лист — набор состояний (фаза/атака/рывок), а не цикл.

### Таблица состояний

| NpcType | покой | движение | атака | темп |
|---|---|---|---|---|
| Slime, IceSlime | весь лист | тот же цикл | нет | 8 |
| DemonEye | весь лист | тот же цикл | нет | 8 |
| CaveBat | нет | 0–3 | нет | 6 |
| Harpy | нет | 0–5 | нет | 5 |
| Hornet | нет | пинг-понг 0–1–2–1 | нет | 2 |
| Vulture | 0 | 1–5 | нет | 5 |
| Poltergeist | нет | 0–7 | нет | 8 |
| Drippler | нет | 0–7 | нет | 7 |
| Mothron | нет | 0–5 | нет | порог 6, счётчик `speed/4+1` |
| WallOfFlesh | 0 при атаке | 0–1 | удержание 0 | 12, частично |
| MartianDrone | — | 0–1 | нет | 6 |
| MoonLord (ядро) | 0 при AI[0]≤0 | 0–4 | нет | 6 |
| Everscream | нет | 0–9 | нет | 5 |
| Pumpking | от AI[3] | 0–11 | состояния AI[3] | 6, частично |
| EmpressOfLight | 0 | 1 (фаза 2) | — | состояние, частично |
| Skeletron | 0 | 1 только в спец-сиде | — | статичен |
| PrimeArm, FlyingDutchman, EaterOfWorlds, EaterOfWorldsSegment, Creeper | 1 кадр | нет | нет | поворот |
| TheDestroyer | голова/хвост 1 кадр | тело 0–1 | — | нет таймера |
| QueenSlime | земля 0–3 | вверх 4–7/20–23, вниз 8–10 | 10–12 | 2×16, частично |
| Deerclops | 0 | 2–11 | 12–24 | частично |
| BrainOfCthulhu | 0–3 | 4–7 | — | 7, частично |
| Plantera | 0–3 не показываются | 4–7 | — | 7 |
| Golem | 0–4 по AI[1] | — | кадр 1 при AI[0]=1 | состояние, частично |
| DukeFishron | 0–5 | 0–5 | 6–7 | 5 (фаза 2 — 4), частично |
| QueenBee | 0–3 | 4–11 | — | 5, частично |
| KingSlime | 0–3 | 4–5 | — | земля 8, воздух 4 |
| EyeOfCthulhu, Retinazer, Spazmatism | 0–2 | 0–2 | 3–5 при AI[0]>1 | 7 |
| SkeletronPrime | 0–1 | 3–4 | 2 и 5 | 12 |
| LunaticCultist | по состоянию | — | 0–15 | 5, частично |
| MartianSaucer | — | 0–3 | окно атаки | 6 |
| Zombie, GingerbreadMan | 0 | 0→1→2→1 | нет | пороги 8/16/24/32 |
| Skeleton, Goblin, Vampire, Frankenstein, PirateDeckhand, PirateCorsair, ZombieElf, BloodZombie | 0 (BloodZombie 1) | 2…N−1 | нет | порог 6, `2·|vx|+1` |
| DarkCaster | 0 | — | 1 | 2 = воздух, состояние |
| SkeletonArcher | воздух 0 | 6–19 | 1–5 по AI[2] | порог 6, `3·|vx|` |
| Scarecrow | 0 | — | — | по скорости |
| Hellhound | 2/3 | 2–9 | нет | порог 4, `0.4·|vx|` |
| SwampThing | 0–5 | 7–12 | нет | 7/9 |

Реализация пока использует один непрерывный цикл; переход на таблицу состояний записан как следующая задача.
