# Stylist

Статус: research (публичная вики + установка 1.4.6.2).
Реализация: `NpcType::Stylist` (внутренний id 352), общий `Ai::TownNpc`.

## Характеристики (Terraria NPC 353, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Town NPC, парикмахер | высокая |
| AI | Passive AI (Stylish Scissors) | высокая |
| Max Life | 250 | высокая |
| Урон | 10 | высокая |
| Defense | 15 | высокая |
| KB resist | 50% | высокая |

Webbed Stylist (NPC 354) — спасённая форма из Spider Nest (Cavern).
При смерти 12.5% шанс выдать Stylish Scissors.

## Магазин и услуги

Hair Dyes (Depth 5G, Life 5G при 400 HP, Mana, Money 10G при 1 платине,
Time, Team, Party 7G50S, Biome, Speed, Rainbow 15G, Martian/Twilight 30G),
Gentleman's Beard 5G, Hair Dye Remover 2G, Pretty Mirror 1G, пилоны.
Стрижка 10G, покраска 2G (с happiness-множителем). В проекте этих
предметов и услуг нет.

## Вселение

- Валидный дом; сначала спасается Webbed Stylist. Не моделируется.

## Текстура

- `NPC_353`: лист **40×1288**, **23 кадра 40×56** (1 колонка; 1288/56 = 23).

## Реализация в проекте

- `Npc::stylist`: 24×40 (провизорно), 250 HP, урон 10, defense 15,
  KB resist 0.50, `Ai::TownNpc`.
- Спрайт: `NPC_353` (40×56, 23 кадра).

## Ограничения и открытые вопросы

- Webbed Stylist, услуги стрижки и магазин не реализованы.
