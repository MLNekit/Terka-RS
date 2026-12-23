# Lihzahrd и Lihzahrd (Crawler Form)

Статус: research (публичная вики + установка 1.4.6.2).
Реализация: `NpcType::Lihzahrd` (внутренний id 267),
`NpcType::LihzahrdCrawler` (268), общий `Ai::Lihzahrd`.

## Характеристики (Terraria NPC 198/199, Classic)

| форма | Life | Урон | Defense | KB resist | Спрайт |
|---|---|---|---|---|---|
| Lihzahrd (198) | 400 | 38 | 20 | 60% | `NPC_198`, 40×56, 16 кадров |
| Crawler Form (199) | 400 | 60 | 30 | 100% | `NPC_199`, 66×50, 8 кадров |

- Тип: Enemy, Jungle Temple, Fighter AI.
- Хитбоксы: 18×40 и 42×30 (вторичные данные вики-модуля).
- Монеты: 6S 50C.
- Дропы: Lihzahrd Power Cell 2%, Lizard Egg 0.1%, Solar Tablet Fragment
  14.29%, баннер.
- Контактного дебаффа нет. Иммунитеты: Bleeding, Hemorrhage, Poisoned.
- Expert/Master: только масштабирование статов.

## AI

- Fighter AI: преследует игрока, прыгает, ходит по платформам, открывает
  двери и Tall Gates.
- При HP ниже 55% (220/400) превращается в Crawler Form: быстрее
  (до 20 mph против 8), выше урон и defense, иммунитет к knockback,
  но прыжок ниже.
- Если превращение происходит у стены, может «фазироваться» сквозь неё
  (не реализовано).
- Точные скорости, прыжки и тайминги не публикуются.

## Спавн

- Jungle Temple, перед unsafe Lihzahrd Brick Wall; тайлы Lihzahrd Brick или
  Wooden Spike. Доступен и до Hardmode.
- Порядок выбора в храме: сначала Flying Snake (1/3), затем Lihzahrd.
- Для храма: spawn rate ×0.8, max spawns ×1.2.
- Spawn weight и лимиты не публикуются.

## Текстуры

- `NPC_198`: лист **40×896**, **16 кадров 40×56** (1 колонка) — измерено.
- `NPC_199`: лист **66×400**, **8 кадров 66×50** (1 колонка) — измерено.

## Реализация в проекте

- `Npc::lihzahrd`: 18×40, 400 HP, урон 38, defense 20, KB resist 0.60.
- `Npc::lihzahrd_crawler`: 42×30, 400 HP, урон 60, defense 30, KB resist 1.0.
- `Ai::Lihzahrd { jump_timer }`: fighter; у формы 198 при HP < 55%
  вызывается `transform(NpcType::LihzahrdCrawler)` с сохранением текущей
  жизни. Спеки: `LIHZAHRD_FIGHTER` (96 px/s) и `LIHZAHRD_CRAWLER_FIGHTER`
  (240 px/s, ниже прыжок).
- Спавн: оба добавлены в `UNDERGROUND` без Hardmode-гейта (Jungle Temple
  не смоделирован).
- Спрайты: `NPC_198` (40×56, 16 кадров), `NPC_199` (66×50, 8 кадров).

## Ограничения и открытые вопросы

- Хитбоксы вторичны.
- Точное неравенство порога и наследование HP не детализированы (использовано
  <55% с сохранением жизни).
- Фазирование сквозь стену при превращении не реализовано.
- Тайминги анимации и AI не публикуются.
