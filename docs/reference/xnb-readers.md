# XNB readers in Terraria 1.4.6.2

Evidence date: 2026-12-20. Source: the read-only installation at
`D:\SteamLibrary\steamapps\common\Terraria`. No game bytes are stored in the
repository; the formats below were reconstructed from the files and public XNA
documentation.

## Inventory

`terraria-tools assets check --install <dir> --all` decoded every XNB file:

| Reader | Files | Result |
|---|---:|---|
| `Texture2DReader` | 15 134 | Color textures, 2.0 GiB of mip data |
| `DynamicSpriteFontReader` | 5 | 797 pages, 193 180 glyphs |
| `SoundEffectReader` | 863 | 176.8 MiB of samples |
| `EffectReader` | 3 | 176.2 KiB of compiled effects |
| **Total** | **16 005** | all decoded without errors |

## Container

- Header: `XNB`, platform byte, version 5, flags, little-endian `u32` file size.
- Flag `0x80` means LZX: `u32` decompressed size, then big-endian framed blocks
  (64 KiB window, 32 KiB frames).
- Body: 7-bit reader count, reader names and `i32` versions, 7-bit shared
  resource count, 7-bit primary type id, then the primary payload.
- Nested objects carry a 7-bit type id. Terraria does not use shared resources.

## `Texture2DReader`

`i32` surface format, width, height, mip count; per mip an `i32` byte count and
the pixels. The crate accepts Color, Bgr565, Bgra5551, Bgra4444, DXT1, DXT3 and
DXT5, and validates every size against the format and dimensions.

## `DynamicSpriteFontReader`

This is Terraria's own font reader (`ReLogic.Graphics`), not XNA's
`SpriteFontReader`. Fields:

```
f32 spacing
i32 lineSpacing
char defaultCharacter          // UTF-8, as .NET BinaryReader.ReadChar
i32 pageCount
repeat pageCount times:
   7-bit type id              // nested object marker
   Texture2D
   7-bit type id; i32 count; count * Rectangle (4 * i32)
   7-bit type id; i32 count; count * Rectangle
   7-bit type id; i32 count; count * Char (UTF-8)
   7-bit type id; i32 count; count * Vector3 (3 * f32)
```

The four tables on a page have the same count. In the installed fonts the page
count is 159 or 160 and every font has 38 636 characters. The parser rejects
negative or implausibly large counts, requires non-zero nested type ids, and
requires the payload to end exactly after the last page.

## `SoundEffectReader`

```
i32 formatLength; formatLength bytes      // WAVEFORMATEX, >= 16
i32 dataLength; dataLength bytes          // samples
i32 loopStart
i32 loopLength
i32 durationMilliseconds
```

The format block is kept raw; codec handling belongs to the audio layer.

## `EffectReader`

```
i32 length; length bytes                 // compiled effect bytecode
```

The bytecode is opaque to the asset layer; the renderer compiles or executes it.

## Not covered yet

- XACT banks (`TerrariaMusic.xgs`, `Sound Bank.xsb`, `Wave Bank.xwb`).
- The asset catalog, lazy loading and PNG/WAV extraction.
- Standard XNA `SpriteFontReader`: Terraria 1.4.6.2 does not use it for the
  installed fonts.
