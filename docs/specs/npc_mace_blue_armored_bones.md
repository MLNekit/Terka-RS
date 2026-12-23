# Mace Blue Armored Bones

Статус: research (публичная вики + установка 1.4.6.2; семейство описано в отчёте
по Armored Bones).
Реализация: `NpcType::MaceBlueArmoredBones` (внутренний id 241), `Ai::ArmoredBones`.

## Характеристики (Terraria NPC 274, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Enemy (Undead), Dungeon, Hardmode, post-Plantera | высокая |
| AI | Fighter AI | высокая |
| Max Life | 350 | высокая |
| Контактный урон | 65 | высокая |
| Defense | 34 | высокая |
| KB resist | 60% | высокая |
| Хитбокс | не публикуется (в реализации 18×40) | не подтверждено |
| Дебафф | Broken Armor, шанс 50%, 10 с | высокая |
| Монеты | 10S | высокая |

Дропы те же, что у Blue Armored Bones (Bone Feather 0.33%, Wisp in a Bottle
0.25%, Magnet Sphere 0.33%, Keybrand 0.5%, Morning Star 0.5%, Armor Polish
1%), плюс баннер за 50 убийств.

## AI

- Fighter AI: преследует игрока, прыгает, ходит по платформам, открывает
  двери и Tall Gates.
- Булава в руках — вариант спрайта, отдельной атаки нет.
- Expert/Master: только статы, KB resist 64/68%, длительность дебаффа.
- Снарядов нет.

## Спавн

- Hardmode Dungeon, только после Plantera; Blue чаще у brick walls.
- Spawn weight и лимиты не публикуются.

## Текстура

- `NPC_274`: лист **40×872**, **15 кадров 40×58** (1 колонка) — измерено
  декодированием `NPC_274.xnb`.
- 2×2-дублирование пикселей (логический кадр 20×29).
- Семантика кадров не подтверждена.

## Реализация в проекте

- `Npc::mace_blue_armored_bones`: 18×40 (провизорно), 350 HP, урон 65,
  defense 34, KB resist 0.60.
- `Ai::ArmoredBones { jump_timer }`: `update_fighter` со спекой
  `CHARGER_FIGHTER`.
- Контактный дебафф Broken Armor общий с Blue Armored Bones (шанс 1/2, 10 с).
- Спавн: добавлен в `UNDERGROUND`,
  `requires_hardmode(MaceBlueArmoredBones)` = true.
- Спрайт: `NPC_274` (40×58, 15 кадров).

## Ограничения и открытые вопросы

- Хитбокс не публикуется.
- Скорость ходьбы, spawn weight и лимиты не публикуются.
- Семантика кадров анимации не подтверждена.
