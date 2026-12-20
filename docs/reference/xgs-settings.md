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

## Category entry (10 байт)

Подтверждено по open-source reader FAudio:

```
u8  instanceLimit
u16 fadeInMs
u16 fadeOutMs
u8  maxInstanceBehavior (старшие 5 бит)
u16 parentCategory (0xFFFF = нет)
u8  volumeByte
u8  visibility
```

Volume byte переводится в dB и затем в амплитуду:

```
db   = 3969 * log10(byte / 28240) + 8715
gain = 10 ^ (db / 2000)
```

Для `0xB4` gain ≈ 1.001 (фактически 0 dB).

## Наблюдённые категории

- `Global`: parent нет, visibility 2, volume byte `0xB4`.
- `Default`: parent `Global`, visibility 2.
- `Music`: parent `Global`, visibility 3.

## Реализовано

- `terraria-audio::xgs::XgsSettings` парсит header, категории и имена.
- Клиент применяет `Music` volume к музыкальному голосу.
- Unit-тесты: synthetic XGS, bad magic/version/offset; real XGS (3 категории).

## Осталось

- Variables, RPC presets и DSP-параметры XGS.
- Сверка громкости с оригинальным проигрывателем.
