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

## Variables и RPC

- Variable entry (13 байт): accessibility `u8`, initial/min/max `f32`.
- Имена переменных: name-index table по 6 байт (u32 offset + u16 unknown).
- RPC entry: variable `u16`, point count `u8`, parameter `u16`, затем точки
  `(x f32, y f32, type u8)`.
- В TerrariaMusic.xgs: 8 переменных и 1 RPC.

## DSP

- Preset: accessibility `u8`, parameter count `u16`, unknown `u16`.
- Parameter (15 байт): type `u8`, value/min/max `f32`, unknown `u16`.
- Параметры хранятся отдельным блоком и распределяются по preset'ам
  последовательно.
- В TerrariaMusic.xgs DSP preset'ов нет; layout проверен synthetic-тестом.

## Runtime RPC

- `evaluate_rpc(index, x)` делает линейную интерполяцию между точками и
  клампит за диапазон.
- `volume_rpc_gain(x)` находит RPC у переменной `Volume`, переводит
  hundredths-of-dB в amplitude `10^(db/2000)`.
- Наблюдённая кривая: `(0, -2500) .. (1, 600)`, gain 0.056..1.995.
- Клиент применяет gain к музыке через `--music-volume`.

## Осталось

- Применение DSP-параметров к эффектам.
- Интерпретация RPC `kind` (сейчас линейная интерполяция).
- Сверка громкости с оригинальным проигрывателем.
