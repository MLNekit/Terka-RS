# Audio Parity

Original: Terraria 1.4.6.2.

## Implemented

- Decoding XNB `SoundEffect` into interleaved `f32`:
  - PCM 8/16/24/32-bit;
  - IEEE float 32-bit.
- `Mixer`:
  - multiple voices;
  - volume;
  - linear resampling from source rate to device rate;
  - mono → stereo duplication.
- `AudioEngine` on `cpal` 0.18:
  - default output device;
  - support for `f32`, `i16`, `u16` sample formats;
  - software mixing in the callback;
  - stream errors are stored and available via `take_error`.
- Real data: `Sounds/Coin_0.xnb` → 44,100 Hz, 1 channel, 30,737 frames.
- Manual smoke: `cargo run -p terraria-audio --example play_coin` opened a stream,
  played the sound, and exited without errors.
- The client loads `Coin_0`/`Coin_1` and plays them on a shot and item pickup
  (smoke: `audio: 2 sounds loaded`).
- XWB reader (`terraria-audio::xwb`): lazy reading of header/bankdata/entry
  metadata, access to waves by index.
- MS ADPCM: grouped header, predictors/deltas/sample1/sample2, nibble stream,
  adaptation table.
- Real music: `Wave Bank.xwb`, entry 0 decoded from ADPCM and
  played by the `play_music` example (exit 0).
- XSB cue mapping (version 46): simple cue → sound → wave index, cue names.
  For example `Music_1 → wave 2`, `Music_2 → 1`, `Music_3 → 0`.
- XWB loop regions: `Mixer::play_looping` loops `[start, end)`;
  `play_music` selects `Music_1` by name and uses the loop region (exit 0).
- At startup, the client plays `Music_1` via XSB cue mapping and the XWB loop region
  (smoke: `music: Music_1 (wave 2)`, category volume `1.001`).
- XGS category parser: 10-byte category entries, names, parent, fade,
  instance limit, visibility, and volume-byte → linear amplitude.
- XGS variables (accessibility, initial/min/max), RPC curves
  (variable, parameter, x/y/type points), and DSP presets/parameters.
- Runtime RPC evaluation with linear interpolation; the `Volume` RPC converts
  hundredths-of-dB to amplitude and is applied to music via
  `--music-volume`.
- Mixer DSP chain: one-pole low-pass and feedback echo. The chain
  connects to `Mixer` and processes the final mix.
- XSB complex cues and variations: variation tables of types 0/1/3/4, nested
  simple sounds, multiple wave targets per cue.

## Not implemented

- XGS DSP parameters are parsed, but their `type` → effect mapping has not been established:
  the real TerrariaMusic.xgs has no DSP presets. DSP effects exist
  separately and are connected explicitly.
  See [reference/xgs-settings.md](reference/xgs-settings.md).
- RPC `kind` is not interpreted yet: linear interpolation is used.
- XSB complex sounds with clip graphs are not resolved into waves yet.
- Exact loop boundaries in samples/channels have not been verified against the original.
- Spatial positioning and 3D panning.
- Exact volumes/pitches of original sound events.
- Comparison of spectrograms/waveforms with the original.

## Verification

```text
cargo test -p terraria-audio  -> 30 tests
```

Covered: PCM normalization, float, format/alignment errors, mixing,
volume, voice stopping, resampling, and real sound from the installation.

## Limitation

XWB, ADPCM, XSB cue mapping, and loop regions already work. The next step is
XGS global settings, complex cues/variations, and loop boundary verification.
