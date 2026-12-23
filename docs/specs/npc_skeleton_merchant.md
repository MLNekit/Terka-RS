# Skeleton Merchant

Статус: research (публичная вики + установка 1.4.6.2).
Реализация: `NpcType::SkeletonMerchant` (внутренний id 361), общий
`Ai::TownNpc`; в move-in **не входит** (он не town NPC).

## Характеристики (Terraria NPC 453, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | NPC-торговец в Cavern, странствующий | высокая |
| AI | Passive AI (Bone) | высокая |
| Max Life | 250 | высокая |
| Урон | 10 | высокая |
| Defense | 30 | высокая |
| KB resist | 50% | высокая |

## Магазин

Ассортимент меняется на рассвете и зависит от фазы луны: бумеранг 1G,
Umbrella 1G, Wand of Sparking 1G, Magic Dagger 50S, Step Stool 2G50S,
Aglet/Climbing Claws/Guide to Plant Fiber Cordage/Radar по 2G50S, зелья,
Bone Torch, стрелы, counterweights 5G, коньки 10G, Hardmode-товары
(Gradient 20G, Yoyo Glove 50G, Magic String 1P, Slap Hand 25G,
Magic Lantern 10G). В проекте этих предметов нет, магазин пуст.

## Появление

- Случайно в Cavern; исчезает, когда уходит за экран; не занимает дом.
  Спавн не моделируется.

## Текстура

- `NPC_453`: лист **44×1456**, **26 кадров 44×56** (1 колонка; 1456/56 = 26).

## Реализация в проекте

- `Npc::skeleton_merchant`: 24×40 (провизорно), 250 HP, урон 10,
  defense 30, KB resist 0.50, `Ai::TownNpc`.
- Спрайт: `NPC_453` (44×56, 26 кадров).

## Ограничения и открытые вопросы

- Спавн/деспавн, лунный ассортимент и магазин не реализованы.
