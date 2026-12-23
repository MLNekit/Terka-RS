# Mechanic

Статус: research (публичная вики + установка 1.4.6.2).
Реализация: `NpcType::Mechanic` (внутренний id 345), общий `Ai::TownNpc`.

## Характеристики (Terraria NPC 124, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Town NPC, торговка проводкой | высокая |
| AI | Passive AI (Mechanic's Wrench) | высокая |
| Max Life | 250 | высокая |
| Урон | 11 | высокая |
| Defense | 15 | высокая |
| KB resist | 50% | высокая |

Bound Mechanic (NPC 123) — связанная форма в Dungeon (Cavern и ниже),
освобождается после Skeletron.

## Магазин

Red/Blue/Green/Yellow Wrench по 2G, Wire Cutter 2G, Wire 5S, Lever 30S,
Switch 20S, Pressure Plates 50S, Teal Pressure Pad 2G, Booster Track 50S,
Actuator 10S, Teleporter 2G50S, Junction Box 2S, Pixel Box 2S,
Mechanical Ruler/Lens 1G, Engineering Helmet 1G, Wire Bulb 5G, таймеры
1G–2G, Mechanic's Rod 20G (нужен Angler), Spectre Goggles 10G,
пилоны.

## Вселение

- Валидный дом; сначала спасается Bound Mechanic (Skeletron). В проекте
  Bound Mechanic не реализован, вселение через `update_town_npcs`.

## Текстура

- `NPC_124`: лист **40×1334**, **23 кадра 40×58** (проверено по альфа-каналу
  System.Drawing: 23 полосы с шагом 58).

## Реализация в проекте

- `Npc::mechanic`: 24×40 (провизорно), 250 HP, урон 11, defense 15,
  KB resist 0.50, `Ai::TownNpc`.
- Магазин: `MECHANIC_SHOP` (6 строк для уже заведённых предметов:
  Red/Blue/Green/Yellow Wrench 2G, Lever 30S, 1 Second Timer 1G).
- Спрайт: `NPC_124` (40×58, 23 кадра).

## Ограничения и открытые вопросы

- Bound Mechanic и большинство товаров не реализованы.
