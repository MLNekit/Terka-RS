# Wizard

Статус: research (публичная вики + установка 1.4.6.2).
Реализация: `NpcType::Wizard` (внутренний id 344), общий `Ai::TownNpc`.

## Характеристики (Terraria NPC 108, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Town NPC, торговец магией, Hardmode | высокая |
| AI | Passive AI (Ball of Fire) | высокая |
| Max Life | 250 | высокая |
| Урон | 18 | высокая |
| Defense | 15 | высокая |
| KB resist | 50% | высокая |

Bound Wizard (NPC 106) — связанная форма в Cavern, освобождается действием.

## Магазин

Crystal Ball 10G, Ice Rod 50G, Greater Mana Potion 5S, Bell 1G, Harp 1G,
Spell Tome 5G, Book 15S, Music Box 10G, Empty Dropper 1S, Killing Deck 20G
(Blood Moon), Wizard's Hat 3G (Halloween), пилоны. В проекте этих предметов
нет, магазин пуст.

## Вселение

- Валидный дом; появляется только в Hardmode (после Wall of Flesh) как
  Bound Wizard в Cavern. В проекте Bound Wizard не реализован: Wizard
  вселяется по Hardmode-флагу реестра.

## Текстура

- `NPC_108`: лист **40×1472**, **23 кадра 40×64** (проверено по альфа-каналу
  System.Drawing: 23 непрозрачные полосы с шагом 64).

## Реализация в проекте

- `Npc::wizard`: 24×40 (провизорно), 250 HP, урон 18, defense 15,
  KB resist 0.50, `Ai::TownNpc`, вселение через `update_town_npcs`.
- Спрайт: `NPC_108` (40×64, 23 кадра).

## Ограничения и открытые вопросы

- Bound Wizard, магазин и фаерболы не реализованы.
