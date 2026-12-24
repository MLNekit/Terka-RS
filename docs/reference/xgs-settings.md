# Terraria Global Settings (`TerrariaMusic.xgs`)

Investigated on a Terraria 1.4.6.2 installation. Original data is not copied into the
repository.

## File

- `Content/TerrariaMusic.xgs`, 489 bytes.
- Signature `XGSF`, tool version 46, header version 42.

## Header

Fields (public XGS specification + verification against the file):

- CRC u16;
- last-modified low/high u32;
- platform u8 (`3` — PC);
- category count = 3;
- variable count = 8;
- two unknown u16 = 16, 16;
- RPC count = 1;
- DSP preset count = 0;
- DSP param count = 0;
- 11 u32 offsets: categories, variables, unknown, category-name index,
  unknown, variable-name index, category names, variable names, RPC,
  DSP presets, DSP params.

Observed offsets: categories 77, variables 107, category names 284,
variable names 385, RPC 211.

## Strings

- Categories: `Global`, `Default`, `Music`.
- Variables: `NumCueInstances`, `AttackTime`, `ReleaseTime`,
  `OrientationAngle`, `DopplerPitchScalar`, `SpeedOfSound`, `Distance`,
  `Volume`.

## Category entry (10 bytes)

Confirmed by the open-source reader FAudio:

```
u8  instanceLimit
u16 fadeInMs
u16 fadeOutMs
u8  maxInstanceBehavior (upper 5 bits)
u16 parentCategory (0xFFFF = none)
u8  volumeByte
u8  visibility
```

The volume byte is converted to dB and then to amplitude:

```
db   = 3969 * log10(byte / 28240) + 8715
gain = 10 ^ (db / 2000)
```

For `0xB4`, gain ≈ 1.001 (effectively 0 dB).

## Observed categories

- `Global`: no parent, visibility 2, volume byte `0xB4`.
- `Default`: parent `Global`, visibility 2.
- `Music`: parent `Global`, visibility 3.

## Implemented

- `terraria-audio::xgs::XgsSettings` parses the header, categories, and names.
- The client applies the `Music` volume to the music voice.
- Unit tests: synthetic XGS, bad magic/version/offset; real XGS (3 categories).

## Variables and RPC

- Variable entry (13 bytes): accessibility `u8`, initial/min/max `f32`.
- Variable names: name-index table of 6 bytes each (u32 offset + u16 unknown).
- RPC entry: variable `u16`, point count `u8`, parameter `u16`, then points
  `(x f32, y f32, type u8)`.
- In TerrariaMusic.xgs: 8 variables and 1 RPC.

## DSP

- Preset: accessibility `u8`, parameter count `u16`, unknown `u16`.
- Parameter (15 bytes): type `u8`, value/min/max `f32`, unknown `u16`.
- Parameters are stored in a separate block and distributed across presets
  sequentially.
- TerrariaMusic.xgs has no DSP presets; the layout was verified by a synthetic test.

## Runtime RPC

- `evaluate_rpc(index, x)` performs linear interpolation between points and
  clamps outside the range.
- `volume_rpc_gain(x)` finds the RPC for the `Volume` variable and converts
  hundredths-of-dB into amplitude `10^(db/2000)`.
- Observed curve: `(0, -2500) .. (1, 600)`, gain 0.056..1.995.
- The client applies the gain to music via `--music-volume`.

## Remaining

- Applying DSP parameters to effects.
- Interpreting RPC `kind` (currently linear interpolation).
- Comparing loudness against the original player.
