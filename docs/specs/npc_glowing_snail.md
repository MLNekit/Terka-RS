# Glowing Snail

Статус: research (публичная вики + установка 1.4.6.2).
Реализация: `NpcType::GlowingSnail` (внутренний id 413), общий `Ai::Critter`.

## Характеристики (Terraria NPC 360, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Critter, Glowing Mushroom biome | высокая |
| AI | Snail AI (ползает) | высокая |
| Max Life | 5 | высокая |
| Урон | 0 | высокая |
| Defense | 0 | высокая |
| KB resist | 0% | высокая |

Ловится Bug Net; Glowing Snail Cage; bait power 15; продаётся за 50S;
Effective NPC count 0.5.

## Спавн

- Surface/underground Glowing Mushroom biome, «uncommon»; чаще под землёй.
  Может появиться в Blood Moon. Статуя (20%) даёт неловимых.

## Текстура

- `NPC_360`: лист **42×144**, **6 кадров 42×24** (1 колонка; вывод по размерам).

## Реализация в проекте

- `Npc::glowing_snail`: 20×14 (провизорно), 5 HP, урон 0, defense 0,
  `Ai::Critter`.
- Спрайт: `NPC_360` (42×24, 6 кадров).

## Ограничения и открытые вопросы

- Спавн, поимка и приманка не реализованы.
