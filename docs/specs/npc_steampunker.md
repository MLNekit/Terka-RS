# Steampunker

Статус: research (публичная вики + установка 1.4.6.2).
Реализация: `NpcType::Steampunker` (внутренний id 346), общий `Ai::TownNpc`.

## Характеристики (Terraria NPC 178, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Town NPC, торговка, Hardmode-условие | высокая |
| AI | Passive AI (High Velocity Bullet) | высокая |
| Max Life | 250 | высокая |
| Урон | 10 | высокая |
| Defense | 15 | высокая |
| KB resist | 50% | высокая |

## Магазин

Clentaminator 2P, Steampunk-костюм 1G50S, Jetpack 40G, Steampunk Wings 3P,
Static Hook 50G, Logic Gates 2G, Conveyor Belts 5S, Blend-O-Matic 10G,
тематические станции 10G, Solutions 15S (Green/Purple/Red/Blue), Cog 7S,
пилоны. В проекте из этого заведён только Dark Blue Solution (Truffle),
поэтому магазин пуст.

## Вселение

- Валидный дом и победа над механическим боссом (не моделируется;
  используется Hardmode-флаг реестра).

## Текстура

- `NPC_178`: лист **40×1334**, **23 кадра 40×58** (тот же размер, что у Mechanic,
  где шаг кадра проверен по альфа-каналу).

## Реализация в проекте

- `Npc::steampunker`: 24×40 (провизорно), 250 HP, урон 10, defense 15,
  KB resist 0.50, `Ai::TownNpc`, вселение через `update_town_npcs`.
- Спрайт: `NPC_178` (40×58, 23 кадра).

## Ограничения и открытые вопросы

- Магазин и условие вселения не реализованы.
