# Axe Rusty Armored Bones

Статус: research (публичная вики + установка 1.4.6.2; семейство описано в отчёте
по Armored Bones).
Реализация: `NpcType::RustyArmoredBonesAxe` (внутренний id 245), `Ai::ArmoredBones`.

## Характеристики (Terraria NPC 269, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Enemy (Undead), Dungeon, Hardmode, post-Plantera | высокая |
| AI | Fighter AI | высокая |
| Max Life | 550 | высокая |
| Контактный урон | 70 | высокая |
| Defense | 34 | высокая |
| KB resist | 70% | высокая |
| Хитбокс | не публикуется (в реализации 18×40) | не подтверждено |
| Дебафф | Bleeding 33%, 20 с или Slow 22%, 5 с — только один | высокая |
| Монеты | 10S | высокая |

Дропы семейства (Bone Feather 0.33%, Wisp in a Bottle 0.25%, Magnet Sphere
0.33%, Keybrand 0.5%, Morning Star 0.5%), Rusty дополнительно Adhesive
Bandage 1%; баннер за 50 убийств.

## AI

- Fighter AI: преследует игрока, прыгает, ходит по платформам, открывает
  двери и Tall Gates.
- Топор в руках — вариант спрайта, отдельной атаки нет.
- Expert/Master: только статы, KB resist 73/76%, длительности дебаффов.
- Снарядов нет.

## Спавн

- Hardmode Dungeon, только после Plantera; Rusty чаще у slab walls.
- Spawn weight и лимиты не публикуются.

## Текстура

- `NPC_269`: лист **46×842**, **15 кадров 46×56** (1 колонка) — измерено
  декодированием `NPC_269.xnb`.
- 2×2-дублирование пикселей (логический кадр 23×28).
- Семантика кадров не подтверждена.

## Реализация в проекте

- `Npc::rusty_armored_bones_axe`: 18×40 (провизорно), 550 HP, урон 70,
  defense 34, KB resist 0.70.
- `Ai::ArmoredBones { jump_timer }`: `update_fighter` со спекой
  `CHARGER_FIGHTER`.
- Контактный дебафф: Bleeding с шансом 1/3 (20 с), иначе Slow с шансом 2/9
  (5 с) — одновременно только один.
- Спавн: добавлен в `UNDERGROUND`,
  `requires_hardmode(RustyArmoredBonesAxe)` = true.
- Спрайт: `NPC_269` (46×56, 15 кадров).

## Ограничения и открытые вопросы

- Хитбокс не публикуется.
- Скорость ходьбы, spawn weight и лимиты не публикуются.
- Семантика кадров анимации не подтверждена.
