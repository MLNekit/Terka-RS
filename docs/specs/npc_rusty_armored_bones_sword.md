# Sword Rusty Armored Bones

Статус: research (публичная вики + установка 1.4.6.2; семейство описано в отчёте
по Armored Bones).
Реализация: `NpcType::RustyArmoredBonesSword` (внутренний id 247), `Ai::ArmoredBones`.

## Характеристики (Terraria NPC 271, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Enemy (Undead), Dungeon, Hardmode, post-Plantera | высокая |
| AI | Fighter AI | высокая |
| Max Life | 450 | высокая |
| Контактный урон | 70 | высокая |
| Defense | 40 | высокая |
| KB resist | 75% | высокая |
| Хитбокс | не публикуется (в реализации 18×40) | не подтверждено |
| Дебафф | Bleeding 33%, 20 с или Slow 22%, 5 с — только один | высокая |
| Монеты | 10S | высокая |

Дропы семейства (Bone Feather 0.33%, Wisp in a Bottle 0.25%, Magnet Sphere
0.33%, Keybrand 0.5%, Morning Star 0.5%), Rusty дополнительно Adhesive
Bandage 1%; баннер за 50 убийств.

## AI

- Fighter AI: преследует игрока, прыгает, ходит по платформам, открывает
  двери и Tall Gates.
- Меч в руках — вариант спрайта, отдельной атаки нет.
- Expert/Master: только статы, KB resist 78/80%, длительности дебаффов.
- Снарядов нет.

## Спавн

- Hardmode Dungeon, только после Plantera; Rusty чаще у slab walls.
- Spawn weight и лимиты не публикуются.

## Текстура

- `NPC_271`: лист **40×872**, **15 кадров 40×58** (1 колонка) — измерено
  декодированием `NPC_271.xnb`.
- 2×2-дублирование пикселей (логический кадр 20×29).
- Семантика кадров не подтверждена.

## Реализация в проекте

- `Npc::rusty_armored_bones_sword`: 18×40 (провизорно), 450 HP, урон 70,
  defense 40, KB resist 0.75.
- `Ai::ArmoredBones { jump_timer }`: `update_fighter` со спекой
  `CHARGER_FIGHTER`.
- Контактный дебафф общий с остальными Rusty-вариантами (Bleeding 1/3 20 с,
  иначе Slow 2/9 5 с).
- Спавн: добавлен в `UNDERGROUND`,
  `requires_hardmode(RustyArmoredBonesSword)` = true.
- Спрайт: `NPC_271` (40×58, 15 кадров).

## Ограничения и открытые вопросы

- Хитбокс не публикуется.
- Скорость ходьбы, spawn weight и лимиты не публикуются.
- Семантика кадров анимации не подтверждена.
