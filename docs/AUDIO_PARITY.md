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
- XSB cue mapping (version 46): simple cue → sound → wave index, cue names.
  Например `Music_1 → wave 2`, `Music_2 → 1`, `Music_3 → 0`.
- Loop-регионы XWB: `Mixer::play_looping` зацикливает `[start, end)`;
  `play_music` выбирает `Music_1` по имени и использует loop region (exit 0).
- Клиент при старте играет `Music_1` через XSB cue mapping и XWB loop region
  (smoke: `music: Music_1 (wave 2)`, category volume `1.001`).
- XGS category parser: 10-байтные category entries, имена, parent, fade,
  instance limit, visibility и volume-byte → linear amplitude.
- XGS variables (accessibility, initial/min/max), RPC-кривые
  (variable, parameter, точки x/y/type) и DSP presets/parameters.
- Runtime-оценка RPC с линейной интерполяцией; `Volume` RPC переводит
  hundredths-of-dB в амплитуду и применяется к музыке через
  `--music-volume`.
- DSP-цепочка микшера: one-pole low-pass и feedback echo. Цепочка
  подключается к `Mixer` и обрабатывает итоговый микс.
- XSB complex cues и variations: variation-таблицы типов 0/1/3/4, вложенные
  simple sounds, несколько wave-target'ов на cue.

## Не реализовано

- XGS DSP-параметры разобраны, но их `type` → effect mapping не установлен:
  в реальном TerrariaMusic.xgs DSP preset'ов нет. DSP-эффекты существуют
  отдельно и подключаются явно.
  См. [reference/xgs-settings.md](reference/xgs-settings.md).
- RPC `kind` пока не интерпретируется: используется линейная интерполяция.
- Complex sounds XSB с clip-графами пока не разрешаются в волны.
- Точные loop-границы в samples/channels не сверены с оригиналом.
- Пространственное позиционирование и 3D-панорама.
- Точные громкости/питчи оригинальных звуковых событий.
- Сравнение спектрограмм/волн с оригиналом.

## Проверка

```text
cargo test -p terraria-audio  -> 30 тестов
```

Покрыто: нормализация PCM, float, ошибки формата/выравнивания, микширование,
громкость, остановка голоса, resampling и реальный звук из установки.

## Ограничение

XWB, ADPCM, XSB cue mapping и loop-регионы уже работают. Следующий шаг —
XGS global settings, сложные cues/variations и сверка loop-границ.
