# Compatibility

The target version is determined from the installation: currently on this machine Terraria is
**1.4.6.2** (`Content` and `changelog.txt`). The versions of save formats and the protocol are
fixed from the data.

## Assets

| Source | Format | Status |
|---|---|---|
| `Content/Images/**/*.xnb` | XNB (XNA 4.0, LZX) + Texture2D | implemented |
| `Content/Fonts/*.xnb` | XNB + Terraria DynamicSpriteFont | implemented |
| `Content/Sounds/**/*.xnb` | XNB + SoundEffect | implemented |
| `Content/*.xnb` (shaders) | XNB + Effect | implemented |
| `Content/TerrariaMusic.xgs`, `Sound Bank.xsb`, `Wave Bank.xwb` | XACT | implemented (cue map, wave bank, music/sound bank and settings parser) |

All 16 005 XNBs of the 1.4.6.2 installation decode (see `docs/reference/xnb-readers.md`).

XNB container: 10-byte header, with the `0x80` flag — LZX blocks (64 KiB window, 32 KiB frames,
big-endian block lengths). LZ4 (`0x40`) does not occur in Terraria and is rejected.

## Saves

| File | Contents | Plan |
|---|---|---|
| `<player>.plr` | player | M2: all format versions |
| `<player>.plr.bak`, `.tplr` | backups | M2 |
| `<world>.wld` | world | M2 |
| `<world>.wld.bak`, `.twld` | backups | M2 |
| `<player>.map` | exploration map | M2: read/write |

Current state: `.wld` version 329 (1.4.6.2) is read (file header, sections,
world header completely, tile grid), an unmodified world is re-saved
byte-for-byte, and a recoded tile section is accepted by the original server.
Also parsed are chests, signs, footer, NPCs, pressure plates, town manager,
bestiary, and journey powers; tile entities are still saved as raw data. The
tile and chest editing API is implemented (`set_tiles`, `set_chests`), and the
client can save edits on exit via `--save-edits` to a separate copy. `.map` is read and written
according to the documented format, but verified only on synthetic data: no real 1.4.6.2 sample
was available. `.plr` parsing and writing are implemented for the documented modern layout
(AES-128-CBC, character core, inventory, equipment, banks 1-4, Void Vault, buffs, spawn points,
Journey powers, super cart, loadouts, voice, crafting refunds and dialogues) with a byte-exact
synthetic round-trip test; validation against a real save file has not been performed yet.
Details: [reference/world-format.md](reference/world-format.md).

Rules:

- parsers are versioned by the version field in the file;
- writing only to a new copy (`*.migrated`), the original is untouched;
- tests: round-trip on real saves + fuzz on truncated/corrupted data;
- backward compatibility is verified by the original game and tModLoader.

## Multiplayer

- Reference: the Terraria protocol (TCP, default port 7777) and its message set.
- Priority: compatibility with vanilla and tModLoader servers, then our own
  extensions (prediction, compression) behind a feature flag.
- Quality: fuzz testing of packet parsers, message ordering checks, load
  tests, absence of position/world desynchronization.
- Steam P2P (`steamnetworkingsockets.dll` in the original) — optional integration via
  Steamworks.

## tModLoader

The installed tModLoader contains `tModLoader.dll`, libraries (FNA, MonoMod, Roslyn), and
`Content`. The `.tmod` mod format is a zip archive with metadata, assets, and a `.dll` assembly.

Staged strategy:

1. **Content mods** (assets, items, tiles via data) — native loading.
2. **Code mods** require execution of C#. Options:
   - an embedded .NET host as an optional bridge (behind a feature flag, separate process);
   - a native API layer implementing popular tModLoader hooks.
3. Limitations are documented honestly; "full compatibility with all mods" is not
   promised without a separate M9 stage.

## Versioning

`terraria-assets` reads the game version from the installation (`changelog.txt`/`Terraria.exe`) and
stores it in reports; parsers are not tied hard to a single version, but accept it as a
parameter when needed.
