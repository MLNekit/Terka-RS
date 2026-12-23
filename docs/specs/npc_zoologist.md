# Zoologist

Статус: research (публичная вики + установка 1.4.6.2).
Реализация: `NpcType::Zoologist` (внутренний id 357), общий `Ai::TownNpc`.

## Характеристики (Terraria NPC 633, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Town NPC, торговка животными | высокая |
| AI | Passive AI (Strike) | высокая |
| Max Life | 250 | высокая |
| Урон | 15 | высокая |
| Defense | 15 | высокая |
| KB resist | 50% | высокая |

В полнолуние и Blood Moon превращается в werefox до 4:30 (визуально,
без геймплейных отличий, кроме цвета атаки).

## Магазин

Ассортимент зависит от прогресса Bestiary: Guide to Critter Companionship
5G, лицензии на питомцев 5G, Squirrel Hook 2G, Leather Whip 5G, Koi Kite 2G,
Critter Shampoo 10G, Mollusk Whistle 20G, сёдла 25G, Jousting Lance 6G,
Digging Molecart 50G, Rabbit Perch 15G, глобусы 3G, Lightning Carrot 50G,
Ball O' Fuse Wire 50G, Universal Pylon 1P (Bestiary 100%), уши/хвосты 3G,
пилоны. В проекте этих предметов и Bestiary нет, магазин пуст.

## Вселение

- Валидный дом и Bestiary ≥ 10% (не моделируется).

## Текстура

- `NPC_633`: лист **42×1334**, **23 кадра 42×58** (проверено по прозрачным
  строкам). Alt-1/Alt-2 — werefox-форма, Credits — человеческая.

## Реализация в проекте

- `Npc::zoologist`: 24×40 (провизорно), 250 HP, урон 15, defense 15,
  KB resist 0.50, `Ai::TownNpc`.
- Спрайт: `NPC_633` (42×58, 23 кадра).

## Ограничения и открытые вопросы

- Bestiary, превращение, магазин и условие вселения не реализованы.
