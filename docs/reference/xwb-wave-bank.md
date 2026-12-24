# Terraria Wave Bank (`Wave Bank.xwb`)

Investigated on a Terraria 1.4.6.2 installation. Original data is not copied into the
repository.

## File

- `Content/Wave Bank.xwb`, 495 773 696 bytes.
- Signature `WBND` (little-endian XACT).
- Tool version 46, header version 44.
- Segment table (5 offset/length pairs): bank data, entry metadata, seek tables,
  entry names, wave data.

## Bank header

- Bank data starts at offset 52.
- Flags `0x00080001`: streaming bank + seek tables.
- 104 wave entries.
- Bank name: `Wave Bank`.
- Entry metadata element size: 24 bytes.
- Entry name element size: 64 bytes.
- Alignment: 2048 bytes.

## Entry metadata

Starts at offset 148, 104 records of 24 bytes each:

```
u32 flags_and_duration
u32 mini_wave_format
u32 play_region_offset
u32 play_region_length
u32 loop_region_start
u32 loop_region_length
```

First record: format `0x1815888a`, play length 2 797 620, loop length
2 557 824. `mini_wave_format` decodes as XACT ADPCM, 2 channels.

## Wave data

- Offset 4096.
- Length field in the header: `0x011D8CD8`.
- Actual length to EOF: `495 769 600` = `0x1D8CD800`.
- Observation: `0x011D8CD8 << 8 == 0x1D8CD800`, i.e. the field is stored in
  256-byte units (or otherwise encodes the length). For reading, the
  end of file is used as the boundary, and entry offsets are checked against the file size.

## Implemented

- Lazy XWB reader: header, bank data, entry metadata, reading a wave by
  index.
- MS ADPCM decoder: grouped header, nibble stream, adaptation table.
- Actual block size: `(stored_block_align + 22) * channels` bytes.
- Entry 0 is decoded and played back by the `play_music` example (exit 0).

## Implemented in XSB

- XSB v46 header, simple cue table, cue-name offsets, sound entries.
- Cue → sound → wave index: `Music_1 → 2`, `Music_2 → 1`, `Music_3 → 0`.
- XWB loop regions are used by the mixer via `play_looping`.

## Remaining

- XGS global settings: categories, volumes, priorities.
- Complex cues and variations.
- No spectrogram/duration verification against the original player.

## Next step

1. Parse XGS for categories and volume.
2. Support complex cues/variations.
3. Compare the decoded wave against a reference playback.
