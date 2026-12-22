# Giant Bat и Giant Flying Fox

Статус: research (публичная вики + установка 1.4.6.2 только на чтение).
Реализация: `Npc::giant_bat`, `Npc::giant_flying_fox` на общем `Ai::Bat`.

## Характеристики (Classic)

| свойство | Giant Bat | Giant Flying Fox |
|---|---|---|
| Terraria NPC id | 93 | 152 |
| AI | Bat AI (style 14) | Bat AI |
| Max Life | 100 | 220 |
| Контактный урон | 45 | 80 |
| Defense | 16 | 24 |
| KB resist | 25% | 35% |
| Иммунитеты | Bleeding, Confused, Poisoned, Hemorrhage | особых не указано |
| Спавн | Cavern, Hardmode, любое время | поверхность Jungle, ночь, Hardmode |
| Дропы | монеты, Depth Meter 1%, Trifold Map 1%, Bat Bat 0.33% | монеты, Grapes 2.5%, Bat Bat 0.33% |

Оба накладывают Feral Bite в Expert; Giant Bat ещё и Confused (7.14%, 5 с).

## AI

- Тот же Bat AI, что у обычной пещерной мыши: хаотичный полёт к игроку, натыкается на препятствия, не входит в воду.
- Отдельного AI для Giant Bat/Fox нет: разница в статах и размере спрайта.
- Точные скорость/ускорение/рывки публично не описаны.

## Текстуры

- Giant Bat: NPC_93, 44×128, 4 кадра по 44×32.
- Giant Flying Fox: NPC_152, 80×184, 4 кадра по 80×46.

## Реализация

- `NpcType::GiantBat = 130`, `GiantFlyingFox = 131`; хитбоксы 40×22 и 76×40
  (предварительные по контенту кадров), статы Classic, KB resist 0.25/0.35,
  `Ai::Bat`.
- Спавн: Giant Bat в подземной таблице; Giant Flying Fox пока не в таблице
  (ночная джунглевая ветка не уточнялась).
- Листы NPC_93/152 (4 кадра).
- Проверено: `giant_bat_stats_match_the_original`; workspace-тесты и clippy
  зелёные.

## Ограничения

- Хитбоксы официально не опубликованы.
- Наложение дебаффов (Confused, Feral Bite) не реализовано.
- Giant Flying Fox не имеет записи в таблице спавна.
