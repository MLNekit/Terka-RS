# Truffle Worm

Статус: research (публичная вики + установка 1.4.6.2).
Реализация: `NpcType::TruffleWorm` (внутренний id 379), общий `Ai::Critter`
без коллизии.

## Характеристики (Terraria NPC 374, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Critter, Glowing Mushroom, Hardmode | высокая |
| AI | Passive Worm AI (убегает от игрока) | высокая |
| Max Life | 5 | высокая |
| Урон | 0 | высокая |
| Defense | 0 | высокая |
| KB resist | 0% | высокая |

Предмет (Item 2673): bait power **666**, use time 15, продажа 10G, ставится
в Terrarium/Truffle Worm Cage. Как приманка работает **только в Ocean** и
призывает **Duke Fishron**, всегда расходуется (Tackle Box не помогает).
Связанный NPC 375 `TruffleWormDigger` (Worm AI, KB 100%) публично не описан.

## Спавн

- Hardmode, Mushroom grass в Glowing Mushroom biome: 2/3 шанс «грибной»
  сущности, затем 1/5 что это Truffle Worm; зависит от Luck.

## Текстура

- `NPC_374`: лист **38×144**, **4 кадра 38×36** (1 колонка).

## Реализация в проекте

- `Npc::truffle_worm`: 24×12 (провизорно), 5 HP, урон 0, defense 0,
  без коллизии, `Ai::Critter`.
- Спрайт: `NPC_374` (38×36, 4 кадра).

## Ограничения и открытые вопросы

- Призыв Duke Fishron этой приманкой не реализован; предмет 2673 не заведён.
