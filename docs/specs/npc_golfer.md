# Golfer

Статус: research (публичная вики + установка 1.4.6.2).
Реализация: `NpcType::Golfer` (внутренний id 355), общий `Ai::TownNpc`.

## Характеристики (Terraria NPC 588, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Town NPC, торговец гольф-товарами | высокая |
| AI | Passive AI (Golf Ball) | высокая |
| Max Life | 250 | высокая |
| Урон | 10 | высокая |
| Defense | 15 | высокая |
| KB resist | 50% | высокая |
| Хитбокс | 18×40 (опубликован) | высокая |

Golfer Rescue (NPC 589) — спасаемая форма в Underground Desert.

## Магазин

Worn Golf Clubs 10S, Pin Flags 20S, Golf Tee/Ball/Cup 1G, Golf Whistle
10G, Country Club-набор 2G50S, Lawn Mower 1G, а по мере golf score:
клубы 1G–25G, трофеи, картины, Golf Cart Keys 50G. В проекте этих
предметов нет, магазин пуст.

## Вселение

- Валидный дом; сначала спасается Golfer Rescue из Underground Desert.
  Не моделируется.

## Текстура

- `NPC_588`: лист **42×1400**, **25 кадров 42×56** (проверено по
  альфа-каналу System.Drawing: 25 полос с шагом 56, а не 35×40).

## Реализация в проекте

- `Npc::golfer`: 18×40 (опубликованный хитбокс), 250 HP, урон 10,
  defense 15, KB resist 0.50, `Ai::TownNpc`.
- Спрайт: `NPC_588` (42×56, 25 кадров).

## Ограничения и открытые вопросы

- Гольф, магазин и спасаемый Golfer Rescue не реализованы.
