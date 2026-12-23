# Goblin Warlock и Shadowflame Apparition

Статус: research (публичная вики + установка 1.4.6.2).
Реализация: `NpcType::GoblinWarlock` (внутренний id 263),
`NpcType::ShadowflameApparition` (264), `Ai::GoblinWarlock` и общий
`Ai::DungeonSpirit`.

## Характеристики (Terraria NPC 471/472, Classic)

Goblin Warlock (internal name `GoblinSummoner`):

| свойство | значение | уверенность |
|---|---|---|
| Тип | Goblin, Goblin Army, Hardmode | высокая |
| AI | Fighter AI + полёт/призыв | высокая |
| Max Life | 2000 | высокая |
| Контактный урон | 80 | высокая |
| Defense | 26 | высокая |
| KB resist | 85% | высокая |
| Хитбокс | не публикуется (в реализации 18×40) | не подтверждено |
| Дебафф | нет | средняя |
| Монеты | 50S | средняя |

Дропы: Shadowflame Bow, Hex Doll и Knife по 16.7% (33.3% в Expert), баннер
(25 убийств вместо 50). Иммунитеты: Confused, Shadowflame.

Shadowflame Apparition (NPC 472): 180 HP, урон 50, defense 18, KB resist 100%,
Ancient Vision AI, проходит сквозь блоки, таранит игрока; его убийство не
идёт в счёт события.

## Снаряды и призывы

- **Chaos Ball** (NPC-снаряд, Spell AI): урон 20, 1 HP, 31 mph, проходит
  сквозь блоки, уничтожается любым оружием. Точный NPC id для версии
  Warlock не опубликован (предположительно 30).
- Warlock призывает **Shadowflame Apparition**.

## AI

- Сначала ведёт себя как Fighter AI; при подходе к игроку призывает
  Apparition над собой, взлетает выше игрока, затем рывок и медленное
  планирование «прямоугольником» к земле; проходит сквозь блоки.
- В зависании стреляет Chaos Ball примерно раз в 0.5 с.
- Expert/Master: только масштабирование статов.

## Спавн

- Goblin Army, Hardmode, не больше одного Warlock одновременно; шанс 1/30
  в группе спавна.
- Apparition естественно не спавнится (только призыв).

## Текстуры

- `NPC_471`: лист **44×1120**, **20 кадров 44×56** (1 колонка).
- `NPC_472`: лист **52×252**, **6 кадров 52×42** (1 колонка).
- Chaos Ball: `NPC_30`, 16×16.

## Реализация в проекте

- Goblin Warlock: 18×40 (провизорно), 2000 HP, урон 80, defense 26,
  KB resist 0.85, `no_collision`; `Ai::GoblinWarlock { attack_timer }` —
  парит на 120 px выше игрока со скоростью 120 px/s и стреляет раз в 0.5 с.
- Chaos Ball: hazard `ProjectileType::ChaosBall`, урон 20, 372 px/s.
- Призыв: при атаке Warlock сервер спавнит одного Apparition, если ни одного
  живого нет.
- Apparition: 24×40 (провизорно), 180 HP, урон 50, defense 18, KB resist 1.0,
  `no_collision`; переиспользует `Ai::DungeonSpirit` (инерционное
  преследование сквозь блоки).
- Спавн: Warlock добавлен в `GOBLIN_ENEMIES`, Hardmode-флаг в записи реестра.
  Попутно исправлен путь спавна вторжения: он выбирал врага без фильтра
  Hardmode, из-за чего Warlock мог появиться до Hardmode (это поймал тест
  `invasion_spawns_goblins`).
- Спрайты: `NPC_471` (44×56, 20 кадров), `NPC_472` (52×42, 6 кадров).

## Ограничения и открытые вопросы

- Точные тайминги, скорости и траектория рывка не публикуются.
- Точный Chaos Ball id не опубликован.
- Лимит «один Warlock одновременно» не реализован.
- Семантика кадров анимации не подтверждена.
