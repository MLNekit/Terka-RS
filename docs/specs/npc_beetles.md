# Жуки: Cochineal, Cyan и Lac Beetle

Статус: research (публичная вики + установка 1.4.6.2).
Реализация: `NpcType::CochinealBeetle` (внутренний id 285),
`NpcType::CyanBeetle` (286), `NpcType::LacBeetle` (287), общий `Ai::Beetle`.

## Характеристики (Terraria NPC 217/218/219, Classic)

| вариант | биом | дроп | спрайт |
|---|---|---|---|
| Cochineal Beetle (217) | Cavern | Red Husk | `NPC_217`, 34×24, 2 кадра |
| Cyan Beetle (218) | Ice cavern | Cyan Husk | `NPC_218`, 34×22, 2 кадра |
| Lac Beetle (219) | Underground Jungle (на Jungle Grass) | Violet Husk | `NPC_219`, 32×28, 2 кадра |

Общие статы: 40 HP, контактный урон 20, defense 10, KB resist 0%; хитбокс
28×20 (вторичные данные вики-модуля). Иммунитет к Confused. Снарядов
и контактного дебаффа нет.

Монеты: 60C в Classic, 1S 50C в Expert, 2S 40C в Expert+Hardmode.
Expert/Master: только статы (KB resist 10/20%); в Hardmode defense 20.

## AI

- Fighter AI: ходьба по земле, прыжки через препятствия, преследование
  игрока. Фаз, таймеров и телепортов нет.
- Скорость и тайминги не публикуются.

## Спавн

- Cavern (Cochineal, не в снежном биоме), Ice cavern (Cyan),
  Underground Jungle (Lac).
- Шанс ролла ≈1/60 (вторичные данные); веса и лимиты не публикуются.

## Текстуры

- `NPC_217`: **34×48** → 2 кадра 34×24 (разбиение по прозрачным строкам).
- `NPC_218`: **34×44** → 2 кадра 34×22.
- `NPC_219`: **32×56** → 2 кадра 32×28.

## Реализация в проекте

- `Npc::cochineal_beetle`, `Npc::cyan_beetle`, `Npc::lac_beetle`:
  28×20 (вторичные данные), 40 HP, урон 20, defense 10.
- `Ai::Beetle { jump_timer }`: `update_fighter` со `BEETLE_FIGHTER`
  (100 px/s; скорость не документирована).
- Спавн: все три добавлены в `UNDERGROUND` (биомы не смоделированы),
  Hardmode-флаг `false`.
- Спрайты: `NPC_217`, `NPC_218`, `NPC_219`.

## Ограничения и открытые вопросы

- Хитбокс вторичен.
- Скорость и тайминги не публикуются.
- Биомы (Cavern/Ice/Jungle) не смоделированы.
- Разбиение кадров выведено по прозрачным строкам, официально не документировано.
