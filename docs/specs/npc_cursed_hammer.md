# Cursed Hammer

Статус: research (публичная вики + установка 1.4.6.2).
Реализация: `NpcType::CursedHammer` (внутренний id 377), общий `Ai::Flying`
без коллизии.

## Характеристики (Terraria NPC 83, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Flying Enemy, Underground Corruption, Hardmode | высокая |
| AI | Flying Weapon AI | высокая |
| Max Life | 200 | высокая |
| Контактный урон | 80 | высокая |
| Defense | 18 | высокая |
| KB resist | 60% | высокая |
| Хитбокс | не публикуется (в проекте 40×40) | низкая |
| Дебафф | Cursed 33%, 4 с | высокая |
| Монеты | 10S | высокая |

Дропы: Meat Grinder 0.5%, Nazar 1%, Eater Of Life 0.5%, Wicked Armlet 4%,
баннер. Иммунитеты: Poisoned, Hemorrhage, On Fire!, Hellfire, Bleeding,
Confused. Снарядов нет.

## AI

- Как у Enchanted Sword/Crimson Axe: крутится, затем рывок к игроку сквозь
  блоки; урон отменяет атаку.
- Expert/Master: масштабирование статов и длительности Cursed.
- Число оборотов и тайминги не публикуются.

## Спавн

- Hardmode, Corrupt-блоки (Corrupt grass, Ebonstone, Ebonsand, Purple Ice),
  особые условия «игрок недавно действовал». Индивидуальный вес не
  публикуется.

## Текстура

- `NPC_83`: лист **82×492**, **6 кадров 82×82** (1 колонка).

## Реализация в проекте

- `Npc::cursed_hammer`: 40×40 (провизорно), 200 HP, урон 80, defense 18,
  KB resist 0.60, без коллизии, `Ai::Flying`.
- Контакт: Cursed 4 с с шансом 1/3.
- Спрайт: `NPC_83` (82×82, 6 кадров).

## Ограничения и открытые вопросы

- Хитбокс и тайминги не публикуются; вращение/рывок упрощены.
