# Magma Snail

Статус: research (публичная вики + установка 1.4.6.2).
Реализация: `NpcType::MagmaSnail` (внутренний id 380), общий `Ai::Critter`.

## Характеристики (Terraria NPC 655, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Critter, The Underworld | высокая |
| AI | Snail AI | высокая |
| Max Life | 5 | высокая |
| Урон | 0 | высокая |
| Defense | 0 | высокая |
| KB resist | 0% | высокая |

Ловится только Lavaproof/Golden Bug Net; bait power 35 (позволяет рыбачить
в лаве); Magma Snail Cage (Terrarium + снайл); продажа 50S.

## Спавн

- Underworld; при тряске Ash tree. Effective NPC count 0.5.
  Точные веса не публикуются.

## Текстура

- `NPC_655`: лист **42×144**, **6 кадров 42×24** (1 колонка).

## Реализация в проекте

- `Npc::magma_snail`: 20×14 (провизорно), 5 HP, урон 0, defense 0,
  `Ai::Critter`.
- Спрайт: `NPC_655` (42×24, 6 кадров).

## Ограничения и открытые вопросы

- Поимка, клетка и приманка не реализованы.
