# Princess

Статус: research (публичная вики + установка 1.4.6.2).
Реализация: `NpcType::Princess` (внутренний id 354), общий `Ai::TownNpc`.

## Характеристики (Terraria NPC 663, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Town NPC, торговка, Hardmode (после Plantera) | высокая |
| AI | Passive AI (Royal Resonance) | высокая |
| Max Life | 250 | высокая |
| Урон | 10 | высокая |
| Defense | 15 | высокая |
| KB resist | 50% | высокая |

При смерти в Hardmode 12.5% шанс выдать Resonance Scepter.

## Магазин

Royal Tiara/Blouse/Dress 50G, Royal Scepter 1P, Glass Slipper 1P,
Prince-набор 50G, горшечные кристаллы и картины 10G, Bernie's Button 25G,
Royal Romance 10G (после King/Queen Slime), Music Box 10G (после Moon Lord),
спец-товары Celebration Mk 10/Zenith. В проекте этих предметов нет,
магазин пуст.

## Вселение

- Валидный дом и все остальные горожане (кроме Santa и pets) — на практике
  после Plantera. Не моделируется.

## Текстура

- `NPC_663`: лист **40×1288**, **23 кадра 40×56** (проверено по альфа-каналу
  System.Drawing: 23 полосы с шагом 56).

## Реализация в проекте

- `Npc::princess`: 24×40 (провизорно), 250 HP, урон 10, defense 15,
  KB resist 0.50, `Ai::TownNpc`, Hardmode-флаг.
- Спрайт: `NPC_663` (40×56, 23 кадра).

## Ограничения и открытые вопросы

- Магазин и условие вселения не реализованы.
