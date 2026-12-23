# Sword Blue Armored Bones

Статус: research (публичная вики + установка 1.4.6.2; семейство описано в отчёте
по Armored Bones).
Реализация: `NpcType::SwordBlueArmoredBones` (внутренний id 242), `Ai::ArmoredBones`.

## Характеристики (Terraria NPC 276, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Enemy (Undead), Dungeon, Hardmode, post-Plantera | высокая |
| AI | Fighter AI | высокая |
| Max Life | 500 | высокая |
| Контактный урон | 85 — самый высокий среди Blue | высокая |
| Defense | 54 | высокая |
| KB resist | 80% | высокая |
| Хитбокс | не публикуется (в реализации 18×40) | не подтверждено |
| Дебафф | Broken Armor, шанс 50%, 10 с | высокая |
| Монеты | 10S | высокая |

Дропы те же, что у Blue Armored Bones (Bone Feather 0.33%, Wisp in a Bottle
0.25%, Magnet Sphere 0.33%, Keybrand 0.5%, Morning Star 0.5%, Armor Polish
1%), плюс баннер за 50 убийств.

## AI

- Fighter AI: преследует игрока, прыгает, ходит по платформам, открывает
  двери и Tall Gates.
- Меч в руках — вариант спрайта, отдельной атаки нет.
- Expert/Master: только статы, KB resist 82/84%, длительность дебаффа.
- Снарядов нет.

## Спавн

- Hardmode Dungeon, только после Plantera; Blue чаще у brick walls.
- Spawn weight и лимиты не публикуются.

## Текстура

- `NPC_276`: лист **50×840**, **15 кадров 50×56** (1 колонка) — измерено
  декодированием `NPC_276.xnb`.
- 2×2-дублирование пикселей (логический кадр 25×28).
- Семантика кадров не подтверждена.

## Реализация в проекте

- `Npc::sword_blue_armored_bones`: 18×40 (провизорно), 500 HP, урон 85,
  defense 54, KB resist 0.80.
- `Ai::ArmoredBones { jump_timer }`: `update_fighter` со спекой
  `CHARGER_FIGHTER`.
- Контактный дебафф Broken Armor общий с остальными Blue-вариантами.
- Спавн: добавлен в `UNDERGROUND`,
  `requires_hardmode(SwordBlueArmoredBones)` = true.
- Спрайт: `NPC_276` (50×56, 15 кадров).

## Ограничения и открытые вопросы

- Хитбокс не публикуется.
- Скорость ходьбы, spawn weight и лимиты не публикуются.
- Семантика кадров анимации не подтверждена.
