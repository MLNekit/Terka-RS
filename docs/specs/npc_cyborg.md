# Cyborg

Статус: research (публичная вики + установка 1.4.6.2).
Реализация: `NpcType::Cyborg` (внутренний id 356), общий `Ai::TownNpc`.

## Характеристики (Terraria NPC 209, Classic, 1.4.5+)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Town NPC, торговец ракетами, Hardmode (после Plantera) | высокая |
| AI | Passive AI (Grenade/Rocket/Proximity Mine) | высокая |
| Max Life | 500 (с 1.4.5.0; раньше 250) | высокая |
| Урон | 10 | высокая |
| Defense | 30 (с 1.4.5.0; раньше 15) | высокая |
| KB resist | 75% (с 1.4.5.0; раньше 50%) | высокая |
| Хитбокс | 18×40 | высокая |

## Магазин

Rocket I 50C, Rocket II 2S50C (Blood Moon), Rocket III 1S (ночь/затмение),
Rocket IV 5S (затмение), Dry Rocket 50S, Proximity Mine Launcher 35G,
Nanites 15S, Cluster Rockets, Cyborg-костюм 3G (Halloween), HiTek
Sunglasses/Night Vision Helmet 5G, Portal Gun Station 10G, Echo Block 10S,
Spectre Goggles 10G, Kwad Racer Drone/Wall Racer Car/FPV Goggles 10G,
Toybreaker Brick 2S, CRT/Retro Monolith 25G, пилоны. В проекте этих
предметов нет, магазин пуст.

## Вселение

- Валидный дом и победа над Plantera (не моделируется, Hardmode-флаг).

## Текстура

- `NPC_209`: лист **40×1456**, **26 кадров 40×56** (1 колонка).
- Есть `NPC_209_Alt_1` (та же сетка), `Glow_209` (20 кадров) и `Extra_209`.

## Реализация в проекте

- `Npc::cyborg`: 18×40 (опубликованный хитбокс), 500 HP, урон 10,
  defense 30, KB resist 0.75, `Ai::TownNpc`.
- Спрайт: `NPC_209` (40×56, 26 кадров).

## Ограничения и открытые вопросы

- Магазин ракет, мины и условие вселения не реализованы.
