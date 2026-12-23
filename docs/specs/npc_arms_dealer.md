# Arms Dealer

Статус: research (публичная вики + установка 1.4.6.2).
Реализация: `NpcType::ArmsDealer` (внутренний id 342), общий `Ai::TownNpc`.

## Характеристики (Terraria NPC 19, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Town NPC, торговец оружием | высокая |
| AI | Passive AI (стреляет Bullet) | высокая |
| Max Life | 250 | высокая |
| Урон | 24 (в Hardmode 15 с Minishark) | высокая |
| Defense | 15 | высокая |
| KB resist | 50% | высокая |

## Магазин

Musket Ball 7C, Silver/Tungsten Bullet, Unholy Arrow, Flintlock Pistol 5G,
Minishark 35G, Illegal Gun Parts 20G (ночью), Shotgun 25G (Hardmode),
Ammo Box 10G, Empty Bullet и условные боеприпасы, Nurse-костюм на Halloween.
В проекте этих предметов нет, поэтому магазин пуст.

## Вселение

- Валидный дом и пуля/стреляющее пулями оружие в инвентаре
  (не моделируется: таких предметов в item-пространстве нет).

## Текстура

- `NPC_19`: лист **40×1400**, **25 кадров 40×56** (1 колонка).

## Реализация в проекте

- `Npc::arms_dealer`: 24×40 (провизорно), 250 HP, урон 24, defense 15,
  KB resist 0.50, `Ai::TownNpc`, вселение через `update_town_npcs`.
- Спрайт: `NPC_19` (40×56, 25 кадров).

## Ограничения и открытые вопросы

- Магазин оружия и условие вселения не реализованы (нет item-записей).
