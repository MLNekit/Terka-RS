# Паритет аудио

Оригинал: Terraria 1.4.6.2.

## Реализовано

- Декодирование XNB `SoundEffect` в interleaved `f32`:
  - PCM 8/16/24/32-bit;
  - IEEE float 32-bit.
- `Mixer`:
  - несколько голосов;
  - громкость;
  - линейный resampling из source rate в device rate;
  - mono → stereo дублирование.
- `AudioEngine` на `cpal` 0.18:
  - default output device;
  - поддержка `f32`, `i16`, `u16` sample formats;
  - программный микс в callback;
  - ошибки потока сохраняются и доступны через `take_error`.
- Реальные данные: `Sounds/Coin_0.xnb` → 44 100 Hz, 1 канал, 30 737 frames.
- Ручной smoke: `cargo run -p terraria-audio --example play_coin` открыл поток,
  воспроизвёл звук и завершился без ошибок.
- Клиент загружает `Coin_0`/`Coin_1` и проигрывает их на выстрел и подбор
  предмета (smoke: `audio: 2 sounds loaded`).
- XWB reader (`terraria-audio::xwb`): ленивое чтение header/bankdata/entry
  metadata, доступ к волнам по индексу.
- MS ADPCM: grouped header, predictors/deltas/sample1/sample2, nibble stream,
  adaptation table.
- Реальная музыка: `Wave Bank.xwb`, entry 0 декодирован из ADPCM и
  воспроизведён примером `play_music` (exit 0).

## Не реализовано

- XGS/XSB cue mapping: музыка играется по индексу волны, но имя трека и
  категории ещё не восстановлены.
- Категории, вариации, loop-регионы, приоритеты и затухание XACT.
- Пространственное позиционирование и 3D-панорама.
- Точные громкости/питчи оригинальных звуковых событий.
- Сравнение спектрограмм/волн с оригиналом.

## Проверка

```text
cargo test -p terraria-audio  -> 19 тестов
```

Покрыто: нормализация PCM, float, ошибки формата/выравнивания, микширование,
громкость, остановка голоса, resampling и реальный звук из установки.

## Ограничение

XWB и ADPCM уже работают, музыка воспроизводится по индексу волны. Следующий
шаг — XGS/XSB cue mapping, loop-регионы и категории XACT.
