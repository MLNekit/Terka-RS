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
