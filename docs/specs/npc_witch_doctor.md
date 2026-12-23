# Witch Doctor

Статус: research (публичная вики + установка 1.4.6.2).
Реализация: `NpcType::WitchDoctor` (внутренний id 349), общий `Ai::TownNpc`.

## Характеристики (Terraria NPC 228, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Town NPC, торговец, Lihzahrd | высокая |
| AI | Passive AI (Poison Dart) | высокая |
| Max Life | 250 | высокая |
| Урон | 20 (Poison Dart) | высокая |
| Defense | 15 | высокая |
| KB resist | 50% | высокая |

## Магазин

Imbuing Station 7G, Blowgun 5G, водные фонтаны 4G, Cauldron 1G50S
(Halloween), Tiki Totem 2P (Jungle, Hardmode), Leaf Wings 1P50G (после
Plantera), Vial of Venom 15S, Tiki-броня 50G, Pygmy Necklace 20G (ночь),
Hercules Beetle 40G, Bewitching Table 10G (нужен Wizard), пилоны.
В проекте этих предметов нет, магазин пуст.

## Вселение

- Валидный дом и победа над Queen Bee (трекер побед не ведётся).

## Текстура

- `NPC_228`: лист **50×1456**, **26 кадров 50×56** (проверено по альфа-каналу
  System.Drawing: 26 полос с шагом 56).

## Реализация в проекте

- `Npc::witch_doctor`: 24×40 (провизорно), 250 HP, урон 20, defense 15,
  KB resist 0.50, `Ai::TownNpc`.
- Спрайт: `NPC_228` (50×56, 26 кадров).

## Ограничения и открытые вопросы

- Магазин, Poison Dart и условие вселения не реализованы.
