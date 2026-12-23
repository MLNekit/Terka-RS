# Sword No Armor Rusty Armored Bones

Статус: research (публичная вики + установка 1.4.6.2; семейство описано в отчёте
по Armored Bones).
Реализация: `NpcType::RustyArmoredBonesNoArmor` (внутренний id 248),
`Ai::ArmoredBones`.

## Характеристики (Terraria NPC 272, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Enemy (Undead), Dungeon, Hardmode, post-Plantera | высокая |
| AI | Fighter AI | высокая |
| Max Life | 400 | высокая |
| Контактный урон | 75 — самый высокий среди Rusty | высокая |
| Defense | 28 — самый низкий среди Rusty | высокая |
| KB resist | 65% | высокая |
| Хитбокс | не публикуется (в реализации 18×40) | не подтверждено |
| Дебафф | Bleeding 33%, 20 с или Slow 22%, 5 с — только один | высокая |
| Монеты | 10S | высокая |

Дропы семейства (Bone Feather 0.33%, Wisp in a Bottle 0.25%, Magnet Sphere
0.33%, Keybrand 0.5%, Morning Star 0.5%), Rusty дополнительно Adhesive
Bandage 1%; баннер за 50 убийств.

## AI

- Fighter AI: преследует игрока, прыгает, ходит по платформам, открывает
  двери и Tall Gates.
- Отсутствие доспеха — только вид спрайта; отдельной атаки нет.
- Expert/Master: только статы, KB resist 69/72%, длительности дебаффов.
- Снарядов нет.

## Спавн

- Hardmode Dungeon, только после Plantera; Rusty чаще у slab walls.
- Spawn weight и лимиты не публикуются.

## Текстура

- `NPC_272`: лист **46×870**, **15 кадров 46×58** (1 колонка) — измерено
  декодированием `NPC_272.xnb`.
- 2×2-дублирование пикселей (логический кадр 23×29).
- Семантика кадров не подтверждена.

## Реализация в проекте

- `Npc::rusty_armored_bones_no_armor`: 18×40 (провизорно), 400 HP, урон 75,
  defense 28, KB resist 0.65.
- `Ai::ArmoredBones { jump_timer }`: `update_fighter` со спекой
  `CHARGER_FIGHTER`.
- Контактный дебафф общий с остальными Rusty-вариантами.
- Спавн: добавлен в `UNDERGROUND`,
  `requires_hardmode(RustyArmoredBonesNoArmor)` = true.
- Спрайт: `NPC_272` (46×58, 15 кадров).

## Ограничения и открытые вопросы

- Хитбокс не публикуется.
- Скорость ходьбы, spawn weight и лимиты не публикуются.
- Семантика кадров анимации не подтверждена.
