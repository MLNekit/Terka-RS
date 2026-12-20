# Terraria Wave Bank (`Wave Bank.xwb`)

Исследовано на установке Terraria 1.4.6.2. Оригинальные данные не копируются в
репозиторий.

## Файл

- `Content/Wave Bank.xwb`, 495 773 696 байт.
- Signature `WBND` (little-endian XACT).
- Tool version 46, header version 44.
- Segment table (5 пар offset/length): bank data, entry metadata, seek tables,
  entry names, wave data.

## Заголовок банка

- Bank data начинается с offset 52.
- Flags `0x00080001`: streaming bank + seek tables.
- 104 wave entries.
- Имя банка: `Wave Bank`.
- Entry metadata element size: 24 байта.
- Entry name element size: 64 байта.
- Alignment: 2048 байт.

## Entry metadata

Начинается с offset 148, 104 записи по 24 байта:

```
u32 flags_and_duration
u32 mini_wave_format
u32 play_region_offset
u32 play_region_length
u32 loop_region_start
u32 loop_region_length
```

Первая запись: format `0x1815888a`, play length 2 797 620, loop length
2 557 824. `mini_wave_format` декодируется как XACT ADPCM, 2 канала.

## Wave data

- Offset 4096.
- Поле длины в заголовке: `0x011D8CD8`.
- Фактическая длина до EOF: `495 769 600` = `0x1D8CD800`.
- Наблюдение: `0x011D8CD8 << 8 == 0x1D8CD800`, то есть поле хранится в
  256-байтовых единицах (или иначе кодирует длину). Для чтения используется
  конец файла как граница, а entry offsets проверяются по размеру файла.

## Блокер

- Волны в банке — Microsoft ADPCM. Нужен проверенный ADPCM-декодер с
  XACT-параметрами (coefficients, block align), прежде чем музыку можно будет
  воспроизводить.
- Cues/категории/loop-метаданные находятся в `TerrariaMusic.xgs` и
  `Sound Bank.xsb`; их формат ещё не разобран.

## Следующий шаг

1. Реализовать или подключить проверенный ADPCM-декодер.
2. Разобрать XGS/XSB для cue → wave mapping.
3. Проверить длительность/спектрограмму декодированной волны.
