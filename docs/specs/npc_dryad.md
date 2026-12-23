# Dryad

Статус: research (публичная вики + установка 1.4.6.2).
Реализация: `NpcType::Dryad` (внутренний id 343), общий `Ai::TownNpc`.

## Характеристики (Terraria NPC 20, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Town NPC | высокая |
| AI | Passive AI | высокая |
| Max Life | 250 | высокая |
| Урон | 0 | высокая |
| Defense | 15 | высокая |
| KB resist | 50% | высокая |
| Хитбокс | не публикуется (community 18×40) | средняя |

## Поведение

- «Status» показывает процент Corruption/Crimson/Hallow по миру.
- Dryad's Ward: вращающиеся листья, бафф Dryad's Blessing союзникам и Bane
  врагам.
- Joja Cola → «Purify» с Junimo/Stardrop.
- Магазин: Purification Powder 75C, семена, Sunflower, Acorn, Dirt Rod 5G,
  Pumpkin Seed, Planter Boxes, стенки, пилоны.

## Вселение

- Валидный дом и победа над одним из Eye of Cthulhu / Eater of Worlds /
  Brain of Cthulhu / Skeletron (трекер побед в проекте не ведётся,
  условие не моделируется).

## Текстура

- `NPC_20`: лист **40×1176**, **21 кадр 40×56** (1 колонка; по прозрачным строкам).

## Реализация в проекте

- `Npc::dryad`: 24×40 (провизорно), 250 HP, урон 0, defense 15,
  KB resist 0.50, `Ai::TownNpc`, вселение через `update_town_npcs`.
- Спрайт: `NPC_20` (40×56, 21 кадр).

## Ограничения и открытые вопросы

- Статус мира, Ward и магазин не реализованы; условие вселения не моделируется.
