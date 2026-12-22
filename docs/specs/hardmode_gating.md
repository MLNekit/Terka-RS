# Hardmode gating

Статус: реализовано. Источник списка Hardmode-врагов — поспецифичные спеки
NPC в `docs/specs/` (каждая отмечает Hardmode, если вики его указывает).

## Зачем

До этого витка все враги спавнились всегда, включая Hardmode-only (Wraith,
Pigron, Paladin, Necromancer, Ice Golem и др.), что делало спавн-таблицы
неточными. Оригинал переключает мир в Hardmode после победы над Wall of
Flesh.

## Реализация

- `GameState::hardmode: bool` (по умолчанию false), доступ через
  `hardmode()` / `set_hardmode(bool)`.
- `requires_hardmode(kind) -> bool` — первый проход по спекам: Wraith,
  Ice Elemental, Ice Golem, Pigron (3), Necromancer, Paladin, Bone Lee,
  Diabolist (2), Ragged Caster (2), Giant Cursed Skull, Skeleton
  Commando/Sniper, Tactical Skeleton, Basilisk, Dune Splicer, Desert Spirit,
  Lamia (2), Ghoul (4), Sand Poacher, Clown, Medusa, World Feeder, Mimic,
  Corruptor, Giant/Ice Tortoise, Wyvern, Giant Bat/Flying Fox, Derpling.
- `GameState::allowed_spawns(table)` фильтрует таблицу спавна до Hardmode;
  таблица, состоящая только из Hardmode-врагов, сохраняется как есть.
- `enemy_type()` выбирает из отфильтрованного пула (общий для биомных и
  событийных таблиц).

## Проверка

- `hardmode_gates_hardmode_enemies`: Wraith отфильтрован до Hardmode и
  возвращается после `set_hardmode(true)`; Dark Caster не фильтруется.
- `underground_spawns_use_the_underground_table` дополнительно требует,
  чтобы до Hardmode не заспавнилось ни одного Hardmode-only врага.
- Полный `cargo test --workspace` и clippy зелёные.

## Ограничения

- Переключение в игре: смерть **Wall of Flesh** (NPC 50) в серверном тике
  включает Hardmode; также доступен `set_hardmode` для тестов и инструментов.
- Список Hardmode-врагов неполон: он покрывает описанные спеки, остальные
  враги пока считаются доступными всегда.
- Биомная принадлежность (Corruption/Crimson/Hallow/Underground Desert
  и т.п.) по-прежнему не моделируется; фильтрация только по Hardmode.
