# Stardust Pillar

Статус: research (публичная вики + установка 1.4.6.2).
Реализация: `NpcType::StardustPillar` (внутренний id 411), `Ai::Pillar`.

## Характеристики (Terraria NPC 493, Classic)

| свойство | значение | уверенность |
|---|---|---|
| Тип | Celestial Pillar, Lunar Events | высокая |
| AI | Celestial Pillar AI | высокая |
| Max Life | 20000 | высокая |
| Контактный урон | 0 | высокая |
| Defense | 20 | высокая |
| KB resist | 100% | высокая |
| Хитбокс | 130×270 (вторичные данные) | низкая |

Иммунен ко всем дебаффам, кроме whip. Монет и баннера нет.

## Механика

- Щит: 100 убийств врагов столпа (50 после Moon Lord).
- Собственная атака: «созвездие» над столпом спавнит случайного врага
  (Star Cell, Milkyway Weaver или Flow Invader при их лимитах).
- Ростер: Flow Invader 1/8, Milkyway Weaver 1/8, Star Cell 1/8,
  Stargazer 3/8, Twinkle Popper 1/4, Twinkle (n/a).
- Дроп: Stardust Fragment, 12–60 Classic / 24–100 Expert+.

## Текстура

- `NPC_493`: **174×364**, один кадр.

## Реализация в проекте

- `Npc::stardust_pillar`: 130×270 (вторичные данные), 20000 HP, урон 0,
  defense 20, KB resist 1.0, без коллизии, `Ai::Pillar`.
- Спрайт: `NPC_493` (174×364, 1 кадр).

## Ограничения и открытые вопросы

- Щит и созвездие не смоделированы.
