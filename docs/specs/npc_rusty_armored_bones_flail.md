# Flail Rusty Armored Bones

Статус: research (публичная вики + установка 1.4.6.2; семейство описано в отчёте
по Armored Bones).
Реализация: `NpcType::RustyArmoredBonesFlail` (внутренний id 246), `Ai::ArmoredBones`.

## Характеристики (Terraria NPC 270, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Enemy (Undead), Dungeon, Hardmode, post-Plantera | высокая |
| AI | Fighter AI | высокая |
| Max Life | 400 | высокая |
| Контактный урон | 55 | высокая |
| Defense | 50 | высокая |
| KB resist | 80% | высокая |
| Хитбокс | не публикуется (в реализации 18×40) | не подтверждено |
| Дебафф | Bleeding 33%, 20 с или Slow 22%, 5 с — только один | высокая |
| Монеты | 10S | высокая |

Дропы семейства (Bone Feather 0.33%, Wisp in a Bottle 0.25%, Magnet Sphere
0.33%, Keybrand 0.5%, Morning Star 0.5%), Rusty дополнительно Adhesive
Bandage 1%; баннер за 50 убийств.

## AI

- Fighter AI: преследует игрока, прыгает, ходит по платформам, открывает
  двери и Tall Gates.
- Цеп в руках — вариант спрайта, отдельной атаки нет.
- Expert/Master: только статы, KB resist 82/84%, длительности дебаффов.
- Снарядов нет.

## Спавн

- Hardmode Dungeon, только после Plantera; Rusty чаще у slab walls.
- Spawn weight и лимиты не публикуются.

## Текстура

- `NPC_270`: лист **46×842**, **15 кадров 46×56** (1 колонка) — измерено
  декодированием `NPC_270.xnb`.
- 2×2-дублирование пикселей (логический кадр 23×28).
- Семантика кадров не подтверждена.

## Реализация в проекте

- `Npc::rusty_armored_bones_flail`: 18×40 (провизорно), 400 HP, урон 55,
  defense 50, KB resist 0.80.
- `Ai::ArmoredBones { jump_timer }`: `update_fighter` со спекой
  `CHARGER_FIGHTER`.
- Контактный дебафф общий с Axe Rusty: Bleeding 1/3 (20 с), иначе Slow 2/9
  (5 с).
- Спавн: добавлен в `UNDERGROUND`,
  `requires_hardmode(RustyArmoredBonesFlail)` = true.
- Спрайт: `NPC_270` (46×56, 15 кадров).

## Ограничения и открытые вопросы

- Хитбокс не публикуется.
- Скорость ходьбы, spawn weight и лимиты не публикуются.
- Семантика кадров анимации не подтверждена.
