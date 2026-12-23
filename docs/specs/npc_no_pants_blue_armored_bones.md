# No Pants Blue Armored Bones

Статус: research (публичная вики + установка 1.4.6.2; семейство описано в отчёте
по Armored Bones).
Реализация: `NpcType::NoPantsBlueArmoredBones` (внутренний id 243), `Ai::ArmoredBones`.

## Характеристики (Terraria NPC 275, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Enemy (Undead), Dungeon, Hardmode, post-Plantera | высокая |
| AI | Fighter AI | высокая |
| Max Life | 550 — самый живучий Blue-вариант | высокая |
| Контактный урон | 45 | высокая |
| Defense | 50 | высокая |
| KB resist | 85% | высокая |
| Хитбокс | не публикуется (в реализации 18×40) | не подтверждено |
| Дебафф | Broken Armor, шанс 50%, 10 с | высокая |
| Монеты | 10S | высокая |

Дропы те же, что у Blue Armored Bones (Bone Feather 0.33%, Wisp in a Bottle
0.25%, Magnet Sphere 0.33%, Keybrand 0.5%, Morning Star 0.5%, Armor Polish
1%), плюс баннер за 50 убийств.

## AI

- Fighter AI: преследует игрока, прыгает, ходит по платформам, открывает
  двери и Tall Gates.
- Отдельных атак нет; отсутствие части доспеха — только вид спрайта.
- Expert/Master: только статы, KB resist 87/88%, длительность дебаффа.
- Снарядов нет.

## Спавн

- Hardmode Dungeon, только после Plantera; Blue чаще у brick walls.
- Spawn weight и лимиты не публикуются.

## Текстура

- `NPC_275`: лист **46×992**, **16 кадров 46×62** (1 колонка) — измерено
  декодированием `NPC_275.xnb` (единственный Blue-вариант с 16 кадрами).
- 2×2-дублирование пикселей (логический кадр 23×31).
- Семантика кадров не подтверждена.

## Реализация в проекте

- `Npc::no_pants_blue_armored_bones`: 18×40 (провизорно), 550 HP, урон 45,
  defense 50, KB resist 0.85.
- `Ai::ArmoredBones { jump_timer }`: `update_fighter` со спекой
  `CHARGER_FIGHTER`.
- Контактный дебафф Broken Armor общий с остальными Blue-вариантами.
- Спавн: добавлен в `UNDERGROUND`,
  `requires_hardmode(NoPantsBlueArmoredBones)` = true.
- Спрайт: `NPC_275` (46×62, 16 кадров).

## Ограничения и открытые вопросы

- Хитбокс не публикуется.
- Скорость ходьбы, spawn weight и лимиты не публикуются.
- Семантика 16 кадров анимации не подтверждена.
