# Spike Shield Hell Armored Bones

Статус: research (публичная вики + установка 1.4.6.2; семейство описано в отчёте
по Armored Bones).
Реализация: `NpcType::HellArmoredBonesSpikeShield` (внутренний id 250),
`Ai::ArmoredBones`.

## Характеристики (Terraria NPC 278, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Enemy (Undead), Dungeon, Hardmode, post-Plantera | высокая |
| AI | Fighter AI | высокая |
| Max Life | 450 | высокая |
| Контактный урон | 65 | высокая |
| Defense | 48 — самый высокий среди Hell | высокая |
| KB resist | 70% | высокая |
| Хитбокс | не публикуется (в реализации 18×40) | не подтверждено |
| Дебафф | On Fire!, 100%, 10 с | высокая |
| Монеты | 10S | высокая |

Дропы семейства (Bone Feather 0.33%, Wisp in a Bottle 0.25%, Magnet Sphere
0.33%, Keybrand 0.5%, Morning Star 0.5%); баннер за 50 убийств.

## AI

- Fighter AI: преследует игрока, прыгает, ходит по платформам, открывает
  двери и Tall Gates.
- Шипастый щит в руках — вариант спрайта, отдельной атаки нет.
- Expert/Master: только статы, KB resist 73/76%, длительность дебаффа.
- Снарядов нет.

## Спавн

- Hardmode Dungeon, только после Plantera; Hell чаще у tiled walls.
- Spawn weight и лимиты не публикуются.

## Текстура

- `NPC_278`: лист **46×870**, **15 кадров 46×58** (1 колонка) — измерено
  декодированием `NPC_278.xnb`.
- 2×2-дублирование пикселей (логический кадр 23×29).
- Семантика кадров не подтверждена.

## Реализация в проекте

- `Npc::hell_armored_bones_spike_shield`: 18×40 (провизорно), 450 HP,
  урон 65, defense 48, KB resist 0.70.
- `Ai::ArmoredBones { jump_timer }`: `update_fighter` со спекой
  `CHARGER_FIGHTER`.
- Контактный дебафф On Fire! общий с Hell Armored Bones (100%, 10 с).
- Спавн: добавлен в `UNDERGROUND`,
  `requires_hardmode(HellArmoredBonesSpikeShield)` = true.
- Спрайт: `NPC_278` (46×58, 15 кадров).

## Ограничения и открытые вопросы

- Хитбокс не публикуется.
- Скорость ходьбы, spawn weight и лимиты не публикуются.
- Семантика кадров анимации не подтверждена.
