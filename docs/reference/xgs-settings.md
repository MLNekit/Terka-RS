# Terraria Global Settings (`TerrariaMusic.xgs`)

Исследовано на установке Terraria 1.4.6.2. Оригинальные данные не копируются в
репозиторий.

## Файл

- `Content/TerrariaMusic.xgs`, 489 байт.
- Signature `XGSF`, tool version 46, header version 42.

## Header

Поля (публичная спецификация XGS + проверка по файлу):

- CRC u16;
- last-modified low/high u32;
- platform u8 (`3` — PC);
- category count = 3;
- variable count = 8;
- два unknown u16 = 16, 16;
- RPC count = 1;
- DSP preset count = 0;
- DSP param count = 0;
- 11 u32 offsets: categories, variables, unknown, category-name index,
  unknown, variable-name index, category names, variable names, RPC,
  DSP presets, DSP params.

Наблюдённые offset'ы: categories 77, variables 107, category names 284,
variable names 385, RPC 211.

## Строки

- Категории: `Global`, `Default`, `Music`.
- Переменные: `NumCueInstances`, `AttackTime`, `ReleaseTime`,
  `OrientationAngle`, `DopplerPitchScalar`, `SpeedOfSound`, `Distance`,
  `Volume`.

## Что не восстановлено

Регион categories занимает 30 байт. Похоже на три записи по 10 байт, но
семантика полей (volume, instance limit, crossfade и т.д.) не подтверждена.
Публичные описания XGS дают только заголовок, а не структуру category entry.
Гадать о кодировке громкости нельзя: это исказит звук.

## Следующий шаг

1. Найти декомпилированный/открытый reader category entry или runtime oracle.
2. Сопоставить поля с `Global`/`Default`/`Music` и проверить volume.
3. Подключить категории к микшеру и добавить тест на изменение громкости.
