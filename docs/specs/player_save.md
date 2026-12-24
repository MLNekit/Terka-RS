# Player save (.plr)

Status: research (public wiki and community documentation).
Implementation: **partial** — `terraria-saves::plr` (AES-128-CBC, header,
metadata).

## Container

- The file is encrypted with **AES-128-CBC**; the key and IV are the string `h3y_gUyZ`
  in UTF-16 LE encoding (16 bytes). The key is publicly known and built into the game.
- The payload is zero-padded to the block boundary (the community parser TEdit
  uses `PaddingMode.None`), not PKCS7.
- There is no official specification: terraria.wiki.gg describes only the Character
  page (the `.plr` extension, the name is stored inside the file). The fields are documented by
  community parsers (TEdit, gopheria, terra-plr, plr-parser, Hydra, etc.).
- There is no checksum/signature in the public documentation (the claim of one
  project, medium confidence).

## Header

1. `version` — int32, the **format version**, not the game version.
2. For `version >= 135`, a metadata block:
   - `word` u64: the low 7 bytes are the magic `relogic`, the high byte is the file type
     (**3** for a player);
   - `revision` u32 (how many times the file has been saved);
   - `flags` u64: `favorite` — bit 0.

## Remaining fields (community documentation, not implemented)

A sequential stream of fields with no section table; presence depends on the version:
name (.NET string), difficulty (0 Classic, 1 Mediumcore, 2 Hardcore, 3 Journey),
appearance (7 RGB colors, hair, skinVariant, hideVisual, etc.), stats
(life/mana/max), progress flags (extraAccessory, biome torches, aegis fruits,
deaths, super cart, etc.), inventory 50 + 4 coins + 4 ammo, equipment
(3 armor, 7 accessories, vanity, dye), miscEquip/miscDye (pet, light, mount,
hook), storage (~40 slots: Piggy Bank, Safe, Defender's Forge, Void Vault),
loadouts (v269), buffs (44 slots on v269+), spawn points, Journey research
and powers (v220), creative sacrifices (v218), temporary items (v214).

Version thresholds: 10/17 (difficulty), 125, 128, 135, 138, 182, 214, 218, 220,
229, 253, 254, 256, 260, 269, 282, 324.

## Implementation in the project

- `plr::KEY` (16 bytes UTF-16LE), `plr::MAGIC`, `plr::PLAYER_FILE_TYPE`.
- `plr::decrypt` / `plr::encrypt` (AES-128-CBC, zero padding).
- `plr::parse` → `PlrFile`: version, metadata, name, difficulty, play time,
  appearance (hair/hairDye/skin), 4 stats, 7 colors, for v≥124 equipment
  (20 slots), dyes (10) and the main inventory (58 slots), misc equipment
  and dyes (5), banks 1–4 (40 slots each; favorite only in bank 4 from v≥255),
  Void Vault, buffs (44 raw slots on v≥252), spawn points, Journey powers
  (loop `bool → u16 id → bool/f32`), super cart, three loadouts, voice (skipped),
  crafting refunds and one-time dialogues.
- `plr::write` serializes `PlrFile` back into the decrypted payload (mirroring `parse`); the test `character_core_roundtrips` checks byte-for-byte equality of `write(parse(x)) == x`.
- Errors: `SaveError::BadPlayerMagic`, `BadPlayerFileType`, `BadPadding`,
  `UnsupportedCreativePower`.
- 4 unit tests (full character read and write, non-player, garbage,
  old format).

## Limitations and open questions

- The full field layout for all versions is not documented; the banner array
  is not publicly described.
- There is no reference real `.plr` in the project: the tests are synthetic
  (encrypted with the same public key).
- Writing is fully supported for v≥124; older equipment
  layouts are not parsed and therefore not rewritten.
- Matching against a real save file has not been verified.
