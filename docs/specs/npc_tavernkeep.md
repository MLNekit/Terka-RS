# Tavernkeep

Статус: research (публичная вики + установка 1.4.6.2).
Реализация: `NpcType::Tavernkeep` (внутренний id 348), общий `Ai::TownNpc`.

## Характеристики (Terraria NPC 550, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Town NPC, бармен (кроссовер DD2) | высокая |
| AI | Passive AI (кидает Ale) | высокая |
| Max Life | 250 | высокая |
| Урон | 24 | высокая |
| Defense | 15 | высокая |
| KB resist | 50% | высокая |

Unconscious Man (NPC 579) — «спящая» форма, будится действием.
При смерти 12.5% шанс выдать Ale Tosser.

## Магазин

Ale 1S, Eternia Crystal 25S–4G (по прогрессу), Eternia Crystal Stand 1G;
за Defender Medals: Defender's Forge 50 DM, sentry rods 5 DM, canes 15 DM,
staffs 60 DM, броня 15/50 DM за часть. В проекте Defender Medals и предметов
нет, магазин пуст.

## Вселение

- Валидный дом; появляется как Unconscious Man после победы над Eater of
  Worlds или Brain of Cthulhu (трекер побед не ведётся). All-One's-Army
  не реализовано.

## Текстура

- `NPC_550`: лист **46×1350**, **25 кадров 46×54** (1 колонка; вывод по 1350/54).

## Реализация в проекте

- `Npc::tavernkeep`: 24×40 (провизорно), 250 HP, урон 24, defense 15,
  KB resist 0.50, `Ai::TownNpc`.
- Спрайт: `NPC_550` (46×54, 25 кадров).

## Ограничения и открытые вопросы

- Old One's Army, Defender Medals и магазин не реализованы.
