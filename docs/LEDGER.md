# Checkpoint Log

## 2026-12-20 · M0 "Foundation" + start of M1

**Done**

- Initialized the git repository, Cargo workspace (edition 2024, Rust 1.100).
- Documentation: GOAL, ARCHITECTURE, ROADMAP, COMPATIBILITY, LEGAL, DEVELOPMENT, ADR.
- Crate `terka-assets`: install/license verification, XNB container (LZX), Texture2D.
- CLI `terka-tools`: verify, scan, check, decompress, texture.

**Verified**

- `cargo test --workspace` (unit + real-data with `TERRARIA_DIR`).
- `terka-tools assets check --install ... --all` on all XNB files in the install.
- Install: Terraria 1.4.6.2, Steam app id 105600, 15 134 files in Content.

**Next**

- XACT banks, asset catalog, PNG/WAV extraction.
- M2: parsers for `.plr`/`.wld`/`.map` saves with migration.

## 2026-12-20 · M1: all XNB files in the install decode

**Done**

- `DynamicSpriteFontReader` (Terraria): atlas pages, glyphs, cropping,
  characters, kerning; real fonts — 159–160 pages, 38 636 glyphs.
- `SoundEffectReader`: WAVEFORMATEX, samples, loop points, duration.
- `EffectReader`: compiled shader as opaque bytecode.
- `Texture2D` is read from a nested object graph, not only as a root asset.
- `terka-tools assets check` decodes all four types and prints statistics.
- Fixed two incorrect synthetic tests (BC3 alpha, mip-level chain).

**Verified**

- `cargo test --workspace` with `TERRARIA_DIR`: 30 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `terka-tools assets check --all`: 16 005 of 16 005 XNB, 0 errors;
  15 134 textures, 5 fonts (797 pages), 863 sounds, 3 effects.
- The font format is parsed to the exact end of payload on all 5 files.

**Next**

- XACT banks, asset catalog with lazy loading, PNG/WAV extraction.
- Then M2: `.plr`/`.wld`/`.map` parsers and round-trip on save copies.

## 2026-12-20 · M1: asset catalog and extraction

**Done**

- `AssetCatalog`: walks `Content` without escaping the root through symlink/junction,
  normalized relative keys and file sizes.
- `AssetCache` + `Asset`: lazy XNB decoding and repeated retrieval via `Arc`.
- Extraction: `assets texture` (PNG), `assets font` (all font pages to PNG),
  `assets sound` (RIFF/WAV), `assets effect` (bytecode).
- Extraction commands create parent directories.

**Verified**

- `cargo test --workspace` with `TERRARIA_DIR`: 37 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- The real catalog loaded a texture, font, sound and effect from the install.
- Extracted WAV (`Coin_0`) and 160 PNG pages of the `Combat_Crit` font;
  the PNG encoder was verified by decoding back in a test.

**Next**

- XACT banks.
- M2: `.plr`/`.wld`/`.map`.

## 2026-12-20 · M2: `.wld` v329 reads

**Done**

- New crate `terka-saves`: bounds-checked reader/writer, versioned errors.
- File header `.wld`: version 329, `relogic`, file type, revision, favorite,
  section table, bitset of frame-important blocks.
- World header section: name, seed, generator version, GUID, id, bounds,
  `maxTilesX/Y`; the remaining fields are preserved as raw bytes.
- Tile section: column-major grid, both RLE modes, frame-important data,
  block/wall palette, liquids, extended block/wall id.
- Re-saving an unmodified world is byte-for-byte identical to the source.

**Verified**

- Reference world 1.4.6.2 (`RustTest`, seed 12345, 4200×1200) created by
  `TerrariaServer.exe`; all paths directed into `.cache`, the game install
  was not modified.
- `cargo test -p terka-saves` with `TERRARIA_WORLD`: 9 tests, 0 failures.
- Tile grid: exactly 5 040 000 tiles, 2 409 226 non-empty; the cursor ends
  exactly at the section boundary.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Next**

- Tile encoding and writing a modified world.
- The remaining `.wld` sections, then `.plr` and `.map`.

## 2026-12-20 · M2: tiles are written back

**Done**

- Tile encoder: both RLE modes, run limited to one column,
  exclusion of blocks 423/520 (as in the original saver), frame/paint/liquid/
  extended id.
- `WorldFile::set_tiles`: replaces the tile section with size validation;
  `to_bytes` recomputes section offsets.

**Verified**

- Semantic round-trip: `decode(encode(grid)) == grid` on the real world.
- The re-encoded world (2 889 561 bytes vs. 2 987 878 original) was successfully
  loaded by the original `TerrariaServer.exe` 1.4.6.2 and started the server.
- Byte-for-byte match was not achieved: the original's run-splitting heuristics
  differ. This does not affect loading or tile data.
- `cargo test -p terka-saves` with `TERRARIA_WORLD`: 13 tests, 0 failures.

**Next**

- Tile editing API and the remaining `.wld` sections.
- `.plr` player and `.map`.

## 2026-12-20 · M2: world header v329 parsed to the end

**Done**

- Read the entire field sequence of the version 329 world-header section:
  seed flags, time, spawning/layers, bosses, weather, backgrounds, events, NPCs,
  team spawns, world manifest.
- The model keeps the key fields: game mode, moon, spawn, surface, rock
  layer, dungeon, crimson, hard mode; the rest stay in the raw section.
- Added validated bounds for collections and strings.

**Verified**

- On the real world, the parser ends exactly at the section boundary:
  `unparsed header = 0`.
- Values: spawn (2095, 232), surface 331, rock 427, dungeon (3413, 190),
  classic mode.
- `cargo test --workspace` with `TERRARIA_WORLD`: all tests green.

**Next**

- chests/signs/NPCs/entities/town/bestiary/powers/footer sections.
- `.plr` and `.map`.

## 2026-12-20 · M2: chests, signs, footer

**Done**

- Parsed the chest sections (174 chests, item slots with stack/id/prefix),
  signs (0 in the test world) and footer.
- Each section is checked for exact byte consumption.

**Verified**

- Real world 1.4.6.2: `chests=174 signs=0 footer=(true, "RustTest", …)`.
- `cargo test -p terka-saves` with `TERRARIA_WORLD`: all tests green.

**Next**

- NPCs/tile entities/town/bestiary/journey powers.
- Then the game world model and client.

## 2026-12-20 · M2: the remaining world sections

**Done**

- NPCs: shimmered ids, town NPCs (name, position, home, variant, despawn),
  celestial pillars. In the test world, 2 town NPCs.
- Weighted pressure plates, town manager, bestiary, journey creative powers.
- All parsed sections are checked for exact byte consumption.
- Tile entities are still stored raw: the format is complex and belongs to the
  future entity layer.

**Verified**

- Real world 1.4.6.2: `npcs=2 shimmered=0 pillars=0 plates=0 rooms=0
  bestiary=0 powers=default`.
- `cargo test -p terka-saves` with `TERRARIA_WORLD`: all tests green.

**Next**

- Game world model (`terka-core`/`terka-world`).
- First client with a world fragment renderer.
- `.plr`/`.map` after reference files or a documented format appear.

## 2026-12-20 · M3: start of the game world model

**Done**

- `terka-core`: shared `Tile` and `LiquidKind`, with no dependency on engine/IO.
- `terka-saves` switched to the core types; saves still pass
  all tests on the real world.
- `terka-world`: 64×64 chunk storage with coordinate access,
  chunk boundaries and out-of-world checks.

**Verified**

- `cargo test -p terka-core -p terka-saves`: 18 tests, 0 failures,
  the real 1.4.6.2 world reads.
- `cargo test -p terka-world`: 6 tests, 0 failures (chunk boundaries,
  no shared memory, liquids, invalid sizes).

**Next**

- Loading a saved world into the `World` model.
- First client vertical slice: window, camera, fragment rendering.
- `.plr` deferred: the file is encrypted, there is no reference sample, and it
  is outside the DRM-circumvention boundary; `.map` requires a real sample to
  verify the version.

## 2026-12-20 · M5: first client vertical slice

**Done**

- `terka-client`: `winit` 0.30 + `wgpu` 31, ApplicationHandler loop.
- `loader`: real `.wld` → `terka-world::World`.
- Camera centered on spawn, with panning, zoom and clipping of the
  visible range.
- wgpu pipeline: dynamic vertex buffer, camera uniform, WGSL shader,
  colored tile quads (debug palette by block id, walls darker, liquids
  tinted).
- `--world` and `--frames` arguments; window size is still fixed at 1280×720.

**Verified**

- `cargo run -p terka-client -- --world <RustTest.wld> --frames 2`:
  `loaded RustTest (4200x1200), spawn (2095, 232)` and `rendered 2 frames`.
- `cargo test --workspace` with `TERRARIA_WORLD`: 72 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Next**

- Texture batching of tiles and walls from XNB instead of debug colors.
- Player physics, collisions, entities.
- UI/inventory, then networking.

## 2026-12-20 · M5: textured tile and wall rendering

**Done**

- Textured wgpu pipeline: XNB atlases are loaded through `AssetCache`,
  cached in GPU textures, and drawn with one draw call per unique texture.
- Nearest-neighbor sampler, sRGB textures, UVs from the source rectangle.
- For frame-important blocks, exact `frameX`/`frameY` are used.
- For other blocks and walls — a 3×3 neighbor heuristic constrained by
  texture size.
- Walls are drawn before blocks; missing textures are replaced with a white fallback
  with a debug color.
- The client accepts `--install` (or `TERRARIA_DIR`).

**Verified**

- `cargo run -p terka-client -- --world RustTest.wld --install <game> --frames 2`:
  `rendered 2 frames (10 textures loaded, 0 missing, 10 draw calls)`.
- `cargo test --workspace` with `TERRARIA_WORLD`: 74 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- All 16 005 XNB files in the install still decode.

**Limitations**

- Framing of ordinary blocks and walls is not on par with the original; details and plan in
  [RENDERING_PARITY.md](RENDERING_PARITY.md).
- No lighting, parallax, liquid animation, or particles.
- One draw call per texture instead of atlas batching.

**Next**

- Restore exact framing and lighting, then compare frames against the original.
- Player physics and entities.

## 2026-12-20 · M4: player physics and collisions

**Done**

- New crate `terka-entities`: `Player` with an AABB hitbox, gravity,
  acceleration/friction, jump with latch, fall-speed cap.
- Axis-separated tile collision resolution and substeps (at most 8 px per step),
  tunneling protection at high speed.
- `on_ground` determined by a separate probe below the hitbox.
- Client: fixed 60 Hz step with accumulator, A/D + Space/W controls,
  camera follows the player, player is drawn on top of the world.
- `terka-client` depends on `terka-entities`.

**Verified**

- `cargo test -p terka-entities`: 6 tests (falling, walking, wall,
  jump only from the ground, ceiling, tunneling).
- `cargo test --workspace` with `TERRARIA_WORLD`: 80 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (10 textures loaded, 0 missing, 11 draw calls)`.

**Limitations**

- Tile solidity is still `block != 0`; there is no property registry (platforms,
  sloped blocks, furniture, doors).
- Movement constants are preliminary, not on par with the original.
- No NPCs, projectiles, damage, or inventory.

**Next**

- Tile property registry and platforms/slopes.
- NPCs and projectiles, then combat systems.

## 2026-12-20 · M4: property registry, platforms, and slopes

**Done**

- `TileProperties`/`TileRegistry`: solid, one-way platform, per-block-id overrides,
  and a heuristic table from the frame-important bitset.
- Decoding slope bits (`SlopeType` 1–4) from flags.
- AABB vs. slope triangle collision via SAT.
- One-way platforms: landing only from above when moving down; `down`
  drops through.
- `terka-client` builds the registry from the world header and passes it to physics.

**Verified**

- `cargo test -p terka-entities`: 13 tests (physics + properties/slopes).
- `cargo test --workspace` with `TERRARIA_WORLD`: 81 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (10 textures loaded, 0 missing, 11 draw calls)`.

**Limitations**

- Tile properties are heuristic: the exact solid/platform registry for all IDs
  has not been restored; wood platform (19) and several non-solid IDs are set explicitly.
- No smooth slope climbing, half-blocks, or doors.
- Movement constants are preliminary.

**Next**

- Exact tile properties and slope step-up.
- NPCs, projectiles, damage.

## 2026-12-20 · M4: step-up, NPCs, projectiles, damage

**Done**

- Slope step-up: climb up to 16 px only if a slope blocks without a
  solid tile; walls remain impassable.
- Shared AABB collision query moved into `collision`.
- Platforms supplemented with a public ID set: 19, 427, 435–439.
- `terka-core::Rect` for hitboxes and intersections.
- Walker NPC: gravity, patrol, turning at walls, health, contact damage.
- Projectile: movement, lifetime, stopping on solid, hitting an NPC.
- Player: health, damage, i-frames 0.5 s.
- Client: NPCs and projectiles drawn as overlays, left mouse button to shoot,
  aiming by cursor.

**Verified**

- `cargo test -p terka-entities`: 23 tests (physics, properties, slopes,
  platforms, NPCs, projectiles, damage).
- `cargo test --workspace` with `TERRARIA_WORLD`: 94 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (10 textures loaded, 0 missing, 11 draw calls)`.

**Limitations**

- The tile property table is partial: exact solid/platform for all IDs have not
  been restored.
- NPC AI is generic, does not reproduce the behavior of specific Terraria NPCs; no loot.
- Movement, damage, and i-frames constants are preliminary.

**Next**

- Exact tile properties from verified data.
- Inventory, weapons, and specific NPC AI.

## 2026-12-20 · M4: slime AI

**Done**

- `Npc::slime`: hopping AI with gravity, chasing the target along X,
  turning away from walls, and a jump interval.
- `update_toward(target)` separated from `update()`; walker kept.
- Client spawns a slime and passes the player's position to it.

**Verified**

- `cargo test -p terka-entities`: 25 tests, including two slime tests
  (moving toward the target and not passing through a wall).
- `cargo test --workspace` with `TERRARIA_WORLD`: 96 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (10 textures loaded, 0 missing, 11 draw calls)`.

**Limitations**

- One AI type; behavior has not been checked against the original slime.
- No loot drops or animations.

**Next**

- Inventory and weapons.
- More NPC AI and exact tile properties.

## 2026-12-20 · M4: inventory and weapon use

**Done**

- `ItemDefinition`/`ItemRegistry`/`ItemStack`: stable IDs, max stack,
  weapon stats (`damage`, `use_time`, `projectile_speed`).
- `Inventory`: fixed slots, stacking, overflow, slot selection,
  taking a single item.
- `WeaponUse`: cooldown by `use_time`, non-weapon use disallowed.
- Client: starting bow and torches in the inventory, slot selection with keys 1–0,
  firing creates a projectile with the selected weapon's parameters.

**Verified**

- `cargo test -p terka-entities`: 33 tests, including stacking,
  overflow, selection, cooldown, and non-weapon.
- `cargo test --workspace` with `TERRARIA_WORLD`: 104 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (10 textures loaded, 0 missing, 11 draw calls)`.

**Limitations**

- Item IDs and stats are preliminary; original items have not been ported yet.
- No HUD, pickup, drops, crafting, or buffs.

**Next**

- HUD/hotbar and item pickup.
- More NPC AI, exact tile properties, and framing.

## 2026-12-20 · M4/M5: item pickup and hotbar

**Done**

- `terka-entities::drop::ItemDrop`: gravity and collisions, pickup delay,
  partial pickup keeping the remainder, deactivation after full pickup.
- Client updates drops, picks them up into the inventory, and draws an overlay.
- HUD: separate screen-space camera uniform and a pass on top of the world; hotbar
  with selected-slot highlight and colored item markers.
- Test drops spawned near the player to verify pickup.

**Verified**

- `cargo test -p terka-entities --test drop`: 4 tests (falling, delay,
  overlap, partial pickup).
- `cargo test --workspace` with `TERRARIA_WORLD`: 121 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (10 textures loaded, 0 missing, 12 draw calls)`.

**Limitations**

- HUD without text or item icons, only colored markers.
- Drops do not come from NPCs; test drops are created at startup.
- No crafting, equipment, or buffs.

**Next**

- Loot drops from NPCs and pickup in real combat.
- Text/HUD on Terraria fonts, then exact framing.

## 2026-12-20 · M4: loot and flying NPC

**Done**

- NPC loot table (`Vec<ItemStack>`); slimes and demon eyes leave Gel.
- When an NPC dies, the client turns loot into `ItemDrop` next to the body.
- Flying AI `demon_eye`: homing on the target without gravity, world collisions.
- Client item registry supplemented with Gel.

**Verified**

- `cargo test -p terka-entities`: 39 tests, including loot, flying AI,
  contact damage, and projectile.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (10 textures loaded, 0 missing, 12 draw calls)`.

**Limitations**

- Loot is always guaranteed, without chances or per-NPC-type tables.
- Demon eye AI is simplified, not on par.
- Text HUD is not implemented yet.

**Next**

- Text HUD on decoded fonts.
- More AI and exact tile properties.

## 2026-12-20 · M5: text HUD on DynamicSpriteFont

**Done**

- Loading `Fonts/Mouse_Text.xnb` through `AssetCache`, page 0 as a GPU texture.
- Glyph map: source rect, crop-offset, advance from kerning.
- `layout_text`: line wrapping, space skipping, fallback to the default character.
- UI pass extended with a text range on top of the solid HUD.
- HUD shows HP, the number of NPCs/drops, and the selected item.

**Verified**

- `cargo test -p terka-client`: 17 tests, including kerning, newline,
  spaces, and UV.
- `cargo test --workspace` with `TERRARIA_WORLD`: 126 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (10 textures loaded, 0 missing, 13 draw calls)`.

**Limitations**

- Only page 0 and ASCII are used; the other pages/languages are not connected.
- No exact Terraria UI layout, icons, or different-sized fonts.
- Framing remains heuristic.

**Next**

- Item icons/text and full UI, then exact framing and more AI.

## 2026-12-20 · M5: offscreen screenshot and parity pipeline

**Done**

- `terka-client --screenshot <png>`: render to an offscreen texture, readback
  via `copy_texture_to_buffer`, unpad rows with padding 256, and write PNG.
- Shared `draw` for the windowed and offscreen paths.
- `--zoom` for reproducible frames.
- Pipeline check: own frames → `terka-tools parity image`.

**Verified**

- `--screenshot shot1.png --zoom 1.0`: `1280x720`, 13 draw calls.
- `--screenshot shot2.png --zoom 2.0`: 11 draw calls.
- `parity image shot1 shot1` → `0/921600` differences.
- `parity image shot1 shot2 --diff diff.png` →
  `19264/921600 (2.09%)`, mean 2.313, max 249, diff map written.
- `cargo test --workspace` with `TERRARIA_WORLD`: 126 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Blocker**

- A reference frame of the original Terraria 1.4.6.2 has not been captured. Needed is a controlled
  launch of the original client with a fixed world/camera and a manual
  screenshot; after that, the parity run will become meaningful.

**Next**

- Capture reference frames (manual step) and compare framing/lighting.
- Continue independent subsystems: UI, AI, content.

## 2026-12-20 · M5: real item icons

**Done**

- `ItemDefinition::icon` — Terraria item texture id.
- Client loads `Images/Item_*.xnb` through `AssetCache` and caches them on the GPU.
- Hotbar draws real icons on top of slots, preserving proportions and
  centering; HUD text shows the name and quantity.
- Starting items: Wooden Bow (icon 39), Torch (8), Gel (23).

**Verified**

- Smoke: `rendered 5 frames (10 world textures, 2 item icons, 0 missing, 15 draw calls)`.
- Offscreen: `--screenshot shot3.png` → 15 draw calls.
- Diff against the previous frame without icons:
  `362/921600 pixels differ (0.04%)`, diff map written.
- `cargo test --workspace` with `TERRARIA_WORLD`: 127 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- The item id → texture id mapping is known only for three items.
- Icons are drawn with one texture per draw call; no atlas batching.
- HUD still does not reproduce the exact Terraria layout.

**Next**

- Full item registry with icons and stacks.
- Atlas batching for UI and exact framing after reference frames.

## 2026-12-20 · M6: terka-net framing and handshake

**Done**

- New crate `terka-net`.
- Terraria frame: `u16` total frame length, `u8` message id, payload;
  bounds 3..=65535, clean EOF, rejection on overflow.
- Payload primitives: little-endian numbers, `.NET 7BitEncodedInt`, UTF-8 strings
  with a 7-bit length, bounds-checked reading.
- Handshake: `ConnectRequest(Terraria<release>)` → `ContinueConnecting(slot,
  server flags)`.
- Blocking TCP transport and local server/client handshake.

**Verified**

- `cargo test -p terka-net`: 12 tests, including round-trip, all truncations
  of a valid frame, short lengths, overflow, wrong version/id, trailing
  bytes, and a real TCP handshake on `127.0.0.1:0`.
- `cargo test --workspace` with `TERRARIA_WORLD`: 139 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Only the initial handshake; world info, tile sections, and player sync are not
  implemented.
- The exact protocol release number for 1.4.6.2 is still a parameter (329 in tests).
- No rate limiting, reconnect, or Steam P2P.

**Next**

- World Info and tile section messages.
- Rate limiting and protection against slow/malicious clients.

## 2026-12-20 · M6: World Info and Tile Section

**Done**

- `World Info (7)`: parsing of the stable prefix (time, flags, sizes, spawn,
  layers, id, name, game mode); the remainder is preserved lossless.
- `Tile Section (10)`: header, size validation, zlib decompression with limits,
  preservation of the source payload for exact write-back.
- Added dependency `flate2` (permissive, pure-Rust backends).

**Verified**

- `cargo test -p terka-net`: 20 tests, including World Info round-trip,
  truncated name, tile-section uncompressed/compressed round-trip, broken zlib,
  truncated header, and invalid sizes.
- `cargo test --workspace` with `TERRARIA_WORLD`: 147 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Tiles inside the section are not interpreted yet; chest/sign/entity lists are not
  parsed.
- The exact format of messages 7/10 for 1.4.6.2 has not been checked against a live server.

**Next**

- Tile decoder and chest/sign/tile-entity sections.
- Rate limiting and fuzzing of network parsers.

## 2026-12-20 · M6: Tile Section decoder

**Done**

- Full decoder of the network tile stream: row-wise RLE, 1–3 flag bytes,
  block/wall id, frame-important coordinates, paint, liquids, wires,
  slope/half-block, actuator/inactive.
- `SectionTile` with network-format fields and conversion to `terka_core::Tile`.
- Chests and signs are parsed into typed records; the tile-entity count
  is read, data is preserved raw.
- `TileSection::parse(frame, frame_important)` accounts for the bitset
  of frame-important blocks.
- The original stored payload is preserved for exact write-back.

**Verified**

- `cargo test -p terka-net`: 24 tests, including uncompressed/compressed
  section round-trip, frame-important frame, RLE overflow, truncated tile stream,
  negative chest count, broken zlib, truncated header, and invalid sizes.
- `cargo test --workspace` with `TERRARIA_WORLD`: 151 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Tile entity payload is preserved raw, without typed parsing.
- Exact compatibility with a live 1.4.6.2 server has not been verified.
- Write-back uses the source payload; rebuilding from modified
  tiles is not implemented yet.

**Next**

- Tile entity codecs and rebuilding a section from the model.
- Fuzzing of network parsers and rate limiting.

## 2026-12-20 · M6: rebuild, mutation tests, rate limiting

**Done**

- `TileSection::encode`/`rebuild`: reassembly of the tile stream from the model,
  including RLE splitting by the `i16` limit, flags, block/wall/frame/paint/liquid,
  wires, slope, actuator, chests/signs, and tile-entity tail; re-compression with zlib.
- Mutation tests for the frame reader and Tile Section: hundreds of corruptions of valid
  data must not panic.
- `TokenBucket` for rate limiting: burst, refill over time, rejection on
  excess, config validation.

**Verified**

- `cargo test -p terka-net`: 34 tests, including rebuild parity,
  two-byte RLE on a long run, mutations, and token bucket.
- An unchanged uncompressed section after rebuild matches byte-for-byte.
- `cargo test --workspace` with `TERRARIA_WORLD`: 161 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Tile entity payload is still raw.
- The rate limiter is not connected to the server loop.
- Compatibility with a live 1.4.6.2 server has not been verified.

**Next**

- Tile entity codecs.
- Hook rate limiting into the server loop and add reconnect.
## 2026-12-20 · M6: tile entity codecs and rate-limited server loop

**Done**

- `tile_entity`: the complete set of 1.4 codecs (TrainingDummy, ItemFrame,
  LogicSensor, DisplayDoll, WeaponsRack, HatRack, FoodPlatter, Pylon,
  DeadCellsDisplayJar, KiteAnchor, CritterAnchor), with version-gated fields.
- `TileSection::tile_entities(version)` parses the saved tail on demand.
- `Server`: bind/accept/serve_handshake with a connection-bucket and a separate
  packet-bucket per connection; every handshake packet consumes a token.

**Verified**

- `cargo test -p terka-net`: 43 tests, including round-trip of all entity types,
  DisplayDoll/HatRack, unknown/truncated entity, connection burst, packet limit
  in handshake, and a successful handshake through `Server` on localhost.
- `cargo test --workspace` with `TERRARIA_WORLD`: 170 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Reconnect and a multi-client server loop are not implemented.
- Compatibility with a live Terraria 1.4.6.2 server has not been verified.

**Next**

- Reconnect, player sync, and more protocol messages.

## 2026-12-20 · M6: player sync and reconnect

**Done**

- `Update Player (13)`: slot, control/pulley/misc/sleeping, selected item,
  position, optional velocity, lossless remainder.
- `SessionRegistry`: player slots, state (name, position, life),
  grace period after disconnect, restore or clear on a new connect.
- TCP integration: handshake → player sync over the socket → disconnect →
  reconnect within grace with slot/state restoration.

**Verified**

- `cargo test -p terka-net`: 54 tests, including PlayerSync round-trip,
  truncated payload, reconnect before/after grace, slot exhaustion, and TCP sync+
  reconnect.
- `cargo test --workspace` with `TERRARIA_WORLD`: 181 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Reconnect has no identity token: the slot is chosen as the first available in
  the grace window.
- No full multi-client loop and no other sync messages.
- Compatibility with a live 1.4.6.2 server has not been verified.

**Next**

- Identity-token reconnect, multi-client loop, and NPC/item sync.

## 2026-12-20 · M6: identity-token reconnect and session loop

**Done**

- `SessionRegistry`: identity token per slot, slot reservation during grace,
  reconnect only with a matching token, cleanup after grace.
- Session messages 250/251 (`SessionRequest`/`SessionResponse`) as a
  documented protocol extension.
- `SessionServer`: accept-loop, handler thread per client, handshake, session
  exchange, reading `Update Player` until EOF and updating player state.
- TCP integration: two clients receive different slots; client A sends sync,
  disconnects; client C with A's token restores the slot and state.

**Verified**

- `cargo test -p terka-net`: 58 tests, including token mismatch,
  reservation, session message round-trip, and multi-client TCP sync/reconnect.
- `cargo test --workspace` with `TERRARIA_WORLD`: 185 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Session messages 250/251 are not compatible with a vanilla Terraria server.
- NPC/item/world-data sync does not exist yet.
- The reconnect token is not a cryptographic secret (monotonic counter).

**Next**

- NPC/item sync and a cryptographically strong reconnect token.
- Steam P2P and testing against a live server.

## 2026-12-20 · M6: NPC and item sync codecs

**Done**

- `NPC Update (23)`: slot, position/velocity, target, flags, AI floats,
  net id, optional difficulty/strength/life, lossless remainder.
- `Item Drop (21)`: slot, position/velocity, stack, prefix, no-delay, net id.
- The SessionServer handler already accepts `Update Player`; the NPC/item codecs
  are ready for the broadcast layer.

**Verified**

- `cargo test -p terka-net`: 65 tests, including NPC/item round-trip,
  truncated payloads, wrong life width, wrong ids, and TCP transmission of both
  messages.
- `cargo test --workspace` with `TERRARIA_WORLD`: 192 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Server-side broadcast of NPC/item changes is not implemented yet.
- The format has not been checked against a live 1.4.6.2 server.

**Next**

- Broadcast NPC/item sync between clients and a cryptographically strong reconnect token.
- Steam P2P.

## 2026-12-20 · M6: NPC/item broadcast

**Done**

- `SessionServer` keeps a hub of sender channels per slot.
- Per connection: a writer thread that reads the channel and writes frames to the socket.
- Incoming `NPC Update`/`Item Drop` are validated and broadcast to the other
  clients without echoing back to the sender.
- Dead channels are removed from the hub.

**Verified**

- `cargo test -p terka-net`: 66 tests, including a TCP test: client A sends
  NPC and item sync, client B receives and parses both messages.
- `cargo test --workspace` with `TERRARIA_WORLD`: 193 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- The server currently relays client messages; there is no authoritative
  simulation of NPCs/items.
- The reconnect token is not cryptographically strong.
- Compatibility with a live 1.4.6.2 server has not been verified.

**Next**

- Authoritative server simulation and a cryptographically strong token.
- Steam P2P.

## 2026-12-20 · M6: CSPRNG token and server entity snapshot

**Done**

- The reconnect token now comes from the OS CSPRNG (`getrandom`); on an RNG error no slot
  is issued.
- `ServerEntities` keeps the latest validated NPC/item states.
- The hub broadcasts updates to the other clients, and the new client receives a snapshot
  after the session response through its writer thread.

**Verified**

- `cargo test -p terka-net`: 67 tests, including late-join snapshot over TCP.
- `cargo test --workspace` with `TERRARIA_WORLD`: 194 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- The server stores and distributes state but does not yet simulate NPCs/items
  on its own: updates come from clients.
- The token is cryptographically strong, but the transport is not encrypted.
- Compatibility with a live 1.4.6.2 server has not been verified.

**Next**

- Authoritative server-side simulation tick for NPCs/items.
- Transport encryption and Steam P2P.

## 2026-12-20 · M6: server tick for NPCs/items

**Done**

- `SimulationConfig`: NPC speed, item gravity, world bounds.
- `ServerEntities::tick`: the NPC moves toward the nearest connected player, the item
  integrates velocity/gravity and bounces off the bounds.
- `SessionServer::tick`: a simulation step + broadcast of updates to all clients.
- `SessionRegistry::player_positions` for simulation targets.

**Verified**

- `cargo test -p terka-net`: 69 tests, including a TCP test where client B
  receives, after a tick, the NPC/item changed by the server rather than A's original data.
- `cargo test --workspace` with `TERRARIA_WORLD`: 196 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Simulation without a world: no collisions of NPCs/items with tiles, no content AI, and no damage
  under server rules.
- The transport is not encrypted.
- Compatibility with a live 1.4.6.2 server has not been verified.

**Next**

- Connect the world to the server simulation and add damage/spawn.
- Transport encryption and Steam P2P.

## 2026-12-20 · M4/M7: boss AI prototype

**Done**

- Eye of Cthulhu: gravity-free flight, hover above the player, periodic
  dashes toward the target, acceleration and a shorter interval in the second phase.
- Transition to the second phase at life ≤ 50%.
- Access to the NPC phase and velocity for tests and debugging.
- The client spawns the boss and draws it with a separate overlay color.

**Verified**

- `cargo test -p terka-entities`: 42 tests, including hover, phase transition,
  and a dash speed check.
- `cargo test --workspace` with `TERRARIA_WORLD`: 199 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (10 world textures, 2 item icons, 0 missing, 15 draw calls)`.

**Limitations**

- Boss prototype: no original stats, phase attacks, minions, drops, or
  textures; behavior has not been checked against Terraria.
- No server authority for bosses.

**Next**

- More boss AI and attacks, drops, server simulation.
- Exact framing after reference frames.

## 2026-12-20 · M5: audio subsystem

**Done**

- `terka-audio`: decoding of XNB `SoundEffect` into f32 (PCM 8/16/24/32,
  float32).
- Voice mixer: volume, sum, stop, linear resampling,
  mono→stereo.
- `AudioEngine` on cpal 0.18: default device, f32/i16/u16, callback mixing,
  stream error collection.
- Real sound `Coin_0`: 44 100 Hz, 1 channel, 30 737 frames.
- The manual smoke `play_coin` successfully opened a stream and played the sound.

**Verified**

- `cargo test -p terka-audio` with `TERRARIA_DIR`: 12 tests, 0 failures.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: 211 tests,
  0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- XACT music (`xgs`/`xsb`/`xwb`) is not implemented.
- No spatial sound, categories, variations, or loop regions.
- The client does not yet play in-game sound events.

**Next**

- XACT/XWB parser and music.
- Wire sound events into the client.

## 2026-12-20 · M5: client sound events and XWB

**Done**

- The client loads `Coin_0`/`Coin_1` from the installation and plays them on a shot
  and on item pickup; the absence of an audio device does not stop the game.
- `Wave Bank.xwb` has been explored: WBND/version 46, 104 entries, ADPCM format,
  segment table, and the wave data length quirk (256-byte units).
- The music blocker is recorded: an ADPCM decoder and parsing of XGS/XSB cues are needed.

**Verified**

- Client smoke: `audio: 2 sounds loaded`, a frame was rendered.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: 211 tests,
  0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Music does not play: the ADPCM decoder and XACT cue mapping are not implemented.
- No spatial audio and no exact sound event volumes.

**Next**

- ADPCM decoder and XGS/XSB cue mapping.
- Sound events for more actions.

## 2026-12-20 · M5: XWB and ADPCM music

**Done**

- Lazy XWB reader: header, bank data, entry metadata, wave reading.
- MS ADPCM decoder with grouped header and adaptation table.
- The actual XACT block size was established: `(stored + 22) * channels`.
- A trailing incomplete ADPCM block is discarded.
- `play_music` example: decoding entry 0 and playing two seconds.

**Verified**

- `cargo test -p terka-audio` with `TERRARIA_DIR`: 19 tests.
- Real `Wave Bank.xwb`: 104 entries, entry 0 is ADPCM 44.1 kHz stereo,
  the first block decodes into 256 PCM samples.
- `cargo run -p terka-audio --example play_music`: exit 0.
- `cargo test --workspace`: 218 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- XGS/XSB cue mapping, loop regions, and categories have not been parsed yet.
- No spectrogram comparison with the original player.

**Next**

- XGS/XSB cue mapping and loop regions.
- Next: content, bosses, and exact framing.

## 2026-12-20 · M5: XSB cue mapping and loop regions

**Done**

- `XsbCueMap` for XSB v46: header offsets, simple cue index, name offsets,
  sound entries; cue name → wave index.
- Real map: `Music_1 → 2`, `Music_2 → 1`, `Music_3 → 0`.
- `Mixer::play_looping` and loop-wrap over `[start, end)`.
- `play_music` selects `Music_1` by name and uses the XWB loop region.

**Verified**

- `cargo test -p terka-audio` with `TERRARIA_DIR`: 25 tests, including
  synthetic XSB, the real 104 cues, and loop-wrap.
- `cargo run -p terka-audio --example play_music`: exit 0.
- `cargo test --workspace`: 224 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- XGS global settings (categories/volume) have not been parsed.
- Complex cues and variations are not supported.
- Loop boundaries have not been checked against the original.

**Next**

- XGS categories, complex cues, and variations.
- In parallel: content, bosses, framing, .plr/.map.

## 2026-12-20 · M5: music in the client; XGS explored

**Done**

- On startup the client selects `Music_1` through `CueMap` and plays it with the loop
  region from XWB.
- An inventory of `TerrariaMusic.xgs` was made: header fields, offsets,
  category names `Global`/`Default`/`Music` and variable names.
- `docs/reference/xgs-settings.md` was created with the known facts and the blocker.

**Verified**

- Client smoke: `music: Music_1 (wave 2)`, then frames were rendered.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: 224 tests,
  0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Blocker**

- The XGS category entry (30 bytes for 3 categories) has no confirmed
  field semantics; the volume encoding cannot be guessed. An open reader
  or a runtime oracle is needed.

**Next**

- Recover the XGS category volume from a verified source.
- Continue with independent subsystems: content, bosses, framing.

## 2026-12-20 · M5: XGS categories and music volume

**Done**

- `terka-audio::xgs::XgsSettings`: header, category entries (10 bytes),
  names via a name-index table, parent/visibility/fade/instance limit.
- Volume byte → dB → linear amplitude using the XACT formula.
- The client applies the `Music` category volume to the music voice.
- Real XGS: 3 categories, `Default`/`Music` with parent `Global`.

**Verified**

- `cargo test -p terka-audio` with `TERRARIA_DIR`: 30 tests, including
  synthetic XGS, bad magic/version/offset, and the real XGS.
- Client smoke: `music: Music_1 (wave 2) (category volume 1.001)`.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: 229 tests,
  0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- XGS variables, RPC presets, and DSP parameters are not wired in.
- Complex XSB cues/variations are not supported.
- Volume has not been checked against the original player.

**Next**

- XGS variables/RPC and complex cues.
- Content, bosses, framing, .plr/.map.

## 2026-12-20 · M5: XGS variables/RPC and XSB variations

**Done**

- XGS variables: accessibility, initial/min/max, names via name-index.
- XGS RPC: variable, parameter, points (x/y/type).
- XSB complex cues: variation tables of types 0/1/3/4, nested simple
  sounds, multiple wave targets per cue.
- `CueMap::cues` returns all targets, `wave_for` returns the first.

**Verified**

- `cargo test -p terka-audio` with `TERRARIA_DIR`: 35 tests, including
  synthetic XGS variables/RPC, real XGS (8 variables, 1 RPC), variation waves,
  variation→sound, complex cue→sound, unsupported variation, and a large count.
- `cargo test --workspace`: 234 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- XGS DSP presets/params and runtime application of RPC are not implemented.
- Complex sounds with clip graphs are not resolved into waves.
- Volume has not been checked against the original.

**Next**

- DSP and runtime RPC.
- Content, bosses, framing, .plr/.map.

## 2026-12-20 · M5: DSP parameters and runtime RPC

**Done**

- XGS DSP presets: accessibility, parameter count; parameters
  (type/value/min/max/unknown) in a separate block.
- `evaluate_rpc`: linear interpolation, clamping outside the range.
- `volume_rpc_gain`: an RPC for the `Volume` variable, converting hundredths-of-dB into
  amplitude.
- Client: `--music-volume` (0..1), the gain is applied to the music voice.

**Verified**

- `cargo test -p terka-audio` with `TERRARIA_DIR`: 35 tests, including
  synthetic DSP, RPC interpolation, and the real `Volume` curve.
- Client smoke: `RPC gain 1.995` at music volume 1.0.
- `cargo test --workspace`: 234 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- DSP parameters are not applied to audio effects.
- RPC `kind` is not interpreted.
- Volume has not been checked against the original player.

**Next**

- DSP effects and volume verification.
- Content, bosses, framing, .plr/.map.

## 2026-12-20 · M6: authoritative GameState

**Done**

- New crate `terka-server`: ownership of the world, tile registry, player
  slots, NPCs, and projectiles.
- `GameState::tick`: player physics, steering NPCs toward the nearest player,
  contact damage, projectile movement and hits, removal of inactive entities.
- `npc_snapshots`: conversion of server NPCs into `NpcSync` for the network.
- API for adding/removing players, NPCs, and projectiles.

**Verified**

- `cargo test -p terka-server`: 6 tests (slime movement toward the player,
  contact damage, NPC death from a projectile, player landing, snapshot
  round-trip, player removal).
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: 240 tests,
  0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- The server TCP loop is not connected to `GameState` yet.
- No content spawning, no boss logic in the server tick, and no player saving.
- XGS DSP effects are not applied.

**Next**

- Connect `GameState` to `SessionServer`, add content spawning.
- DSP effects and exact framing.

## 2026-12-20 · M6: GameServer ties simulation and network together

**Done**

- `terka-net::SessionServer::broadcast_npc`: stores the NPC in the server snapshot state and broadcasts it to clients.
- `terka-server::GameServer`: owns `SessionServer` and `GameState`, delegates the accept-loop, and publishes NPC snapshots after every tick.
- `GameServer::tick`: simulation step → `npc_snapshots` → broadcast.
- TCP test: a client connects, the server ticks the world, the client receives the authoritative NPC state over the network.

**Verified**

- `cargo test -p terka-server`: 7 tests, including TCP publication.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: 241 tests,
  0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- No complete server loop with multiple players, reconnect, and content spawning
  yet.
- No server-side simulation of boss phases and item lifecycle.
- DSP effects are not applied.

**Next**

- Content spawning and a multi-client server loop.
- DSP effects and exact framing.

## 2026-12-20 · M6: server spawn and multi-client NPC

**Done**

- `GameServer::spawn_npc`: adds an NPC to `GameState` and immediately publishes it to all clients.
- NPC publication is factored into a shared `publish_npcs`, used by tick and spawn.
- TCP test with two clients: both receive the server spawn and the subsequent tick update.

**Verified**

- `cargo test -p terka-server`: 8 tests.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: 242 tests,
  0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Only NPC spawning; item spawn and entity removal on the server do not exist yet.
- No boss phases, loot, or complete server loop.
- XGS DSP effects are not applied.

**Next**

- Item spawn/lifecycle, boss phases, and a complete server loop.
- DSP effects and exact framing.

## 2026-12-20 · M6: server loot lifecycle

**Done**

- `GameState` keeps item drops and updates them with physics every tick.
- When an NPC dies, its loot turns into an `ItemDrop`.
- `GameState::item_snapshots` provides `ItemSync` for the network.
- `SessionServer::broadcast_item` stores the item in the server snapshot state and broadcasts it to clients.
- `GameServer` publishes both NPCs and items after tick/spawn.
- TCP test: the server kills an NPC, the client receives the item drop.

**Verified**

- `cargo test -p terka-server`: 11 tests (8 game + 3 TCP).
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: 245 tests,
  0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Item pickup on the server is not implemented: drops stay in the world.
- No boss loot tables or complete server loop.
- XGS DSP effects are not applied.

**Next**

- Item pickup/lifetime, boss loot, and a complete server loop.
- DSP effects and exact framing.

## 2026-12-20 · M6: server pickup, lifetime, and boss loot

**Done**

- `ItemDrop` now has a configurable lifetime; an expired drop
  is deactivated.
- `GameState` keeps an `Inventory` per player and an `ItemRegistry`; pickup goes into
  the inventory, the remainder stays in the world.
- `GameState` updates drops with physics and removes picked-up/expired ones.
- Eye of Cthulhu leaves two items (Gel and Demonite Ore).
- The client item registry is extended with Demonite Ore.

**Verified**

- `cargo test -p terka-server`: 14 tests (11 game + 3 TCP).
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: 249 tests,
  0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- No boss loot chances, item ownership, or complete server loop.
- XGS DSP effects are not applied.
- Exact framing still requires reference frames.

**Next**

- More bosses and AI, a complete server loop.
- DSP effects and exact framing.

## 2026-12-20 · Tile model: active separate from type

**Done**

- `Tile.active` is separated from `block`: type 0 (Dirt) can be active.
- `is_active()` remains compatible with nonzero types.
- Updated the `.wld` reader/writer, network tile section, collision, and rendering.
- `SectionTile.active` for the network format.
- The client now loads the Dirt texture.

**Verified**

- Real world: 2 669 096 active tiles, of which 259 870 are Dirt
  (previously Dirt was mistakenly treated as air).
- `.wld` round-trip is preserved.
- Client smoke: 11 world textures, 0 missing, 16 draw calls.
- `cargo test --workspace`: all tests are green.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- The world is still loaded from the original save; our own world generation
  is not implemented.
- Exact framing/lighting are not at parity.

**Next**

- Our own world generation and further content expansion.

## 2026-12-20 · M3: deterministic world generation

**Done**

- `SplitMix64` in `terka-core` for reproducible sequences.
- `terka-world::generation`: config `width/height/seed/dirtDepth/caveThreshold`.
- Generation: fBm terrain, grass/dirt/stone layers, caves from 2D noise,
  a bedrock strip, and a cleared spawn pocket.
- Returns `GeneratedWorld { world, spawnX, spawnY }`.

**Verified**

- The same seed produces identical tiles and spawn.
- Different seeds diverge.
- Surface = grass, dirt below, stone deeper down.
- The spawn pocket is clear.
- Caves are present.
- All workspace tests pass; `cargo clippy ... -D warnings` is clean.

**Limitations**

- This is not parity Terraria generation: no biomes, ores, structures,
  trees, liquids, or the exact original worldgen algorithms.
- The generator is not yet wired into the client as a world source.
- Exact framing/lighting are not at parity.

**Next**

- Wire the generator into the client and add biomes/ores/structures.
- Exact framing after capturing reference frames.
## 2026-12-20 · M3/M5: generated world in the client

**Done**

- `LoadedWorld` no longer depends on `WorldInfo`: it stores name/spawn directly.
- `terka-client --generate <seed>` creates a world with the generator, builds the tile registry,
  lighting, and launches the regular client.
- `--world` and `--generate` are mutually exclusive; exactly one source is required.
- Added a test for loading a generated world.

**Verified**

- `cargo run -p terka-client -- --generate 123 --install <game> --frames 5`:
  `loaded Generated 123 (4200x1200), spawn (2100, 493)`, 5 frames rendered,
  3 world textures, 0 missing.
- `cargo test -p terka-client`: 19 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Generation is not at parity with Terraria: no biomes, ores, structures, trees or liquids.
- Exact framing/lighting is not at parity.

**Next**

- Biomes, ores and structures in the generator.
- Exact framing after capturing reference shots.

## 2026-12-20 · M3: biomes, ores and ruins in worldgen

**Done**

- Desert edges: sand instead of grass/dirt on the first/last 10% of the width.
- Ore veins (Copper/Iron/Silver/Gold) as elliptical clusters only in stone,
  with the type depending on depth.
- Deterministic underground ruins: a carved-out room, stone floor,
  torch.
- The number of ores/ruins scales with the world's area/width.

**Verified**

- `cargo test -p terka-world --test generation`: 8 tests, including
  desert edges, presence of ores and a torch in ruins.
- `cargo run -p terka-client -- --generate 123 ... --frames 5`:
  4 world textures, 0 missing, 9 draw calls.
- `cargo test --workspace`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Biomes/ores/structures are simplified, not at parity with Terraria.
- No trees, liquids, chests or complex structures.
- Exact framing/lighting is not at parity.

**Next**

- Trees, liquids, chests and more complex structures.
- Exact framing after reference shots.

## 2026-12-20 · M3/M5: trees, water and liquid rendering

**Done**

- Deterministic surface trees: trunk and crown made of tile 5 only on grass.
- Underground water bodies in air pockets with a solid floor.
- Client-side liquid layer: water/lava/honey/shimmer are drawn as an overlay quad
  with opacity based on amount and above blocks.
- The liquid group uses a fallback texture and does not increase the missing count.

**Verified**

- `cargo test -p terka-world --test generation`: 10 tests, including trees
  and water.
- `cargo test -p terka-client`: 20 tests, including the Wall→Block→Liquid order.
- `cargo run -p terka-client -- --generate 123 ...`: 5 world textures,
  11 draw calls, 0 missing.
- `cargo test --workspace`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Trees and water are static, with no fluid simulation or growth.
- Chests are not yet placed in worldgen.
- Exact framing/lighting is not at parity.

**Next**

- Chests and more complex structures, fluid simulation.
- Exact framing after reference shots.

## 2026-12-20 · M5/M6: DSP chain and servants

**Done**

- `terka-audio::dsp`: one-pole low-pass and feedback echo, an ordered
  `DspChain`.
- `Mixer` applies the DSP chain to the final mix; API `dsp_mut`/`set_dsp`.
- XGS DSP parameters remain parsed data: their type→effect mapping
  is not established, and there are no real XGS DSP presets.
- Eye of Cthulhu in the second phase periodically summons servant NPCs,
  with an interval and a limit.

**Verified**

- `cargo test -p terka-audio`: 40 tests, including low-pass, echo, effect
  ordering and DSP application in the mixer.
- `cargo test -p terka-server`: 15 tests, including servant spawning.
- `cargo test --workspace`: 255 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- DSP effects are not controlled by XGS parameters.
- Boss behavior is prototype, without the original stats and attacks.
- Exact framing requires reference frames.

**Next**

- More bosses/AI and the full server loop.
- Exact framing after capturing reference shots.

## 2026-12-20 · M4/M7: King Slime and phase publication

**Done**

- King Slime: a large slime boss that jumps toward the player, teleports at
  a distance > 600 px and has a second phase below 50% health.
- The boss phase goes into `NpcSync.ai[0]`, so the client receives
  authoritative state.
- Fixed the world boundary: the sky above the world is open, the bottom/side boundaries
  are solid.

**Verified**

- `cargo test -p terka-entities`: 46 tests, including King Slime jumps,
  phase 2, teleport and open sky.
- `cargo test -p terka-server`: a TCP test publishes King Slime and its
  phase 2 to the client.
- `cargo test --workspace`: 260 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Boss behavior is prototype, not verified against the original parameters.
- No server-side attack/damage per Terraria rules.
- Exact framing still requires reference frames.

**Next**

- Additional bosses and attacks, server-side damage and drops.
- Exact framing after capturing reference shots.

## 2026-12-20 · M7: boss-specific servants and loot over TCP

**Done**

- Eye of Cthulhu in the second phase summons demon eyes, King Slime — slimes.
- Boss loot is published to clients: the TCP test receives Gel and Demonite Ore after Eye of Cthulhu's death.
- The boss phase is transmitted in `NpcSync.ai[0]`.

**Verified**

- `cargo test -p terka-server`: 18 tests (13 game + 5 TCP).
- `cargo test --workspace`: 262 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Boss attacks remain contact/summon based; no full projectile attacks or server damage per Terraria rules.
- Boss parameters are prototype.
- Exact framing has not been restored.

**Next**

- Boss projectile attacks, damage and phases per the original rules.
- Exact framing after reference frames.

## 2026-12-20 · M6/M7: boss hazards and Player HP

**Done**

- Server-side boss hazard projectiles: movement toward the nearest player, lifetime,
  collision with the player and damage.
- `Player HP (16)` codec and publication of health changes via
  `SessionServer`; HP is stored in the snapshot state.
- `GameServer` tracks the last known HP and broadcasts only changes.
- Boss-specific servants: Eye → demon eye, King Slime → slime.

**Verified**

- `cargo test -p terka-server`: 20 tests (14 game + 6 TCP).
- `cargo test --workspace`: 267 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Hazard damage and boss attacks are prototype, not per exact Terraria rules.
- No full server loop or all sync messages.
- Exact framing has not been restored.

**Next**

- Boss attacks/damage per the original rules and more bosses.
- Exact framing after capturing reference shots.

## 2026-12-20 · M7: boss patterns and hazard→HP

**Done**

- Eye of Cthulhu: triple fan of hazard projectiles.
- King Slime: radial volley of 8 projectiles.
- Each hazard has its own damage and lifetime.
- TCP chain test: a boss hazard wounds the player → the server publishes `Player HP` to the client.

**Verified**

- `cargo test -p terka-server`: 23 tests (16 game + 7 TCP).
- `cargo test --workspace`: 270 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Patterns and damage are prototype, not per exact Terraria rules.
- No full server loop or all sync messages.
- Exact framing has not been restored.

**Next**

- More bosses/AI and damage per the original rules.
- Exact framing after reference frames.

## 2026-12-20 · M3/M5: lighting and screenshot comparison

**Done**

- `terka-world::Lighting`: per-tile RGB, sky light down to the first
  opaque block, BFS propagation, different attenuation for blocks,
  walls and air, light sources (torches, lava).
- The client computes light on load and multiplies it by the tile/wall color
  in the vertex tint.
- `terka-tools parity image`: PNG comparison, metrics (differing, mean,
  max), diff map, non-zero exit code on mismatches.

**Verified**

- `cargo test -p terka-world`: 9 tests, including lighting.
- `cargo test --workspace` with `TERRARIA_WORLD`: 116 tests, 0 failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Parity CLI: identical PNGs → `0/77760` differences; different ones →
  `40872/77760 (52.56%)`, diff map written.
- Client smoke: `rendered 5 frames (10 textures loaded, 0 missing, 11 draw calls)`.

**Limitations**

- Lighting is not at parity: one sample per tile, a simplified model
  of absorption and colored light sources.
- Reference screenshots of the original Terraria have not been captured yet; the comparison tool
  is ready, but the references need to be added locally.
- Framing remains heuristic.

**Next**

- Capture reference frames and iterate lighting/framing based on diff metrics.
- Inventory HUD and item pickup.

## 2026-12-20 · M5: measured the 18×18 atlas grid

**Done**

- From the alpha structure of `Tiles_0` it was established: a frame occupies 18×18 px,
  of which 16×16 is content and 2 px is transparent padding on the right/bottom.
- `Wall_1` (468×180) divides exactly into 26×10 such cells.
- Heuristic source coordinates for blocks and walls were switched from a step of 16 to 18;
  exact `frameX/frameY` are already stored in this grid.

**Verified**

- `cargo test -p terka-client`: 14 tests, including UV for a block and a wall.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (10 textures loaded, 0 missing, 11 draw calls)`.

**Limitations**

- Frame selection for regular blocks/walls remains a neighbor heuristic rather than
  the exact Terraria algorithm. Only the grid step was fixed.

**Next**

- Restore the exact frame selection rules and compare with screenshots.

## 2026-12-20 · M3: liquid simulation

**Done**

- `terka-world::liquids`: deterministic `step`/`settle` over a
  rectangular `TileRegion`.
- Water flows down into free tiles, then levels out horizontally
  with neighbors of the same type; solid blocks are impassable.
- Different liquid types do not mix; `LiquidStats` counts transfers and steps.
- `total_liquid` for checking mass conservation.

**Verified**

- `cargo test -p terka-world` (library + generation + lighting + world):
  23 tests, 0 failures.
- Falling down, horizontal spreading, retention in a basin with
  the sum preserved (255 at the bottom), blocking by a solid floor.
- `cargo test --workspace`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Simple discrete model: one downward pass + horizontal leveling,
  not the original Terraria algorithm.
- No lava+water interactions, evaporation, sponge absorption or pressure.
- The simulation is not yet connected to the server tick or the client.
- Exact framing/lighting is not at parity.

**Next**

- Wire the simulation into the game loop and add liquid interactions.
- Chests and structures; exact framing after reference shots.

## 2026-12-20 · M4/M5: mining/placing blocks and incremental lighting

**Done**

- `terka-world::edits`: `mine` removes a block while preserving the wall, liquid, paint
  and flags; `place` places a block only in a dry free tile.
- `Lighting::update_columns`: recomputes full columns after an edit, extending by
  `MAX_LIGHT_RADIUS` to the sides; the result matches a full `compute`.
- Client: mining blocks with the selected pickaxe, accumulating damage per tile,
  placing blocks with the right mouse button, consuming an item.
- Drops and pickup of mined blocks; the item table is extended with dirt, stone,
  wood, sand, ores and a copper pickaxe.
- After each edit, liquid in a 33×129 neighborhood settles,
  and lighting is recomputed only for the affected columns.
- Fixed a lighting bug: an inactive Dirt tile was treated as opaque
  and extinguished entire columns (the whole world was dark). Now only an
  active solid block blocks light.

**Verified**

- `terka-world::lighting` test: after mining, placing and moving a torch,
  the incremental light matches a full recomputation byte-for-byte on an 80×60 world.
- `terka-world::edits`: 4 tests (preserving liquid/wall, air,
  placing, occupied and wet tiles rejected).
- `terka-client::interaction`: 5 tests, including the full cycle
  "water above a block → block mined → water leaked down, mass 255 preserved".
- `loads_a_real_world_when_available`: light at the spawn point > 100 (after the fix).
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Mining rules (hit points, pickaxe power) and the drop table are heuristic,
  not from the original Terraria data.
- No swing animation, particles or mining sounds; placing without adjacency
  checks and without liquid displacement.
- Lighting is still not at parity with the original.

**Next**

- Chests and structures; lava+water interaction; more block/item types.
- Exact framing/lighting after reference frames.

## 2026-12-20 · M4/M5: player death and respawn

**Done**

- `Player`: `is_dead`, `heal` clamped to the maximum, `respawn` (full health,
  position, velocity reset and brief invulnerability).
- Client: while the player is dead, physics and NPC contact damage are not applied;
  after 3 seconds the player respawns at the spawn point.
- The HUD shows "You were slain... respawn in N" with a countdown.

**Verified**

- `cargo test -p terka-entities --test player`: 12 tests, including
  heal clamping, death at zero health and respawn with invulnerability.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- No death penalties, item drops or server respawn.
- Respawn time is fixed (3 s), not as in the original.
- Exact framing/lighting is not at parity.

**Next**

- Server respawn, death penalties and more bosses.
- Chests, crafting and exact framing after reference shots.

## 2026-12-20 · M3/M4/M5: chests (storage, loot, UI, transfer)

**Done**

- `terka-world::chest`: `Chest` with a name and fixed slots,
  `ChestItem`, operations `add`/`take`/`drain`/`is_empty`.
- `World` stores chests by tile position: `chest`/`chest_mut`/`set_chest`/
  `remove_chest`/`chests`/`chest_count`, with world bounds checking.
- `edits::mine` returns `MinedBlock { tile, chest }`: the chest is detached
  along with its contents and no longer sits in the world.
- Worldgen: ruins contain a chest (tile 21) with a `Chest` entry in the world.
- Client: right-clicking a chest opens the panel, left-clicking a slot
  moves the stack into the inventory (returning the remainder), Escape closes the panel.
- Empty chests are deterministically filled with starting loot based on position;
  digging up a chest drops its contents as item drops.
- The chest panel is drawn above the hotbar: background, slot grid, highlight under
  the cursor, item icons and a title.

**Verified**

- `cargo test -p terka-world`: 37 tests (14 lib + 11 generation +
  4 lighting + 8 world), including chest storage/removal, loot on digging
  and chests present in generated ruins.
- `cargo test -p terka-client`: 32 tests, including deterministic loot,
  preserving existing loot, skipping unknown ids, stack transfer,
  empty slot and panel geometry.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Chests from real `.wld` files are not yet transferred into `World`: the save
  stores Terraria item ids, while the client registry uses its own ids.
- No item dragging, renaming, sorting or saving
  chests back to `.wld`.
- UI is simplified: no tooltips, opening sounds or animations.
- Exact framing/lighting is not at parity.

**Next**

- Crafting and recipes; transferring chests to saves once a shared
  item id space appears.
- More bosses and exact framing after reference frames.

## 2026-12-20 · M4/M5: crafting (recipes, stations, UI)

**Done**

- `terka-entities::crafting`: `Recipe` (output, ingredients, optional
  station tile), `CraftingRegistry::available` filtered by inventory and
  reachable stations, `can_craft` and atomic `craft`.
- `craft` does not consume ingredients if the result does not fit entirely.
- `Inventory`: `count`, `remove`, `capacity_for` with tests.
- Client: crafting panel on the C key, recipe rows, clicking a row
  creates the item, Escape closes the panel.
- Stations are determined by active tiles within a radius of 4 from the player
  (`crafting::nearby_stations`).
- Recipes: torches (wood+gel), work bench (wood), bow (wood, requires
  a work bench). The work bench (item 14 ↔ tile 18) can be placed and mined.
- `crafting_layout`: panel on the left above the hotbar, clamped to the viewport.

**Verified**

- `cargo test -p terka-entities --lib`: 13 tests, including recipe
  availability, missing ingredient, station requirement, output order,
  ingredient consumption and atomic failure on overflow.
- `cargo test -p terka-client`: 36 tests, including station search,
  world bounds and panel geometry.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Few recipes; no Terraria-style recipe ordering, categories or sounds.
- Stations only by radius and tile id; no grid inventory GUI.
- No crafting from chests (inventory only).
- Exact framing/lighting is not at parity.

**Next**

- More recipes and items, stations (anvil, furnace), buffs.
- More bosses and exact framing after reference frames.

## 2026-12-20 · M4/M6: new NPC AI and the Queen Bee boss

**Done**

- `Npc::zombie`: ground chaser, walks toward the target, turns around
  at a wall and jumps when obstructed.
- `Npc::cave_bat`: irregular flight with wobble and periodic direction
  changes, seeks the target.
- `Npc::queen_bee`: boss with phases, hovering above the player and dashing toward
  the target; in the second phase (half health) it speeds up.
- `boss_phase` publishes the Queen Bee phase in the shared snapshot.
- Server: the Queen Bee summons cave bats in the second phase and fires
  a fan of 5 stingers toward the nearest player.

**Verified**

- `cargo test -p terka-entities --test combat`: 21 tests, including
  zombie chasing, bat closing in, phase 2 and Queen Bee dash speed.
- `cargo test -p terka-server`: 18 game + 7 TCP tests, including
  the fan of 5 projectiles and summoning bats.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- AI parameters (speeds, damage, health) are prototype, not verified
  against the original.
- No segmented bosses (worm) and no full Queen Bee behavior
  (bee ball, stinger projectiles as NPCs).
- The client is not yet connected to the server as a full multiplayer client.

**Next**

- Connect the client to the server (network play), then more AI/bosses.
- Exact framing after reference frames.

## 2026-12-20 · M6: client connects to the server

**Done**

- `terka-net::client`: `NetClient` performs the TCP handshake and requests
  a session, `recv`/`send_player`/`send_npc`/`send_item`, `into_split` with a background
  reader thread and `NetSender` for writing; `ServerMessage` parses
  NPC/item/HP/player messages.
- `terka-client::multiplayer`: a `Multiplayer` session (connect/poll/send),
  merging authoritative NPC snapshots by server slot id without duplicates,
  updating item drops by net id, applying HP only to its own slot.
- The client gained `--connect host:port`: it sends PlayerSync every
  fixed tick, applies NPC/item/HP from the server, disables local
  AI and local loot for server NPCs; on disconnect it returns to offline.
- On connect, the local NPC demo scene is cleared so ids do not
  collide with server slots.

**Verified**

- `cargo test -p terka-net --test client`: 2 in-process TCP tests
  (an NPC snapshot arrives at the client, PlayerSync reaches SessionRegistry;
  the split client receives messages via a channel).
- `cargo test -p terka-client --lib`: 41 tests, including NPC/item merging,
  HP only for its own slot and a full TCP session with `SessionServer`.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke without `--connect`: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.
- `--connect 127.0.0.1:1` finishes with a clear connection error.

**Limitations**

- No world tile synchronization (World Info/Tile Section) in the client-server
  loop yet: the client loads the world locally.
- No prediction: player physics is local, position is sent to the server.
- Client item pickup and shots are not published to the server.
- Exact framing/lighting is not at parity.

**Next**

- World synchronization on connect and movement prediction.
- More AI/bosses and exact framing after reference frames.

## 2026-12-20 · M6: world synchronization on connect

**Done**

- `WorldInfo::new` and `TileSection::new` build messages from the model;
  `TileSection::new` validates dimensions and tile count.
- `terka-server::world_sync`: the world is encoded into World Info + Tile Sections
  of 200×150 (row-major), with chest entries and `section_count`.
- `SessionServer::set_initial_frames`: initial frames are sent to each new
  client right after the session response, before the entity snapshot.
- `GameServer::publish_world(&WorldInfo)` encodes the current world and publishes
  it for future connections.
- `NetClient` parses World Info and Tile Section into `ServerMessage`.
- The `--connect` client applies sections to the local world, checks dimensions
  against World Info and recomputes lighting once after the series of sections;
  chest entries create empty chests.

**Verified**

- `cargo test -p terka-net --lib`: 17 tests, including round-trip
  of a built section through a frame and failure on a wrong tile count.
- `cargo test -p terka-server --test world_sync`: the client connects to
  `GameServer`, receives World Info and 4 sections for a 260×160 world and
  restores blocks, walls, liquids and a chest.
- `cargo test -p terka-client --lib`: 44 tests, including applying
  a section, clipping beyond the world boundary and a TCP session with a world snapshot.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- The frame-important bitset is not transmitted: block frame coordinates are not
  synchronized; chest contents travel separately and are not transmitted yet.
- Wires, slopes, half-blocks and actuators from the packed flags are not mapped.
- No movement prediction: the client remains authoritative for its own
  physics, the server receives the position.
- The client world must match the server world in dimensions, otherwise sections
  are clipped.
- Exact framing/lighting is not at parity.

**Next**

- Movement prediction and reconciliation with server PlayerSync.
- Synchronization of chest contents and consumable items.

## 2026-12-20 · M6: movement prediction and reconciliation

**Done**

- `PlayerSync::with_remainder`: the message tail can be filled with an extension.
- Client: `Prediction` stores input history with a monotonic sequence,
  `acknowledge` discards confirmed inputs and returns the remainder for replay;
  stale acknowledgements are ignored.
- The `u32` sequence is encoded into the tail of `PlayerSync` (`with_sequence`/`sequence`).
- `Multiplayer::send_player_input` records input and sends position/velocity;
  `acknowledge` returns inputs to replay.
- App: every simulated fixed tick sends input; on the echo of its own
  slot it applies the authoritative position/velocity and replays unconfirmed
  inputs through regular physics.
- Server: each slot's `PlayerSync` is stored in `ServerEntities`,
  is included in the snapshot for new clients and broadcast to all clients, including
  the sender (echo for reconciliation).

**Verified**

- `cargo test -p terka-client --lib multiplayer`: 12 tests, including
  replaying unconfirmed inputs until they match continuous prediction,
  ignoring stale acks, sequence round-trip and a TCP test: after the echo of seq 0
  the position converges with the predicted one after 5 frames.
- `cargo test -p terka-net --test session_tcp`: 4 tests, including
  a reconnect scenario with a player frame echo and a snapshot for a late client.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- The server currently relays the client's position rather than simulating it itself;
  divergence arises only from delay/loss, not from server physics.
- Sequence is stored in the `PlayerSync` tail (an extension, not a vanilla field).
- No interpolation of other players and no time rollback.
- Exact framing/lighting is not at parity.

**Next**

- Server-side player simulation and interpolation of other players.
- Synchronization of chest contents and consumable items.

## 2026-12-20 · M6: server-side input simulation and player interpolation

**Done**

- `Input::to_control_bits`/`from_control_bits` (left/right/up/down/jump)
  in `terka-entities`, with a test for all 32 combinations.
- `PlayerState` stores the `sequence` and `control` from the last `PlayerSync`;
  `SessionRegistry::players()` returns connected slots.
- The session layer no longer broadcasts raw client frames: it only
  records slot state.
- `GameState`: each slot has its own `Input`, `set_player_input`, a `player_entries`
  iterator; the tick simulates players with their input.
- `GameServer::tick`: creates the slot's player on the first sync, applies input,
  simulates a step and publishes the authoritative `PlayerSync` (position, velocity,
  last sequence) to every client.
- `SessionServer::broadcast_player` stores the authoritative frame in the snapshot
  for new connections.
- Client: `Interpolated` smooths positions of other players (exponential
  approach without overshoot); App draws them as a separate overlay and updates
  every frame.

**Verified**

- `cargo test -p terka-entities --test player`: 13 tests, including
  control bit round-trip.
- `cargo test -p terka-net --test player_sync`: 6 tests, including
  the sequence extension through a frame.
- `cargo test -p terka-server --test game`: 19 tests, including
  server player movement from input.
- `cargo test -p terka-client --lib multiplayer`: 13 tests, including
  a TCP test with `GameServer`: the client sends input, the server ticks, the client
  receives the authoritative position and converges to it; interpolation without overshoot.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Server-side player physics uses the same prototype constants as
  the client; divergence is possible when the world changes on the server without the client.
- No time rollback or history buffer for other players: only
  exponential interpolation.
- Sequence is stored in the `PlayerSync` tail (an extension, not a vanilla field).
- Client item pickup and shots are still not published to the server.
- Exact framing/lighting is not at parity.

**Next**

- Synchronization of shots, pickup and chest contents.
- More content and exact framing after reference frames.
## 2026-12-20 · M6: projectile and item pickup synchronization

**Done**

- `terka-net::projectile_sync`: extended `PROJECTILE_SPAWN (252)` with
  owner, position, velocity and damage; the parser rejects NaN/inf and
  negative damage.
- `SessionServer` holds bounded queues (1024 each) of projectile spawns and
  pickup requests; `GameServer::tick` drains them.
- `GameServer` creates projectiles in `GameState`, so NPC damage, death and
  loot go through the authoritative simulation; on pickup the server removes
  the drop and broadcasts `Item Drop` with `stack = 0` as a removal.
- Drops now have stable server-side net ids (`next_drop_id`) instead of array
  indices; `GameState::remove_drop` and `item_snapshots` work by them.
- On firing, the client sends `ProjectileSpawn` (the local projectile stays
  visual) and no longer damages NPCs locally while connected.
- On fully picking up a networked drop, the client sends `Item Pickup (253)`.

**Verified**

- `cargo test -p terka-net --lib projectile_sync`: 4 tests (round-trip,
  foreign id, invalid values, truncated payload).
- `cargo test -p terka-server --test projectile_sync`: client fires →
  server kills a slime → client receives `ItemSync` with Gel.
- `cargo test -p terka-server --test pickup_sync`: client receives a drop,
  sends pickup → server removes it and broadcasts the removal.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Chest contents are not synchronized yet.
- While connected, the client still picks up drops itself and only reports
  them to the server; inventory on the server and client is not reconciled.
- Projectiles are not broadcast to other clients: each one sees only its own.
- Exact framing/lighting is not at parity.

**Next**

- Chest content synchronization and broadcasting projectiles to other clients.
- More content and exact framing after reference frames.

## 2026-12-20 · M6: chest content synchronization

**Done**

- `terka-net::chest_sync`: extended `CHEST_SYNC (254)` with kind
  (request/contents), position and slots `(item, stack)`; limit of 64 slots,
  rejection for unknown kind, overflow and a stack without an item.
- `Chest::from_items`: restores the exact set of slots.
- `SessionServer` holds a bounded queue of chest messages tagged with a slot;
  added `send_to` (reply to a specific client) and `broadcast_frame`.
- `GameState::world_mut` for authoritative world edits.
- `GameServer::tick`: on a request it replies with the chest contents from the
  world, on an update it writes them into the world and broadcasts to clients.
- Client: on opening a chest it sends a request, applies the received
  contents, and after moving an item publishes the full contents.

**Verified**

- `cargo test -p terka-net --lib chest_sync`: 6 tests (round-trip,
  request without slots, unknown kind, stack without an item, slot limit,
  truncated payload).
- `cargo test -p terka-server --test chest_sync`: client requests a
  chest, receives slots, sends modified contents, the server world is
  updated.
- `cargo test -p terka-client --lib chest`: 10 tests, including wire
  round-trip of contents and rejection of requests/positions outside the world.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Chest updates are not saved to `.wld` on exit.
- Chests from real saves still do not make it into `World` due to an item id
  mismatch.
- No transactions and no ownership checks: the last received contents win
  (the client is considered trusted).
- Projectiles are not broadcast to other clients.
- Exact framing/lighting is not at parity.

**Next**

- More content and bosses; moving item ids toward Terraria-compatible ones.
- Exact framing after reference frames.

## 2026-12-20 · M2: reading and writing `.map`

**Done**

- `terka-saves::map`: `MapFile` (version, revision, favorite, world name,
  world id, width/height, palette, tiles), `MapTile` (classification, type,
  paint, light), `MapPalette` (counters and multi-variant bitsets).
- Header per the documented format: magic `relogic`, file type 1,
  world name, height before width, 6 palette counters, bit arrays,
  palette options.
- Data: raw-deflate, structures with flags (color, classification, word-type,
  light, RLE byte/word); RLE is expanded, extra light bytes are read one per
  duplicate; bounds and a 64M tile limit are checked.
- Writing: the header is preserved, tiles are encoded without RLE and compressed
  with raw deflate; `parse(write(map)) == map`.
- Reused `ByteReader`/`ByteWriter`; added `seven_bit_int` and `string` to
  `ByteWriter`.

**Verified**

- `cargo test -p terka-saves --lib map`: 11 tests (map round-trip,
  preservation of header fields including a UTF-8 name, RLE with per-tile
  light, truncated data, tile count overflow, wrong magic/type,
  zero dimensions, palette padding bits, inconsistent palette, wrong
  tile count).
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- No real `.map` from 1.4.6.2: the format is verified on synthetic data.
- Palette colors and map rendering are not implemented: only indices are
  stored.
- Writing does not minimize size (no RLE), but is valid per the format.
- Exact framing/lighting is not at parity.

**Next**

- Verify against a real `.map` from the user once a sample appears.
- Minimap rendering and more content; exact framing after reference frames.

## 2026-12-20 · M4/M5: Skeletron boss and minimap rendering

**Done**

- `Npc::skeletron`: hovering boss, orbits the target during windup and dashes
  at it; in phase 2 (half health) it is faster and attacks more often.
- Server: Skeletron (id 8) fires a fan of 3 skulls; summoning minions is
  limited by an explicit boss table, so Skeletron summons nobody.
- `terka-client::minimap::render`: one RGBA pixel per `.map` tile,
  fixed colors by classification, brightness by light level, sky and hell
  distinguished by row.

**Verified**

- `cargo test -p terka-entities --test combat`: 23 tests, including phase 2
  and Skeletron's dash speed.
- `cargo test -p terka-server --test game`: 21 tests, including the skull
  fan and Skeletron having no minions.
- `cargo test -p terka-client --lib minimap`: 3 tests (pixels,
  darkening by light, sky/hell).
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Skeletron's parameters and patterns are prototype-level, hands/segments are
  not implemented.
- The minimap does not use the game's palette colors: a fixed palette
  by classification, not at parity.
- Exact framing/lighting is not at parity.

**Next**

- More bosses and AI, segmented bosses (worm).
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: segmented boss Eater of Worlds

**Done**

- `Npc::eater_of_worlds`: worm head, flies through blocks (no tile
  collision, clamped to world bounds), phase 2 at half health, speeds up.
- `Npc::worm_segment`: body segment with no AI of its own.
- `Ai::EaterOfWorlds { phase }` and `Ai::WormSegment`; `boss_phase` publishes
  the head's phase.
- `GameState::add_eater_of_worlds`: spawns the head (id 9) and up to 10 segments
  (id 10+).
- `update_worm_chains` keeps segments 20 px apart behind the head every tick;
  without a living head the whole body dies.
- Server pattern: in phase 2 the head fires a radial fan of 6
  projectiles; it summons no minions.

**Verified**

- `cargo test -p terka-entities --test combat`: 25 tests, including the
  head passing through a wall and the segment having no AI.
- `cargo test -p terka-server --test game`: 24 tests, including the
  chain of segments with a 20 px step, the radial fan and segments dying along
  with the head.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Segment damage and health are independent of the head; splitting the worm
  into multiple worms is not implemented.
- Segments have no animation/rendering of their own.
- Boss parameters are prototype-level, not checked against the original.
- Exact framing/lighting is not at parity.

**Next**

- More bosses and AI; a shared segment health pool and worm splitting.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: shared health pool and worm splitting

**Done**

- `WormState` in `GameState`: head, ordered segments, shared health pool
  and its maximum.
- Damage to any segment or the head is subtracted from the shared pool;
  the head syncs its health with the pool (`Npc::sync_health`), so
  phase 2 depends on the worm's overall state.
- When a segment dies, the tail splits off into a new worm: a new head is
  spawned (id from 100), the pool is split in half, the chain keeps following
  its own head segment.
- An empty pool or a dead head kills all remaining segments.
- `worm_count` for checking state in tests.

**Verified**

- `cargo test -p terka-server --test game`: 27 tests, including the
  pool decreasing from segment damage, `worm_count == 2` after splitting,
  two living heads and the worm dying when the pool is empty.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- New segment heads use prototype stats rather than exact
  Terraria parameters; pool division is approximate.
- Segments still have no animation/rendering of their own.
- Exact framing/lighting is not at parity.

**Next**

- More bosses and AI; exact stats and segment behavior.
- Exact framing after reference frames.

## 2026-12-20 · M6: synchronizing tile edits between clients

**Done**

- `terka-net::tile_edit`: extended `TILE_EDIT (249)` with the resulting
  tile state (coordinates, active, block, wall, liquid, liquid kind);
  the parser rejects negative coordinates, an unknown liquid type and
  a block without active.
- `SessionServer` holds a bounded queue (4096) of edits tagged with a slot;
  added `broadcast_frame_except` to forward them to the other clients.
- `GameServer::tick` applies an edit to its world and forwards it to other
  clients.
- The client sends an edit after mining and placing a block, and applies
  received edits to the world and marks lighting for recalculation.

**Verified**

- `cargo test -p terka-net --lib tile_edit`: 6 tests (round-trip, all
  liquid types, negative coordinates, block without active, unknown
  liquid, truncated payload).
- `cargo test -p terka-server --test tile_edit_sync`: client A edits a
  tile, the server applies it, client B receives the edit over TCP.
- `cargo test -p terka-client --lib multiplayer`: applying an edit to
  the world and rejection outside the bounds.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Edits do not touch chest records: a chest mined on another client will
  remain in the server world.
- The server does not settle liquids after an edit.
- Inventory is not synchronized; projectiles are not broadcast to other clients.
- Exact framing/lighting is not at parity.

**Next**

- Inventory synchronization and broadcasting projectiles.
- More content and exact framing after reference frames.

## 2026-12-20 · M6: broadcasting projectiles to other clients

**Done**

- The projectile queue in `SessionServer` now stores `(slot, ProjectileSpawn)`,
  so the server knows the owner.
- `GameServer::tick` creates the projectile in `GameState`, replaces `owner`
  with the real session slot and forwards the frame to the other clients via
  `broadcast_frame_except`.
- `NetClient` parses `PROJECTILE_SPAWN` from server messages;
  the client adds foreign projectiles as visual.

**Verified**

- `cargo test -p terka-server --test projectile_broadcast`: client A
  fires, the server applies the projectile, client B receives it over TCP with
  the original coordinates/velocity/damage and owner = slot A.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Projectiles are broadcast only at spawn time; the foreign client simulates
  further movement itself, so drift is possible.
- Inventory is still not synchronized.
- Exact framing/lighting is not at parity.

**Next**

- Inventory synchronization; periodic projectile snapshots if needed.
- More content and exact framing after reference frames.

## 2026-12-20 · M6: synchronizing client inventory to the server

**Done**

- `terka-net::inventory_sync`: extended `INVENTORY_SYNC (248)` with player
  slot, selected slot and all slots `(item, stack)`; limit of 100 slots,
  rejection for an empty/invalid selected and a stack without an item.
- `Inventory::replace`: replaces all slots and the selected slot with clamping.
- `SessionServer` holds a bounded queue (256) of inventories tagged with a slot;
  `GameServer::tick` replaces the corresponding server player's inventory.
- The client sends its full inventory on change (compared with the last sent,
  throttling 0.1 s).

**Verified**

- `cargo test -p terka-net --lib inventory_sync`: 5 tests (round-trip,
  invalid selected, stack without an item, slot limit, truncated payload).
- `cargo test -p terka-entities --test inventory`: `replace` changes slots
  and clamps selected.
- `cargo test -p terka-server --test inventory_sync`: client connects,
  creates a server player, sends inventory; `GameState` stores it.
- `cargo test -p terka-client --lib multiplayer`: inventory conversion
  into a network message and wire round-trip.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- There is no reverse inventory synchronization to the client: the client is
  authoritative for its inventory, the server merely stores a copy.
- No inventory reconciliation on reconnect and no anti-cheat checks.
- Exact framing/lighting is not at parity.

**Next**

- Reverse inventory synchronization and reconciliation on reconnect.
- More content and exact framing after reference frames.

## 2026-12-20 · M6: returning inventory to the client and a dispatch regression

**Done**

- `GameServer` remembers the slots that sent an inventory (`inventory_known`),
  and once per connection sends them the stored copy via
  `send_to`; the "sent" flag is set only after actual delivery.
- `send_to` now returns `bool` instead of silently dropping a frame if the
  session writer is not registered yet.
- `NetSender::shutdown` closes only the write-half: the reader drains frames
  to server EOF, so test sockets are not reset with RST while unread data
  remains.
- The client applies the received inventory of its own slot and updates the
  "last sent" cache.
- Fixed a dispatch bug: `INVENTORY_SYNC` was not imported, so in a `match`
  it became a variable binding that caught all frames (including
  `UPDATE_PLAYER`) and led to attempting to parse any frame as an inventory.
  The constant is now imported.

**Verified**

- `cargo test -p terka-server --test inventory_reconnect`: the client
  receives its stored inventory after reconnecting with a token.
- `cargo test -p terka-net --test client_messages`: 3 regression tests
  (a player frame parses as Player, inventory as Inventory, an unknown
  id is stored as Other).
- `cargo test -p terka-client --lib multiplayer`: applying the server
  inventory to the local copy.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- The server sends the inventory only on connect, not on every change;
  there are no anti-cheat checks.
- The race "the server sent a copy while the client already changed an item"
  could theoretically overwrite a single change.
- Exact framing/lighting is not at parity.

**Next**

- Sequence numbers for inventory and more bosses/content.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: inventory sequence and Brain of Cthulhu

**Done**

- `InventorySync` got a `u32 sequence`; `PacketReader/Writer` learned
  `u32`.
- The client increments the sequence on every send, accepts the server copy
  only if its sequence is not older than the last sent one
  (`inventory_is_current`) and there are no unsent local changes, then
  adopts the server's sequence.
- The server remembers each slot's sequence and returns it in the copy on
  connect.
- `Npc::brain_of_cthulhu`: blink toward the target and dash, phase 2 at half
  health.
- `Npc::creeper`: flying minion.
- Server: the Brain (id 30) summons creepers (id 31) in phase 2 and fires a
  cross of 4 projectiles.

**Verified**

- `cargo test -p terka-net --lib inventory_sync`: 5 tests, including
  sequence round-trip.
- `cargo test -p terka-server --test inventory_reconnect`: the client
  receives a copy with sequence 1 after reconnecting.
- `cargo test -p terka-client --lib multiplayer`: rejection of a stale copy
  (`inventory_is_current`).
- `cargo test -p terka-entities --test combat`: 27 tests, including phase 2
  and the Brain's dash speed.
- `cargo test -p terka-server --test game`: 29 tests, including the cross of
  4 projectiles and summoning creepers.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Sequences are compared without accounting for `u32` overflow.
- The server copy can still arrive between a local change and its send;
  protection relies on comparison with the last sent one.
- Brain parameters are prototype-level; creepers are not linked to the
  Brain's health pool.
- Exact framing/lighting is not at parity.

**Next**

- Linking creepers to the Brain's health pool and more bosses.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: Brain creepers on the shared health pool

**Done**

- Creepers get unique ids from `FIRST_SERVANT_ID` (500+), so they can be
  tracked individually.
- `GameState::creeper_owner` links a creeper to the Brain: damage to a creeper
  is redirected into the Brain's health (shared pool).
- When the Brain dies, all its creepers die; the links are cleared.
- Projectiles still hit ordinary NPCs by their index, so duplicate ids of
  ordinary NPCs do not break.

**Verified**

- `cargo test -p terka-server --test game`: 31 tests, including
  "damage to a creeper reduces the Brain's health" and "creepers die with the Brain".
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Creepers have no health of their own: all damage goes to the Brain, so
  they do not die individually.
- Brain parameters are prototype-level, not checked against the original.
- Exact framing/lighting is not at parity.

**Next**

- More bosses and content.
- Exact framing after reference frames.

## 2026-12-20 · M6: frame-important bitset in world synchronization

**Done**

- `terka-net::tile_frames`: extended `TILE_FRAMES (247)` with
  `u16 count` + bitset, an 8192-byte limit and `is_frame_important`.
- The client reader (`NetClient::recv` and the background thread `into_split`)
  consumes the bitset and applies it to subsequent Tile Section messages;
  `ServerMessage::parse` keeps an empty bitset for backward compatibility.
- `GameState` stores the frame-important bitset (`set_frame_important`).
- `world_sync::world_frames` encodes sections with the bitset; `publish_world`
  sends `TILE_FRAMES` before World Info if the bitset is not empty.

**Verified**

- `cargo test -p terka-net --lib tile_frames`: 3 tests (round-trip,
  is_frame_important, limit, truncated payload).
- `cargo test -p terka-server --test world_sync`: 2 tests; a chest with frame
  (36, 18) is restored by the client after the bitset transfer.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- The bitset comes from `GameState`; the real-world loader does not yet pass it
  to the server automatically.
- Wires/slopes/actuators/half-blocks are still not mapped.
- Exact framing/lighting is not at parity.

**Next**

- Passing the bitset from the world loader and more bosses/content.
- Exact framing after reference frames.

## 2026-12-20 · M6: periodic projectile snapshots

**Done**

- `Projectile` got `net_id`/`owner`, position and velocity setters and
  velocity getters.
- `ProjectileSpawn` got an `i16 id`; the client sends `id = 0`, the server
  assigns a stable id.
- `GameServer` issues the id, creates the projectile with its owner and
  broadcasts the spawn to the other clients.
- Every 0.1 s the server publishes snapshots of all active projectiles with the
  same id (to everyone except the owner).
- The client updates a remote projectile by id (position/velocity) or creates
  it, without duplicates.

**Verified**

- `cargo test -p terka-net --lib projectile_sync`: 4 tests, including
  round-trip with an id.
- `cargo test -p terka-server --test projectile_broadcast`: the initial frame
  with the assigned id and owner, then a snapshot with the same id and a shifted
  position.
- `cargo test -p terka-client --lib multiplayer`: a snapshot updates the
  existing projectile instead of creating a second one.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Projectile removal is not broadcast: a remote projectile expires on its own
  lifetime.
- Snapshots are broadcast every 0.1 s without delta compression.
- Exact framing/lighting is not at parity.

**Next**

- Broadcasting projectile removal and more bosses/content.
- Exact framing after reference frames.

## 2026-12-20 · M5/M6: Harpy with ranged combat and the bitset in the loader

**Done**

- `LoadedWorld` keeps the frame-important bitset from `.wld` (empty for
  generated worlds); the host can pass it to
  `GameState::set_frame_important`.
- `Npc::harpy`: a flying enemy that closes in at long range,
  backs off up close and holds mid-range; the attack timer is updated in AI.
- `Npc::take_ranged_attack`: consumes an attack with a 2 s cooldown (Harpy only).
- Server: Harpy (id 40) shoots a feather at the nearest player; the client maps
  net id 40 to Harpy.

**Verified**

- `cargo test -p terka-entities --test combat`: 29 tests, including
  Harpy closing in and the attack cooldown.
- `cargo test -p terka-server --test game`: 32 tests, including shooting
  a feather.
- `cargo test -p terka-client --lib loader` with `TERRARIA_WORLD`: a real
  world keeps a non-empty bitset, a generated one keeps an empty bitset.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Harpy has no projectile of its own: the feather is a server-side hazard.
- Nobody passes the loader's bitset into `GameState` automatically yet:
  the host does it when creating the server.
- Exact framing/lighting is not at parity.

**Next**

- Hosting a server from a loaded world with the bitset transfer.
- Exact framing after reference frames.

## 2026-12-20 · M6: hosting from a loaded world (bitset → GameState)

**Done**

- Integration test `terka-client/tests/host_world.rs` spins up
  `GameServer` from a loaded world: the bitset from `LoadedWorld` is passed to
  `GameState::set_frame_important`, the world is published, the client connects
  and restores tiles.
- It is checked that the real world's bitset marks chest (21) as
  frame-important, and after the transfer the client gets frame coordinates
  (36, 18) for the chest.
- The transfer goes through `TILE_FRAMES` → client reader → Tile Section.

**Verified**

- `cargo test -p terka-client --test host_world` with `TERRARIA_WORLD`:
  the client receives World Info and the section, the chest keeps frame (36, 18).
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Hosting itself lives in the test: there is no separate server binary/`--host`
  mode yet, so the client cannot start an embedded server from the CLI.
- The test transfers a small world with the bitset from a real one: a full
  4200×1200 transfer in the test is too slow for a regular run.
- Exact framing/lighting is not at parity.

**Next**

- `--host` mode with an embedded server and a full cycle without an external process.
- Exact framing after reference frames.

## 2026-12-20 · M5/M6: `--host` mode with an embedded server

**Done**

- `terka-client::host::EmbeddedServer`: binds `127.0.0.1:0`, publishes the world
  (loader bitset → `GameState::set_frame_important`), accepts the
  local client and ticks the simulation in a background thread every 15 ms;
  `Drop` stops the loop.
- `--host` in the CLI (mutually exclusive with `--connect`); the client connects
  to the embedded server via the same `Multiplayer` path.
- Launch parameters are grouped into `ClientOptions`, the HUD shows the hosting
  address.
- `terka-server` became a regular dependency of the client (embedded server).

**Verified**

- `cargo test -p terka-client --lib host`: the embedded server serves the world
  with frame (36, 18) and publishes PlayerSync after client input.
- `cargo run -p terka-client -- --generate 123 --host --frames 5`:
  `connected to 127.0.0.1:<port> as slot 0`, `multiplayer: world 'Generated 123'`,
  `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- In host mode only one client is accepted; additional connections
  are not served.
- The world is duplicated in memory (client and server each hold a copy).
- No menu/mode selection: only a CLI flag.
- Exact match with the original is not proven.

**Next**

- More content and bosses; eliminating the world duplication.
- Exact framing after reference frames.

## 2026-12-20 · M6: removing dead NPCs on the client

**Done**

- `GameServer` tracks published NPC ids (`published_npcs`).
- When an NPC disappears from the snapshot (death, despawn), the server sends `NpcSync`
  with `life = 0`; the client removes the entity based on it.
- The client-side `apply_npc_sync` treats zero life as removal and no longer
  leaves dead enemies on the map.

**Verified**

- `cargo test -p terka-server --test npc_removal`: a slime is killed on the server,
  the client receives a removal frame with `npc_id = 2`.
- `cargo test -p terka-client --lib multiplayer`: the removal snapshot clears the
  NPC list.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- The removal frame remains in the server's snapshot state and is sent to new
  clients as a normal NPC with zero life (harmless).
- Removal by id: when ids of different entities coincide (normal NPCs of the same
  type), all matching entities are removed on the client.
- Exact framing/lighting are not at parity.

**Next**

- Unique network ids for normal NPCs and more content/bosses.
- Exact framing after reference frames.

## 2026-12-20 · M6: unique NPC network ids

**Done**

- `Npc::net_id` (unique identity) is separated from `id` (NPC type);
  `set_net_id`/`net_id()`.
- `GameState::add_npc` assigns each spawned NPC a unique id
  from the `next_npc_id` counter.
- `NpcSync` now carries `npc_id = net_id` (identity) and
  `net_id = id` (type); the client creates the entity by type and
  updates and removes by identity.
- Removing a dead NPC no longer affects other NPCs of the same type.

**Verified**

- `cargo test -p terka-server --test game`: 33 tests, including unique
  `npc_id` for two slimes with the same `net_id = 2`.
- `cargo test -p terka-server --test npc_removal`: the removal frame matches
  the id of the previously received NPC.
- `cargo test -p terka-server --test server_tcp`: 7 tests (type checks
  switched to `net_id`).
- `cargo test -p terka-client --lib multiplayer`: removal by identity
  removes only the matching NPC.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Identity and type still coexist in the same `u16` id space;
  there is no shared NPC type registry.
- The client type mapping remains heuristic (some types
  map to a generic NPC).
- Exact framing/lighting are not at parity.

**Next**

- An NPC type registry and more bosses/content.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: NPC type registry and Wall of Flesh

**Done**

- `NpcType` in `terka-entities`: an enum of known types with `id()`,
  `from_id()` and `spawn(x, y)`; the client type mapping uses the registry
  instead of a manual match.
- `Npc::wall_of_flesh`: a 60×400 wall boss that moves horizontally toward the target,
  vertically follows the player, speeds up in phase 2 at half health; passes
  through blocks with clamping to world bounds.
- Server: Wall of Flesh (id 50) fires a fan of 3 projectiles with high
  damage; it does not summon servants.

**Verified**

- `cargo test -p terka-entities --test combat`: 32 tests, including
  Wall of Flesh movement, phase 2 and `NpcType` round-trip.
- `cargo test -p terka-server --test game`: 34 tests, including a fan
  of 3 projectiles.
- `cargo test -p terka-client --lib multiplayer`: 20 tests (the type registry
  sets the entity type, identity comes from the network).
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Wall of Flesh is not tied to the underworld terrain and does not pull the player;
  its parameters are prototype.
- `NpcType` covers only types known to the client; worm segments and servants
  remain outside the registry.
- Exact framing/lighting are not at parity.

**Next**

- Expand the registry and add more bosses/enemies.
- Exact framing after reference frames.

## 2026-12-20 · M6: broadcasting projectile removal

**Done**

- `terka-net::projectile_sync`: `PROJECTILE_REMOVE (246)` with `i16 id`,
  a parser and a round-trip test.
- `NetClient` parses removal into `ServerMessage::ProjectileRemove`.
- `GameServer::publish_projectiles` tracks published ids
  (`published_projectiles`) and before the next snapshot broadcasts removals
  for projectiles that disappeared.
- The client removes a removed projectile by net id (`apply_projectile_remove`),
  so foreign projectiles no longer linger until their lifetime expires.

**Verified**

- `cargo test -p terka-net --lib projectile_sync`: 5 tests, including
  removal round-trip.
- `cargo test -p terka-server --test projectile_broadcast`: after spawn and
  snapshot, client B receives a removal with the same id.
- `cargo test -p terka-client --lib multiplayer`: removal removes the projectile
  by net id.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Removals arrive only on the periodic pass (up to 0.1 s delay).
- The client does not acknowledge removals; a lost frame leaves the projectile until
  its lifetime expires.
- Exact framing/lighting are not at parity.

**Next**

- More content and bosses; expanding the type registry.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: Duke Fishron and chest removal on tile edit

**Done**

- `Npc::duke_fishron` (type 60) added to the `NpcType` registry: a hovering boss
  that dashes toward the target and speeds up in the second phase at half health.
- Server: Duke Fishron fires a fan of 5 "bubbles" toward the player.
- `CHEST_SYNC` got kind `CHEST_REMOVE (2)`; the client removes the local
  record if it exists.
- On a remote edit that removed a block, `GameServer` deletes the chest
  record from the world and broadcasts the removal to the remaining clients.

**Verified**

- `cargo test -p terka-net --lib chest_sync`: 7 tests, including
  removal round-trip.
- `cargo test -p terka-server --test tile_edit_sync`: client A removes the
  chest block, client B receives `CHEST_REMOVE` and the record disappears from the world.
- `cargo test -p terka-client --lib chest`: removal deletes the local
  chest, a repeated removal returns false.
- `cargo test -p terka-entities --test combat`: 34 tests, including
  Duke Fishron and registry round-trip.
- `cargo test -p terka-server --test game`: 35 tests, including a fan
  of 5 Duke Fishron projectiles.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- The contents of a removed chest are not dropped on the server as item drops:
  the record simply disappears.
- Duke Fishron parameters are prototype, not verified against the original.
- Exact framing/lighting are not at parity.

**Next**

- Spawning the contents of a removed chest and more bosses/content.
- Exact framing after reference frames.

## 2026-12-20 · M6: removed chest contents drop as item drops

**Done**

- On a remote edit that removed a chest, `GameServer` now not only
  broadcasts `CHEST_REMOVE` but also adds each item from the chest to the world
  as an `ItemDrop` with a stable network id.
- Drops are published via regular `Item Drop` snapshots, so all clients
  see and can pick up the contents.
- The drop position is computed without precision loss (`u16 → f32`).

**Verified**

- `cargo test -p terka-server --test tile_edit_sync`: client A removes the
  chest block with an item (2 × 5), client B receives `CHEST_REMOVE` and then
  `Item Drop` with `net_id = 2`, `stack = 5`.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Items drop at a single point with a small offset; scatter/velocity
  are not modeled.
- If a drop falls into a region not loaded by the client, it still exists
  on the server.
- Exact framing/lighting are not at parity.

**Next**

- Drop scatter and more bosses/content.
- Exact framing after reference frames.

## 2026-12-20 · M6: segments and servants addressed by net_id

**Done**

- `NpcType::EaterOfWorldsSegment` (type 10): all segments are of one type but
  have unique `net_id` from `add_npc`.
- `WormState` stores the network identities of the head and segments rather than
  type ranges; lookup, damage, splitting and removal go by `net_id`.
- A new head on split is created via `add_npc`, so it gets a
  unique identity automatically; the `next_worm_id` and
  `next_servant_id` counters are removed.
- `creeper_owner` links the creeper's `net_id` to the Brain's `net_id`; servants
  are spawned via `add_npc`.
- Fixed defect: removal of orphaned creepers looked up the NPC by type
  instead of by network identity and did not find the target.

**Verified**

- `cargo test -p terka-server --test game`: 35 tests, including unique
  `npc_id` for two slimes, the chain of segments by network identity,
  worm splitting and creepers dying together with the Brain.
- `cargo test -p terka-client --lib multiplayer`: 20 tests.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Type and identity still share the `u16` space; the registry does not cover all
  types (servants other than creepers remain outside the registry).
- Segments have no own animation/render.
- Exact framing/lighting are not at parity.

**Next**

- More bosses/content and expanding the registry.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: natural enemy spawning via NpcType

**Done**

- `GameState` got a toggleable spawner: a timer, deterministic
  `SplitMix64` and a loop over `NpcType` (slime, zombie, demon eye, cave bat).
- Enemies appear at a distance of ~24 tiles horizontally from the first player,
  clamped to world bounds, and respect the 100 NPC limit.
- Spawning is off by default, so existing scenarios and tests
  stay deterministic.
- The built-in server (`--host`) enables spawning.

**Verified**

- `cargo test -p terka-server --test game`: 38 tests, including
  "does not spawn by default", "spawns enemies near the player" and
  "does not exceed the NPC limit".
- `cargo test -p terka-client --lib host`: the built-in server ticks.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Spawning ignores biomes, time of day and lighting; the enemy type simply
  cycles.
- Enemies appear both in the air and in blocks (the position is not checked for
  occupancy).
- Exact framing/lighting are not at parity.

**Next**

- Spawn conditions (a tile underfoot, biome, day/night) and more enemies.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: enemy spawn conditions

**Done**

- The spawn point is found by scanning ±20 tiles vertically: an active solid
  tile and three free tiles above it are required; the NPC is placed with its
  bottom on the ground.
- An empty world without ground no longer spawns enemies.
- The enemy type is chosen by conditions: underground (below one third of world height) —
  cave bat/slime; night on the surface — zombie/demon eye; day —
  slime.
- Added `GameState::set_time` for testing time of day.

**Verified**

- `cargo test -p terka-server --test game`: 43 tests, including
  "no ground — no spawn", "spawn is not inside blocks", the underground table,
  and the night and day tables.

- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Biomes and lighting are not considered; type selection is random within the table.
- The free space check is approximate (3 tiles above ground).
- Exact framing/lighting are not at parity.

**Next**

- Biome spawn tables and more enemies/bosses.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: biome spawn tables and Vulture

**Done**

- `Biome` (`Forest`, `Desert`, `Underground`) is determined from the player's surroundings:
  depth below one third of the world takes priority over biome, otherwise comparing
  counts of sand and grass within a 4-tile radius.
- Biome-time spawn tables: forest (day/night), desert (day/night),
  underground.
- `NpcType::Vulture` (42) and `Npc::vulture`: circles around the target, then
  dives at it at twice the speed.

**Verified**

- `cargo test -p terka-entities --test combat`: 35 tests, including
  Vulture diving and registry round-trip.
- `cargo test -p terka-server --test game`: 46 tests, including
  desert detection by sand, the desert spawn table and depth priority
  over desert.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Biome is determined by a heuristic on two block types; snow, jungle, corruption
  and underground biomes are not distinguished.
- Vulture uses prototype stats and does not shoot.
- Exact framing/lighting are not at parity.

**Next**

- More biomes, enemies and bosses.
- Exact framing after reference frames.

## 2026-12-20 · M6: broadcasting boss attacks (hazard) to clients

**Done**

- `Hazard` got `net_id`; `GameState` assigns negative ids (separate from
  positive client projectile ids).
- `GameServer::publish_projectiles` broadcasts hazard attacks as server
  `PROJECTILE_SPAWN` with `owner = 255` and removes them via `PROJECTILE_REMOVE`
  when their lifetime expires.
- The client applies them through the existing projectile path: boss attacks are now visible
  to all connected players, not just the server.

**Verified**

- `cargo test -p terka-server --test server_tcp`: 8 tests, including
  publishing a hazard as a server projectile with a negative id and owner 255.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Hazard projectiles are broadcast on the periodic pass (0.1 s), not on every change.
- The client keeps simulating them on its own, so positions may diverge from the server.
- Exact framing/lighting are not at parity.

**Next**

- More content and bosses; hazard collision checks on the client.
- Exact framing after reference frames.

## 2026-12-20: client-side handling of hazard projectiles and Hornet

**Done**

- The client no longer simulates remote projectiles locally: server projectiles
  and hazard attacks move only by server snapshots
  (`multiplayer::is_server_owned`), so they don't disappear behind walls due to
  local tile collision.
- `NpcType::Hornet` (43) and `Npc::hornet`: a fast flyer with oscillation and a
  stinger attack (`take_ranged_attack` works for Harpy and Hornet).
- Hornet added to the underground spawn table.

**Verified**

- `cargo test -p terka-entities --test combat`: 36 tests, including
  Hornet pursuit and attack cooldown.
- `cargo test -p terka-server --test game`: 46 tests, including the underground
  table with Hornet.
- `cargo test -p terka-client --lib multiplayer`: 21 tests, including
  "only local projectiles are simulated locally".
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Remote projectiles look "frozen" between snapshots (0.1 s step).
- The Hornet's sting uses the shared hazard channel with Harpy damage.
- Exact framing/lighting are not at parity.

**Next**

- Separate attack types for different enemies and more bosses/content.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: boss summon items

**Done**

- `NpcType::from_summon_item`: a central "item id → boss" table
  (Slime Crown, item 15 → King Slime).
- `terka-net::boss_summon`: `BOSS_SUMMON (245)` extension with item and
  position; the parser rejects zero item and non-finite coordinates.
- `GameState::try_add_npc` respects the NPC limit when summoning.
- `SessionServer` keeps a bounded queue (64) of requests tagged with the slot;
  `GameServer` clamps the position to the world and spawns the boss.
- Client: new Slime Crown item, recipe (10 gel + 1 gold ore);
  using the item in multiplayer sends a request, offline
  the boss spawns locally; the item is consumed.

**Verified**

- `cargo test -p terka-net --lib boss_summon`: 4 tests (round-trip,
  zero item, non-finite coordinates, truncated payload).
- `cargo test -p terka-entities --test combat`: 37 tests, including the
  summon table.
- `cargo test -p terka-server --test boss_summon`: the client sends a
  request, the server spawns King Slime and publishes the NPC over TCP.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- One summon item; no condition checks (arena, time, biome).
- The client consumes the item even if the server refused (NPC limit).
- Exact framing/lighting are not at parity.

**Next**

- More summon items and server-side condition validation.
- Exact framing after reference frames.

## 2026-12-20 · M2/M5: saving world edits to `.wld`

**Done**

- `TileGrid::new`/`set_tile` for assembling the grid; `Chest::new`, `ChestItem::new`,
  `Chest::items_mut`.
- `WorldFile::set_chests` writes the chests section in the same format as
  the parser.
- `terka-client::loader`: `apply_world_to_save` transfers the runtime world
  (tiles + chests) into the parsed `WorldFile`, `save_edited_world`
  re-reads the source, applies the edits and writes to a separate file
  (the original is not touched).
- `LoadedWorld` stores the source path; CLI `--save-edits <path>` saves the
  world on exit in offline mode.

**Verified**

- `cargo test -p terka-saves --test world edits_tiles`: a real world,
  a modified tile and a chest slot survive `to_bytes` → `parse`.
- `cargo test -p terka-client --lib loader`: `save_edited_world` writes
  a copy with a modified tile and a chest item, then re-reads it.
- CLI: `--world RustTest.wld --save-edits ... --frames 5` → the file is written
  (magic `relogic`, type 2), and the `terka-saves` test on it passes
  a byte-identical round-trip.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Runtime chests store client item ids, not Terraria-compatible ones.
- Saving only via explicit `--save-edits` and only in single-player mode:
  in multiplayer the world belongs to the server.
- tile entities and other sections are not edited but transferred as is.
- Exact framing/lighting are not at parity.

**Next**

- A shared item id: transferring chests from/to real saves.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: server-side player respawn and disconnect handling

**Done**

- `GameState` stores the spawn point (`set_spawn_point`) and a per-slot respawn timer:
  a dead player does not move, after 3 s respawns with full health
  at the spawn point; health is published again.
- The built-in server sets the spawn point from the `WorldInfo` of the loaded world.
- A connection break (RST/abort/broken pipe/not connected) in `session_loop`
  is treated as a normal disconnect rather than a server error.

**Verified**

- `cargo test -p terka-server --test game`: 48 tests, including
  "dead player does not move" and "respawns at the spawn point".
- `cargo test --workspace` three times in a row with `TERRARIA_DIR`/`TERRARIA_WORLD`:
  exit 0 (the flaky reset test no longer fails).
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Respawn time and spawn point are prototype; there are no death penalties.
- Client and server respawn independently, the position is corrected by PlayerSync.
- Exact framing/lighting are not at parity.

**Next**

- Death penalties and more bosses/content.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: Queen Slime

**Done**

- `Npc::queen_slime` (type 61) in the `NpcType` registry: hovers above the target, periodically dives at it; in the second phase (half health) it is faster and dives more often.
- Server: Queen Slime fires a radial fan of 5 projectiles and summons slimes in the second phase.

**Verified**

- `cargo test -p terka-entities --test combat`: 39 tests, including phase 2 and Queen Slime's dive speed.
- `cargo test -p terka-server --test game`: 50 tests, including the fan of 5 projectiles and slime summoning.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Parameters and patterns are prototype, not verified against the original.
- Summoned slimes are not linked to Queen Slime's health pool.
- Exact framing/lighting are not at parity.

**Next**

- Linking servants to the health pool and more bosses/content.
- Exact framing after reference frames.

## 2026-12-20 · M5/M6: time of day in the shared core and TIME_SYNC

**Done**

- `terka_core::time`: `DAY_LENGTH = 120 s`, `day_fraction`, `is_night`
  with handling of negative and non-finite time.
- The server uses the shared time instead of a local constant.
- `terka-net::time_sync`: `TIME_SYNC (244)` extension with `f32 time`;
  the parser rejects negative and non-finite time.
- `GameServer` publishes time once per second of simulation.
- The client applies time: the scene background color transitions smoothly from day to night
  (`sky::sky_color`), the HUD shows a clock and day/night.

**Verified**

- `cargo test -p terka-core --lib time`: 3 tests (phases, night, negative
  and non-finite time).
- `cargo test -p terka-net --lib time_sync`: 3 tests (round-trip,
  invalid values, truncated payload).
- `cargo test -p terka-client --lib sky`: 3 tests (noon is brighter than midnight,
  channel range, cycle wrap).
- `cargo test -p terka-server --test server_tcp`: time is published to the client.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Day/night changes only the background color and the HUD; tile lighting is not recalculated.
- Time is published once per second, without clock interpolation on the client between frames.
- Exact framing/lighting are not at parity.

**Next**

- Take time of day into account in world lighting.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: The Destroyer and a generalized worm

**Done**

- `NpcType::TheDestroyer` (62) and `Npc::the_destroyer`: a mechanical worm head on shared burrowing AI.
- `WormState` stores `head_kind`, so the worm chain is no longer tied to Eater of Worlds.
- `GameState::add_worm(head_kind, x, y, segments)` — a shared spawn for a segmented boss; `add_eater_of_worlds` delegates to it.
- On split, the new head is created of the same kind as the original.
- Server: The Destroyer (62) fires a ring of 8 lasers in the second phase.

**Verified**

- `cargo test -p terka-server --test game`: 52 tests, including "The Destroyer splits into a second head of the same type" and "ring of 8 lasers".
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Parameters are prototype; The Destroyer does not spawn probe servants.
- Segments of all worms use one type (10).
- Exact framing/lighting are not at parity.

**Next**

- More bosses and content.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: Plantera

**Done**

- `NpcType::Plantera` (63) and `Npc::plantera`: hovers above the target, in the second phase (half health) speeds up threefold and switches to straight-line pursuit.
- Server: Plantera fires a ring of 10 "thorns" with low damage.

**Verified**

- `cargo test -p terka-entities --test combat`: 41 tests, including phase 2 and Plantera's pursuit speed.
- `cargo test -p terka-server --test game`: 53 tests, including the ring of 10 projectiles.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Parameters and patterns are prototype; Plantera has no hooks/tentacles.
- Exact framing/lighting are not at parity.

**Next**

- More bosses and content.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: Golem and applying boss phase from the network

**Done**

- `NpcType::Golem` (64) and `Npc::golem`: a grounded boss with gravity, walks toward the target, periodically jumps; faster in the second phase.
- Server: Golem fires two projectiles with high damage.
- `Npc::set_boss_phase`: the client applies the boss phase from `NpcSync.ai[0]` (clamped to 1..=2), so other players' bosses display in the correct phase; non-boss AI ignores it.

**Verified**

- `cargo test -p terka-entities --test combat`: 44 tests, including Golem walking, phase 2 and applying the network phase.
- `cargo test -p terka-server --test game`: 54 tests, including Golem's two projectiles.
- `cargo test -p terka-client --lib multiplayer`: 22 tests, including applying the phase from the snapshot.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Golem parameters are prototype; fists/laser eyes are not implemented.
- The phase is applied only to known phase-driven AI.
- Exact framing/lighting are not at parity.

**Next**

- More bosses and content.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: Moon Lord

**Done**

- `NpcType::MoonLord` (65) and `Npc::moon_lord`: the final boss hovers over the target and performs dashes; in the second phase (half health) it is faster and dashes more often.
- Server: Moon Lord fires a ring of 12 projectiles with high damage and summons "true eyes" (demon eye) in the second phase.

**Verified**

- `cargo test -p terka-entities --test combat`: 46 tests, including phase 2 and Moon Lord's dash speed.
- `cargo test -p terka-server --test game`: 56 tests, including the ring of 12 projectiles and the eye summon.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Parameters are prototype-grade; real beams and the three eyes are not implemented.
- Exact framing/lighting are not at parity.

**Next**

- More boss mechanics (beams, weak points) and content.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: Empress of Light with daytime enrage

**Done**

- `NpcType::EmpressOfLight` (66) and `Npc::empress_of_light`: hovers over the target and performs dashes; in the second phase (half health) it is faster and dashes more often.
- Server: the pattern depends on the time of day — at night 6 beams, during the day (enraged) 12 beams with damage 18. This ties `TIME_SYNC`/the shared day-night cycle to combat.
- `set_boss_phase` understands Empress, so the phase also reaches the client.

**Verified**

- `cargo test -p terka-entities --test combat`: 48 tests, including phase 2 and Empress's dash speed.
- `cargo test -p terka-server --test game`: 57 tests, including 6 beams at night and 12 during the day.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Parameters are prototype-grade; there are no real moon beams and no arena conditions.
- Exact framing/lighting are not at parity.

**Next**

- More boss mechanics and content.
- Exact framing after reference frames.

## 2026-12-20 · M4: buffs and debuffs

**Done**

- `terka-entities::buffs`: `BuffKind` (OnFire, Poisoned, Regeneration), `Buffs` with timers, refresh to the longer duration, a 60 s cap, and fractional damage accumulation between ticks.
- Debuff damage/healing goes directly to health, bypassing i-frames.
- `Player` owns `Buffs`: ticks it in `update`, clears it on `respawn`; `Player` is no longer `Copy` (only `Clone`).
- Sources: touching lava on the server and in the client applies On Fire (5 s), Hornet contact applies Poisoned (5 s).
- HUD shows active effects with remaining time.

**Verified**

- `cargo test -p terka-entities --lib buffs`: 5 tests (duration refresh, expiry, damage accumulation, regeneration, cap).
- `cargo test -p terka-entities --test player`: poison damage, regeneration healing, clearing on respawn.
- `cargo test -p terka-entities --test combat`: Hornet applies poison on contact.
- `cargo test -p terka-server --test game`: lava applies On Fire.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Effects are not synchronized over the network (client and server tick their own).
- No buff icons, sounds, or visual effects.
- Exact framing/lighting are not at parity.

**Next**

- Buff synchronization and more effects/content.
- Exact framing after reference frames.

## 2026-12-20 · M6: tile state (wires, slopes, actuator) in Tile Section

**Done**

- `SectionTile::from_tile`: packed save flags → wires (red/blue/green/yellow), block shape (half-block/slopes), actuator, and actuated.
- `SectionTile::as_tile`: reverse packing into a flag word (shape 1 = half-block, 2..5 = slopes, wire/actuator bits).
- `world_sync` uses the shared mapping instead of manually copying fields, so tile state survives client-server transfer.

**Verified**

- `cargo test -p terka-net --lib state_tests`: round-trip of flags via `from_tile`/`as_tile`, half-block shape.
- `cargo test -p terka-server --test world_sync`: a tile with a wire and a slope keeps `flags` after TCP transfer.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Paint/echo/illuminant coating and shimmer are not carried by these fields.
- The exact meaning of Slope variants in collision remains heuristic.
- Exact framing/lighting are not at parity.

**Next**

- More tile state (paint/coating) and content.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: buff synchronization over the network

**Done**

- New protocol extension `Buff Sync (243)`: `u8 slot, u8 count`, then pairs `(u8 kind, f32 remaining)`; the parser checks finiteness and the 0..=60 s range, and exact payload consumption.
- `BuffKind::id`/`from_id` — stable network ids (1 On Fire, 2 Poisoned, 3 Regeneration); `Buffs::clear`.
- The server is authoritative for timers: `GameState::player_buffs` + `GameServer::publish_buffs` send the full list for a slot when it changes, with second precision (baseline without sending, like HP).
- `SessionServer::broadcast_buffs` stores the list in the snapshot for new connections; `ServerMessage::Buffs` delivers it to the client.
- The client replaces local buffs for its own slot (`apply_buff_sync`), ignores unknown ids, and does not touch other slots.

**Verified**

- `cargo test -p terka-net --lib buff_sync`: round-trip, empty list, rejection of NaN/infinity/negative/over 60 s, unknown id, and truncated payload.
- `cargo test -p terka-client --lib buff_sync`: applied only to the own slot, replaces the local list, ignores unknown id.
- `cargo test -p terka-server --test server_tcp player_buffs`: the On Fire buff is published as a Buff Sync frame over TCP.
- `cargo test -p terka-entities --lib buffs`: 7 tests, including wire-id round-trip and `clear`.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Other players' buffs are not drawn (no remote visualizations).
- No buff icons, sounds, or visual effects.
- Exact framing/lighting are not at parity.

**Next**

- Buff icons/effects and more content.
- Exact framing after reference frames.

## 2026-12-20 · M6: paint and coating in Tile Section

**Done**

- `SectionTile` gained `block_coating`/`wall_coating` (bits `COATING_ECHO`, `COATING_ILLUMINANT`).
- The Tile Section codec reads and writes the fourth flag byte with its presence chain (`b3` bit 0 → `b4`), following the documented bits of the full flag word: 19/20 paint, 25/26 echo coating for block/wall, 27/28 illuminant coating.
- `SectionTile::from_tile`/`as_tile` carry coating both ways along with paint; `world_sync` transfers it automatically.
- Flag-byte packing was moved into `tile_flag_bytes` to keep `write_tile_run` short.

**Verified**

- `cargo test -p terka-net --lib tile_section`: 5 tests, including a codec round-trip with paint+coating and mapping of all four coating bits via `from_tile`/`as_tile`.
- `cargo test -p terka-server --test world_sync`: TCP transfer preserves the flags of a tile with a wire, a slope, and coating.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Shiny coating is not described in the documented bits and is not carried.
- `wall_extra` (the extra byte of the extended wall id) is not reconstructed from Tile Section.
- Exact framing/lighting are not at parity.

**Next**

- `wall_extra` and wall-id high byte in Tile Section.
- Exact framing after reference frames.

## 2026-12-20 · M6: extended wall id through Tile Section

**Done**

- `SectionTile.wall` carries the full 16-bit wall id; `from_tile` assembles it from `Tile.wall`/`Tile.wall_extra`, `as_tile` decomposes it back into the save model (low byte, marker 256, and `wall_extra` = high byte).
- `as_tile` restores the documented bit 22 ("wall id is int16") in the packed flags, so extended-wall flags also round-trip.
- The `.wld` model was not changed: the byte-identical round-trip of a real world remains untouched.

**Verified**

- `cargo test -p terka-net --lib tile_section`: 6 tests, including mapping of an extended wall (low 200 + high 7) both ways and a codec round-trip of a tile with wall 700.
- `cargo test -p terka-server --test world_sync`: TCP transfer preserves the wall id, wall high byte, and flags of a tile with a wire, a slope, coating, and an extended wall.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- The save model stores the wall's low byte with marker 256 and a separate high byte; this works byte-exact, but the in-memory wall id is not a direct 16-bit value. A separate task is to bring the `.wld` model to an honest id.
- Exact framing/lighting are not at parity.

**Next**

- More content (items, bosses, biomes).
- Exact framing after reference frames.

## 2026-12-20 · M4: Skeletron Prime

**Done**

- `NpcType::SkeletronPrime = 67`, constructor `Npc::skeletron_prime` (5500 HP, contact damage 35, loot).
- `Ai::SkeletronPrime { phase, timer, spinning }`: the first phase is hovering over the target and dashing; the second (from half health) alternates a dash and a fast spin on an orbit around the target (speed 275 px/s versus 375 for the dash).
- The phase is part of `boss_phase`/`set_boss_phase`, so it is sent over the network via the existing channel.
- Server: in the second phase Skeletron Prime fires a radial volley of 8 lasers (210 px/s, damage 20).
- `NpcType::spawn`/`from_id` support the new type.

**Verified**

- `cargo test -p terka-entities --test combat skeletron_prime`: transition to the second phase at half health and observable orbital spin.
- `cargo test -p terka-server --test game skeletron_prime`: the radial volley yields exactly 8 hazard projectiles.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Skeletron Prime's arms are not modeled: the boss is a single entity.
- No summon item (Mechanical Skull) and no natural spawn.
- Boss sprite/sounds are not hooked up; exact framing/lighting are not at parity.

**Next**

- The next boss or a set of items; Prime's arms/servants.
- Exact framing after reference frames.

## 2026-12-20 · M4: The Twins (Retinazer and Spazmatism)

**Done**

- `NpcType::Retinazer = 68` and `NpcType::Spazmatism = 69` with constructors `Npc::retinazer`/`Npc::spazmatism` (8000/9000 HP, different contact damage and loot).
- `Ai::Retinazer` keeps its distance (orbit ~220 px) and makes short dashes; `Ai::Spazmatism` circles closer (~100 px) and strikes more often and faster. Both enter the second phase at half health, speeding up.
- Both phases are part of `boss_phase`/`set_boss_phase`, so they are sent over the network via the existing channel.
- Server: in the second phase Retinazer fires paired lasers (320 px/s, damage 22), Spazmatism a fan of 5 flame projectiles (200 px/s, damage 16).
- `NpcType::spawn`/`from_id` support both types.

**Verified**

- `cargo test -p terka-entities --test combat twins`: both entities enter the second phase at half health.
- `cargo test -p terka-entities --test combat spazmatism`: Spazmatism's maximum speed is higher than Retinazer's.
- `cargo test -p terka-server --test game retinazer`: exactly 2 hazard projectiles.
- `cargo test -p terka-server --test game spazmatism`: exactly 5 hazard projectiles.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- The pair is not coordinated: each eye is independent, and there is no shared "The Twins" fight and no summon item (Mechanical Eye).
- Sprites/sounds are not hooked up; exact framing/lighting are not at parity.

**Next**

- The next boss or a set of items; Twins coordination.
- Exact framing after reference frames.

## 2026-12-20 · M4: Lunatic Cultist

**Done**

- `NpcType::LunaticCultist = 70` and constructor `Npc::lunatic_cultist` (3200 HP, contact damage 28, loot).
- `Ai::LunaticCultist { phase, timer, charging, blinks }`: dash to the target, then teleport (blink) to a new point around the target, clamped to the world bounds, then hover and the next dash; the second phase from half health speeds up the cycle.
- The phase is part of `boss_phase`/`set_boss_phase`, so it is sent over the network via the existing channel.
- Server: in the second phase it fires a fan of 4 bolts (260 px/s, damage 20).
- `NpcType::spawn`/`from_id` support the new type.

**Verified**

- `cargo test -p terka-entities --test combat lunatic`: transition to the second phase at half health and an observable teleport (position jump > 50 px per step).
- `cargo test -p terka-server --test game lunatic`: exactly 4 hazard projectiles.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- No clones/Ancient Visions or other original mechanics; sprites/sounds are not hooked up.
- Exact framing/lighting are not at parity.

**Next**

- The next boss or a set of items.
- Exact framing after reference frames.

## 2026-12-20 · M4: Deerclops

**Done**

- `NpcType::Deerclops = 71` and constructor `Npc::deerclops` (5000 HP, contact damage 30, loot).
- `Ai::Deerclops { phase, timer }` — a ground boss: walks toward the target with gravity and collisions, periodically jumps-stomps, and jumps toward targets above itself; the second phase from half health shortens the stomp interval.
- The phase is part of `boss_phase`/`set_boss_phase`, so it is sent over the network via the existing channel.
- Server: in the second phase the stomp produces a ring of 6 ice shards (190 px/s, damage 22).
- `NpcType::spawn`/`from_id` support the new type.

**Verified**

- `cargo test -p terka-entities --test combat deerclops`: transition to the second phase at half health; the boss advances > 50 px and performs a jump (vy < -100).
- `cargo test -p terka-server --test game deerclops`: exactly 6 hazard projectiles.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- No shadow hands, ice, or other original mechanics; sprites/sounds are not hooked up.
- Exact framing/lighting are not at parity.

**Next**

- The next boss or a set of items.
- Exact framing after reference frames.

## 2026-12-20 · M4: Martian Saucer

**Done**

- `NpcType::MartianSaucer = 72` and constructor `Npc::martian_saucer` (6000 HP, contact damage 30, loot).
- `Ai::MartianSaucer { phase, timer, direction }` — a new flight type without dashes: the craft strafes sideways relative to the target, turning on a timer, and smoothly holds altitude over the target; the second phase from half health speeds up the strafe.
- The phase is part of `boss_phase`/`set_boss_phase`, so it is sent over the network via the existing channel.
- Server: in the second phase a bomb volley of 3 bombs falling downward with lateral spread (260 px/s, damage 24).
- `NpcType::spawn`/`from_id` support the new type.

**Verified**

- `cargo test -p terka-entities --test combat martian`: transition to the second phase at half health; over 10 s the speed changes sign in both directions (strafe).
- `cargo test -p terka-server --test game martian`: exactly 3 hazard projectiles.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- No "shield"/landing phases and no Martian event; sprites/sounds are not hooked up.
- Exact framing/lighting are not at parity.

**Next**

- The next boss or a set of items.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: consumable items (healing potions)

**Done**

- `terka_entities::item`: `Consumable::Potion { heal, buff, seconds }` with `apply(&mut Player)` and a shared table `consumable_effect(item)` (16 Lesser Healing Potion: +50 HP and Regeneration 5 s; 17 Healing Potion: +100 HP and Regeneration 8 s). The table is used by both client and server.
- `Player::heal` already existed; it is covered by a clamp test.
- New protocol extension `Consumable Use (242)`: `u16 item`, zero is rejected; a codec with tests and a queue limit on the server.
- Client: items 16/17 in the registry, recipes (gel + gold / gel + demonite), use on LMB before shooting: the effect is applied locally, the item is deducted, and the request is sent to the server.
- Server: `apply_consumables` before applying inventory syncs checks for the item in the slot's authoritative inventory, deducts one, and applies the effect to the server player; HP and buffs are published via existing channels.
- `session_loop` was offloaded with an `enqueue` helper for bounded client queues.

**Verified**

- `cargo test -p terka-entities --lib item`: the potion effect heals and applies Regeneration; unknown ids have no effect.
- `cargo test -p terka-entities --test player healing`: healing is clamped to the maximum.
- `cargo test -p terka-net --lib consumable`: round-trip, rejection of a zero item, unknown id, truncated payload.
- `cargo test -p terka-server --test consumable`: over TCP the client requests a potion, the server player is healed (40 → 90), Player HP and Buff Sync are published, and one instance remains in the inventory.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- No potion sickness, use animation/sound, or potion effects other than Regeneration.
- Potion icons are not set (item id without a texture).
- Exact framing/lighting are not at parity.

**Next**

- More effects and items; the next boss.
- Exact framing after reference frames.

## 2026-12-20 · M4: Skeletron Prime's arms

**Done**

- `NpcType::PrimeArm = 73` and constructor `Npc::prime_arm` (700 HP, contact damage 20, `Ai::PrimeArm` with no AI of its own — the server sets its position).
- `GameState` stores `PrimeArms { head, arms, angle }`: when the Skeletron Prime head appears, 4 arms are spawned automatically, each getting its own net id.
- `update_prime_arms` rotates the arms on an orbit around the head (radius 70 px, 1.6 rad/s), drops dead arms, and kills the remaining ones when the head is dead or gone.
- The arms take part in normal contact with the player and are removed by the shared `retain`, like other NPCs.

**Verified**

- `cargo test -p terka-server --test game prime`: 4 arms after the head spawns, their positions change per tick (orbit), and no arms remain after the head dies.
- `cargo test -p terka-server --test game skeletron_prime`: the head's radial volley is still 8 projectiles.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- The arms do not shoot and have no separate visual type; there is no rotation animation.
- Exact framing/lighting are not at parity.

**Next**

- Arm attacks (cannons/laser) and more content.
- Exact framing after reference frames.

## 2026-12-20 · M4: Skeletron Prime's arm attacks

**Done**

- In the second phase each living Skeletron Prime arm additionally fires a targeted laser (280 px/s, damage 16) from its current orbit position.
- The attack uses the existing `PrimeArms` state: the arms are looked up by the head's net id, so the volley disappears along with the arms.
- The head still fires a ring of 8 beams (210 px/s, damage 20).

**Verified**

- `cargo test -p terka-server --test game skeletron_prime`: exactly 12 hazard projectiles (8 from the head + 4 from the arms), the arms stay in orbit.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- All arms are identical (no separate cannon/saw/vise/laser) and have no visual type.
- Exact framing/lighting are not at parity.

**Next**

- Different arm types and more content.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: goblin invasion

**Done**

- `NpcType::Goblin = 74` and `Npc::goblin` (80 HP, contact damage 12, loot) on the existing ground-pursuit AI.
- `GameState::Invasion { wave, required, kills }`: `start_invasion` starts the event, the spawner places goblins next to the first player once per second (same spawn-point search and NPC cap), kills advance the wave (4 + 3 per wave, 3 waves), and the event ends after the last one.
- New protocol extension `Event Status (241)`: `kind, wave, required, kills` with validation; the server publishes the start/wave change/end, and the status is included in the snapshot for new clients.
- The client stores the status and draws "Goblin Invasion wave N: kills/required" in the HUD.

**Verified**

- `cargo test -p terka-net --lib event_status`: round-trip none/invasion, rejection of inconsistent fields, unknown id, and truncated payload.
- `cargo test -p terka-server --test game invasion`: a goblin appears within 2 s; waves complete by kills and the event ends.
- `cargo test -p terka-server --test server_tcp invasion`: the first wave's status reaches the client over TCP.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- No in-game way to start the event (server API only) and no completion reward; only goblin walkers spawn.
- Exact framing/lighting are not at parity.

**Next**

- Event trigger (goblin banner/night) and reward; other events.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: invasion trigger and reward

**Done**

- `Consumable::GoblinBattleStandard`: shared item effect 18; on a `Consumable Use` request the server deducts the banner and starts the invasion, while the client applies the item and (offline) spawns a squad of 4 goblins, since there is no offline event simulation.
- Item 18 "Goblin Battle Standard" in the registry and a recipe (wood 10 + gold ore 5).
- Reward on completing the last wave: drops of gold ore 5 and gel 10 next to the first player (with network ids, so all clients see them).

**Verified**

- `cargo test -p terka-entities --lib item`: the banner does not change the player's health/buffs; the table effect is known.
- `cargo test -p terka-server --test consumable`: over TCP, sending the banner starts the invasion (wave 1) and deducts the item from the authoritative inventory; the potion still heals.
- `cargo test -p terka-server --test game invasion`: waves complete by kills and a reward appears (gold ore).
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- The offline banner only gives a goblin squad without waves and HUD; the event lives entirely on the server.
- No sounds/icons for the item and event; exact framing/lighting are not at parity.

**Next**

- Blood Moon or the next boss; offline event simulation.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: Blood Moon

**Done**

- `GameState` stores `blood_moon` and the `was_night` transition: at the day-night change Blood Moon starts with a 1/4 chance, the event ends at dawn; `start_blood_moon()` lets it be forced.
- During the event the natural spawn interval is three times shorter, and the enemy table is fixed (`Zombie`, `DemonEye`, `DemonEye`) regardless of biome.
- `Event Status (241)` gained `kind = 2` (Blood Moon) with zero progress fields; the server publishes it at start/end, and the status is included in the snapshot.
- The client HUD shows "Blood Moon"; the invasion status has priority if both events are active.

**Verified**

- `cargo test -p terka-net --lib event_status`: round-trip Blood Moon and rejection of a status with a non-zero wave.
- `cargo test -p terka-server --test game blood_moon`: the event lives through the night and is removed at dawn; over 9 s more enemies spawn with the event than without it.
- `cargo test -p terka-server --test server_tcp blood_moon`: the Blood Moon status reaches the client over TCP.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- No unique Blood Moon enemies and rewards, music, or visual red sky; the trigger chance is not tested directly (the event behavior is tested).
- Exact framing/lighting are not at parity.

**Next**

- Unique event enemies/rewards and more content.
- Exact framing after reference frames.

## 2026-12-20 · M4: Blood Moon enemies

**Done**

- `NpcType::BloodZombie = 75` (`Npc::blood_zombie`, 120 HP, 16 damage, gold ore drop) and `NpcType::Drippler = 76` (`Npc::drippler`, 60 HP, flying pursuer, gel drop).
- The Blood Moon spawn table was replaced with `[BloodZombie, Drippler, DemonEye]`, so the event now brings its own enemies, not just night ones.
- `from_id`/`spawn` support both types.

**Verified**

- `cargo test -p terka-entities --test combat blood_moon`: Blood Zombie walks toward the target and carries gold ore in its loot, Drippler flies toward the target.
- `cargo test -p terka-server --test game blood_moon`: the event ends at dawn, spawns more enemies, and all spawned NPCs belong to the Blood Moon table, including the new types.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- No unique Blood Moon mechanics (blood water, special rare drops), sprites, or sounds.
- Exact framing/lighting are not at parity.

**Next**

- The next boss or a set of items.
- Exact framing after reference frames.

## 2026-12-20 · M4: boss summon items

**Done**

- `NpcType::from_summon_item` now knows 19 Suspicious Looking Eye → Eye of Cthulhu, 20 Abeemination → Queen Bee, 21 Mechanical Skull → Skeletron Prime, 22 Lihzahrd Power Cell → Golem (15 Slime Crown already existed).
- The client item registry gained these 4 items and recipes from gel/wood/iron/gold ore.
- Offline summon spawns the boss directly, online goes through the existing `Boss Summon`; composite bosses (Prime's arms) are built up by the server.

**Verified**

- `cargo test -p terka-entities --test combat summon_items`: all 5 items map to their bosses, unknown ids are rejected.
- `cargo test -p terka-server --test boss_summon`: summoning Slime Crown over TCP publishes King Slime; summoning Mechanical Skull over TCP spawns Skeletron Prime together with 4 arms.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Items without icons and sounds; offline summon does not create server-side parts (arms, segments).
- Exact framing/lighting are not at parity.

**Next**

- The next boss or a set of items.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: Solar Eclipse

**Done**

- `GameState` stores `solar_eclipse` and the `was_day` transition: at the night-day change Solar Eclipse starts with a 1/5 chance, the event ends at sunset; `start_solar_eclipse()` forces it.
- New enemies: `NpcType::Mothron = 77` (mini-boss, 300 HP, 20 damage, gold ore drop) and `NpcType::Vampire = 78` (90 HP, flying, 14 damage, gel drop).
- Event spawn table: `[Mothron, Vampire, Vampire]`; the spawn interval is three times shorter, like Blood Moon.
- `Event Status (241)` gained `kind = 3` (Solar Eclipse) with zero progress fields; the client HUD shows "Solar Eclipse".

**Verified**

- `cargo test -p terka-net --lib event_status`: round-trip Solar Eclipse and rejection of inconsistent fields.
- `cargo test -p terka-server --test game solar`: the event lives through the day and is removed at sunset; over 12 s all spawned NPCs are from the event table (Mothron/Vampire).
- `cargo test -p terka-server --test server_tcp solar`: the Solar Eclipse status reaches the client over TCP.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- No unique Solar Eclipse mechanics, sprites, sounds, or music; the trigger chance is not tested directly.
- Exact framing/lighting are not at parity.

**Next**

- The next boss or a set of items.
- Exact framing after reference frames.

## 2026-12-20 · M4: Pumpking

**Done**

- `NpcType::Pumpking = 79` and constructor `Npc::pumpking` (2200 HP, contact damage 30, loot).
- `Ai::Pumpking { phase, timer, charging }`: wide circular hovering with dashes; the second phase from half health speeds up and shortens the cycle.
- Server attack: a spiral volley of 10 "blades" whose angle shifts by 0.4 rad between volleys (`boss_volley`).
- The phase is sent over the network via the existing channel.

**Verified**

- `cargo test -p terka-entities --test combat pumpking`: transition to the second phase at half health.
- `cargo test -p terka-server --test game pumpking`: the first volley yields 10 hazard projectiles, the second is offset in angle (spiral).
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- No Pumpkin Moon event, separate faces/weapon phases, or sounds; sprites are not hooked up.
- Exact framing/lighting are not at parity.

**Next**

- The next boss or event; unique Pumpking mechanics.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: Pumpkin Moon

**Done**

- `InvasionKind { Goblin, PumpkinMoon }` and `Invasion.kind`: wave events are generalized; wave parameters (3/5 waves, starting kills, step, enemy, who counts as killed) are defined per event kind.
- `start_pumpkin_moon()` starts a 5-wave event; Scarecrow spawns, and from wave 3 onward Pumpking (no more than one alive).
- `NpcType::Scarecrow = 80` (`Npc::scarecrow`, 140 HP, 14 damage, ground pursuer, gel drop).
- `Event Status (241)` gained `kind = 4` (Pumpkin Moon) with wave and progress; the client HUD shows "Pumpkin Moon wave N: kills/required".
- The completion reward reuses the wave event's drops.

**Verified**

- `cargo test -p terka-net --lib event_status`: round-trip Pumpkin Moon and validations.
- `cargo test -p terka-server --test game pumpkin`: waves advance by Scarecrow kills, Pumpking appears on wave 3; Pumpking's spiral volley shifts between volleys.
- `cargo test -p terka-server --test server_tcp pumpkin`: the Pumpkin Moon status (wave 1) reaches the client over TCP.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- No in-game way to start the event (API only), no unique Pumpkin Moon enemies or per-wave rewards; sprites/sounds are not hooked up.
- Exact framing/lighting are not at parity.

**Next**

- Pumpkin Moon trigger (item/night) and more event enemies.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: Pumpkin Moon trigger

**Done**

- `Consumable::PumpkinMoonMedallion` and item effect 23 in the shared table; on a `Consumable Use` request the server deducts the medallion and starts Pumpkin Moon.
- Item 23 "Pumpkin Moon Medallion" in the client registry and a recipe (wood 10 + gold ore 5 + gel 5).
- The offline client spawns 3 Scarecrows and Pumpking as a simplified substitute for the wave event.

**Verified**

- `cargo test -p terka-entities --lib item`: event items do not change the player's health/buffs.
- `cargo test -p terka-server --test consumable`: over TCP the medallion starts `InvasionKind::PumpkinMoon` (wave 1) and is deducted from the authoritative inventory; the potion and banner work as before.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- The offline medallion only gives an enemy squad without waves and HUD; items without icons and sounds.
- Exact framing/lighting are not at parity.

**Next**

- More event enemies and rewards; the next boss or a set of items.
- Exact framing after reference frames.
## 2026-12-20 · M4: Pumpkin Moon enemies

**Done**

- `NpcType::Hellhound = 81` (fast ground chaser, 160 HP, 16 damage, drops gold ore) and `NpcType::Poltergeist = 82` (flying, 120 HP, 14 damage, drops gel).
- Wave event spawning uses a per-event enemy table: for Pumpkin Moon it is Scarecrow/Hellhound/Poltergeist with random selection; for the goblin invasion it is the previous goblin.
- Kills of any event enemy (and of Pumpking for Pumpkin Moon) count toward wave progress.

**Verified**

- `cargo test -p terka-server --test game pumpkin`: all spawned NPCs belong to the Pumpkin Moon set; waves still advance, Pumpking appears on wave 3; the spiral volley is offset.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- The new enemies have no unique AI (ground/flying chaser), sprites or sounds.
- Exact framing/lighting are not at parity.

**Next**

- The next boss or item set.
- Exact framing after reference frames.

## 2026-12-20 · M6: honest 16-bit wall id

**Done**

- `Tile.wall` is now always a full 16-bit wall id: the `.wld` parser no longer does `wrapping_add(256)` and combines the low byte with the high one (`low | high << 8`).
- The `Tile.wall_extra` field has been removed from the model and all consumers (saves, world edits, Tile Section): the high byte lives inside `wall`, and the `.wld` writer writes `(wall >> 8)` when `wall > 255`.
- Tile Section maps the wall directly (`from_tile`/`as_tile`), with no intermediate save model; bit 22 ("wall id int16") is restored in the packed flags when `wall > 255`.

**Verified**

- `cargo test -p terka-saves` with `TERRARIA_WORLD`: the real world decodes and writes back byte-for-byte; edits round-trip.
- `cargo test -p terka-net --lib tile_section`: 6 tests, including the extended wall 0x07c8 both ways.
- `cargo test -p terka-server --test world_sync`: the TCP transfer preserves wall id 0x07c8, flags, wire, slope and coating.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- A world where the wall high byte is present with a zero value would lose that byte on rewrite; the original writer never produces one, and the real world round-trips.
- Exact framing/lighting are not at parity.

**Next**

- The next boss or item set.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: Frost Moon

**Done**

- `InvasionKind::FrostMoon` (6 waves, starting at 6 kills, step 5) and `start_frost_moon()`.
- New enemies: `NpcType::ZombieElf = 83`, `NpcType::GingerbreadMan = 85` (ground chasers with loot).
- Boss `NpcType::IceQueen = 84` (`Npc::ice_queen`, 2600 HP, `Ai::IceQueen` with wide circling and dashes, speeds up in the second phase); appears from wave 3, like Pumpking.
- Shared event logic: `InvasionKind::boss()` and a per-event enemy table.
- Server-side Ice Queen attack: a ring of 12 ice shards (170 px/s, 20 damage).
- `Event Status (241)` got `kind = 5` (Frost Moon); the HUD shows "Frost Moon wave N: kills/required".

**Verified**

- `cargo test -p terka-net --lib event_status`: Frost Moon round-trip and validations.
- `cargo test -p terka-server --test game frost`: waves advance by killing Gingerbread Man, and Ice Queen appears on wave 3.
- `cargo test -p terka-server --test server_tcp frost`: Frost Moon status (wave 1) is sent to the client over TCP.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- No Frost Moon trigger item, unique drops or sounds; sprites are not hooked up.
- Exact framing/lighting are not at parity.

**Next**

- Frost Moon trigger and the next content.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: Frost Moon trigger

**Done**

- `Consumable::NaughtyPresent` and the item 24 effect in the shared table; on a `Consumable Use` request the server deducts the present and starts Frost Moon.
- Item 24 "Naughty Present" in the client registry and a recipe (wood 10 + gold ore 5 + iron ore 5).
- The offline client spawns 3 Zombie Elf and Ice Queen as a simplified stand-in for the wave event.

**Verified**

- `cargo test -p terka-entities --lib item`: event items do not change the player's life/buffs.
- `cargo test -p terka-server --test consumable`: over TCP the present starts `InvasionKind::FrostMoon` (wave 1) and is deducted from the authoritative inventory; potions, banner and medallion work as before.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Offline, the present only gives a squad of enemies without waves and HUD; the items have no icons or sounds.
- Exact framing/lighting are not at parity.

**Next**

- The next boss or item set.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: Pirate Invasion

**Done**

- `InvasionKind::Pirate` (4 waves) and `start_pirate_invasion()`.
- New enemies: `NpcType::PirateDeckhand = 86`, `NpcType::PirateCorsair = 87` (ground chasers with loot).
- Boss `NpcType::FlyingDutchman = 88` (`Npc::flying_dutchman`, 3000 HP, `Ai::FlyingDutchman` — horizontal passes along the target with swaying, speeds up in the second phase); appears from wave 3.
- Server-side Flying Dutchman attack: a broadside of 4 heavy cannonballs (240 px/s, 26 damage).
- `Event Status (241)` got `kind = 6` (Pirate Invasion); the HUD shows "Pirate Invasion wave N: kills/required".

**Verified**

- `cargo test -p terka-net --lib event_status`: Pirate Invasion round-trip and validations.
- `cargo test -p terka-server --test game pirate`: waves advance by kills, and Flying Dutchman appears on wave 3.
- `cargo test -p terka-server --test server_tcp pirate`: Pirate Invasion status (wave 1) is sent to the client over TCP.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- No trigger item for the pirate event, no unique drops or sounds; sprites are not hooked up.
- Exact framing/lighting are not at parity.

**Next**

- Pirate event trigger and the next content.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: Pirate Invasion trigger

**Done**

- `Consumable::PirateMap` and the item 25 effect in the shared table; on a `Consumable Use` request the server deducts the map and starts Pirate Invasion.
- Item 25 "Pirate Map" in the client registry and a recipe (wood 10 + gold ore 5 + gel 5).
- The offline client spawns 3 Pirate Deckhand and Flying Dutchman as a simplified stand-in for the wave event.

**Verified**

- `cargo test -p terka-entities --lib item`: event items do not change the player's life/buffs.
- `cargo test -p terka-server --test consumable`: over TCP the map starts `InvasionKind::Pirate` (wave 1) and is deducted from the authoritative inventory; the other potions/event items work as before.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Offline, the map only gives a squad of enemies without waves and HUD; the items have no icons or sounds.
- Exact framing/lighting are not at parity.

**Next**

- The next boss or item set.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: armor and defense

**Done**

- `terka_entities::armor`: `ArmorSlot { Head, Chest, Legs }`, `ArmorStats`, the `armor_stats` table (26-28 — iron helmet/chainmail/greaves) and `set_defense`.
- `Player` got armor slots and `defense`: `equip` puts on/removes an item (a wrong-slot item is ignored) and returns the previous one, while `take_damage` reduces damage by `defense / 2` (minimum 1).
- New protocol extension `Equip Sync (240)`: `u16 head, chest, legs`; the server validates the ids against the shared table and applies them to the authoritative player.
- Client: 3 iron armor items in the registry, recipes at the workbench (iron 15/25/20), LMB equips the selected armor (returning the old piece to the inventory or dropping it), and the HUD shows `DEF`.

**Verified**

- `cargo test -p terka-entities --test player armor`: a full set gives 7 defense and reduces 30 damage to 27; a wrong-slot item is ignored.
- `cargo test -p terka-net --lib equip_sync`: round-trip and rejection of a foreign id/truncated payload.
- `cargo test -p terka-server --test server_tcp equipped_armor`: over TCP the server applies the set (defense 7) and ignores an item in the wrong slot.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- One armor set, no set bonuses, no visual on the player and no equipment-slot UI.
- The server trusts client armor item ids (like the rest of the inventory); there is no separate check that the item was in the inventory.
- Exact framing/lighting are not at parity.

**Next**

- More sets, set bonuses and equipment UI; the next boss or event.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: more armor sets and set bonus

**Done**

- `ArmorStats` got `set`, and `SET_BONUS_DEFENSE = 2` was added: a full set of three items from one set gives +2 defense.
- Copper (29-31: 1/2/1) and gold (32-34: 3/4/3) sets alongside iron (26-28: 2/3/2); 9 armor items in total.
- Client registry and workbench recipes for the new sets (copper ore 15/25/20, gold ore 15/25/20).
- `Equip Sync` is unchanged: the server computes the set bonus from the same table.

**Verified**

- `cargo test -p terka-entities --lib armor`: a full iron set = 7 + 2, copper is weaker than iron, a mixed set gets no bonus.
- `cargo test -p terka-entities --test player armor`: defense 9 reduces 30 damage to 26.
- `cargo test -p terka-server --test server_tcp equipped_armor`: the server applies the set over TCP and sees defense 9.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- The set bonus is only in defense; there is no visual on the player and no equipment-slot UI.
- The server trusts client armor item ids.
- Exact framing/lighting are not at parity.

**Next**

- Equipment UI and more sets; the next boss or event.
- Exact framing after reference frames.

## 2026-12-20 · M4: equipment panel

**Done**

- A new client module `equipment` with pure panel geometry (`equipment_layout`) and tests; the panel is centered on the right side of the screen, one row per slot.
- The `E` key opens/closes the panel (mutually exclusive with the chest and crafting), and Escape closes it before exiting the game.
- The panel draws the background, rows with hover highlighting, the equipped item names (or `empty`) and the total defense.
- Clicking a row unequips armor: the item returns to the inventory (or drops as loot if there is no room) and sends `Equip Sync`; the shared `send_equipment` is reused for equipping and unequipping.
- `ArmorSlot::from_index` for reverse row mapping.

**Verified**

- `cargo test -p terka-client --lib equipment`: rows stay inside the panel and go top to bottom; on a tiny viewport the geometry stays positive.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- The panel only unequips armor (equipping is done with LMB from the hotbar); it does not reorder items with the mouse and does not draw icons.
- The server trusts client armor ids.
- Exact framing/lighting are not at parity.

**Next**

- Drag-and-drop in the panel, icons and the next content.
- Exact framing after reference frames.

## 2026-12-20 · M4: boss health bars

**Done**

- A new client module `boss_bar`: `BossBar { label, life, max_life, bounds }`, `fraction`/`fill` with clamping, and `boss_bars(npcs, viewport, max)` for living NPCs with a boss phase, stacked at the top center.
- `NpcType::name()` — display names for all types.
- The HUD draws up to 3 bars (background + red fill) and labels `Name HP/MAX`; the bars are visible both in single player and in multiplayer.
- The client now applies life from `Npc Sync` (`apply_npc_state` calls `sync_health`), so the bars reflect real health rather than the maximum.

**Verified**

- `cargo test -p terka-client --lib boss_bar`: only bosses with a phase get a bar, bars are centered and go downward, fraction/fill are clamped, the count limit works.
- `cargo test -p terka-client --lib npc_snapshot_applies_life`: life from the snapshot is applied to an existing NPC.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- The bars are text-only, without the original's icons and styles; the first 3 bosses in NPC list order are shown.
- Exact framing/lighting are not at parity.

**Next**

- The next boss/event or more UI details.
- Exact framing after reference frames.

## 2026-12-20 · M4/M6: accessories

**Done**

- `terka_entities::accessory`: `ACCESSORY_SLOTS = 2`, `AccessoryStats { defense, move_speed, regen_per_second }` and the table (35 Shackle +1 defense, 36 Band of Regeneration 0.5 HP/s, 37 Hermes Boots +40 px/s).
- `Player` got 2 accessory slots and `equip_accessory`; the shared `recompute_equipment` sums armor and accessory defense, speed and regeneration. Regeneration ticks in `update`, and speed raises the movement cap.
- `Equip Sync (240)` was extended with two accessory fields (5 slots total); the server validates them against the table.
- Client: 3 accessories in the registry and recipes, the equipment panel shows 5 rows, clicking unequips an accessory the same way as armor; LMB equips an accessory into the first free slot.

**Verified**

- `cargo test -p terka-entities --lib accessory`: known accessories give effects, an unknown id gives nothing.
- `cargo test -p terka-entities --test player`: 22 tests, including equipping/removing an accessory, Band of Regeneration regeneration and the movement cap increase with Hermes Boots.
- `cargo test -p terka-net --lib equip_sync`: round-trip of five slots and rejection of a foreign id/truncated payload.
- `cargo test -p terka-server --test server_tcp equipped_armor`: over TCP the server applies armor and an accessory and ignores an item in the wrong slot.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Two accessory slots, simple effects; no visual of accessories on the player.
- The server trusts client item ids.
- Exact framing/lighting are not at parity.

**Next**

- More accessories and effects; the next boss or event.
- Exact framing after reference frames.

## 2026-12-20 · M4: wires (pressure plate → dart trap)

**Done**

- A new module `terka_world::wiring`: `is_wired` based on the documented wire bits, `signal_component` (BFS over 4-neighborhood among wired tiles), and constants `PRESSURE_PLATE = 135` and `DART_TRAP = 137` (confirmed by the wiki).
- Server: each player has a plate cooldown; if a player crosses a pressure plate tile, dart traps are searched for over the wire component, and each fires a dart projectile toward the player (300 px/s, 20 damage) through the existing hazard channel.
- The signal does not cross a gap or run diagonally; a plate without wires does nothing.

**Verified**

- `cargo test -p terka-world --lib wiring`: a wire line is one component, a gap stops the signal, a diagonal does not connect, and a component without wire is empty.
- `cargo test -p terka-server --test game wired`: a plate wired to a trap fires exactly one dart toward the player and does not repeat it on the next tick (cooldown).
- `cargo test -p terka-server --test game unwired`: a plate without wires does not fire.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- There is no tool for laying wires, no switches, timers or other mechanisms; the plate color and trap orientation are ignored (the dart flies at the player).
- The cooldown is shared per player rather than per trap.
- Exact framing/lighting are not at parity.

**Next**

- A wiring tool, switches and timers; the next boss or event.
- Exact framing after reference frames.

## 2026-12-21 · M4/M6: wiring tool

**Done**

- `Tile` in the core got shared wire-bit constants and `wire_bits`/`set_wire_bits` methods (red/blue/green/yellow).
- `Tile Edit (249)` was extended with a wire byte; the parser rejects unknown bits, and the server and client restore wires on top of the tile's other state.
- Item 38 "Red Wrench" (recipe: iron 5 + wood 3) and client logic: right-clicking a tile toggles the red wire, sends an edit and respects a shared timer.
- While the wrench is selected, the client highlights wires in the visible area (colored by wire type), so the laid wires are visible.

**Verified**

- `cargo test -p terka-core --lib wire`: round-trip of wire bits.
- `cargo test -p terka-net --lib tile_edit`: 7 tests, including wire propagation and rejection of unknown bits.
- `cargo test -p terka-server --test tile_edit_sync`: an edit with wire is applied to the server world and relayed to the second client.
- `cargo test -p terka-server --test game wired`: a wire from a plate still causes the trap to fire.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Only red wire; no blue/green/yellow tool, switches or timers.
- The wire highlight draws simplified rectangles; the plate color and trap orientation are ignored.
- Exact framing/lighting are not at parity.

**Next**

- Switches, timers and colored tools; the next boss or event.
- Exact framing after reference frames.

## 2026-12-21 · M4: timers in the wiring system

**Done**

- `terka_world::wiring::timer_period`: tiles 144/145/146 = 1/3/5 second timers.
- On world load `GameState` scans timers once (`scan_wire_timers`) and stores their countdowns; on each tick every timer pulses with its own period.
- The shared `fire_wire_component` fires all dart traps in a component; the plate uses it with the player as target, the timer with the first player's center (or to the right if there are no players).

**Verified**

- `cargo test -p terka-world --lib wiring`: timer periods and the previous component tests.
- `cargo test -p terka-server --test game wired`: a 1-second timer wired to a trap yields one projectile per second (two over two intervals); the plate still fires.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Timers are found only on world load: a timer placed later does not activate until reload; there is no timer item or switches.
- Trap orientation is ignored: the projectile flies at the player.
- Exact framing/lighting are not at parity.

**Next**

- Switches (lever), timer items and index refresh on edits; the next boss or event.
- Exact framing after reference frames.

## 2026-12-21 · M4/M6: levers

**Done**

- `terka_world::wiring::LEVER = 132` (confirmed by the wiki: toggling a lever always sends a signal).
- New extension `Wire Toggle (239)`: `u16 x, u16 y`; codec with validation, a queue on the server, and `send_wire_toggle` on the client.
- Client: right-clicking a lever under the cursor sends the request.
- Server: `GameState::toggle_wire` checks the tile is a lever and runs `fire_wire_component` (target: the nearest player), so traps in the circuit fire.
- `serve_session` was slimmed down by extracting `accept_session`, and tile edit handling with the chest was moved into `apply_tile_edit` (clippy limits).

**Verified**

- `cargo test -p terka-net --lib wire_toggle`: round-trip and rejection of a foreign id/truncated payload.
- `cargo test -p terka-server --test game lever`: a lever wired to a trap fires a dart; a non-lever returns false.
- `cargo test -p terka-server --test wire_toggle`: over TCP a client request triggers a trap on the server.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- The lever's visual state (on/off) is not shown; there is no lever item to place one.
- Offline, a lever does nothing (the wiring logic lives on the server).
- Exact framing/lighting are not at parity.

**Next**

- Lever and timer items, index refresh on edits; the next boss or event.
- Exact framing after reference frames.

## 2026-12-21 · M4/M6: placeable lever and timer

**Done**

- Items 39 "Lever" and 40 "1 Second Timer" in the client registry and recipes; `item_places` places tiles 132 and 144, and `block_drop` returns these items on mining.
- `GameState::on_tile_edited` refreshes the timer index after every server tile edit: a placed timer immediately starts pulsing, and a removed one disappears from the index.
- `GameServer::apply_tile_edit` calls the index refresh after a successful tile write.

**Verified**

- `cargo test -p terka-client --lib rules_cover`: mechanism items round-trip through their tiles.
- `cargo test -p terka-server --test wire_toggle`: over TCP a client-placed 1-second timer with wire results in a trap firing; toggling a lever still works.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Offline, the timer does not pulse (the wiring logic lives on the server); there are no 3/5-second timers as items and no 3rd/5th periods in the item registry.
- The lever's visual state is not shown.
- Exact framing/lighting are not at parity.

**Next**

- Colored wires and other mechanisms; the next boss or event.
- Exact framing after reference frames.

## 2026-12-21 · M4: knockback on hit

**Done**

- `Npc` got a knockback timer: `apply_knockback(vx, vy, seconds)` sets the velocity and interrupts AI for a short time; `knockback_timer` is for observation.
- In `update_toward`, while knockback is active the NPC slides with velocity decay instead of running AI.
- `Projectile::hit_npc` pushes the NPC along the projectile direction (140 px/s, 0.18 s).
- Bosses are resistant to knockback (`boss_phase().is_some()`), as in the original.

**Verified**

- `cargo test -p terka-entities --test combat knock`: knockback overrides chasing and ends by timer; a projectile hit pushes the NPC; a boss ignores the push.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0 (all previous boss tests pass again).
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Knockback is not synchronized separately: clients see position/velocity from the regular NPC snapshots.
- There is no knockback resistance for regular NPCs and no different weights.
- Exact framing/lighting are not at parity.

**Next**:
- Knockback resistance/weight and the next content.
- Exact framing after reference frames.

## 2026-12-21 · M4: colored wires

**Done**

- `signal_component` is now color-aware: the BFS runs over (tile, color) pairs, the signal travels only along a matching color, and a multi-color tile does not bridge circuits. It returns the reached tiles.
- Items 41/42/43 "Blue/Green/Yellow Wrench" (the red wrench 38 already existed); `interaction::wire_color` sets the color for each wrench, `try_wire` toggles exactly that one, and the wire highlight works with any wrench.
- Recipes for the new wrenches and entries in the client registry.

**Verified**

- `cargo test -p terka-world --lib wiring`: 7 tests, including "red and blue do not connect" and "a multi-color tile does not bridge colors"; the previous line/gap/diagonal tests pass.
- `cargo test -p terka-client --lib wrenches`: each wrench toggles its own bit, a non-wrench toggles nothing.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- The wire highlight shows one priority color per tile; there are no separate switch items for each color.
- Offline wiring logic is still absent.
- Exact framing/lighting are not at parity.

**Next**

- More mechanisms (traps of different types); the next boss or event.
- Exact framing after reference frames.

## 2026-12-21 · M4/M6: Martian Madness

**Done**

- `InvasionKind::MartianMadness` (5 waves) and `start_martian_madness()`.
- A new enemy `NpcType::MartianDrone = 89` (`Npc::martian_drone`, 70 HP, flying chaser, 14 damage, drops gel).
- The event boss is the already existing Martian Saucer: it appears from wave 3 and uses its spiral/strafe volley.
- `Event Status (241)` got `kind = 7` (Martian Madness); the HUD shows "Martian Madness wave N: kills/required".

**Verified**

- `cargo test -p terka-net --lib event_status`: Martian Madness round-trip and validations.
- `cargo test -p terka-server --test game martian_madness`: waves advance by killing Martian Drone, and Martian Saucer appears on wave 3.
- `cargo test -p terka-server --test server_tcp martian`: Martian Madness status (wave 1) is sent to the client over TCP.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- No trigger item for Martian Madness (API only), no unique drops or sounds; sprites are not hooked up.
- Remote players' armor/buffs are still not rendered (there are no remote player sprites).
- Exact framing/lighting are not at parity.

**Next**

- Martian Madness trigger and more multiplayer visuals; the next content.
- Exact framing after reference frames.

## 2026-12-21 · M4/M6: Martian Madness trigger

**Done**

- `Consumable::MartianBeacon` and the item 44 effect in the shared table; on a `Consumable Use` request the server deducts the beacon and starts Martian Madness.
- Item 44 "Martian Beacon" in the client registry and a recipe (iron 8 + gold 8 + gel 5, workbench).
- The offline client spawns 3 Martian Drone and Martian Saucer as a simplified stand-in for the wave event.

**Verified**

- `cargo test -p terka-entities --lib item`: event items do not change the player's life/buffs.
- `cargo test -p terka-server --test consumable`: over TCP the beacon starts `InvasionKind::MartianMadness` (wave 1) and is deducted from the authoritative inventory; the other potions/event items work as before.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Offline, the beacon only gives a squad of enemies without waves and HUD; the items have no icons or sounds.
- Exact framing/lighting are not at parity.

**Next**

- The next boss or event; more multiplayer visuals.
- Exact framing after reference frames.

## 2026-12-21 · M6: remote player buff visuals

**Done**

- The client stores other slots' `Buff Sync` (`remote_buffs`) and removes the entry when the list is empty.
- The remote player marker is tinted by its strongest effect: fire outranks poison, poison outranks regeneration (pure helpers `multiplayer::buff_tint`/`buff_label`).
- Above a remote player, in screen coordinates, a label `P<slot>: <effects>` is drawn.
- The protocol is unchanged: the server was already broadcasting buffs for all slots.

**Verified**

- `cargo test -p terka-client --lib remote_buff`: color priority (a debuff outranks a buff) and the label with known effects; unknown ids are ignored.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Remote players remain rectangles: there are no sprites or armor visuals (Equip Sync is not broadcast to other clients).
- Exact framing/lighting are not at parity.

**Next**

- Broadcasting equipment to other clients and player sprites; the next content.
- Exact framing after reference frames.

## 2026-12-21 · M6: remote player equipment

**Done**

- New extension `Remote Equip (238)`: `u8 slot` + 5 item ids. After applying `Equip Sync`, the server broadcasts the equipment to everyone, stores it in `ServerEntities` (a snapshot for new clients) and removes it when the set is empty.
- The client stores other slots' equipment and adds item names to the remote player label (along with buffs).
- Test network: two clients, one sends `Equip Sync`, the other receives `Remote Equip` with its slot and ids.

**Verified**

- `cargo test -p terka-net --lib remote_equip`: round-trip, rejection of a foreign id and a truncated payload, `is_empty`/`item`.
- `cargo test -p terka-server --test server_tcp equipment_is_relayed`: the first client's equipment arrives at the second with slot 0 and the same ids.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- Remote players remain rectangles: equipment is shown as text, without sprites.
- Exact framing/lighting are not at parity.

**Next**

- Player and armor sprites; the next content.
- Exact framing after reference frames.

## 2026-12-21 · M4: Everscream

**Done**

- `NpcType::Everscream = 90` and the constructor `Npc::everscream` (2600 HP, contact damage 28, loot).
- `Ai::Everscream { phase, timer }`: a "drifting" boss without dashes — it circles the target at a changing radius and angle; the second phase from half health speeds up.
- The server attack alternates by volley number: a ring of 8 ornaments (190 px/s, 18 damage) and an aimed fan of 3 needles (300 px/s, 22 damage); with no target the fan flies to the right.
- The phase is sent over the network via an existing channel; the type name was added to `NpcType::name`.

**Verified**

- `cargo test -p terka-entities --test combat everscream`: transition to the second phase at half health.
- `cargo test -p terka-server --test game everscream`: the first volley gives 8 projectiles, the second adds 3 (alternation).
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Limitations**

- No Frost Moon-specific drops, sprites or sounds; the AI is a simplified drift.
- Exact framing/lighting are not at parity.

**Next**

- The next boss or event; unique drops.
- Exact framing after reference frames.

## 2026-12-21 · M3: world projection and HUD fix

**Done**

- A screenshot revealed an offset: the shader treats `offset` as the screen center, but the world uniform received the top-left corner of the visible area and the UI uniform received zero. As a result the entire world, overlay and HUD were shifted by half a screen.
- The world uniform now receives the camera center (`camera.center()`), and the UI uniform receives half the surface size (both at creation and on resize), so UI (0,0) matches the top-left corner.

**Verified**

- Offscreen scene screenshot: HP/DEF and the selected item in the top-left corner, the Eye of Cthulhu bar at the top center, the hotbar at the bottom center, the player exactly in the center of the screen.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: 0 failed.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- Exact tile/wall framing is still not verified against the original.

**Next**

- Frame comparison against the user's reference frames.

## 2026-12-21 · M3: tree tile alignment and canopy breakdown

**Done**

- `block_source` for tile 5 adds x+2: the Tiles_5 sheet has a 22-pixel grid, and each cell's sprite occupies 16×16 with an offset of (2,0). Tree trunks are now even, without breaks.
- Added a render test for the tree offset and the unchanged regular blocks.

**Investigated (Research Memory)**

- Tree canopies are not part of Tiles_5: the installation has separate `Tree_Tops_0..31.xnb` (e.g. 246×82) and `Tree_Branches_0..31.xnb` (84×126), per tree style. Rendering the canopy requires a tile frame → style → sub-rectangle mapping and a large-sprite anchor; that is a separate task.
- The underground darkness in the screenshot is explainable: sky light is seeded into all open columns, and enclosed caves have no sources. The original is also dark without torches; our model lacks the light that a player carries with a torch.

**Verified**

- `cargo test -p terka-client --lib tree_frames`: tree offset (46,22) and regular block (36,18).
- Real world screenshot: trunks without breaks (`.cache/screens/real_tree2.png`).
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (5 world textures, 3 item icons, 0 missing, 12 draw calls)`.

**Open items**

- Tree canopies/branches (Tree_Tops/Tree_Branches): a style and anchor mapping is needed.
- Player-carried light (torch in hand) and ambient lighting.

**Next**

- Implement tree canopies and player light.
- Exact framing after reference frames.
## 2026-12-21 · M3: tree canopies

**Done**

- `TextureKey::TreeTop(style)` → `Images/Tree_Tops_<style>.xnb`; visible treetops are collected into `visible_keys`.
- `tree_top_style`: a canopy is placed only on top of a trunk (no tree above, tree below); the style is taken from the 44-pixel frame block (a first-pass heuristic, not verified against the original).
- The canopy draws the first sprite variant, 80×80, anchored "bottom at the top of the trunk"; lighting is applied the same way as to blocks.
- Branches (`Tree_Branches_*`) are not drawn yet.

**Verified**

- `cargo test -p terka-client --lib only_trunk`: the canopy is anchored only on top of a trunk, not on middle or lower tiles.
- Screenshot of the real world: the trees now have green canopies (`.cache/screens/real_tree3.png`).
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (6 world textures, 3 item icons, 0 missing, 13 draw calls)`.

**Limitations**

- The canopy style and variant are chosen heuristically; branches are not drawn; the canopy is scaled to a 16-pixel grid without the exact geometry of the original.
- Exact framing/lighting are not at parity.

**Next**

- Exact canopy/branch geometry and portable lighting; comparison with reference frames.

## 2026-12-21 · Parity testing system

**Done**

- New crate `tools/terka-parity`:
  - image-diff of two PNGs: number and fraction of differing pixels, maximum and mean channel delta, bounding box, heatmap diff; strict tolerance by default (0 differences).
  - world-diff of two `.wld` files: comparison of all tiles by fields (block/wall/frame/liquid/paint/flags) with coordinates of the first divergences.
  - CLI `terka-parity image|world` with return codes 0/1/2.
- Client: option `--ticks N` runs exactly N fixed steps without input or randomness before the screenshot; the body of a fixed step is moved into `App::step`, and `advance_ticks` is used by the screenshot path.
- `docs/PARITY_TESTING.md`: strict protocol (fixed variables, reference capture by the user from the original, `--ticks` checkpoints, determinism rules, save comparison, tolerance policy, what is not covered).
- `docs/RENDERING_PARITY.md` updated for the real tool (`terka-parity`).

**Verified**

- `cargo test -p terka-parity`: 6 tests (identical frames pass the strict tolerance, a single pixel is localized, different sizes are rejected, heatmap, PNG round-trip, real world vs. an edited copy).
- Checkpoint determinism: two independent runs of `--ticks 120` gave `0/921600 pixels differ, PASS`.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (6 world textures, 3 item icons, 0 missing, 13 draw calls)`.

**Limitations**

- Original reference frames have not been captured yet: only the user can do that by running the original client.
- Sound and `.plr` are not covered; comparison by world seed will become meaningful after worldgen parity.

**Next**

- Capture reference frames and original saves according to the protocol, run the diff and fix the first divergences.

## 2026-12-21 · M4: Snow and Jungle biomes

**Done**

- `Biome` extended with `Snow` and `Jungle` variants; detection counts snow/ice (tiles 147/161) and jungle grass (60) near the player, priority: jungle > snow > desert > forest.
- New enemy `NpcType::IceSlime = 91`; spawn tables: snow daytime `[IceSlime, Slime]`, night `[Zombie, DemonEye]`; jungle daytime `[Hornet, Slime]`, night `[Hornet, DemonEye]`.
- Tile ids confirmed by the wiki (Snow 147, Ice 161); Jungle Grass 60 agrees with Mud 59 in the real world.
- TCP test `equipment_is_relayed` switched to a background reader via `NetClient::into_split`, so a short read-timeout cannot read an incomplete frame (the source of unstable runs).

**Verified**

- `cargo test -p terka-server --test game biome`: desert, snow and jungle are detected by their tiles; depth overrides the biome.
- `cargo test -p terka-server --test game snow`: snow spawning yields only Ice Slime/Slime.
- `cargo test -p terka-server --test server_tcp equipment_is_relayed`: equipment relay is stable.
- `cargo test --workspace` (2 runs): exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (6 world textures, 3 item icons, 0 missing, 13 draw calls)`.

**Limitations**

- Worldgen does not create snow/jungle zones yet; biomes are detected on real worlds.
- Exact framing/lighting are not at parity.

**Next**

- Next content or system.

## 2026-12-21 · M3: first reference frame from the original

**Done**

- With a one-off permission from the user, the original 1.4.6.2 client was launched with `-savedirectory` pointing to the temporary directory `.cache/parity/game` (the real environment was not modified; the test world was copied there as RustTest).
- Captured a frame in the RustTest world at the spawn point during the day (1920×1080), saved to `.cache/parity/reference/real_spawn_1920.png`; the game was closed without saving (the process was terminated, the user's world and character were not written).
- Cut the central 1280×720 frame out of the reference and compared it with our offscreen frame of the same world (`--ticks 0`) via `terka-parity image`.

**Result**

- `672232/921600` pixels differ (72.94%), max channel delta 254, mean 35.353.
- The heatmap shows matching positions of terrain, trees and underground structure; the main differences are sky background layers (parallax, clouds, mountains), HUD, player sprite, and tree canopy geometry.

**Limitations**

- A full-frame comparison includes HUD and background, so 72.94% does not mean tile divergences; the next step is to hide UI in both implementations and enable background layers.
- Exact tile/wall framing has not been verified yet.

**Next**

- Repeat the capture with HUD hidden, add background layers and compare the clean world; fix tolerances per layer.

## 2026-12-21 · M3: clean world comparison and per-band metrics

**Done**

- Client got `--no-hud`: screenshot without HUD, overlay markers, icons and text.
- `terka-parity image --bands N`: breakdown of differences by horizontal bands (`BandDiff` with a fraction), plus a test.
- Repeated comparison of the captured original reference (central crop 1280×720) with our frame `--ticks 0 --no-hud`.

**Result**

- Total 70.65% (was 72.94% with HUD), mean 33.776.
- By band: 0..480 — 99-100% (missing parallax background), 480..600 (surface, player, NPC, trees) — 24.60%, 600..720 (underground) — 0.72%.

**Limitations**

- Per-layer tolerances are not set: structural layers (background and sprites) must be resolved first.
- Exact tile/wall framing has not been verified yet.

**Next**

- Sky background layers, then player/NPC sprites and exact tree geometry.

## 2026-12-21 · M3: gradient sky

**Done**

- `sky::sky_gradient(time)` returns zenith and horizon colors (horizon = the previous `sky_color`, zenith darker and bluer), with a test.
- Renderer got `set_sky_gradient` and a background pass: a full-screen gradient quad is drawn first, under the world, via the UI projection; `push_gradient` writes vertices with different top/bottom colors.
- The client sets the sky color and gradient both in the window and in the screenshot path.

**Result**

- Repeated comparison of the reference (central crop 1280×720) with `--ticks 0 --no-hud`: mean channel delta 33.776 → **11.261**; the fraction of differing pixels did not change (70.65%), because the strict counter counts any non-zero pixel.

**Limitations**

- Parallax layers (mountains, clouds, background trees) are not implemented: a mapping of Background ID → layer and parallax coefficients is needed.
- World time is not read from the save (the parser skips the field), so our frame uses `world_time = 0`.
- Exact framing/lighting are not at parity.

**Next**

- World time from the save, exact sky colors and parallax layers.

## 2026-12-21 · M3: world time from the save and sky calibration

**Done**

- `WorldInfo` parses the saved `time` (f64, ticks) and `day` (bool) with getters; the raw section is still written byte-exact.
- `terka_core::time::from_save(ticks, day)` converts Terraria ticks into our cycle seconds: day 54000 ticks and night 32400 ticks map onto halves of our symmetric cycle. With tests.
- `LoadedWorld.time` initializes the client's `world_time` from the save (previously always 0).
- Sky model: colors are defined in display space and converted to linear (gamma 2.2) before being sent to the frame; the day constant is calibrated against the measured reference [0.42, 0.50, 0.72]. The day holds full brightness, dusk/dawn is a short transition.

**Result**

- Reference vs. our frame: mean channel delta 33.776 → **11.220**; the fraction of differing pixels is still 70.65%. The lower band (underground) is 0.72%, the sky still diverges because of missing parallax layers.

**Limitations**

- Parallax background (mountains, clouds, sun, trees) is not implemented.
- Night is not calibrated against a reference (no night capture).
- Exact tile/wall framing has not been verified.

**Next**

- Parallax layers from `Background_*` and a night reference.

## 2026-12-21 · M3: sky parallax layers

**Done**

- `TextureKey::Background(id)` → `Images/Background_<id>.xnb`; layers are loaded through the shared texture cache.
- `push_backgrounds`: horizontal tiling rollout of each layer in screen space under the world, parallax from the camera center, a separate draw per texture.
- Identified textures: `Background_7` (mountains, 1024×435) and `Background_11` (conifer line, 1024×480) were exported to PNG and matched against the reference frame.
- Anchoring: the mountain line at the horizon (screen center + half the player's height), the conifer line at the bottom edge of the screen so that only treetops are visible.

**Result**

- `terka-parity image --bands`: 69.61% differing pixels (was 70.65% without parallax), mean delta 14.320 (11.220 for the flat sky). Visually the layers are correct, but the parallax coefficients, anchors and tinting are still heuristic.

**Verified**

- Screenshot `--ticks 0 --no-hud`: mountains behind the conifer line, open sky.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (8 world textures, 3 item icons, 0 missing, 16 draw calls)`.

**Limitations**

- Parallax coefficients and anchors are not verified against the original; tinting/opacity of the layers is absent.
- Night reference has not been captured.
- Known risk: single runs of `cargo test --workspace` sometimes exit with code 101, while repeated runs (5 in a row for server/client and the full suite) show no failures; the defect is not localized.

**Next**

- Calibrate parallax and tinting against the reference, night capture.

## 2026-12-21 · Parity align tool

**Done**

- `terka-parity align <ref> <actual> --region x,y,w,h --max-shift-x/y`: searches for an integer shift at which the frames match best (a coarse pass of 4 px, then refinement to 1 px); the metric is the mean absolute channel delta.
- Documented semantics: `expected(x, y) ~ actual(x + dx, y + dy)`.
- First measurement over the sky area (0..470) at spawn: `dx = 8, dy = -3`, mean 20.640.

**Verified**

- `cargo test -p terka-parity --lib alignment`: a shifted copy of the image is recovered exactly ((6, 2)), the metric is small.
- `cargo run -p terka-parity -- align ...`: outputs the shift and metric on the real reference.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- The shift is searched over the whole region at once, so it mixes layers with different parallax; per-layer calibration needs separate regions or masks.
- Exact tile/wall framing and the night reference have not been checked.

**Next**

- Per-layer calibration (mountains separately from the conifer line), layer tinting and night capture.

## 2026-12-21 · M3/M4: parallax calibration and Solar Eclipse enemies

**Done**

- Per-layer `terka-parity align`: mountains (region 0..200) gave `dx=129, dy=-48` (mean 15.222), the conifer line (240..380) — `dx=130, dy=-99` (mean 25.464). Both results hit the search bounds, i.e. the layers are not aligned by a global shift: scale, tinting and the original's positioning formulas diverge. The parallax coefficients are left heuristic, and the method is recorded as insufficient.
- Solar Eclipse extended with enemies `NpcType::Frankenstein = 92` (220 HP, 18 damage, gold ore) and `NpcType::SwampThing = 93` (200 HP, 16 damage, gel); the event table now has 5 entries.

**Verified**

- `cargo test -p terka-server --test game solar_eclipse_spawns`: all spawned NPCs belong to the event set.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (8 world textures, 3 item icons, 0 missing, 16 draw calls)`.

**Limitations**

- Parallax is not calibrated: a per-layer search with a mask or the original's exact formulas is needed.
- Exact tile/wall framing has not been verified; the night reference has not been captured.

**Next**

- Per-layer calibration with a mask, night capture; next content.

## 2026-12-21 · M6: remote player health in the HUD

**Done**

- The client stores `Player HP` of other slots (`remote_health`) and draws a health bar above the remote player's rectangle (dark background + green fill) via the pure `multiplayer::health_fill` with clamping.
- The remote player's label starts with `HP current/max`, followed by equipment and buffs.

**Verified**

- `cargo test -p terka-client --lib remote_health`: the fill is clamped (half, negative, above maximum, zero maximum).
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (8 world textures, 3 item icons, 0 missing, 16 draw calls)`.

**Limitations**

- Remote players are still rectangles without sprites; the bar is drawn with world rectangles.
- Exact framing/lighting are not at parity.

**Next**

- Player/armor sprites; next content.

## 2026-12-21 · M3: masked align

**Done**

- `best_alignment` got an optional mask: only pixels opaque in the mask are compared (in the actual frame's coordinates); the mask size must match the frame.
- CLI `terka-parity align --mask <png>`.
- The mountain layer mask is built from `Background_7` with the same tiling rollout and anchor as in the renderer (phase shift from the camera center, bottom at the horizon).

**Measurements**

- Masked align on mountains: `dx=8, dy=-3`, mean 20.921 (without hitting the search bounds).
- Experiment: shifting the mountain anchor 3 px down gave `dx=8, dy=-3`, mean 20.905, overall delta 14.313 vs. 14.320. The change is within noise, so the edit was reverted: the residual shift is not an anchor error.

**Verified**

- `cargo test -p terka-parity --lib`: 8 tests, including masked search and an empty mask (mean = MAX).
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.

**Limitations**

- The residual `dx=8, dy=-3` is unexplained; it is probably an internal texture offset/layer scale rather than the anchor.
- The night reference has not been captured; exact tile/wall framing has not been verified.

**Next**

- Investigate the residual shift (layer scale), capture a night reference; next content.

## 2026-12-21 · M6: editing the saved world time

**Done**

- `WorldInfo` remembers the byte offset of the time field in the header section (`time_offset`).
- `WorldFile::set_time(time, day)` patches the f64 ticks and the day flag directly in raw section 0, updates the model and returns false if the section is too short. The remaining bytes are preserved.

**Verified**

- `cargo test -p terka-saves time_can_be`: the real RustTest is moved to night (16200 ticks), re-parsed with the expected time/day, then restoring the original time gives the original file bytes.
- `cargo test --workspace` with `TERRARIA_DIR`/`TERRARIA_WORLD`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Smoke: `rendered 5 frames (8 world textures, 3 item icons, 0 missing, 16 draw calls)`.

**Limitations**

- There is no CLI for editing time: it is used by test code.
- Exact framing/lighting are not at parity.

**Next**

- Create a night copy of RustTest and capture a night reference from the original.

## 2026-12-21 · M6: night sky calibration

**Done**

- `world_time` CLI: overwrites the saved time and day flag of a world copy.
- A night copy of RustTest (16200 ticks, night) was loaded by an isolated original client; captured the night reference `.cache/parity/reference/real_spawn_night_1920.png` (1920x1080).
- Median of a clean sky patch (x 40–140, y 100–320): display `[0.027, 0.035, 0.071]`; p10–p90 by R: 0.024–0.031.
- `NIGHT` in `sky.rs` replaced from `[0.02, 0.03, 0.09]` with the measured value; added test `midnight_matches_the_measured_night_sky`.

**Verified**

- `cargo test -p terka-client sky`: 6 passed.
- `cargo clippy -p terka-client --all-targets -- -D warnings`: clean.

**Limitations**

- The measurement was made at the spawn point at midnight; stars and the exact gradient toward the horizon are not modeled separately.
- Parity with the original is still not proven.

**Next**

- Compare our client's night frame with the reference and continue with the residual parallax shift.

## 2026-12-21 · M6: night world parity without entities

**Done**

- `--no-entities` on the client: the frame contains only the world, without player, NPCs, drops and projectiles; HUD is disabled separately via `--no-hud`.
- Lighting accepts the sky light color: `Lighting::compute_with_sky`. Night ambient `[0.075, 0.10, 0.11]` was measured from the day value over the surface away from light sources.
- The parallax background is tinted by time of day: the linear night tint `[0.0045, 0.0045, 0.0041]` was measured as the night/day ratio of identical reference regions.
- `terka-parity image --bands` prints the mean channel delta for each band.

**Measured** (night, RustTest, spawn, 1280x720, ticks 0, no entities and HUD)

- Before calibration: 66.71% pixels, mean 53.077.
- After: mean **5.380**; bands 0..120 → 4.971, 120..240 → 6.438, 240..360 → 8.773, 360..480 → 11.982, 480..600 → 0.111, 600..720 → 0.005.
- The fraction of differing pixels remains 66.71%: the strict counter counts any non-zero pixel, and the sky diverges subpixel-wise; the mean delta shows the real convergence.

**Limitations**

- The original has clouds and stars at night, we have none.
- The treeline (360..480) diverges: the original has a palm and different canopy geometry.
- Parity is still not proven.

**Next**

- Cloud layer and night sky stars.
- Investigate the residual parallax shift.

**Addendum**

- `terka-parity image --regions N` describes the largest connected difference regions: bounding box, fill fraction, mean colors of the reference and our frame, mean delta. This is a numerical replacement for visual inspection.
- Night frame, largest region: `0,0 1280x525`, 91.2% filled, reference `[11,16,16]`, ours `[2,5,6]`, mean 10.78 — it is now clear that after tinting the background became on average darker than the original; this is the next parameter to calibrate.
- Regions also print the signed `bias` (reference minus our frame): positive means we are darker than the original. Testing a tint of 0.02 gave a worse overall delta (5.526 vs. 5.380), so the measured 0.0045 was kept.

## 2026-12-21 · M6: world-only baseline at night

**Done**

- `terka-parity image --ignore x,y,w,h`: explicit exclusion of regions from the comparison (for not-yet-implemented entities); each region is printed.
- Difference regions are supplemented with the signed `bias` (reference minus our frame).

**Measured** (night, RustTest, spawn, 1280x720, ticks 0, no entities and HUD, player excluded by region `560,300 180x180`)

- 63.20% differing pixels, mean **4.195**; bands: 4.971 / 6.438 / 6.079 / 7.567 / 0.111 / 0.005.
- Largest region `0,0 1280x525`: reference `[9,13,15]`, ours `[2,5,7]`, bias `[+7,+8,+8]`, mean 8.88.
- An attempt to raise the night background tint to 0.02 worsened the overall delta (5.526 vs. 5.380 without excluding the player), so the measured 0.0045 was kept.

**Conclusion**

- The residual background difference is structural: the original has clouds and a different layer layout in the same places where we have mountains; a global tint does not fix this.

## 2026-12-21 · M6: --time override

**Done**

- `terka-client --time <fraction>`: overrides the time of day without a world copy; affects both the sky and lighting (`loader::load_with_time`).

**Verified**

- A day-world with `--time 0.75` vs. the night copy of the world: `0/921600` differing pixels, PASS — the frame depends only on time, not on other save fields.
- `cargo test -p terka-client`: 88 passed; clippy: clean.

**Day baseline and shift experiment**

- Day, world-only, player excluded: 66.27% pixels, mean **13.338** (4.195 at night). Errors are more visible by day: bands 14.295 / 18.577 / 25.795 / 19.834 / 1.092 / 0.432.
- Largest day region: reference `[94,114,148]`, ours `[82,123,148]`, bias `[+12,-10,+1]` — the background hue diverges.
- Shifting the parallax layers by the measured `(-8,+3)` px worsened the day (13.338 → 13.363) and barely changed the night (4.195 → 4.190); the shift belongs to the original's clouds, which we do not have. Reverted.

## 2026-12-21 · M6: numerical description of differences and texture search

**Done**

- `terka-parity image`: bands print the mean delta; the largest connected difference regions print bounding box, fill, mean colors of both sides, signed `bias` (reference minus our frame) and the mean delta.
- `terka-parity image --ignore x,y,w,h` (repeatable): explicit exclusion of regions (e.g. the not-yet-implemented player); each region is printed.
- `terka-parity locate <reference> <template>`: finds the most contrasting patch of the texture in the reference by normalized cross-correlation (invariant to brightness/tinting), a coarse pass with a step and refinement to 1 px, prints the top matches.

**Verified**

- bg_7 (mountains) in the day reference: `(581,13)`, score 0.895 — the vertical anchor of our layer (`top ≈ 13`) is correct.
- bg_11 (conifer) in the day reference: `(110,221)`, score 0.773 (occluded by the foreground, below the confidence threshold 0.8).
- `cargo test -p terka-parity`: 11 passed; clippy: clean.

**Next**

- Run `locate` over the remaining `bg_*` and verify the layer set and offsets; then clouds/stars.

## 2026-12-21 · M6: trees from the original's data

**Done**

- `WorldInfo` reads `tree_x` and tree-top variations (13 zones; the list is stored in the header).
- `TreeStyles`: areaId by ground (forest is divided by `tree_x`, then biomes in the original's order); forest style: `variation 0 → 0`, `5 → 10`, otherwise `5 + variation`.
- Trunk of tile 5 is drawn 20×20 from a 22-pixel cell with offset −2 and in the biome group `Tiles_5` (`176·(group+1)`).
- Canopy: only `frameX==22 && frameY>=198`, variant from `frameY` (220→1, 242→2), source `(frame*82, 0, 80, 80)`, anchor bottom-center of the cell.
- Branches: `frameX 44` (right) / `66` (left), source `(0|42, frame*42, 40, 40)`, dest `(x*16−24 | x*16, y*16−12)`.

**Verified**

- Sheet layout measured: `Tree_Tops_0` 246×82 (3×1 frames 82×82), `Tree_Branches_*` 84×126 (2×3 frames 42×42), `Tiles_5` 1408×264 (64×12 cells 22×22, 8 biome groups of 176).
- RustTest: `treeX=[2858,4200,4200]`, variations `[2,4,0,0,1,5,0,2,3,2,5,2,0]`; for x=2089 → area 0 → variation 2 → style 7.
- Day: mean 13.287 (was 13.338); night: 4.192 (was 4.195); the canopy in the render is now palm-like, as in the reference.
- `cargo test -p terka-client`: 88 passed; clippy: clean.

**Limitations**

- The trunk biome group is mapped only for jungle and snow; non-forest canopy rules are not confirmed.

## 2026-12-21 · M6: starry sky

**Done**

- `star_alpha(time)` in `sky.rs`: stars are visible at night and disappear during the day.
- Star field in `render.rs`: deterministic positions from a 64×64 cell hash, parallax 0.02, drawn over the background layers (as in the original), brightness tuned to the measured reference range.

**Verified**

- In the reference, a clean sky area (500×300) has no pixels brighter than 60; stars are dimmed into this range.
- Night frame: mean 4.194 (4.192 without stars) — the impact on the metric is minimal, the layer is displayed.
- `cargo test -p terka-client`: 89 passed; clippy: clean.

**Background styles**

- `WorldInfo` now reads 13 saved background style indices (0..7 surface, 8..12 the rest). RustTest: `[51,1,5,0,2,3,2,5,2,0,9,2,6]`.
- A style index is not equal to a `Background_*` texture id (51 > 38), so the set of real layers is determined only via `locate` against the reference.

## 2026-12-21 · M6: full-texture check for locate

**Done**

- `full_score(reference, template, x, y, patch)`: Pearson correlation over brightness of all opaque pixels of the texture at the found patch offset. Cuts off false matches of a single window (different textures gave the same offset).
- CLI `locate` prints `full score` and considers a match confident only when `patch > 0.8` and `full > 0.5`.

**Verified**

- `cargo test -p terka-parity --lib`: 12 passed (exact placement > 0.99, shifted < 0.5, outside the world 0).
- `cargo check -p terka-parity --all-targets` and clippy for lib/tests are clean. The CLI run is deferred: the background sweeps hold the old exe.

## 2026-12-21 · M2: fuzz robustness of the world parser

**Done**

- `crates/terka-saves/tests/robustness.rs`: 32 rounds of deterministic mutations of the real RustTest (1–8 bit flips) fully decode, read the footer and re-encode without a panic; truncations (0, 10, 100, 1000, half, −1 byte) are rejected during full decoding.

**Verified**

- `cargo test -p terka-saves --test robustness`: 2 passed (10.76 s); clippy clean.
- The M2 item is marked in ROADMAP; cargo-fuzz remains a separate item.

**Note**

- `WorldFile::parse` is lazy and does not validate the footer/tiles; a truncated file is rejected only when decoding sections. This is documented by the test.

## 2026-12-21 · M6: full texture match check

**Done**

- `terka-parity score <reference> <template> --at x,y [--patch N]`: computes correlation over the entire opaque part of the texture at the already found `locate` offset (fast, without re-searching).
- `locate` in the CLI prints `full score` and requires `patch > 0.8 && full > 0.5`.

**Measured** (full 1920×1080 reference, crop offsets +320/+180)

- Best confirmation: `bg_17` → full **0.635** at `(989,396)`; `bg_21` 0.458; `bg_11/31` 0.351.
- Clouds are not confirmed: maximum `Cloud_16`/`Cloud_29` 0.367, `Cloud_3` 0.343. The likely reason: the original draws clouds scaled, while the search runs only at 1:1 scale.
- A single 48×48 patch gives many false matches: different textures find the same reference point, and the full correlation cuts that off.

**Limitations**

- The set of background layers is not fully established by this method; clouds need a multi-scale search.

**Weather from the save**

- `WorldInfo` reads the saved rain state (`raining`, `rain_time`, `max_rain`) and sandstorm state (`sandstorm`, timers and severity) instead of skipping the fields. RustTest: no rain or sandstorm.
- `cargo test -p terka-saves` and clippy are clean.

**Confirmed layer bg_17**

- `score` also prints the texture position: `bg_17` (1024×540) is placed at `(365,396)` of the 1920×1080 frame, i.e. `(45,216)` in our 1280×720.
- This is the only layer confirmed by full correlation (0.635). The other candidates are ≤ 0.46.

## 2026-12-21 · M6: background layers from the source, multi-scale search

**Investigated** (decompiled 1.4.x source, confirmed by measurement on the installation)

- The 13 saved background style bytes are `WorldGen.setBG` selectors: treeBG1, corrupt, jungle, snow, hallow, crimson, desert, ocean, mushroom, underworld, treeBG2..4. RustTest: `treeBG1=51`.
- `SetForestBGSet(51)` → mountains `[93, 94]`, trees `[-1, -1, 11]`.
- Surface order and parallax: cloud background `Background_112` (0.09, ×1.65) and `113` (0.12, ×1.85) when `cloudBGActive`; `Background_93`, `94` (0.15); `Background_11` (0.49, ×1.34).
- On the installation there are `Background_0..343` (344 files), not 0..38.
- Clouds `Cloud_*` are generated on load via `UnifiedRandom` not tied to the seed, and are not saved; the save has only `cloudBGActive` (negative in RustTest = inactive), `numClouds=157`, `wind=0.1789`. Exact reproduction of clouds from the save is impossible — only statistics.

**Done**

- `scale_image` (bilinear resampling) and the `--scale` option on `locate`/`score`.
- `full_score`/`placement` allow negative coordinates and compute correlation over the visible part of the texture.

**Measured**

- `bg_11` at ×1.34: patch 0.944 (0.773 at 1:1), but full correlation 0.13 → not confirmed.
- `bg_93` (−0.47), `bg_94`, `bg_112` (wider than the frame), `bg_113` are not confirmed.

**Limitation**

- Background layers cannot be confirmed by matching; a different approach is needed (e.g. an exact positioning model from the source).

## 2026-12-21 · M6: cloud layer

**Done**

- `TextureKey::Cloud(u16)` → `Images/Cloud_*.xnb`.
- Deterministic cloud field: 512×256 cells, the hash sets the type (0..41), offset and scale 0.7–1.3, parallax 0.1, only above the horizon.
- `cloud_tint(time)`: night linear `[0.0078, 0.0085, 0.0095]` → white during the day.
- The draw call counter accounts for stars and clouds.

**Measured** (night, RustTest, spawn, 1280×720, ticks 0, no entities/HUD, player excluded)

- mean **4.134** (4.192 without clouds); band 240..360: 5.703 (was 6.049); 360..480: 7.621 (was 7.572).
- 20 draw calls.

**Limitations**

- Cloud positions are statistical: the original generates them randomly on load and does not save them, so matching specific clouds is impossible.

**Cloud density**

- 1/2 of cells: day 14.108, night 4.134. 1/4 of cells: day 14.003, night 4.129 (kept).
- Day without clouds: 13.287. The worsening is expected: cloud positions in the original are random and non-reproducible, so the strict metric penalizes any clouds on average. To evaluate the remaining layers, the sky with clouds must be excluded from the comparison rather than fitting clouds to a single frame.

## 2026-12-21 · M3: rain

**Done**

- `WorldInfo` already reads the saved rain state; the client gets the intensity from the save (`raining`, `max_rain`), `--rain <0..1>` overrides it for testing.
- Screen-space rain layer: deterministic drops from a 24 px grid hash, falling at 900 px/s in world time, oblique strokes 2×14 px, alpha proportional to intensity.
- Rain is drawn over the world in screen coordinates (UI camera), after the text.

**Verified**

- Unit test: at intensity 0 there are no vertices, the frame at 0.25 is smaller than the frame at 1.0, and when time shifts the drops move.
- Visual capture with `--rain 0.6`: 2.86% of pixels differ from the dry frame, regions show 4×18 strokes.
- `cargo test -p terka-client`: 90 passed; clippy clean.

**Limitations**

- The animation is tied to the world time cycle (a jump once per 120 s); server-side weather simulation and network synchronization are not done yet.

## 2026-12-21 · Process: clean room

**Done**

- `docs/CLEANROOM.md`: roles (RE agent → specification, implementer → specification only, critic), the "firewall" (decompiled code does not enter the implementer's context), specification format.
- `docs/specs/`: `trees.md` (styles/frames confirmed, biome groups partially), `backgrounds.md` (styles confirmed; positioning not confirmed: at ×2.68 the bg_11 patch is 0.939, but the position is `(-160,-102)` vs. the predicted `(-866,438)`, full correlation 0.224).
- `docs/LEGAL.md` references the process.

**Verified**

- Specifications record only what is measured or explicitly marked as a hypothesis; divergences are not hidden.

**Trunk group 6**

- Jungle below the surface level uses `Tiles_5` group 6, the surface uses 2. Verified by the test `the_trunk_group_follows_the_ground`; 93 client tests passed, clippy clean.

**Palms**

- The trunk `Tiles_323` is drawn 20×20 at `(x·16−2, y·16)` with row `22·biome`; the canopy at `frameX` 88..132 is taken from `Tree_Tops_15` (biome 0..3) or `Tree_Tops_21` (4..7), `frameY` shifts it along X, and it is anchored by its bottom.
- Verified: tests `palm_canopies_use_their_biome_sheet` and `palm_canopy_samples_the_column_of_its_frame`; 95 client tests passed, clippy clean.
- Limitation: oasis palms (biome +4) are not implemented.

## 2026-12-21 · M3: weather (rain)

**Done**

- `Weather` in `terka-server`: a deterministic cycle from the seed (`SplitMix64`): dry 120–600 s, rain 60–300 s, intensity smoothly moves toward a target of 0.3–1.0 and back to zero. `GameState::tick` advances the weather, `weather()` returns the state.
- `TimeSync` (extension id 244) carries `rain` in `0..=1` with validation and `InvalidRain`; the server publishes the intensity once per second, the client applies it to the rain layer.

**Verified**

- `cargo test -p terka-net`: 72 unit + all integration tests (including TimeSync dispatch) passed.
- `cargo test -p terka-server weather`: 2 passed (the cycle is deterministic and repeats from the seed; GameState advances the weather).
- clippy for net/server/client is clean.

**Note**

- Weather and sandstorm are not simulated yet; the saved state is read from the save.

## 2026-12-21 · M4: wall placement

**Done**

- `edits::place_wall`: places a wall if there is none; a block and liquid do not interfere (the wall is placed behind an existing block).
- `interaction::item_places_wall`: item 45 (Wood Wall) → wall 1.
- Client: right-click with a wall item places a wall; the edit goes through the existing TileEdit and recalculates lighting. Wood Wall (id 45, icon Item_30) is added to the starting inventory.

**Verified**

- Test `walls_go_behind_existing_blocks`: a wall is placed behind a block, an occupied one is not overwritten.
- `cargo test -p terka-world -p terka-client`: 96 client + all world suites passed; clippy clean.

**Multi-tile foundation**

- `World::vertical_run(x, y)`: a vertical run of active tiles with the same block id, inclusive `(top, bottom)`. Needed for doors and other furniture. Test `vertical_runs_span_multi_tiles`; clippy clean.

## 2026-12-21 · M4: door collision and server_tcp flake

**Done**

- Tile registry: closed door (10) — solid, open door (11) — pass-through (per the door spec).
- The test `equipped_armor_is_applied_by_the_server` waited a fixed 10 ticks after sending EquipSync; a frame arrives asynchronously over TCP. Now the test waits for a state change with a 2 s deadline, like the neighboring loop over defense.

**Verified**

- `closed_doors_block_and_open_doors_do_not` passed; clippy clean.
- Flake: 10/10 consecutive runs of the test passed (it previously failed in the full `cargo test --workspace`).

## 2026-12-21 · M4: opening and closing doors

**Done**

- `interaction`: parsing frames of a closed (1×3) and an open (2×3) door, state conversion (`open_door_tiles`, `close_door_tiles`).
- Client: right-clicking a door opens it (the leaf moves to the free neighboring column, the side is determined by the player's position) or closes it (only if there is no player/NPC in the opening). Every changed cell is synchronized via TileEdit.
- Collision: closed door (10) is solid, open door (11) is passable.

**Verified**

- `doors_convert_between_their_states` (style/hinge, columns, reverse conversion, invalid hinge) and `closed_doors_block_and_open_doors_do_not`.
- `cargo test -p terka-client`: 97 passed; clippy clean.

**Limitations**

- The style number for the door drop and oasis variants are not implemented; the hinge on closing is determined by a hash, rather than random as in the original.

**Door drop by style**

- `interaction::door_drop`: for a closed and an open door the style is extracted from the frames; style 0 (wooden door) drops item 25, the other styles are not mapped yet. Door harvesting uses it before the general drop table.
- Test `wooden_doors_drop_their_item`; `cargo test -p terka-client`: 98 passed, clippy clean.

**Full workspace check**

- `cargo test --workspace`: all suites passed, 0 failed (including `server_tcp` after the race fix); `cargo clippy --workspace --all-targets -- -D warnings`: clean.
## 2026-12-21 · M3/M4: half-block and slope-bit fix

**Found**

- The `blockType` field (`(flags>>20)&7`): 0 full block, 1 half, 2..5 slope 1..4. The previous parsing treated 1..4 as slope, i.e., it was shifted by one: half tiles were counted as slopes, and slope 4 was lost.

**Done**

- `Tile::block_shape()`/`is_half_block()`; `Slope::from_flags` fixed (2..5 → slope 1..4, value 1 → half).
- Collision: `CollisionKind::HalfBlock`, solid only in the bottom half; half takes priority over slope.
- Render: the top 8 px of the frame are drawn in the bottom half of the tile.

**Verified**

- Core/entities/client tests: half-blocks block only the bottom half, slopes are parsed correctly, the quad starts at the middle of the tile; `cargo test -p terka-client` 99 passed; clippy clean.

**Limitations**

- The hammer cycle (full → half → slope → full) is not implemented: the prototype has no hammer item.

## 2026-12-21 · M3: wind

**Done**

- Wind speed is read from the world header (`WorldInfo::wind_speed`) and passed to the client.
- `Weather` on the server: wind smoothly moves toward a random target in −1..1, the target changes every 20–80 s; published in `TimeSync` together with rain (`wind`, validation −10..10).
- Client: wind tilts rain drops (X shift) and shifts the cloud field.

**Verified**

- `TimeSync` roundtrip with negative wind; invalid wind is rejected.
- A rain frame with wind differs in X from one without wind.
- `cargo test -p terka-net -p terka-server -p terka-client -p terka-saves`: all suites passed; clippy clean.

## 2026-12-21 · M3: falling sand

**Done**

- `terka-world::falling`: `step` moves unsupported falling tiles down by 1 per pass (bottom-up, the stack moves as a whole, without duplicates), `settle` repeats until stabilized. Placement preserves wall/paint/liquid, liquid does not hold the tile.
- The client calls `settle` around the edit before settling liquids.

**Verified**

- 5 tests: fall by 1, support, stack as a unit, wall preservation, column falling to the floor; `cargo test -p terka-client -p terka-world` passed; clippy clean.

**Limitations**

- The set of falling ids: sand 53 is confirmed by world data; 112/116/234 follow the public ids and await a clean spec (as does falling-block damage).

**Falling tile set per spec**

- Full original set: 53, 112, 116, 123 (silt), 224 (slush), 234, 330–333 (coins), 495 (shells). Added a test for silt/slush.
- Limitations: falling is implemented by moving the tile, not as a projectile (an internal difference, behavior is the same); falling-block damage and crushing of half/slope on landing are not yet implemented.

**Crushing on landing**

- A falling tile stopped by a half-block or a slope turns it into a full block (resetting the shape field), like the original projectile on impact.
- Test `landing_crushes_a_half_block_below`; 7 falling tests passed, clippy clean. Falling-block damage awaits a spec with exact values.

**Falling-block damage**

- `falling::DAMAGE = 10` per spec (coin piles 0, not distinguished here). `settle_landing` reports the landing point of each moved tile; the client deals damage to players and NPCs overlapping that cell (player i-frames limit the frequency).
- Test `landings_are_reported`; 8 falling tests passed; `cargo test -p terka-world -p terka-client` passed; clippy clean.

**Limitations**

- Difficulty multipliers and the original ×2 are not applied: their exact values are not confirmed. NPC damage uses the same base value.

**Hammer cycle**

- `interaction::hammer_shape`: full → half → slope 1 → 2 → 3 → 4 → full (shape field 0..5); `hammer_power` for item 46 (Copper Hammer).
- Client: left click with the hammer on a solid tile changes the shape field, syncs the edit and recalculates lighting; the item is added to the starting inventory.
- Test `the_hammer_cycles_through_every_shape`; `cargo test -p terka-client` 100 passed; clippy clean.

**Limitation**

- Hammer damage is fixed: each hit changes the shape (in the original this is the case when damage is 100).

## 2026-12-21 · M4: skeleton (fighter AI)

**Done**

- `NpcType::Skeleton = 94`, `Npc::skeleton`: 18×40, life 60, contact damage 20, defense 8.
- NPC defense added to the model (`defense`, default 0) and applied in `take_damage` (half of defense).
- `Ai::Skeleton`: acceleration toward the target direction (252 px/s²), max speed 60 px/s, jump 480 px/s when obstructed and 420 px/s at a ceiling.

**Verified**

- `skeleton_chases_and_jumps_over_a_wall` (jumps over a 2-tile wall), `skeleton_defense_halves_damage` (10 damage → 6), `skeleton_types_roundtrip` (id 94, name, spawn).
- `cargo test -p terka-entities`: all suites passed; clippy clean.

**Limitations**

- A skeleton opening doors requires world mutation from the entity layer and is not connected yet; the loot table and knockback resistance are not implemented.

**Skeleton in spawn**

- Underground spawn table: CaveBat, Slime, Hornet, Skeleton.
- `cargo test -p terka-server`: all suites passed; clippy clean.

**Limitation**

- The skeleton loot table (probabilistic drops 1/25 and rarer) is not implemented: the current loot model is a guaranteed list, probabilities need a separate mechanism.

**Probabilistic loot**

- `terka-entities::loot`: `LootEntry` (item, stack, chance) and `LootTable` with a fallback chain (first success wins, like the original's rare drops) and independent extras. Deterministic via `SplitMix64`.
- Tests: guaranteed/impossible drop, at most one from the chain, determinism by seed; clippy clean.
- Next: the table field on NPC (skeleton: Hook 1/25 and rare drops) and a roll on death in the server.

## 2026-12-21 · Handoff (session limit)

**State**

- Latest systems: skeleton (AI, defense, spawn), probabilistic loot mechanism, doors, walls, half-block and slope bits, wind, sand with damage, hammer.
- Workspace gates are green at the time of the latest commits (`cargo test --workspace` + clippy, run via cargo from the toolchain).
- Parity: night mean 4.129, day 14.003 (world-only, player excluded).

**Next actions**

1. Connect `LootTable` to NPCs: the table field, skeleton (Hook 1/25 and rare drops), a roll on death in the server, tests. Account for the fact that prototype item ids do not match Terraria.
2. NPC door opening (world mutation from the entity layer).
3. Background layers: we need a capture with a known camera state or a coordinate model of `bgTopY`/`scAdj` (docs/specs/backgrounds.md).
4. `.plr` is blocked (encrypted format, no sample).

## 2026-12-21 · M4: loot table connected to NPC and server

**Done**

- `Npc` got a `loot_table: Option<LootTable>` field; `roll_loot(&mut SplitMix64)` returns guaranteed loot plus one table roll.
- Skeleton: Hook (item id 2585) with a 1/25 chance in the fallback chain.
- The server rolls the table on NPC death via its own `spawn_rng`, instead of only giving the guaranteed list.
- The id mismatch is accounted for: the prototype item registry does not yet know Hook 2585, so the item drops but is not picked up until the registry is filled in.

**Verified**

- `skeleton_drops_a_hook_about_one_in_twenty_five` (1000 rolls with a fixed seed: 20..=60 drops with an expectation of 40), `roll_loot_keeps_guaranteed_drops`.
- `cargo test --workspace`: all suites passed; `cargo clippy --workspace --all-targets -- -D warnings`: clean.

## 2026-12-21 · M4: NPCs open doors, TileEdit with frames

**Done**

- Door rules moved to `terka-world::door` (shared by client, entities and server); the client re-exports them, behavior unchanged.
- When a skeleton bumps into a closed door it files a request `(tile, top, side)` via `Npc::take_door_request`; the server opens the door in the authoritative world and queues the changed tiles for publication.
- `TileEdit` on the network now carries `frame_x`/`frame_y`: doors and furniture sync correctly between clients (frames used to be lost).
- `GameServer` sends clients tiles changed by the simulation (NPC), not only player edits.

**Verified**

- `skeleton_requests_a_closed_door` (request `(20, 7, true)`), `a_skeleton_opens_a_closed_door` (the door became open block 11, 6 tiles published), `TileEdit` roundtrip with frames and applying frames on the client.
- `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` are green.

## 2026-12-21 · M4/M6: shared item registry for client and server

**Problem**

- The prototype item table lived only in the client (`default_item_registry`), while the server `ItemRegistry` is empty by default. In multiplayer the server could not pick up any drop: `Inventory::add` returned the whole stack as leftover.

**Done**

- The table moved to `terka_entities::item`: `ItemRegistry::prototype()` is the single source for client and server.
- The client uses `ItemRegistry::prototype()`; the embedded server (`EmbeddedServer::start`) gets the same registry via `GameState::set_item_registry`.

**Verified**

- `the_prototype_registry_covers_the_builtin_items`: Gel (99), Wooden Bow (1, weapon), every built-in consumable has an entry in the registry.
- `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` are green.

**Note**

- `cargo fmt --all` reformatted other files; the formatting is reverted, only the target changes go into the commit.

## 2026-12-21 · M4: Skeleton Archer

**Behavior source** (public Terraria wiki, current version)

- 210 HP, 14 defense, 45 contact damage, arrow 70 damage, 45% knockback resistance.
- Shoots only with line of sight within 43.75 tiles, once every 1.17 s; first shot after 0.58 s; a hit on the archer resets the draw for 1.08 s.
- 1/3 of arrows apply On Fire! for 7 seconds.

**Done**

- `NpcType::SkeletonArcher = 95` (internal id in the prototype space), `Npc::skeleton_archer`: 18×40, 210 HP, defense 14, contact 45.
- `Ai::SkeletonArcher { jump_timer, attack_timer, aiming }`: fighter movement (jumping over walls, doors) stops while the target is within radius and on line of sight; the shot goes through `take_ranged_attack`.
- `collision::line_of_sight`: segment sampled every half-tile, only solid/slope/half-block block it.
- Server: arrow `Hazard` (speed 360 px/s, damage 70, 1/3 chance of ignition), `Hazard` got a `debuff` field applied on hit. The archer was added to the underground spawn table.

**Verified**

- `skeleton_archer_stats_match_the_original`, `skeleton_archer_shoots_only_with_line_of_sight`, `hitting_the_archer_resets_its_draw`, `solid_tiles_block_line_of_sight`, `a_skeleton_archer_shoots_an_arrow` (a hazard with damage 70 flies at the target).
- `cargo test --workspace` and clippy are green.

**Limitations**

- Arrow speed and the exact knockback/resistance mechanics are not confirmed by the source (speed 360 px/s is a first estimate); 45% knockback resistance is not yet implemented.

## 2026-12-21 · M4/M5: knockback resistance and mismatch map

**Done**

- `Npc::knockback_resist` (resistance fraction): `apply_knockback` scales the impulse. The skeleton archer has 0.45 (wiki data), the rest default to 0; bosses still resist completely.
- Test `the_archer_resists_part_of_the_knockback`: 100 → 55 for the archer, 100 for a regular skeleton; clippy clean.

**Parity measurements** (without the player ignore region)

- `terka-parity image .cache/parity/reference/real_spawn_1280.png .cache/parity/actual/day_1280.png --bands 8`: 69.63% differing pixels, mean 15.060.
  - Sky (rows 0..450): mean 14.6–32.8, all pixels differ; ground (540..720): mean ≈0.4 — matches.
  - Maximum in the middle of the sky (270..360: mean 32.8) — where the parallax layers are drawn.
- `terka-parity image ... real_spawn_night_1280.png night_1280.png`: 66.71%, mean 5.256.
  - The night sky is on average darker than the original by (+9,+10,+9); the ground matches (mean 0.005).
- Conclusion: the mismatches are concentrated in the sky, especially in the middle rows during the day; this runs up against unconfirmed background layer positions (see docs/specs/backgrounds.md). Heatmap: `.cache/parity/reports/day_regions_diff.png`.

## 2026-12-21 · M4: Dark Caster (cast and teleport)

**Behavior source** (public Terraria wiki, classic values)

- 50 HP, 2 defense, 20 damage, 40% knockback resistance.
- Casts AI: fires three water spheres (pass through walls), then teleports to another place on screen.

**Done**

- `NpcType::DarkCaster = 96` (prototype space), `Npc::dark_caster`: 18×40, 50 HP, defense 2, contact 20, resist 0.40.
- `Ai::DarkCaster { attack_timer, casts, aiming }`: cast every 1.6 s within 40 tiles; after three casts, teleport 12 tiles behind the target (free space checked by vertical shift); gravity like a walker.
- Server: water sphere `Hazard` (180 px/s, damage 20, through walls), the type was added to the underground spawn table.

**Verified**

- `dark_caster_stats_match_the_original`, `the_dark_caster_casts_three_times_then_blinks`, `the_dark_caster_does_not_cast_out_of_range`, `a_dark_caster_casts_a_water_sphere`.
- `cargo test --workspace` and clippy are green.

**Limitations**

- The original's exact teleport behavior is random; here it is a deterministic jump behind the target. Sphere damage is classic (20), without difficulty scaling.

## 2026-12-21 · M4: the skeleton's Hook drop became a real item

**Fix**

- Item id 2585 is Slime Hook, not Hook. The real Hook is 118 (checked against the public wiki). The constant in the skeleton was fixed to 118.
- Hook (118, max_stack 1, icon Item_118) was added to the shared `ItemRegistry::prototype()` registry, so the skeleton's rare drop is now picked up in a hosted game.

**Verified**

- `skeleton_drops_a_hook_about_one_in_twenty_five` (filter by 118), `the_prototype_registry_covers_the_builtin_items` (max_stack(118) == 1); clippy clean.

## 2026-12-21 · Handoff (after the series of M4 systems)

**Done in this session**

- Probabilistic loot is rolled on NPC death; skeleton table (Hook 1/25).
- NPCs open doors; `TileEdit` carries `frame_x`/`frame_y`; the server broadcasts edits made by the simulation.
- Shared `ItemRegistry::prototype()` for client and server (the server could not pick up drops before).
- Skeleton Archer: 210 HP, 14 defense, 45 contact, arrow 70, LOS, interval 1.17 s.
- Knockback resistance (`knockback_resist`), 45% for the archer.
- Dark Caster: 50 HP, 2 defense, 20 damage, three casts → teleport, water sphere 20.
- Fixed the Hook id (2585 was Slime Hook; Hook = 118) and added it to the registry.

**Gates**: `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` are green at `ffd2080`.

**Parity (1280, without ignore)**: day mean 15.060 (69.63% of pixels), night 5.256 (66.71%). The ground matches (mean ≈0.4/0.005), the mismatches are in the sky; during the day the maximum is in rows 270..360 (mean 32.8) — the parallax layer area.

**Next actions**

1. Background layers: we need a capture with a known camera state or an exact model of `bgTopY`/`scAdj` (docs/specs/backgrounds.md).
2. Entity render: NPCs and the player are drawn as colored rectangles (`Overlay`), there are no sprites — a major M5 gap.
3. Other AI (Angry Bones, Giant Worm, etc.); refine Dark Caster teleport and damage per the original.
4. `.plr` is blocked (encrypted format, no sample).

## 2026-12-21 · M5: sprite rendering of NPCs

**Done**

- `EntitySprite` (NPC sheet, world bounds, source frame, flip, tint) and a world sprite batch in the renderer: sprites are grouped by texture and drawn over tiles, under world overlays.
- Texture cache `Images/NPC_<id>.xnb`; `build_sprite_vertices` extracted into a pure function with tests (grouping, skipping unknown sheets, mirrored UVs).
- `npc_sprites`: table of verified sheets (Slime, DemonEye, Zombie, CaveBat, Harpy, Hornet, Skeleton, SkeletonArcher, DarkCaster, EyeOfCthulhu, KingSlime, QueenBee) and frame selection by phase; an NPC with a sheet no longer has a red rectangle.
- `Npc::direction()` for sprite flipping.
- `docs/specs/npc_sprites.md`: NpcType → Terraria NPC id mapping for 53 types (ids from the wiki, sizes from the installation) and frame grids for 12.

**Verified**

- `cargo test -p terka-client`: 104 + 1 passed; `cargo clippy --workspace --all-targets -- -D warnings` clean.
- Screenshot with NPCs: 28 draw calls vs 24 with `--no-entities` (3 sheets + overlay); region diff at the NPC shows texture colors instead of flat red.

**Limitations**

- Lighting is taken at the center of the sprite (one sample per NPC); frame assignment (idle/walk/attack) is not confirmed by the source; the player and NPCs without a sheet are still drawn as rectangles.

## 2026-12-21 · M5: player layer via EntitySprite

**Done**

- `player_sprites`: player standing pose from `Player_0_*` parts and `Player_Hair_1` in a 40×56 cell with offset (−10,−10) from the hitbox; layer order "legs → torso → face → hair", lighting by position.
- The player's yellow rectangle is removed from the overlays.
- `SpriteKey::PlayerPart` in the renderer: a shared sheet cache for NPCs and player parts.
- `docs/specs/player_sprites.md`: names `Player_<variant>_<textureID>`, part table, 9×4 atlas, frame meanings, draw order.

**Verified**

- Screenshot with NPCs and the player: 38 draw calls vs 28 before the player layer (+10 parts); diff only in the player area (624,335 30×48) — the yellow rectangle is replaced with texture colors.
- `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` are green.

**Limitations**

- Only frame 0 so far: walk/jump animation (`bodyFrame` 7–19, `legFrame`), front/back arm and facing-based flipping are not connected (the player has no persistent facing field).

**Player layer: direction**

- `Player::facing` (last walk direction, default right) and `facing()`; the player sprite is mirrored via `flip_x`.
- Test `faces_the_last_walk_direction`: left → −1, right → 1; workspace tests and clippy are green.

## 2026-12-21 · M5: player animation (bodyFrame/legFrame, hair, arms)

**Done**

- Player `Pose`: standing 0, jump/fall 5, walk 7–19 (phase by pixels traveled), `legFrame = bodyFrame`.
- Hair frame `clamp(bodyFrame − 6, 0, 13)`; head, sclera and eyes follow `bodyFrame`.
- Atlas cells: torso (0,0), for frame 5 — (1,0); front arm by the X table from the spec, Y = 0 for frames 0–4 and 1 for 5–19; back arm Y+2.
- Layer order: hair behind → back arm → legs/pants/shoes → torso → face → hair in front → front arm. Arm offsets (+6/−5 px) change sign with direction.

**Verified**

- Tests: poses by movement, hair clamp, arm/torso cells, offset mirroring, hair behind and in front.
- Screenshot: 41 draw calls vs 38 (+3 arm sheets), diff only in the player area.
- `cargo test --workspace` and clippy are green. Parity does not change: its captures run with `--no-entities`.

**Limitations**

- Shoulder sleeves, the held item and the eyelid are not connected; frames 1–4 (item use) and 6 (flight) are unused; phase timings are not checked against the original.

## 2026-12-21 · M5: world items are drawn with icons

**Done**

- `EntitySprite.source` became `Option<Rect>`: `None` draws the whole texture.
- `SpriteKey::Item(u16)` (`Images/Item_<id>.xnb`) in the shared sprite cache.
- Dropped items are drawn with their own 20×20 icon with lighting; the green rectangle is removed.

**Verified**

- Screenshot: 42 draw calls vs 41, diff only in two 20×20 regions at the drops; the green rectangles are replaced with texture colors.
- Test `a_sprite_without_a_source_draws_the_whole_sheet`; `cargo test --workspace` and clippy are green.

## 2026-12-21 · M5: sprite sheets for all NPCs

- `SpriteInfo` simplified to the model "one frame set + idle animation flag"; the table covers all 53 `NpcType` types (Terraria ids from the spec, grids from alpha-channel analysis of the real textures).
- Multi-column sheets (QueenSlime 2×16, Deerclops 5×5) are supported row-major; the column order is not confirmed.
- Verified: tests of the table and frame math; screenshot 42 draw calls (the scene has only Slime/DemonEye/EyeOfCthulhu, the other types await a spawn source); `cargo test --workspace` and clippy are green.

**Remote players as sprites**

- `player_sprites::sprites_for(bounds, facing, on_ground, vx, x, lighting)` extracted for any player-like entity; the local player calls it via `player_sprites`.
- Other players are drawn with the same part set with buff tints; the body rectangle is removed (the health bar remains). Remote players' direction is not synced yet, so they face right.
- `cargo test -p terka-client` and clippy are green.

## 2026-12-21 · M5: the player's held item

- `EntitySprite.natural_size`: the texture is drawn at natural size, centered in `bounds`; world drops also switched to natural size (no stretching to 20×20).
- The hand position is determined by the alpha bounds of frame (2,0) of the `Player_0_9` texture: center (12.5, 39.5) in a 40×56 cell; the item is drawn over the front arm, respecting direction mirroring.
- `sprites_for`/`player_sprites` accept `Option<u16>` with the item texture; App passes the icon of the selected inventory slot.
- Verified: screenshot and diff at the hand (brown bow pixels appeared in the arm area), drops are no longer stretched; test `natural_size_centers_the_texture_in_its_anchor`; `cargo test --workspace` and clippy are green.

**Despawn of enemies outside the radius**

- Regular NPCs farther than 100 tiles from all players are removed on the server before rolling loot; bosses (`boss_phase`) stay. Despawn does not work without players (test worlds without a player keep NPCs).
- Test `far_enemies_despawn_but_bosses_stay`; `cargo test -p terka-server` and clippy are green.

## 2026-12-21 · M5: NPC animation states

- `Anim` (idle/air/walk start/ticks per frame) and a table of confirmed families: Skeleton, Goblin, Vampire, Frankenstein, PirateDeckhand/Corsair, ZombieElf, BloodZombie, SkeletonArcher, DarkCaster; `anim_frame` selects the frame by state, otherwise the continuous loop remains.
- Tests: idle/air/walk selection with wrap, static caster, table consistency with the sheets.
- Limitation: the special Zombie sequence 0→1→2→1 and boss attacks are not implemented; the screenshot scene has no NPC with Anim, so visual verification awaits a spawn source.

**Walking ping-pong for Zombie/GingerbreadMan**

- `Anim.ping_pong`: the walk cycle goes 0→1→2→1 instead of wrapping; Zombie and GingerbreadMan added (threshold of 8 ticks from the spec).
- Test `zombie_like_walks_bounce`; client tests and workspace-clippy are green.

**Syncing player direction (M6)**

- `PlayerSync` models the Terraria direction bit (control bit 7): `DIRECTION_RIGHT`, `with_direction(facing)`, `direction()`; client and server fill it from `Player::facing`.
- The client stores remote players' direction (`remote_facing`) and passes it to the sprite: they no longer always face right.
- Source of the bit: public protocol documentation (control flags), not decompiled code.
- Test of bit roundtrip through serialization; workspace tests and clippy are green.

## 2026-12-21 · M5: sprite layer order and item animation spec

- Clean-room report on item-use animation: `useStyle` styles, frames 1–4, hand positions, rotation formulas, timings, layer order. The spec is supplemented (docs/specs/player_sprites.md).
- An architectural bug was uncovered and fixed: `build_sprite_vertices` grouped by texture via BTreeMap and lost layer order between different textures. Now the batch goes in contiguous runs in sprite order (adjacent identical textures merge).
- The held item is now drawn UNDER the front arm (the original's default `BehindFrontArm`), not over it.
- Verified: screenshot 45 draw calls vs 42, diff only in the hand/arm area; batching tests `sprite_batches_keep_layer_order`, `the_held_item_sits_under_the_front_arm`; workspace tests and clippy are green.

## 2026-12-21 · M5: sprite rotation and item-use poses

- `EntitySprite.rotation` and `pivot`: the quad rotates around a world point; UV math extracted into the shared `sprite_uvs`.
- `ItemAnimation` (phase, aim, shoot) in player_sprites: frames 1–4 by style, hand positions from the frame 0–4 table, item rotation by the swing formula or by aim.
- App stores `item_animation`/`item_animation_max`/`item_aim`, starts the animation on shooting and decrements it in the tick; the `--item-animation <phase>` flag provides a pose capture for checking.
- Verified: screenshot with `--item-animation 1.0` (45 draw calls, diff only in the arm/item area 41×39); tests of swing, shot and rotation; `cargo test --workspace` and clippy are green.

**Swing pose when mining**

- A pickaxe hit starts the swing animation (`item_animation_shoot = false`, duration `MINE_INTERVAL`), so the arm and item go through frames 1→2→3, as in the original (the pickaxe uses useStyle Swing).
- Client tests and clippy are green; the frame math of the swing is covered by `swing_poses_run_through_frames_one_to_three`.

## 2026-12-21 · M4/M5/M6: projectile type, sync and sprites

- `ProjectileType` (Generic, Arrow, EyeLaser, Feather, Stinger, WaterSphere, Skull) and a `kind` field on `Projectile`; `ProjectileSpawn.kind` in the protocol; client, server and hazards pass the type.
- Ranged-attack hazards got types: the archer's arrow, the caster's water sphere, Harpy's feather, Hornet's stinger.
- `projectile_sprites`: mapping to Terraria textures (Projectile_1/83/38/55/27/270), rotation by velocity with a +90° correction, frames by rows; `SpriteKey::Projectile`.
- `docs/specs/projectiles.md` saved from the clean-room report (id tables, draw rules, sync fields, unconfirmed).
- Verified: test `projectile_kinds_roundtrip`, `ProjectileSpawn` roundtrip with kind, mapping/rotation/frame tests; screenshot with `--spawn-projectile 1` (46 draw calls, diff in the projectile area); `cargo test --workspace` and clippy are green.

## 2026-12-21 · M4/M5: boss projectile types and their sprites

- `ProjectileType` extended with 17 types (DeathLaser, CursedFlame, Bomb, QueenStinger, SharknadoBolt, RegalGel, ThornBall, GolemBeam, PhantasmalEye, PrismaticBolt, Fireball, IceSpike, MartianLaser, Cannonball, FrostShard, PineNeedle, FlamingScythe); `from_id` covers 0..=23.
- In 24 boss branches of the server AI the projectile type is chosen once per branch (`let shot = ...`) and passed to `push_hazard_typed`; the `_` branch stays `Generic`.
- `projectile_sprites` knows the textures of the new types (Projectile_100/96/102/719/385/926/277/259/452/873/467/961/449/240/349/345/329).
- Verified: id roundtrip 0..=23, screenshot with `--spawn-projectile 2` (laser 2×60, 46 draw calls, diff 60×14), `cargo test --workspace` and clippy are green.
- Limitation: one representative texture per boss branch (different attacks of one branch are not distinguished); the hazard hitbox does not equal the sprite size.

**Player eyelid blinking**

- EyeBlink layer (`Player_0_15`) added after the eyes; the frame is chosen by a deterministic `blink_frame` cycle (a short blink once every 4 seconds). The exact frame durations are still being checked against the reference.
- `sprites_for`/`player_sprites` accept `ticks` for time-based animation.
- Verified: test `the_eyes_blink_briefly`, screenshot 46 draw calls (+1 eyelid sheet), client tests and workspace-clippy are green.

**Shoulder sleeves and exact blink timings**

- Clean-room refinement (per the 1.4.6 reference; not checked line-by-line for 1.4.6.2): the back shoulder (cell 1,1) is drawn without offset; the front one (0,1) has "raw" position −5·dir compensated by origin, so the effective shift is 0. Order: item → front arm → front shoulder.
- Back sleeves (0_4, 0_6) were added before the torso and front ones (0_8, 0_13, 0_6) after the front arm.
- Blinking refined to the confirmed 240-tick cycle: open 234, half-closed 2, closed 2, half-closed 2. Debuff blinking (storm, damage, blindness) is not implemented.
- Verified: tests `shoulder_sleeves_wrap_the_arms`, updated blink and arm tests; screenshot 51 draw calls (+5 sleeve layers) with 0 differing pixels (for the default shirt the sleeves are transparent); workspace tests and clippy are green.

**Strained blinking and hold styles in the spec**

- `blink_frame(ticks, strained)`: under debuffs (On Fire, Poisoned) a 120-tick cycle — closed for the first 20, otherwise half-closed; the normal 240 cycle unchanged. `player_sprites` derives the flag from the player's buffs.
- A hold section was added to the spec: holdStyle frames 1–7 and a note that composite arms and offsets depend on the item; prototype items have no holdStyle data, so hold poses are not implemented.
- Verified: updated blink test (normal and strained cycle), screenshot 51 draw calls and 0 differing pixels (the normal state did not change), workspace tests and clippy are green.

**Hold poses and PlayerLook**

- `PlayerLook` (held, animation, ticks, strained, hold_style) replaced the growing parameter list of `sprites_for`; `hold_frame`/`hold_style` implement hold poses (HoldFront/HoldHeavy/HoldGuitar → frame 3, HoldUp → 2, HoldGolfClub → 0, HoldRadio → 11). The prototype item table only knows the torch so far.
- An active item-use animation takes priority over the hold pose.
- `--selected-slot` flag for captures.
- Verified: test `hold_styles_change_the_pose`; a screenshot with the torch selected differs from the bow in the player and in the HUD (51 draw calls); workspace tests and clippy are green.

**Boss attack frames**

- `Npc::attacking()` is true for charging eyes (Eye of Cthulhu, Retinazer, Spazmatism).
- `npc_sprites::attack_frame`: frame range 3–5 at 7 ticks per frame from the confirmed semantics table; outside an attack the normal animation remains.
- Verified: tests `the_eye_attacks_while_charging` and `attack_frames_stay_inside_their_range`, screenshot after 400 ticks (51 draw calls), workspace tests and clippy are green.

**Collision-free movement for NPCs**

- `Npc::with_no_collision()`/`no_collision()`: `move_x`, `move_y` and gravity skip the tile check; needed for ghosts and worm-like burrowers.
- Test `a_no_collision_npc_passes_through_walls` (a ghost passes through a wall, a regular walker turns around); clippy green.

## 2026-12-21 · M4: Wraith (hovering through blocks)

- `Npc::wraith` (24×40 preliminary, 160 HP, defense 16, damage 65, KB resist 0.30) and `Ai::Wraith`: chases the target up to 120 px/s, hovers 2 tiles above the found surface, position clamped to the world.
- `NpcType::Wraith = 97`, sheet NPC_82 (frame 26×50, 4 frames), server night table. Hardmode is not modeled in the prototype, so spawn has no gate.
- A bug was found and fixed: `f32::signum(0.0) == 1.0` sent the ghost right to the edge of the world, where everything is considered solid.
- Giant Worm is not implemented yet: it needs a segment chain with a shared pool (the server worm system).
- Verified: `the_wraith_hovers_two_tiles_over_the_floor`, `the_wraith_chases_through_walls`, `a_no_collision_npc_passes_through_walls`, updated `night_spawns_night_enemies`; `cargo test --workspace` and clippy are green.

## 2026-12-21 · M4: Giant Worm in the segment system

- `NpcType::GiantWormHead/Body/Tail = 98/99/100` and constructors: 18×30 (preliminary), head 30 HP/damage 8, body 4/defense 4, tail 4/defense 6, no collision.
- `GameState::add_worm_chain(head, body, tail, ...)` generalizes the former `add_worm`: the last segment gets the tail type. `add_giant_worm` creates a head, five bodies and a tail.
- The head flies toward the target through blocks (`Ai::Flying` + no-collision), segments are dragged by `update_worms`, the health pool is shared. Underground spawn table: GiantWormHead, spawn is a chain.
- Sprite sheets NPC_10/11/12 added to the table.
- Verified: `a_giant_worm_spawns_with_a_tail_and_one_pool` (7 NPCs, one tail, damage to the tail reduces the shared pool), updated `underground_spawns_use_the_underground_table` and `night_spawns_night_enemies`; `cargo test --workspace` and clippy are green.

## 2026-12-21 · M4: Face Monster and shared fighter AI

- `FighterSpec` (speed, acceleration, jump, low jump) generalizes humanoid AI: `update_fighter` is shared by the skeleton and Face Monster, the AI variant keeps the caller's code.
- `Npc::face_monster` (18×44 preliminary, 70 HP, damage 25, defense 10, KB resist 0.60), `Ai::FaceMonster`, `NpcType::FaceMonster = 101`, sheet NPC_181 (34×66, 16 frames).
- Crimson is not modeled in the prototype, so it was added to the underground spawn table.
- Verified: `face_monster_chases_as_a_fighter`, the former skeleton tests (doors, jumps) pass through the shared AI; `cargo test --workspace` and clippy are green.
- Limitation: acceleration and hitbox are not officially confirmed.

## 2026-12-21 · M4: Antlion (stationary desert shooter)

- Clean-room spec docs/specs/npc_antlion.md: NPC 69, Antlion AI, 45 HP, damage 10, defense 6, KB resist 100%, Sand Ball every 200 ticks only upward with line of sight, spawn Desert during the day.
- `Npc::antlion` (36×40 by the head frame, official hitbox not confirmed), `Ai::Antlion { attack_timer, aiming }`, `NpcType::Antlion = 102`, sheet NPC_69 (36×40, frames 0–3, attack frame 4 not connected).
- `ProjectileType::SandBall = 24` (Projectile_31, 14×14); the server sends hazard 200 px/s with damage 10. The hazard has no gravity or conversion into a sand block yet.
- Spawn: DESERT_DAY.
- Verified: `antlion_shoots_sand_when_the_target_is_in_sight` (shoots; a wall blocks both line of sight and the shot), updated `desert_spawns_desert_enemies`; `cargo test --workspace` and clippy are green.

## 2026-12-21 · M4: Antlion, Sand Ball physics and exact hitbox

- The Antlion hitbox was fixed to the official 24×24; the head sprite is shifted 4 px up from the center (offset table in `npc_sprites`).
- Sand Ball: spawns from the hitbox center, speed 720 px/s, gravity 720 px/s², max fall 600 px/s, lifetime 5 s. `Hazard` got a `gravity` field; on collision with a tile the projectile places sand (tile 53) in a free cell and disappears.
- Verified: `a_sand_ball_arcs_down_and_leaves_sand` (after the arc sand is actually placed), `antlion_shoots_sand_when_the_target_is_in_sight`; `cargo test --workspace` and clippy are green.
- Limitations: ±15% damage variance, the exact "mouth" position and the Antlion body drawing are not implemented.

## 2026-12-21 · M5: multi-part NPC sprite (Antlion body)

- `npc_sprites::ExtraPart`/`extra_parts`: extra textures behind the main sprite; for the Antlion it is `AntlionBody` with offset (0, 26) from the hitbox center.
- `SpriteKey::Misc(stem)` for arbitrary textures `Images/<stem>.xnb`.
- `--spawn-npc <kind>` flag for capturing any NPC.
- Verified: screenshot with the Antlion — 53 draw calls (+2), diff exactly in the head (28×38) and body (36×28) regions; test `extra_parts_are_listed_per_type`; `cargo test --workspace` and clippy are green.
- Limitation: counter-rotation of the body (−0.3 × head rotation) is not implemented because the head does not rotate in our renderer yet.

**NPC rotation plumbing**

- `Npc.rotation` with `rotation()`/`set_rotation()`; the head sprite is drawn rotated around origin (18,28), the body with `rotation_factor = −0.3` around its center.
- `ExtraPart.rotation_factor` in the parts table.
- The Antlion head rotation formula is confirmed by the clean-room report: `atan2(ΔY, ΔX) + π/2` when the target is above, clamp ±0.8 rad, shot at an angle up to ±1.2 rad before clamping; implemented in `update_antlion`.
- Fixed per the report: the head is centered on the hitbox (the erroneous −4 offset removed), pivot (centerX, centerY+8), Antlion frames 0 at rest and 2→3→4 when moving (frame 4 is not an attack).
- Verified: Antlion test (rotation in range when the target is above, 0 when the target is below), parts table tests, client and entity tests, workspace-clippy are green.

## 2026-12-21 · M5: composite arm when drinking a potion

- `ItemAnimation.drink`: body frame 0, front arm rotation `dir·(−π/5 − (2π/5)·t)`, item by the hand formulas and position from the clean-room report; the front arm is drawn as a single rotated ArmSkin frame around the shoulder `(20−5·dir, 28)`.
- App starts the 17-tick drinking animation when using a consumable (`item_animation_drink`); a shot and a pickaxe hit reset it.
- The spec was updated with exact formulas: the constant rotation `π/10 − π/2` was a mistake — the angle goes linearly from −π/5 to −3π/5.
- Verified: `the_drink_hand_follows_the_composite_arm` (hand (−0.55, 7.85) at t=0; item +7.725/+3.925 from the hand), `cargo test --workspace` and clippy are green.
- Limitations: the front shoulder sleeve is not drawn in the drinking pose; the item is centered on the hand, not by the original's origin.

**Eating pose (EatFood)**

- `ItemAnimation.drink` replaced with `UsePose { Standard, Drink, Eat }`; `Eat` gives body frame 3, arm rotation `−π/2·dir`, atlas row by the stretch stage (Full→3/4→Quarter→None by progress) and hand length 10/8/6/4.
- Test `the_eat_pose_shortens_the_arm` (row stages, lengths, body frame, rotation); client tests and workspace-clippy are green.
- Limitation: the prototype has no food as a consumable, so the pose is only reachable through the mechanism, and the back composite arm and exact item offset (`W/2`, `H/2`) are not implemented.

## 2026-12-21 · M4: spiders climbing walls

- Clean-room spec docs/specs/npc_spiders.md: Wall Creeper (164/165, 80 HP, damage 30, defense 10) and Blood Crawler (239/240, 60 HP, 30, 8); Fighter AI on the ground, Spider AI on a wall.
- `Ai::Climber`: when there is a background wall at the NPC's center it sticks and moves toward the target without gravity (90 px/s), otherwise the shared fighter AI. `NpcType::WallCreeper = 103`, `BloodCrawler = 104`, sheets NPC_164/239, underground spawn table.
- Verified: `spider_stats_match_the_original`, `spiders_climb_walls_and_walk_without_them` (without walls it chases the target, with a wall it climbs up), updated `underground_spawns_use_the_underground_table`; workspace tests and clippy are green.
- Limitations: exact speeds and hitboxes are not confirmed.

**Spider wall texture**

- `Npc.climbing` (set by `Ai::Climber`) and `npc_sprites::wall_sprite`: when climbing, the client draws NPC_165 (Wall Creeper, 62×62) or NPC_240 (Blood Crawler, 68×68).
- Tests `wall_variants_are_listed` and checking `climbing` in `spiders_climb_walls_and_walk_without_them`; workspace tests and clippy are green.
- Limitation: in the original the wall variant is a separate NPC id with its own hitbox; here stats and hitbox are shared with the ground one.

**Back composite arm and arm layer separation**

- `layers()` now returns only body layers; `back_arm()` and `front_arm()` are extracted separately, assembly order: back arm → body → item → front arm.
- In the Eat pose the back arm is drawn as a single rotated `(5,row)` frame around pivot `(20 + 6·dir, 30)`, replacing the regular one.
- Verified: updated layer tests, screenshot unchanged (51 draw calls, 0 differing pixels), client tests and workspace-clippy are green.

**Man Eater: spec**

- Clean-room report saved in docs/specs/npc_man_eater.md (NPC 43, Plant AI, 110 HP, 34 damage, 10 defense, KB resist 100%, stem passive, limits 15.6/20.3 tiles, 5/2.5 s).
- Blockers removed by a second clean-room report: acceleration 126 px/s² (+189 when moving away from the target), max 180 px/s, limit 250/325 px with a 5/2.5 s cycle, stem of `Chain4` in 28 px steps, hitbox 30×30, frames 0→1→2→1.
- Implemented: `Npc::man_eater`, `Ai::Plant { anchor, timer }` (no gravity or collision), client sheet NPC_43 with ping-pong animation and a stem of Chain4 segments under the head. Test `the_man_eater_reaches_through_walls_within_its_anchor`.
- Verified by screenshot: `--spawn-npc 105` gives 53 draw calls (+2: head and stem), diff localized at the plant.
- Supplemented: death when the anchor tile is destroyed (`the_man_eater_dies_with_its_anchor`) and spawn in the server underground table; `--spawn-npc` places the NPC on the surface so plants take root.
- Not implemented: the exact head origin offset (1 px).

## 2026-12-21 · M4: Devourer

- Clean-room spec docs/specs/npc_devourer.md: Terraria NPC 7/8/9, shared pool 100 HP, head/body/tail damage 31/16/13, defense 2/6/10, 10–14 segments, Worm AI through blocks.
- `NpcType::DevourerHead/Body/Tail = 106/107/108` with constructors (hitboxes by visible content, preliminary), `GameState::add_devourer` (head, nine bodies, tail) and shared dispatch of segment spawns; sheets NPC_7/8/9; underground table.
- Verified: `a_devourer_spawns_as_a_chain_with_a_tail` (11 NPCs, one tail), updated underground spawn roster; workspace tests and clippy are green.

## 2026-12-21 · M4: Eater of Souls

- Clean-room spec docs/specs/npc_eater_of_souls.md: Terraria NPC 6, Flying AI, 40 HP, damage 22, defense 8, KB resist 50%, hitbox 30×30, no gravity but collides with blocks; variants −11/−12 and Crimera.
- `Npc::eater_of_souls`, `NpcType::EaterOfSouls = 109`, sheet NPC_6 (2 frames), underground spawn table; `Ai::Flying` (direct chase).
- Verified: `the_eater_of_souls_chases_but_cannot_pass_walls` (moves toward the target but does not pass through a wall), updated underground spawn roster; workspace tests and clippy are green.
- Limitations: circling/lunge and exact accelerations are not implemented (not official), variants and Crimera are not added.

## 2026-12-21 · M4: World Feeder

- Clean-room spec docs/specs/npc_world_feeder.md: Terraria NPC 98/99/100, shared pool 500 HP, damage 70/55/40, defense 36/40/44, 22–27 segments, Hardmode Corruption.
- `NpcType::WorldFeederHead/Body/Tail = 110/111/112`, `GameState::add_world_feeder` (head, 23 bodies, tail), `MAX_WORM_SEGMENTS` cap raised to 26, server spawn from the underground table, sheets NPC_98/99/100.
- Verified: `a_world_feeder_spawns_as_a_long_chain` (25 NPCs, one tail), updated underground spawn roster; workspace tests and clippy are green.

## 2026-12-21 · M4: Corruptor and Vile Spit

- Clean-room spec docs/specs/npc_corruptor.md: Terraria NPC 94, Flying AI, 230 HP, damage 60, defense 32, KB resist 45%, hitbox 44×44; Vile Spit is NPC 112 (not a projectile), 420 px/s, damage 65, Weak debuff 5%.
- `Npc::corruptor`, `Ai::Corruptor { attack_timer, aiming }` (shoots with line of sight every 3 s, a hit resets the timer), `NpcType::Corruptor = 113`, sheet NPC_94, underground spawn table.
- `SpriteKey` added to `ProjectileSprite.texture`, so Vile Spit is drawn from NPC sheet 112 (`ProjectileType::VileSpit = 25`); the server sends hazard 420 px/s, damage 65.
- Verified: `the_corruptor_spits_only_with_line_of_sight` (spits; a wall blocks), workspace tests and clippy are green.
- Limitations: the Weak debuff is not implemented (the buff model has no damage weakening), afterimage and exact speeds are not implemented.

## 2026-12-21 · M4: Mother Slime and Baby Slime

- Clean-room spec docs/specs/npc_mother_slime.md: NPC 16/‑5, Slime AI, 90/30 HP, damage 20/13, defense 7/4; on death the Mother spawns 1–3 Baby.
- `Npc::mother_slime`/`baby_slime`, `NpcType::MotherSlime = 114`, `BabySlime = 115`, sheets NPC_16 (44×34) and NPC_1 (32×26, there is no separate Baby asset), the Mother is in the underground table.
- Server death hook: 1–3 Baby Slime with offsets −20/0/+20 px, deterministic from spawn_rng.
- Verified: `a_mother_slime_sheds_baby_slimes_on_death`, updated underground spawn roster; workspace tests and clippy are green.
- Limitations: exact offsets/distribution of the children, inheritance and official hitboxes are not confirmed.

## 2026-12-21 · M4: Piranha (swimming AI)

- Clean-room spec docs/specs/npc_piranha.md: NPC 58, Swimming AI, 30 HP, damage 25, defense 2; in water it swims toward the player in a zigzag, out of water it thrashes; Cavern/Jungle pools.
- `Npc::piranha`, `Ai::Swimmer { timer }`, `NpcType::Piranha = 116`, sheet NPC_58 (6 frames), underground spawn table.
- Water check: the tile at the NPC's center has water; in water the speed is 90 px/s (undocumented), on land gravity and hopping.
- Verified: `the_piranha_swims_in_water_and_falls_on_land`, updated underground spawn roster; workspace tests and clippy are green.
- Limitations: the original's exact water check, hitbox and speed are not confirmed.

## 2026-12-21 · M4: Bone Serpent

- Clean-room spec docs/specs/npc_bone_serpent.md: Terraria NPC 39/40/41, shared pool 300 HP, damage 36/20/16, defense 12/18/18, 14–20 segments, Worm AI through blocks, Underworld.
- `Npc::bone_serpent_head/body/tail`, `NpcType::BoneSerpentHead/Body/Tail = 117/118/119`, `GameState::add_bone_serpent` (head, 15 bodies, tail), server spawn, sheets NPC_39/40/41.
- Verified: `a_bone_serpent_spawns_as_a_chain_with_a_tail` (17 NPCs, one tail), updated underground spawn roster; workspace tests and clippy are green.
- Limitations: segment hitboxes are not published, the immunity set needs rechecking.

**Sand Ball hitbox**

- The `SandBall` hazard got a 10×10 hitbox (sprite 14×14) instead of the shared 12×12, per the Antlion spec.
- Verified: `a_sand_ball_arcs_down_and_leaves_sand` passes, workspace-clippy clean.

## 2026-12-21 · M4: Crimera

- Clean-room spec docs/specs/npc_crimera.md: NPC 173, Flying AI, 40 HP, damage 22, defense 8, KB resist 50%, hitbox 30×30; variants −22/−23; the only difference from the Eater of Souls is Expert acceleration (0.02 vs 0.035).
- `Npc::crimera`, `NpcType::Crimera = 120`, sheet NPC_173 (42×80, 2 frames), underground spawn table; `Ai::Flying`.
- Verified: `crimera_stats_match_the_original`, updated underground spawn roster; workspace tests and clippy are green.
- Limitations: Little/Big variants are not added (the NPC model has no scale).

## 2026-12-21 · M4: Lost Girl → Nymph (NPC transformation)

- Clean-room spec docs/specs/npc_nymph.md: NPC 195 → 196, Lost Girl stands still (250 HP, defense 30), on damage, a close target with LOS (<200 px) or movement it turns into the Nymph (300 HP, damage 35, defense 16, fighter 120 px/s).
- `Npc::transform(kind)`: changes the type on the fly while preserving position, velocity, net_id, direction and current HP; `Ai::LostGirl` and `Ai::Nymph`, `NpcType::LostGirl = 121`, `Nymph = 122`, sheets NPC_195/196, underground spawn.
- Verified: `the_lost_girl_reveals_the_nymph` (a distant target does not change the form, a close one transforms it, HP stays 250 out of 300); workspace tests and clippy are green.
- Limitations: hitboxes 20×42 are preliminary, the visual transformation effect and the loss of Confused immunity are not confirmed.

## 2026-12-21 · M4: Giant Tortoise and Ice Tortoise

- Clean-room spec docs/specs/npc_tortoise.md: NPC 153/154, Tortoise AI, 470/400 HP, damage 80/55, defense 30/28, hitbox 46×32; cycle retract 0.5 s → lunge 1.5 s → recovery, cooldown 6.67/1.33/0.61 s by distance and visibility, a hit cancels the lunge.
- `Ai::Tortoise(TortoisePhase)` with Walk/Retract/Charge/Recover states; `Npc::giant_tortoise`/`ice_tortoise`, `NpcType::GiantTortoise = 123`, `IceTortoise = 124`, sheets NPC_153/154, underground table.
- Verified: `the_tortoise_leaps_at_the_target` (lunge speed >200 px/s after the cooldown); workspace tests and clippy are green.
- Limitations: double defense/damage during the lunge, mid-air correction and water are not implemented; speeds are undocumented.

## 2026-12-21 · M4: Mimic

- Clean-room spec docs/specs/npc_mimic.md: NPC 85, Mimic AI, 500 HP, damage 80, defense 30, KB resist 70%, hitbox 24×24; disguise and active form are one NPC, reveal by proximity ±100 px, damage or movement; jumps alternate (−4/−8 px/tick).
- `Npc::mimic`, `Ai::Mimic { revealed, jumps, timer }`, `NpcType::Mimic = 125`, sheet NPC_85 (18 frames), underground spawn table.
- `Npc::frame_override()`: the disguise draws the Gold Chest frame (6), a jump draws 7–11; App uses it instead of the regular animation.
- Verified: `the_mimic_disguises_then_jumps` (a distant target does not reveal it, a close one reveals it and it jumps); workspace tests and clippy are green.
- Limitations: chest variants by height and biome mimics are not implemented.

## 2026-12-21 · M4: Jellyfish

- Clean-room spec docs/specs/npc_jellyfish.md: NPC 63/64/103, Jellyfish AI, 34/70/120 HP, damage 25/30/80, defense 4/6/30, hitbox 26×26; in water a lunge toward the player at 420 px/s (Green 540), out of water gravity; Expert+ electrification.
- `Npc::blue_jellyfish`/`green_jellyfish`, `Ai::Jellyfish { drift, vertical }`, `NpcType::BlueJellyfish = 126`, `GreenJellyfish = 127`, sheets NPC_63/103, underground spawn table.
- Verified: `the_jellyfish_bursts_in_water_and_falls_on_land` (falls without water, swims toward the target in a flooded world); workspace tests and clippy are green.
- Limitations: electrification, emitted light, wandering without a target and Pink Jellyfish are not implemented.

## 2026-12-21 · M4: Fire Imp and Burning Sphere

- Clean-room spec docs/specs/npc_fire_imp.md: Terraria NPC 24 (not 62), Caster AI, 70 HP, damage 30, defense 16, hitbox 18×40; teleport after 150 ticks, then every 650 (250 after a hit), a volley of three spheres with windups of 120/100/100 ticks.
- Burning Sphere is NPC 25, not a projectile: NPC_25 16×16, 300 px/s, damage 30, On Fire 1/3 for 7 s, passes through blocks.
- `Npc::fire_imp`, `Ai::FireImp { teleport, shots, windup }`, `NpcType::FireImp = 128`, `ProjectileType::BurningSphere = 26`, sheets NPC_24/25, underground spawn table.
- Verified: `the_fire_imp_teleports_and_casts` (the teleport shifts the NPC, ≥3 spheres released); workspace tests and clippy are green.
- Limitations: sphere light, the exact teleport point check and animation timings are not implemented/confirmed.

## 2026-12-21 · M4: Shark

- Clean-room spec docs/specs/npc_shark.md: NPC 65, Swimming AI, 300 HP, damage 40, defense 2, KB resist 30%; chases only a player in water, spawn in Ocean.
- `Npc::shark`, `NpcType::Shark = 129`, sheet NPC_65 (120×48, 4 frames), underground spawn table; swim speed 150 px/s vs 90 for other swimmers.
- Verified: `the_shark_swims_faster_than_a_piranha` (in the same time the shark travels farther) and stats; workspace tests and clippy are green.
- Limitations: hitbox 100×36 is preliminary, exact Swimming AI numbers, frame timing and minimum water depth are not confirmed; Orca is not added.

## 2026-12-21 · M4: Giant Bat and Giant Flying Fox

- Clean-room spec docs/specs/npc_giant_bat.md: NPC 93/152, Bat AI, 100/220 HP, damage 45/80, defense 16/24; Giant Bat in Cavern (Hardmode), Flying Fox in the night Jungle.
- `Npc::giant_bat`/`giant_flying_fox` on the shared `Ai::Bat`, `NpcType::GiantBat = 130`, `GiantFlyingFox = 131`, sheets NPC_93/152 (4 frames), Giant Bat in the underground table.
- Verified: `giant_bat_stats_match_the_original`; workspace tests and clippy are green.
- Limitations: hitboxes are preliminary, debuffs (Confused, Feral Bite) are not implemented, Flying Fox has no spawn table entry.
## 2026-12-21 · M4: Lava Slime

- Clean-room spec docs/specs/npc_lava_slime.md: NPC 59, Slime AI, 50 HP, damage 15, defense 10, lava immunity; leaves lava on death only in Expert/Master (and Skyblock).
- `Npc::lava_slime`, `NpcType::LavaSlime = 132`, NPC_59 sheet (2 frames), underground spawn table.
- Verified: `lava_slime_stats_match_the_original`; workspace tests and clippy green.
- Limitations: lava on death is not implemented because difficulty modes are not modeled (Classic behavior without lava matches the model); lava immunity and hitbox are unconfirmed.

## 2026-12-21 · M5: map and minimap (first slice)

- Clean-room spec docs/specs/map.md: 1 cell = 1 tile, classification as in `.map`, reveal budget 1000 cells, palette from textures, portrait/overlay/hidden/fullscreen modes, frame 256×264; connection to the already finished `.map` codec.
- `map::MapState` in the client: reveals the visible area every tick with maximum light, classification liquid → block → wall → background; HUD draws a 70×45 tile panel (148×98 px) in the top-right corner.
- `minimap::cell_rgba` extracted as a shared color function.
- Verified: `reveal_records_classifications`, `reveal_stops_at_the_budget`, `explored_cells_keep_the_brightest_light`; screenshot with `--ticks 10` shows a filled panel; workspace tests and clippy green.
- Markers: player (yellow 3×3), regular NPCs (red 2×2), bosses (purple 2×2) over explored cells; a clean `map::window_rect` with the test `window_rects_stay_inside_the_window`. Screenshot: 21 differing pixels exactly inside the panel.
- Save/load: `MapState::to_map_file` and `merge_map_file` convert the live map to `.map` format and back (maximum light, foreign dimensions ignored); flags `--map-in`/`--map-out` write the file on window close and after screenshot ticks.
- Verified: `map_files_roundtrip_through_the_save_format`; real cycle — saving 5252 bytes with `--ticks 10`, then loading with `--ticks 0`: the minimap panel matches (24 differing pixels out of 14504 — only player/NPC/boss markers).
- Not implemented: palette from textures, fullscreen mode/zoom.

## 2026-12-21 · M5: fullscreen map with zoom and pan

- `map_open`, `map_zoom` (2–24 px/tile), `map_pan`: M opens/closes, Escape closes, +/− zoom, arrows pan; while the map is open, player input is disabled.
- `full_map()` draws only the visible tile window with the player marker in the center; flag `--map-open` for captures.
- Verified: screenshot with the map open covers the entire 1280×720 area (51 draw calls, UI pass); workspace tests and clippy green.

## 2026-12-21 · M4: Medusa and petrification

- Clean-room spec docs/specs/npc_medusa.md: NPC 480, 400 HP, damage 30, defense 20, KB resist 85%; 20-tick windup → 3 s gaze window (4 s at HP<1/3), applying Stoned at distance <700 px, ±45° cone, mutual gaze and line of sight; duration 60+remaining ticks, damage 20.
- `Ai::Medusa { phase, timer, cooldown, gaze }`, `Npc::take_gaze()`, `NpcType::Medusa = 133`, NPC_480 sheet (25 frames), underground spawn table.
- `BuffKind::Stoned` (id 4) blocks player input (gravity persists); the server applies the debuff to the nearest player looking at Medusa, the single client does the same.
- Verified: `medusa_petrifies_a_target_in_front`, `stoned_blocks_movement`; workspace tests and clippy green.
- Limitations: player gaze approximated by direction, fall damage under Stoned is not boosted, player stone appearance is not implemented.

## 2026-12-21 · M5: map palette from block textures

- `MapCell.tile_type` (block id), `map::Palette` (color/miss cache) and `map::average_color` (average color of opaque pixels of an RGBA texture).
- The client lazily loads `Images/Tiles_<id>.xnb` for visible cells at 4 colors per tick and darkens by map light; walls still retain the classification color.
- Verified: `average_color_ignores_transparent_pixels`, `the_palette_caches_colors_and_misses`; screenshot with `--ticks 60` shows changed minimap panel colors (region 140×24); workspace tests and clippy green.

**Wall palette on the map**

- Separate cache `wall_palette`: walls load `Images/Wall_<id>.xnb`, blocks — `Tiles_<id>`; `MapCell::is_wall` distinguishes them.
- Verified: `walls_are_distinguished_from_blocks`; surface screenshot unchanged (no walls in the visible area), workspace tests and clippy green.

## 2026-12-21 · M4: Wyvern

- Clean-room spec docs/specs/npc_wyvern.md: Terraria NPC 87/89/92, shared pool 4000 HP, damage 80/40, defense 10/20, 15 segments (head, legs, bodies, tail), Worm AI in Space only in Hardmode.
- `Npc::wyvern_head/body/tail`, `NpcType::WyvernHead/Body/Tail = 134/135/136`, `GameState::add_wyvern` (head, 13 bodies, tail), server spawn, NPC_87/89/92 sheets.
- Verified: `a_wyvern_spawns_as_a_chain_with_a_tail` (15 NPCs, one tail), updated underground spawn roster; workspace tests and clippy green.
- Limitations: "legs" and body variants are not modeled (the chain uses one body type), hitboxes and Worm AI constants are unconfirmed.

## 2026-12-22 · M4: Goblin Sorcerer and Chaos Ball

- Clean-room spec docs/specs/npc_goblin_sorcerer.md: Terraria NPC 29, Caster AI, 40 HP, damage 20, defense 2, hitbox 18×38; teleport 2.5/10.83 s (250 ticks after a hit), volley of three Chaos Balls; in the invasion ~every ninth goblin.
- Chaos Ball is NPC 30, not a projectile: NPC_30 16×16, 364 px/s, damage 20, passes through blocks.
- `Ai::FireImp` renamed to `Ai::Caster` (shared Caster AI), `Npc::goblin_sorcerer`, `NpcType::GoblinSorcerer = 138`, `ProjectileType::ChaosBall = 27`, NPC_29/30 sheets, goblin invasion roster expanded.
- Verified: `the_goblin_sorcerer_casts_three_chaos_balls` (≥3 balls over 12 s); workspace tests and clippy green.
- Limitations: timings from 1.4.5.x not re-verified, Chaos Ball light not implemented.

## 2026-12-22 · M5: screen-space texture sprite pass and minimap frame

- The renderer got `ui_sprites: &[EntitySprite]` (screen-space textures, under the HUD): a separate pass with a UI camera, batching through the shared `build_sprite_vertices`.
- `MinimapFrame` is loaded from `Images/UI/Minimap/Default/MinimapFrame.xnb` and drawn at half scale around the 56×54 tile minimap window; the frame's inner area (16,24,224,216) is an accepted approximation.
- Verified: screenshot with `--ticks 10` gives 52 draw calls (+1 frame sheet) and a diff exactly in the minimap area; workspace tests and clippy green.

## 2026-12-22 · M4: Clown and Happy Bomb

- Clown (original NPC 109): `NpcType::Clown = 139`, fighter-AI with a throw timer (`Ai::Clown`), 800 HP, damage 60, defense 25, KB resist 0.80; hitbox 58×98 from visible content (original not published).
- `ProjectileType::HappyBomb = 28` (original projectile 75): arc flight with gravity, explodes on tile collision, on fuse, or on touching a player; the explosion hits all players in a 128×128 square (8×8 tiles) for 120.
- Clown added to Blood Moon spawn; texture entries NPC_109 (84×126, 12 frames) and Projectile_75 (22×30).
- Spec: docs/specs/npc_clown.md.
- Verified: `the_clown_throws_bombs_on_a_timer` (0 thrown in first second, then ≥2 bombs), `clippy --workspace --all-targets -- -D warnings` clean.
- Limitations: bomb bounces not implemented; no Chattering Teeth Bomb; explosion does not hit NPCs.

## 2026-12-22 · M4: Dark Caster and Water Sphere check

- Dark Caster was already implemented earlier; the missing spec docs/specs/npc_dark_caster.md was added.
- Water Sphere: speed 180 → 360 px/s (22.5 tiles/s), texture Projectile_27 (Water Bolt) → NPC_33 (this is "projectile NPC" 33, not a projectile); docs/specs/projectiles.md updated.
- The Blood Moon test now allows Clown (id 139) in the spawn table.
- Verified: workspace tests without the client green, client library tests green, clippy green. The full workspace run is blocked by the running game (exe busy) — not a code error.
- Limitations: caster teleport simplified (no 41×41 square, Dungeon Brick Wall check, and 3×4 platform); timings unconfirmed.

## 2026-12-22 · M4: caster teleport model

- `try_teleport` rewritten according to the confirmed model: iterate over a 41×41 tile square around the target in deterministically shuffled order (SplitMix64 from NPC state), minimum 4 tiles from the target, free 3×4 platform above a solid support, lava ban directly above the support, requirement of a Dungeon wall (id 7–9/17–19).
- The fixed 12-tile teleport constant was removed.
- Tests: `the_dark_caster_casts_three_times_then_blinks` rewritten for a Dungeon world (floor + walls) with square, distance, and support checks; new `the_dark_caster_does_not_blink_outside_the_dungeon`.
- Verified: terka-entities 106+36+… tests green; workspace tests without the client and client library tests green; clippy green. The full workspace run is still blocked by the running game (exe busy).
- Limitations: no 20-tick player position prediction, no actuator check, wall variant unconfirmed.

## 2026-12-22 · M4: Necromancer and Shadow Beam

- Necromancer (original NPC 283): `NpcType::Necromancer = 140`, 18×40, 300 HP, damage 50, defense 18, KB resist 0.45; `Ai::Necromancer` with teleport on spawn and every 7.5 s, 5 beams (1.67 s, then 0.83 s), pattern reset on hit with 50% chance.
- `ProjectileType::ShadowBeam = 29` (original projectile 290): hazard 4×4, damage 60, 600 px/s, axis-aligned ricochet off solid tiles, applies `BuffKind::Slow` (id 5; player speed halved).
- Spawn: Necromancer added to the underground roster (Hardmode/Plantera gating not modeled yet).
- Spec: docs/specs/npc_necromancer.md; projectile added to docs/specs/projectiles.md.
- Verified: `the_necromancer_blinks_then_fires_five_beams`, `the_slow_debuff_halves_move_speed`, server `a_necromancer_casts_a_shadow_beam` and `a_shadow_beam_ricochets_off_walls`; workspace tests without the client and client library green; clippy green. The full workspace run is blocked by the running game (exe busy).
- Limitations: no player position prediction, no actuator/unsafe-wall check; the beam bounce count is limited only by lifetime.

## 2026-12-22 · M4: Hoplite and Javelin

- Hoplite (original NPC 481): `NpcType::Hoplite = 141`, 18×40, 70 HP, damage 22, defense 10, KB resist 0.60; `Ai::Hoplite` with a stop and 100-tick throw animation (Javelin at tick 50), range 400 px with line of sight, 0.5 s stun on hit.
- `ProjectileType::Javelin = 30` (original projectile 508): hazard 4×4, damage 18, 480 px/s, spread ±16 px; the 18/36 damage conflict is noted in the spec.
- Spawn: Hoplite added to the underground roster (Marble Cave not modeled).
- Spec: docs/specs/npc_hoplite.md; projectile added to docs/specs/projectiles.md.
- Verified: `the_hoplite_throws_a_javelin_only_in_range`, server `a_hoplite_throws_a_javelin`; workspace tests without the client and client library green; clippy green.
- Limitations: Javelin gravity and piercing not implemented; damage 18 unconfirmed.

## 2026-12-22 · Check: full workspace after closing the game

- The game window is closed, the exe is free: `cargo test --workspace` fully green (all crates and targets, including the client bin), `cargo clippy --workspace --all-targets -- -D warnings` clean. The check previously deferred due to the running game is closed.

## 2026-12-22 · M4: Granite Elemental

- Granite Elemental (original NPC 483): `NpcType::GraniteElemental = 142`, 20×30, 40 HP, damage 24, defense 8, KB resist 0.40; `Ai::GraniteElemental { wander }` — hovering without gravity, smooth pursuit (120 px/s + 0.3·distance, smoothing 1/50 per tick), tile bounce ×−0.8 with 0.5 s of wandering.
- `Anim` extended with `walk_end` and `flying` fields; the elemental animates frames 0–11 at 5 ticks each regardless of on_ground (frame 12 is unused, 13–21 is the shield).
- The Expert/Master shield (1/6 on hit, 120 ticks of invulnerability) is not implemented: difficulty modes are not modeled, in Classic it does not activate.
- Spawn: added to the underground roster (Granite Cave and the one-instance limit not modeled).
- Spec: docs/specs/npc_granite_elemental.md.
- Verified: `the_granite_elemental_floats_toward_its_target`, npc_sprites tests; full `cargo test --workspace` green; clippy green.

## 2026-12-22 · M4: Cursed Skull

- Cursed Skull (original NPC 34): `NpcType::CursedSkull = 143`, 26×28, 40 HP, damage 35, defense 6, KB resist 0.80; `Ai::CursedSkull { timer, dashing }` — flight through blocks without gravity, orbit (2 s) and dash (0.6 s) phases, drift toward the target beyond 400 px; kept within world bounds.
- `BuffKind::Cursed` (id 6) added; contact applies it with 1/3 chance for 4 s. Item use blocking is not wired yet (there is no separate item-use entry in the engine).
- Spawn: added to the underground roster.
- Spec: docs/specs/npc_cursed_skull.md.
- Verified: `the_cursed_skull_dashes_through_blocks` (crosses a wall), full `cargo test --workspace` green, clippy green.
- Limitations: AI numbers and phase timings are not published (hypotheses), hitbox unconfirmed, Cursed effect not implemented.

## 2026-12-22 · M4: Cursed effect

- `Player::can_use_items()` returns false while `BuffKind::Cursed` is active; the client blocks the left button (shooting, mining, placing/using items) and right-button block placement, leaving movement, doors, chests, and wiring. There is no server validation.
- Verified: `cursed_blocks_item_use`; full `cargo test --workspace` green; clippy green.

## 2026-12-22 · M4: Ice Elemental and Frost Blast

- Ice Elemental (original NPC 169): `NpcType::IceElemental = 144`, 22×54, 200 HP, damage 55, defense 20, KB resist 0.40; `Ai::IceElemental` — hovering 3 tiles above the ground, pursuit 80 px/s (acceleration 240), shooting when the target is within 600 px and in line of sight.
- `ProjectileType::FrostBlast = 31` (original projectile 128): hazard 12×12, damage 90, 240 px/s, no gravity, stops on tiles, 1/3 chance of Frostburn for 6 s.
- `BuffKind::Frostburn` (id 7): damage −3 HP/s (like On Fire, exact rate unconfirmed).
- Spawn: added to `SNOW_NIGHT` (Hardmode not modeled).
- Spec: docs/specs/npc_ice_elemental.md; projectile added to docs/specs/projectiles.md.
- Verified: `the_ice_elemental_hovers_and_shoots`, server `an_ice_elemental_casts_a_frost_blast`, full `cargo test --workspace` green, clippy green.
- Limitations: hitboxes/speed/lifetime unconfirmed, pierce not implemented, shooting and animation timings hypothetical.

## 2026-12-22 · M4: Pigron

- Pigron (original NPC 170/171/180): `NpcType::PigronCorruption/PigronHallow/PigronCrimson = 145/146/147`, 90×66, 210 HP, damage 70, defense 16, KB resist 0.50; shared `Ai::Pigron { phasing, blocked }` — flight toward the target with smoothing, wall bounce, phasing through blocks after 1.5 s without line of sight (held while the body intersects a block).
- Spawn: three variants in the underground roster (ice biome and Corruption/Crimson/Hallow not modeled).
- The underground spawn test was updated with current roster ids (140–143, 145–147): the static list lagged behind the table.
- Spec: docs/specs/npc_pigron.md.
- Verified: `the_pigron_phases_through_blocks`, `underground_spawns_use_the_underground_table`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox not published (90×66 is an upper bound), phase timings unconfirmed, visual transparency not reproduced.

## 2026-12-22 · M4: Paladin and Paladin's Hammer

- Paladin (original NPC 290): `NpcType::Paladin = 148`, 34×62, 5000 HP, damage 100, defense 50, KB resist 1.0; `Ai::Paladin` — fighter walking with jumps, stops and throws a hammer when the target is within 600 px and in line of sight (interval 2 s).
- `ProjectileType::PaladinsHammer = 32` (original projectile 300): hazard 38×38, damage 120, 300 px/s, no gravity (passes through blocks), 4 s lifetime.
- Spawn: Paladin in the underground roster (post-Plantera gating not modeled); the id list in the spawn test was updated.
- Spec: docs/specs/npc_paladin.md; projectile added to docs/specs/projectiles.md.
- Verified: `the_paladin_throws_hammers`, server `a_paladin_throws_its_hammer`, full `cargo test --workspace` green, clippy green.
- Limitations: hammer timings, speed, gravity, and lifetime unconfirmed; the 34×62 hitbox conflicts with data about passing through 3-tile corridors; 12-frame semantics unconfirmed.

## 2026-12-22 · M4: Bone Lee

- Bone Lee (original NPC 287): `NpcType::BoneLee = 149`, 40×48, 1000 HP, damage 90, defense 42, KB resist 0.70; `Ai::BoneLee { jump_timer }` via the shared `update_fighter` with the `BONE_LEE_FIGHTER` spec (120 px/s vs the usual 60, skeleton jumps, door opening).
- Spawn: underground roster (post-Plantera gating not modeled); the id list in the spawn test was updated.
- Spec: docs/specs/npc_bone_lee.md.
- Verified: `bone_lee_is_a_fast_fighter` (>150 px in 2 s), full `cargo test --workspace` green, clippy green.
- Limitations: exact speed/acceleration/jump not published; the 40×48 hitbox is preliminary; 16-frame semantics unconfirmed.

## 2026-12-22 · M4: Giant Shelly

- Giant Shelly (original NPC 496/497): `NpcType::GiantShelly/GiantShellyOrange = 150/151`, 40×30, 50 HP, damage 16, defense 12, KB resist 0.25.
- `Ai::GiantShelly { phase }` on the shared `TortoisePhase`: Walk → Retract (1 s) → Charge (1.5 s) → Recover (1 s); cooldowns 6.67/2.22/1.33 s by distance and line of sight. While rolling, defense 24 and damage 24, otherwise 12/16; damage cancels rolling.
- `frame_override` returns rotation frames 5–10 while rolling; walking animates frames 0–3 (`Anim::bounded` added).
- Spawn: both variants in the underground roster (Crawdad/Shelly/Salamander exclusivity not modeled); the id list in the spawn test was updated.
- Spec: docs/specs/npc_giant_shelly.md.
- Verified: `the_giant_shelly_rolls_at_the_target` (rolling gives defense 24 and damage 24, a hit resets it), full `cargo test --workspace` green, clippy green.
- Limitations: frame speeds and timings are undocumented, hitbox not published, 4–11 frame semantics partly hypothetical.

## 2026-12-22 · M4: Diabolist and Inferno Bolt

- Diabolist (original NPC 285/286): `NpcType::DiabolistRed/DiabolistWhite = 152/153`, 18×40; Red 200 HP / damage 50 / def 12 / KB 0.30, White 250 HP / damage 60 / def 10 / KB 0.35.
- `Ai::Diabolist { attack_timer, shots, teleport_timer }`: teleport on spawn and every 6.67 s (shared caster point search, renamed to `DUNGEON_CASTER_TELEPORT_MIN`), 3 bolts with 1.67 s windup; a hit zeroes the teleport timer and volley.
- `ProjectileType::InfernoBolt = 33` (original projectile 291): hazard 12×12, damage 80, 300 px/s, through blocks, On Fire! 8 s, 2.5 s lifetime; surrogate sprite Projectile_295 (the hostile texture is transparent).
- Spawn: both variants in the underground roster (Hardmode/post-Plantera not modeled); the id list in the spawn test was updated.
- Spec: docs/specs/npc_diabolist.md; projectile added to docs/specs/projectiles.md.
- Verified: `the_diabolist_blinks_and_casts_three_bolts`, server `a_diabolist_casts_an_inferno_bolt`, full `cargo test --workspace` green, clippy green.
- Limitations: Inferno Blast (292) is not created, speed/lifetime unconfirmed, 3-frame semantics unconfirmed.

## 2026-12-22 · M4: Angry Bones

- Angry Bones (original NPC 31/294/295/296): `NpcType::AngryBones/BigAngryBones/BigMuscleBones/BigHelmetBones = 154–157`, shared `Ai::Skeleton` (fighter with jumps and doors), 18×40 hitbox per skeleton convention.
- Stats: 31 → 80/26/8/20%; 294 → 70/34/6/10%; 295 → 70/28/12/30%; 296 → 120/24/14/40%.
- Spawn: four variants in the underground roster; the id list in the spawn test was updated.
- Spec: docs/specs/npc_angry_bones.md.
- Verified: `the_angry_bones_family_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: Short Bones (−13) and Big Boned (−14) are not implemented (negative ids and sprite scale), hitbox and timings unconfirmed.

## 2026-12-22 · M4: Desert Spirit and Desert Spirit's Curse

- Desert Spirit (original NPC 533): `NpcType::DesertSpirit = 158`, 18×40, 220 HP, damage 40, defense 20, KB resist 1.0.
- `Ai::DesertSpirit { attack_timer, shots, teleport_timer }`: teleport on spawn and every 6 s, 5 curses (4 s windup, then 0.5 s), 2/3 interrupt chance on hit.
- `try_teleport`/`teleport_spot` parameterized with the `require_dungeon_wall` flag (true for Dungeon casters, false for Desert Spirit; arguments grouped under the clippy limit).
- `ProjectileType::DesertCurse = 34` (original projectile 596): hazard 20×20, 180 px/s, homing at the nearest player, through blocks, no direct damage; after 3 s it explodes and deals 60 within a 40 px radius.
- Spawn: underground roster (desert/Corruption/Crimson not modeled); the id list in the spawn test was updated.
- Spec: docs/specs/npc_desert_spirit.md; projectile added to docs/specs/projectiles.md.
- Verified: `the_desert_spirit_blinks_and_casts_curses`, server `a_desert_spirit_casts_a_curse`, full `cargo test --workspace` green, clippy green.
- Limitations: hitboxes, explosion radius, speed, and gravity unconfirmed; curse frame grid unconfirmed.

## 2026-12-22 · M4: Lamia

- Lamia (original NPC 528/529): `NpcType::LamiaLight/LamiaDark = 159/160`, 24×44, 350 HP, damage 52, defense 28, KB resist 0.65.
- `Ai::Lamia { jump_timer }` with a separate `update_lamia`: fighter walking 180 px/s (acceleration 252), jumping over obstacles and **without opening doors** (in the original Lamia does not open doors).
- Spawn: both variants in the underground roster (Underground Desert and Hardmode not modeled); the id list in the spawn test was updated.
- Client: `NPC_528/529` (frame 50×62, idle 0 / walk 1–7 / air 8), `Anim::walking` added.
- Spec: docs/specs/npc_lamia.md.
- Verified: `the_lamia_variants_match_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: gravity and jump constants are shared with the project (not 0.3 px/tick²), sprite offset not checked.

## 2026-12-22 · M4: Ghoul

- Ghoul (original NPC 524–527): `NpcType::Ghoul/VileGhoul/TaintedGhoul/DreamerGhoul = 161–164`, 30×48, stats 180/50/26, 250/60/30, 220/64/32, 300/54/32; shared `Ai::Skeleton`.
- Variant contact debuffs: Cursed Inferno 7 s, Ichor 7 s, Confused 14 s.
- `BuffKind::CursedInferno` (id 8, damage −3/s), `BuffKind::Ichor` (id 9, effect not implemented yet), `BuffKind::Confused` (id 10, horizontal control inversion in `Player::update`).
- Spawn: four variants in the underground roster (biomes not modeled); the id list in the spawn test was updated.
- Spec: docs/specs/npc_ghoul.md.
- Verified: `the_ghoul_variants_match_the_original`, `confused_reverses_horizontal_input`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox not published, Ichor effect not implemented, door opening and spawn weights unconfirmed.

## 2026-12-22 · M4: Meteor Head

- Meteor Head (original NPC 23): `NpcType::MeteorHead = 165`, 22×22 (datamined, unconfirmed), 26 HP, damage 40, defense 6, KB resist 0.60; `no_collision = true` + shared `Ai::Flying` (flies through blocks).
- Contact On Fire! with 1/3 chance for 7 s (deterministic `SplitMix64`).
- Spawn: underground roster (meteor biome not modeled); the id list in the spawn test was updated.
- Sprite: `NPC_23` (26×28, 2 flame flicker frames).
- Spec: docs/specs/npc_meteor_head.md.
- Verified: `the_meteor_head_flies_through_blocks`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox unconfirmed, AI speeds unknown, fire trail not implemented.

## 2026-12-22 · M4: Mummy

- Mummy (original NPC 78/79/80/630): `NpcType::Mummy/DarkMummy/LightMummy/BloodMummy = 166–169`, 18×40, stats 130/50/16, 180/60/18, 200/55/18, 180/60/18; shared `Ai::Skeleton`.
- Contact debuffs: Slow 1/8 (15 s); Silenced 1/5 + Darkness 1/4 (two rolls); Confused 1/14 (5 s). `damage_player` reworked to a shared `SplitMix64` roll.
- `BuffKind::Silenced` (id 11) and `Darkness` (id 12) added (effects not wired yet).
- Spawn: four variants in the underground roster; the id list in the spawn test was updated.
- Spec: docs/specs/npc_mummy.md.
- Verified: `the_mummy_variants_match_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: speed/acceleration shared, Dark/Blood ×1.5 not implemented, Silenced/Darkness effects not implemented.

## 2026-12-22 · M4: Ice Golem and Frost Beam

- Ice Golem (original NPC 243): `NpcType::IceGolem = 170`, 60×126, 4000 HP, damage 60, defense 32, KB resist 0.95; `Ai::IceGolem` — fighter with jumps and doors, stops on the ground to shoot when the target is within 700 px and in line of sight; cooldown 0.5 + 15·(HP/max HP) s (linear approximation).
- `ProjectileType::FrostBeam = 35` (original projectile 257): hazard 8×8, damage 64, 600 px/s, stops on tiles, Chilled 45 s; 20% chance of Frozen for 1 s.
- `BuffKind::Chilled` (id 13) halves speed, `Frozen` (id 14) blocks control.
- Spawn: added to `SNOW_NIGHT` (Hardmode/Blizzard not modeled).
- Spec: docs/specs/npc_ice_golem.md; projectile added to docs/specs/projectiles.md.
- Verified: `the_ice_golem_fires_frost_beams`, server `an_ice_golem_fires_a_frost_beam`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox and Frost Beam parameters unconfirmed, Blizzard and the one-golem limit not modeled.

## 2026-12-22 · M4: Crawdad

- Crawdad (original NPC 494/495): `NpcType::Crawdad/CrawdadBlue = 171/172`, 28×22, 50 HP, damage 28, defense 6, KB resist 0.
- `Ai::Crawdad { jump_timer, claw_timer }`: fighter walking 90 px/s + 20-tick claw attack at melee range and on the ground (stands still); damage ×1.5 for the first 5 ticks, then 52 (×1.875).
- Spawn: both variants in the underground roster (triple exclusivity not modeled); the id list in the spawn test was updated.
- Sprites: `NPC_494`/`NPC_495` (8 frames), walk 0–4.
- Spec: docs/specs/npc_crawdad.md.
- Verified: `the_crawdad_claw_boosts_contact_damage`, full `cargo test --workspace` green, clippy green.
- Limitations: claw hitbox enlargement and the "below surface/at night" condition are not implemented.

## 2026-12-22 · M4: Sand Poacher

- Sand Poacher (original NPC 530/531): `NpcType::SandPoacher = 173`, 60×40, 320 HP, damage 66, defense 24, KB resist 0.50; `Ai::Climber` (shared with spiders) — climbing walls, walking without walls.
- Client: ground texture `NPC_530` (64×46, 5 frames) and wall `NPC_531` (58×80, 4 frames) via `wall_sprite`; semantics as with Wall Creeper/Blood Crawler (one species, two ids in the original).
- `BuffKind::AcidVenom` (id 15): contact applies 100% for 4 s, damage −4 HP/s (approximation).
- Spawn: underground roster (Hardmode/Underground Desert not modeled); the id list in the spawn test was updated.
- Spec: docs/specs/npc_sand_poacher.md.
- Verified: `the_sand_poacher_poisons_on_contact`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox and spawn weights unconfirmed, exact Acid Venom DPS unconfirmed.

## 2026-12-22 · M4: Sand Elemental and Ancient Storm

- Sand Elemental (original NPC 541): `NpcType::SandElemental = 174`, 30×76, 5000 HP, damage 40, defense 30, KB resist 0.95; `Ai::SandElemental` — flight toward the target with smoothing, speed 100 + 150·(1 − HP/max), tile collision and bounce.
- `ProjectileType::AncientStorm = 36` (original projectile 657): hazard 10×10, damage 60, stationary, 5 s lifetime, sprite 60×60. An attack every 4 s creates 3 tornadoes around the player with random spread.
- Spawn: added to `DESERT_DAY`/`DESERT_NIGHT` (Hardmode and Sandstorm not modeled).
- Spec: docs/specs/npc_sand_elemental.md; projectile added to docs/specs/projectiles.md.
- Verified: `the_sand_elemental_flies_and_summons_storms`, server `a_sand_elemental_summons_ancient_storms`, full `cargo test --workspace` green, clippy green.
- Limitations: timings and range unconfirmed, tornado damage is one-shot (i-frames not modeled), Mark (658) not reproduced.

## 2026-12-22 · M4: Ragged Caster and Lost Soul

- Ragged Caster (original NPC 281/282): `NpcType::RaggedCaster/RaggedCasterOpenCoat = 175/176`, 18×40, 400/450 HP, damage 40/35, defense 20/28, KB resist 0.40/0.50.
- `Ai::RaggedCaster { attack_timer, shots, teleport_timer }`: first teleport after 0.67 s, then every 9 s; 9 Lost Souls per cycle (volleys of 3, intervals 0.33/1.0 s, first windup 1.67 s); hit → 2.33 s cooldown and shooting stops.
- `ProjectileType::LostSoul = 37` (original projectile 293): hazard 12×12, damage 80, 200 px/s, homing (shared code with Desert Curse), through blocks, 2.5 s, Blackout 4 s; visuals from Glow_293 (54×108 × 7).
- `BuffKind::Blackout` (id 16): type and timer, lighting effect not wired.
- Spawn: both variants in the underground roster; the id list in the spawn test was updated.
- Spec: docs/specs/npc_ragged_caster.md; projectile added to docs/specs/projectiles.md.
- Verified: `the_ragged_caster_fires_nine_lost_souls`, server `a_ragged_caster_casts_lost_souls`, full `cargo test --workspace` green, clippy green.
- Limitations: Lost Soul speed not published, Blackout not implemented, the contradiction about the spawn wall is unresolved.

## 2026-12-22 · M4: Skeleton Commando and rocket

- Skeleton Commando (original NPC 293): `NpcType::SkeletonCommando = 177`, 18×40, 400 HP, damage 60, defense 28, KB resist 0.60; fighter walking, on the ground stops and shoots when the target is within 700 px and in line of sight (cooldown 1.5 s, first shot after 0.75 s, hit → 1.25 s).
- `ProjectileType::Rocket = 38` (original projectile 303): hazard 14×14, 720 px/s, collides with tiles, no gravity; the 128×128 explosion deals 120 to all players in the area. Damage accepted as 120 (wiki), IL number 60 noted in the spec.
- Spawn: underground roster (post-Plantera not modeled); the id list in the spawn test was updated.
- Spec: docs/specs/npc_skeleton_commando.md; projectile added to docs/specs/projectiles.md.
- Verified: `the_skeleton_commando_fires_rockets`, server `a_skeleton_commando_fires_a_rocket`, full `cargo test --workspace` green, clippy green.
- Limitations: rocket damage conflict, On Fire is not applied, a direct hit does not create an explosion.

## 2026-12-22 · M4: Skeleton Sniper

- Skeleton Sniper (original NPC 291): `NpcType::SkeletonSniper = 178`, 18×40, 400 HP, damage 60, defense 28, KB resist 0.60.
- Movement extracted into the shared `update_marksman` (Commando and Sniper): fighter walking, stops and shoots on the ground when the target is within radius and line of sight.
- `Ai::SkeletonSniper`: first shot after 1.67 s, cycle 3.33 s, a hit resets to 2.17 s.
- `ProjectileType::SniperBullet = 39` (original projectile 302): hazard 4×4, damage 200, 5280 px/s, no gravity; tile collision is computed with 8 substeps per tick (analog of extraUpdates) so it does not fly through thin walls.
- Clarified: the Commando rocket damage conflict (120 vs 60) is explained by a ×2 multiplier for hostile projectiles in Classic; the Commando spec was updated.
- Spawn: underground roster; the id list in the spawn test was updated.
- Spec: docs/specs/npc_skeleton_sniper.md; projectile added to docs/specs/projectiles.md.
- Verified: `the_skeleton_sniper_fires`, server `a_skeleton_sniper_fires_a_bullet`, full `cargo test --workspace` green, clippy green.
- Limitations: NPC frame semantics not confirmed frame-by-frame, timings for 1.4.6.2 not separately re-verified.

## 2026-12-22 · M4: Tactical Skeleton

- Tactical Skeleton (original NPC 292): `NpcType::TacticalSkeleton = 179`, 18×40, 400 HP, damage 60, defense 28, KB resist 0.60.
- `Ai::TacticalSkeleton { jump_timer, attack_timer, aiming }` via the shared `update_marksman`: first fan after 1 s, cycle 2 s, a hit resets to 1.5 s.
- `ProjectileType::DeadeyeBullet = 40` (original projectile 180): fan of 4 projectiles at angles ±0.15/±0.05 rad, 900 px/s, damage 100, 4×4, no gravity, 1.5 s lifetime.
- Spawn: underground roster; the id list in the spawn test was updated.
- Spec: docs/specs/npc_tactical_skeleton.md; projectile added to docs/specs/projectiles.md.
- Verified: `the_tactical_skeleton_fires`, server `a_tactical_skeleton_fires_a_fan` (≥4 bullets), full `cargo test --workspace` green, clippy green.
- Limitations: NPC hitbox not published, fan angles and bullet speed not published (hypotheses).

## 2026-12-22 · M4: Antlion Charger

- Antlion Charger (original NPC 580/508): `NpcType::AntlionCharger/GiantAntlionCharger = 180/181`; 62×28, 80 HP, damage 25, defense 10, KB 0.50 and 80×36, 110 HP, damage 38, defense 16, KB 0.60.
- The shared fighter without door opening was extracted into `update_ground_fighter(spec)` (renamed from `update_lamia`); Lamia and Charger use different `FighterSpec` (`LAMIA_FIGHTER`, `CHARGER_FIGHTER`).
- `Ai::AntlionCharger { jump_timer }`: acceleration 252 px/s² to 120 px/s, jumping over obstacles, no doors.
- Spawn: both variants in the underground roster; the id list in the spawn test was updated.
- Sprites: `NPC_580`/`NPC_508`, 6 frames.
- Spec: docs/specs/npc_antlion_charger.md.
- Verified: `the_antlion_charger_variants_match_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: hitboxes and charge constants unconfirmed, the overspeed bug is not reproduced, Sandstorm spawn not modeled.

## 2026-12-22 · M4: Salamander

- Salamander (original NPC 498–506): `NpcType::Salamander = 182`, 24×44, 65 HP, damage 18, defense 10, KB resist 0.55. The nine original variants differ only in palette, so the project has one type with texture NPC_498 (its internal id space is separate).
- `Ai::Salamander { jump_timer, attack_timer, fired }`: walking via `update_ground_fighter` (no doors); when the target is <190 px and in line of sight, a 70-tick cycle starts, one shot at tick 35.
- `ProjectileType::PoisonSpit = 41` (original projectile 572): hazard 10×10, 420 px/s, damage 14, no gravity, collides with tiles, 2/3 chance of Poisoned for 3 s. The original texture is fully transparent (drawn with dust) — the client uses the same, the projectile is invisible.
- Spawn: underground roster.
- NPC sprite: `NPC_498` (11 frames; walk 0–7, air 10).
- Spec: docs/specs/npc_salamander.md.
- Verified: `the_salamander_spits_at_close_targets`, full `cargo test --workspace` green, clippy green.
- Limitations: the 8 palette variants are not separate types, spit frames and dust are not reproduced.

## 2026-12-22 · M4: Giant Cursed Skull

- Giant Cursed Skull (original NPC 289): `NpcType::GiantCursedSkull = 183`, 44×44 (original hitbox), 400 HP, damage 60, defense 20, KB resist 0.80, `no_collision`.
- `Ai::CursedSkull` extended with an `attack_timer` field; the Shadowflames shot every 2 s is exposed by `take_ranged_attack` only for Giant Cursed Skull (the type is checked before borrowing the AI).
- `ProjectileType::Shadowflame = 42` (original projectile 299): hazard 6×6, damage 50, 900 px/s, through blocks, applies Cursed for 4 s. The original texture is transparent, the visual is invisible.
- Spawn: underground roster; the id list in the spawn test was updated. Sprite: `NPC_289` (52×64, 6 frames).
- Spec: docs/specs/npc_giant_cursed_skull.md; projectile added to docs/specs/projectiles.md.
- Verified: `the_giant_cursed_skull_casts_shadowflames`, server `a_giant_cursed_skull_casts_shadowflames`, full `cargo test --workspace` green, clippy green.
- Limitations: AI timings and projectile parameters unconfirmed, palette frames/Glow_289/Extra_289 unconfirmed, pierce not reproduced.

## 2026-12-22 · M4: Basilisk

- Basilisk (original NPC 532): `NpcType::Basilisk = 184`, 32×31 (original hitbox), 270 HP, damage 65, defense 34, KB resist 0.70.
- AI: reused `Ai::AntlionCharger` (charging ground fighter without doors) with `CHARGER_FIGHTER`; project constants, not the original's.
- Spawn: underground roster (Hardmode not modeled); the id list in the spawn test was updated.
- Sprite: `NPC_532` (80×40, 8 frames).
- Spec: docs/specs/npc_basilisk.md.
- Verified: `the_basilisk_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: charge constants unconfirmed, doors undocumented, frame semantics unchecked.

## 2026-12-22 · M4: Dune Splicer

- Dune Splicer (original NPC 510/511/512): `NpcType::DuneSplicerHead/Body/Tail = 185/186/187`; head 46×24, 500 HP, damage 58, defense 18, KB resist 1.0; body 50×18, damage 54, defense 28; tail 46×18, damage 50, defense 34. Hitboxes from visible content (not published).
- `GameState::add_dune_splicer`: a "head + 16 bodies + tail" chain (18 segments) via the shared `add_worm_chain` with a single HP pool.
- Spawn: `DuneSplicerHead` in the underground roster, the dispatcher creates the chain; the id list in the spawn test was updated.
- Sprites: `NPC_510/511/512`, frame 50×24, 2 frames.
- Spec: docs/specs/npc_dune_splicer.md.
- Verified: `the_dune_splicer_segments_match_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: hitboxes not published, Worm AI constants and storm bonus unconfirmed, sheet frame splitting inferred from alpha.

## 2026-12-22 · M4: Antlion Swarmer

- Antlion Swarmer (original NPC 581/509): `NpcType::AntlionSwarmer/GiantAntlionSwarmer = 188/189`; 70×36, 60 HP, damage 29, defense 8, KB 0.50 and 100×52, 90 HP, damage 34, defense 12, KB 0.70. Hitboxes from visible content (not published).
- AI: shared `Ai::Flying` (flight toward target, 80 px/s); Flying Fish AI not numerically confirmed.
- Spawn: both variants in the underground roster (biomes and Sandstorm not modeled); the id list in the spawn test was updated.
- Sprites: `NPC_581`/`NPC_509`, 9 frames.
- Spec: docs/specs/npc_antlion_swarmer.md.
- Verified: `the_antlion_swarmer_variants_match_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: hitboxes not published, AI constants unconfirmed, afterimage not reproduced.

## 2026-12-22 · M4: Tomb Crawler

- Tomb Crawler (original NPC 513/514/515): `NpcType::TombCrawlerHead/Body/Tail = 190/191/192`; head 26×28, 60 HP, damage 18, defense 0; body 26×20, damage 7, defense 12; tail 26×20, damage 7, defense 14; KB resist 1.0. Hitboxes from visible content (not published).
- `GameState::add_tomb_crawler`: a "head + 8 bodies + tail" chain (10 segments) via the shared `add_worm_chain`.
- Spawn: `TombCrawlerHead` in the underground roster; the id list in the spawn test was updated.
- Sprites: `NPC_513/514/515`, one frame each.
- Spec: docs/specs/npc_tomb_crawler.md.
- Verified: `the_tomb_crawler_segments_match_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: hitboxes not published, Worm AI constants and the one-specimen limit not modeled.

## 2026-12-22 · M4: Derpling

- Derpling (original NPC 177): `NpcType::Derpling = 193`, 66×62 (hitbox not published), 300 HP, damage 80, defense 26, KB resist 0.50.
- `Ai::Derpling { jump_timer }`: Herpling-like jumper — high jump (520 px/s) when touching the ground, air steering toward the target (120 px/s, acceleration 252), normal gravity and collision.
- Spawn: added to `JUNGLE_DAY` (Hardmode not modeled; in the original only surface jungle during the day).
- Sprite: `NPC_177` (76×76, 3 frames; bouncing animation 0/1/1–2).
- Spec: docs/specs/npc_derpling.md.
- Verified: `the_derpling_hops_toward_its_target` (jumps and moves toward the target), full `cargo test --workspace` green, clippy green.
- Limitations: hitbox not published, jump constants unconfirmed, 3-frame semantics unconfirmed.

## 2026-12-22 · M4: Hardmode gating

- `GameState` got the `hardmode` flag (default false) with `hardmode()`/`set_hardmode()`.
- `requires_hardmode(kind)` — first pass over the specs (Wraith, Ice Elemental/Golem, Pigron×3, Necromancer, Paladin, Bone Lee, Diabolist×2, Ragged Caster×2, Giant Cursed Skull, Skeleton Commando/Sniper, Tactical Skeleton, Basilisk, Dune Splicer, Desert Spirit, Lamia×2, Ghoul×4, Sand Poacher, Clown, Medusa, World Feeder, Mimic, Corruptor, Giant/Ice Tortoise, Wyvern, Giant Bat/Flying Fox, Derpling).
- `allowed_spawns(table)` filters the table until Hardmode (a table consisting only of Hardmode enemies is kept as is); `enemy_type()` picks from the filtered pool.
- Spec: docs/specs/hardmode_gating.md.
- Verified: `hardmode_gates_hardmode_enemies`, `underground_spawns_use_the_underground_table` (before Hardmode not a single Hardmode-only enemy spawns), full `cargo test --workspace` green, clippy green.
- Limitations: the switch is not tied to Wall of Flesh (API), the list is incomplete, biomes are still not modeled.

## 2026-12-22 · M4: Herpling

- Herpling (original NPC 174): `NpcType::Herpling = 194`, 52×26 (reference book 1.4.5.6, not officially published), 220 HP, damage 65, defense 26, KB resist 0.70.
- AI: reused `Ai::Derpling` (Herpling AI, style 41); jump constants simplified and shared with Derpling.
- Spawn: underground roster (Crimson not modeled); the id list in the spawn test was updated.
- Sprite: `NPC_174` (70×46, 5 frames; frame 4 only in Bestiary).
- Spec: docs/specs/npc_herpling.md.
- Verified: `the_herpling_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: exact Herpling jump constants not ported, hitbox not published.

## 2026-12-22 · M4: Moth

- Moth (original NPC 205): `NpcType::Moth = 195`, 78×64 (hitbox undocumented), 1000 HP, damage 70, defense 28, KB resist 0.60.
- AI: shared `Ai::Flying` (pursuit, 80 px/s); the original flies "very slowly", the number is not published.
- Spawn: underground roster (Underground Jungle and Hardmode not modeled); the id list in the spawn test was updated.
- Sprite: `NPC_205` (80×66, 3 wing-flap frames).
- Spec: docs/specs/npc_moth.md.
- Verified: `the_moth_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox and Flying AI parameters unconfirmed, frame semantics and spawn weight unconfirmed.

## 2026-12-22 · M4: Bee

- Bee/Small Bee (original NPC 210/211): `NpcType::Bee/SmallBee = 196/197`; 16×16, 20 HP, damage 20, defense 5 and 10×10, 10 HP, damage 15, defense 2; KB resist 0.50; shared `Ai::Flying`.
- Contact Poisoned not added: it is absent in Classic (only Expert/Master).
- Spawn: both variants in the underground roster (hives and Jungle not modeled); the id list in the spawn test was updated.
- Sprites: `NPC_210`/`NPC_211`, 4 frames each.
- Spec: docs/specs/npc_bee.md.
- Verified: `the_bee_variants_match_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: hitboxes and AI numbers unconfirmed, enemy attack and hive spawning not modeled.

## 2026-12-22 · M4: Black Recluse

- Black Recluse (original NPC 163/238): `NpcType::BlackRecluse = 198`, 50×20 (ground hitbox), 350 HP, damage 90, defense 40, KB resist 0.75; `Ai::Climber` (shared with spiders) with ground texture `NPC_163` and wall texture `NPC_238` via `wall_sprite`.
- Contact: 10% chance of Acid Venom (4 s).
- Spawn: underground roster (Spider Nest and Hardmode not modeled); the id list in the spawn test was updated.
- Spec: docs/specs/npc_black_recluse.md.
- Verified: `the_black_recluse_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: wall stats (damage 100, 36×36) not modeled, Web Spit (Expert) not implemented, Spider AI speeds unconfirmed.

## 2026-12-22 · M4: Jungle Creeper

- Jungle Creeper (original NPC 236/237): `NpcType::JungleCreeper = 199`, 50×20 (hitbox not public), 400 HP, damage 100, defense 28, KB resist 0.75; `Ai::Climber` with ground texture `NPC_236` and wall texture `NPC_237` via `wall_sprite`.
- Contact: 10% chance of Acid Venom (4 s).
- Spawn: underground roster (Underground Jungle and Hardmode not modeled); the id list in the spawn test was updated.
- Spec: docs/specs/npc_jungle_creeper.md.
- Verified: `the_jungle_creeper_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox not public, Web Spit (Expert) not implemented, AI speeds and frame semantics unconfirmed.

## 2026-12-22 · M4: Moss Hornet

- Moss Hornet (original NPC 176): `NpcType::MossHornet = 200`, 34×32, 220 HP, damage 70, defense 22, KB resist 0.50; AI reused `Ai::Hornet` (shared with Hornet).
- Server: the Hornet/Moss Hornet stinger flies as `ProjectileType::Stinger`; for Moss Hornet damage 60 (Hornet has 12), 1/3 chance to apply Poisoned for 10 s (clarification for the shared Stinger path).
- Spawn: underground roster (Underground Jungle and Hardmode not modeled); the id list in the spawn test was updated.
- Sprite: `NPC_176` (48×47, 2 frames).
- Spec: docs/specs/npc_moss_hornet.md.
- Verified: `the_moss_hornet_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: size variants not implemented, shooting timings and stinger speed unconfirmed.

## 2026-12-22 · M4: Angry Trapper

- Angry Trapper (original NPC 175): `NpcType::AngryTrapper = 201`, 40×40 (hitbox not published), 300 HP, damage 100, defense 30, KB resist 0.75; shared `Ai::Plant` (Plant AI).
- Plant AI range now depends on type: Angry Trapper 31.2/40.6 tiles (normal/extended) vs 15.6/20.3 for Man Eater.
- Client: `NPC_175` (3 frames, jaw ping-pong 0→1→2→1), stem `Chain14` (width 24) instead of the shared `Chain4`.
- Spawn: underground roster (Jungle and Hardmode not modeled); the id list in the spawn test was updated.
- Spec: docs/specs/npc_angry_trapper.md.
- Verified: `the_angry_trapper_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox not published, head rotation along the stem and exact frame timings unconfirmed.

## 2026-12-22 · M4: Arapaima

- Arapaima (original NPC 157): `NpcType::Arapaima = 202`, 60×24 (hitbox not published), 200 HP, damage 75, defense 30, KB resist 0; shared `Ai::Swimmer`.
- Spawn: underground roster (Jungle, Hardmode, and water bodies not modeled); the id list in the spawn test was updated.
- Sprite: `NPC_157` (84×28, 6 swimming frames).
- Spec: docs/specs/npc_arapaima.md.
- Verified: `the_arapaima_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox not published, Swimming AI parameters unconfirmed, water jump not implemented separately.

## 2026-12-22 · M4: Goldfish

- Goldfish (original NPC 55/57/465): `NpcType::Goldfish/CorruptGoldfish/ViciousGoldfish = 203/204/205`, 26×22 (hitboxes not published), 5 HP/0 damage, 100/30/6, 110/31/7; shared `Ai::Swimmer`.
- Walker (230) and Gold variants (592/593) not implemented; there is no Hallow variant in the original.
- Spawn: all three in the underground roster (water and biomes not modeled); the id list in the spawn test was updated.
- Sprites: `NPC_55/57/465` (38×28, 6 frames).
- Spec: docs/specs/npc_goldfish.md.
- Verified: `the_goldfish_variants_match_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: walker/gold variants not implemented, flop and rain conversion approximated by the shared Swimmer, hitboxes not published.

## 2026-12-22 · M4: Rune Wizard

- Rune Wizard (original NPC 172): `NpcType::RuneWizard = 206`, 34×56 (hitbox not published), 600 HP, damage 200, defense 30, KB resist 0.70.
- `Ai::RuneWizard { attack_timer, shots, teleport_timer }`: first teleport after 2.5 s, then every 10.83 s (shared caster point search without a dungeon-wall requirement), 6 Rune Blasts with 1.25 s windup; a hit interrupts and sets 3.33 s.
- `ProjectileType::RuneBlast = 43` (original projectile 129): hazard 14×14, damage 80, 300 px/s, through blocks, no debuff.
- Spawn: underground roster (Cavern depth and 1/400 rarity not modeled); the id list in the spawn test was updated.
- Sprites: `NPC_172` (40×70, 3 frames), `Projectile_129` (16×16).
- Spec: docs/specs/npc_rune_wizard.md; projectile added to docs/specs/projectiles.md.
- Verified: `the_rune_wizard_blinks_and_casts_six_blasts`, server `a_rune_wizard_casts_a_rune_blast`, full `cargo test --workspace` green, clippy green.
- Limitations: NPC hitbox, Rune Blast speed/lifetime/debuff, and frame semantics unconfirmed.

## 2026-12-22 · M4: Tim

- Tim (original NPC 45): `NpcType::Tim = 207`, 34×56 (hitbox not published), 200 HP, damage 20, defense 4, KB resist 0.40.
- `Ai::Tim { attack_timer, shots, teleport_timer }`: first teleport after 2.5 s, then every 10.83 s, 3 Chaos Balls with 1.67 s windup; a hit interrupts and sets 4.17 s.
- Server: Tim shoots the existing `ProjectileType::ChaosBall` (360 px/s, through blocks), damage 20.
- Spawn: underground roster (Cavern depth, 1/400 rarity, and Gem Robe boost not modeled); the id list in the spawn test was updated.
- Sprite: `NPC_45` (40×70, 3 frames; alpha silhouette shared with Rune Wizard).
- Spec: docs/specs/npc_tim.md.
- Verified: `tim_blinks_and_casts_three_chaos_balls`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox not published, Chaos Ball lifetime unconfirmed, frame semantics unconfirmed.

## 2026-12-22 · M4: Pufferfish

- Pufferfish (original NPC 688): `NpcType::Pufferfish = 208`, 32×16 (original hitbox), 5 HP, damage 0, defense 0, KB resist 0.50; shared `Ai::Swimmer`.
- Spawn: underground roster (Ocean and water not modeled); the id list in the spawn test was updated.
- Sprite: `NPC_688` (46×42, 6 frames: 0–3 swimming, 4–5 inflating).
- Spec: docs/specs/npc_pufferfish.md.
- Verified: `the_pufferfish_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: inflation/rising not implemented, frame semantics and spawn weights unconfirmed.

## 2026-12-22 · M4: Angler Fish

- Angler Fish (original NPC 102): `NpcType::AnglerFish = 209`, 38×24 (hitbox not published), 90 HP, damage 80, defense 22, KB resist 0; shared `Ai::Swimmer`.
- Contact: 1/5 chance to apply `BuffKind::Bleeding` (id 17) for 45 s.
- `BuffKind::Bleeding`: blocks natural regeneration (Regeneration and accessory regeneration) while active; verified by the test `bleeding_blocks_regeneration`.
- Spawn: underground roster (water, Cavern, and Jungle not modeled); the id list in the spawn test was updated.
- Sprite: `NPC_102` (48×28, 6 frames).
- Spec: docs/specs/npc_angler_fish.md.
- Verified: `the_angler_fish_matches_the_original`, `bleeding_blocks_regeneration`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox not published, speed relative to Piranha unconfirmed (shared Swimmer speed), frame timing unconfirmed.

## 2026-12-22 · M4: Pink Jellyfish

- Pink Jellyfish (original NPC 64): `NpcType::PinkJellyfish = 210`, 26×26 (original hitbox), 70 HP, damage 30, defense 6, KB resist 0; shared `Npc::jellyfish`/`Ai::Jellyfish`.
- Electrification (Expert+) not implemented (Classic is modeled); Pink has no contact debuff.
- Spawn: underground roster (Ocean and water not modeled); the id list in the spawn test was updated.
- Sprite: `NPC_64` (56×46, 7 frames: 0–3 swimming, 4–6 electrification).
- Spec: docs/specs/npc_pink_jellyfish.md.
- Verified: `the_pink_jellyfish_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: electrification/light not implemented, spawn weights unconfirmed, vertical duplication of texture rows unexplained.

## 2026-12-22 · M4: Fungo Fish

- Fungo Fish (original NPC 256): `NpcType::FungoFish = 211`, 26×26 (hitbox unconfirmed), 140 HP, damage 90, defense 20, KB resist 0; shared `Npc::jellyfish`/`Ai::Jellyfish`.
- Does not electrify (the only exception among jellyfish) — the project does not model electrification, so no separate code was needed.
- Spawn: underground roster (Glowing Mushroom biome and water not modeled); the id list in the spawn test was updated.
- Sprite: `NPC_256` (34×43, 4 pulsing frames).
- Spec: docs/specs/npc_fungo_fish.md.
- Verified: `the_fungo_fish_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox, dash speed, light, and spawn weights unconfirmed.

## 2026-12-22 · M4: Blood Jelly

- Blood Jelly (original NPC 242): `NpcType::BloodJelly = 212`, 26×26 (hitbox not published), 150 HP, damage 75, defense 20, KB resist 0; shared `Npc::jellyfish`/`Ai::Jellyfish`.
- Electrification not modeled (Classic); Monster Meat not added (item id not defined).
- Spawn: underground roster (Crimson and water not modeled); the id list in the spawn test was updated.
- Sprite: `NPC_242` (50×56, 7 frames: 0–3 pulsing, 4–6 electrification).
- Spec: docs/specs/npc_blood_jelly.md.
- Verified: `the_blood_jelly_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox, dash speed, light, and coin row unconfirmed.

## 2026-12-22 · M4: Orca

- Orca (original NPC 692): `NpcType::Orca = 213`, 120×44 (hitbox not published), 400 HP, damage 50, defense 20, KB resist 0.30; shared `Ai::Swimmer`.
- Spawn: underground roster (Ocean and water not modeled); the id list in the spawn test was updated. The note "Orca not added" in the Shark spec was updated.
- Sprite: `NPC_692` (136×62, 16 frames).
- Spec: docs/specs/npc_orca.md.
- Verified: `the_orca_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox not published, Swimming AI parameters undocumented, out-of-water behavior not described.

## 2026-12-22 · M4: Demon

- Demon (original NPC 62): `NpcType::Demon = 214`, 60×48 (hitbox not published), 120 HP, damage 32, defense 8, KB resist 0.20.
- `Ai::Demon { timer, attack_timer, aiming }`: Bat AI movement via the shared `update_bat`, volley when the target is within 700 px and in line of sight once every 3 s.
- `ProjectileType::DemonSickle = 44` (original projectile 44): 4 sickles at angles ±0.3/±0.1 rad, 300 px/s, damage 42, 1/3 chance of Darkness for 15 s, stops on blocks.
- Spawn: underground roster (Underworld not modeled); the id list in the spawn test was updated.
- Sprites: `NPC_62` (86×62, 5 frames), `Projectile_44` (48×48, rotation along velocity).
- Spec: docs/specs/npc_demon.md; projectile added to docs/specs/projectiles.md.
- Verified: `the_demon_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox, volley timings, and sickle parameters unconfirmed, Voodoo Demon not implemented.

## 2026-12-23 · M4: Voodoo Demon

- Voodoo Demon (original NPC 66): `NpcType::VoodooDemon = 215`, 60×48, 140 HP, damage 32, defense 8, KB resist 0.20; the same `Ai::Demon` (Bat AI + Demon Sickle volley) as Demon.
- Data taken from the Demon subagent report (the same research), no new research was required.
- Guide Voodoo Doll not added (item id not defined in the project); the Demon spec was updated.
- Spawn: underground roster; the id list in the spawn test was updated. Sprite: `NPC_66` (86×88, 5 frames).
- Verified: `the_voodoo_demon_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox not published, doll drop not implemented.

## 2026-12-23 · M4: Red Devil

- Red Devil (original NPC 156): `NpcType::RedDevil = 216`, 28×48 (reference book), 600 HP, damage 50, defense 40, KB resist 0.50.
- `Ai::RedDevil { timer, attack_timer, shots, aiming }`: Bat AI via the shared `update_bat`, volley of 5 tridents with interval 0.33 s and cycle 6 s after the volley.
- `ProjectileType::UnholyTrident = 45` (original projectile 115): hazard 16×16, 365 px/s, damage 160, no gravity, collides with tiles, 5 s lifetime.
- Spawn: underground roster; the id list in the spawn test was updated.
- Sprites: `NPC_156` (104×100, 5 frames), `Projectile_115` (48×48, rotation +45°).
- Spec: docs/specs/npc_red_devil.md; projectile added to docs/specs/projectiles.md.
- Verified: `the_red_devil_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: trident acceleration approximated by constant speed, timings not checked against captures.

## 2026-12-23 · M4: Hellbat

- Hellbat (original NPC 60): `NpcType::Hellbat = 217`, 22×18 (reference book), 46 HP, damage 35, defense 8, KB resist 0.20; shared `Ai::Bat`.
- Spawn: underground roster (Underworld not modeled); the id list in the spawn test was updated.
- Sprite: `NPC_60` (44×32, 5 frames; 0–3 used).
- Spec: docs/specs/npc_hellbat.md.
- Verified: `the_hellbat_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: exact Bat AI speeds not measured, hitbox offset not checked, banner chance unconfirmed.

## 2026-12-23 · M4: Spiked Jungle Slime

- Spiked Jungle Slime (original NPC 204): `NpcType::SpikedJungleSlime = 218`, 24×18 (original hitbox), 65 HP, damage 28, defense 8, KB resist 0.
- `Ai::SpikedSlime { jump_timer, attack_timer, aiming }`: movement via the shared `update_slime`, shooting when the target is <400 px, on the ground, and in line of sight; cooldown 65 ticks.
- `ProjectileType::JungleSpike = 46` (original projectile 176): hazard 6×6, 420 px/s, damage 26, collides with tiles; Poisoned 2/8 for 20 s, 3/8 for 5 s, otherwise nothing.
- Spawn: underground roster; the id list in the spawn test was updated. Sprites: `NPC_204` (2 frames), `Projectile_176` (10×20).
- Spec: docs/specs/npc_spiked_jungle_slime.md; projectile added to docs/specs/projectiles.md.
- Verified: `the_spiked_jungle_slime_shoots_spikes`, full `cargo test --workspace` green, clippy green.
- Limitations: spike gravity unconfirmed, Expert fan not implemented, frame semantics unconfirmed.

## 2026-12-23 · M4: Hardmode is enabled by defeating Wall of Flesh

- In the server tick when processing a dead NPC: if it is Wall of Flesh (NPC 50), `hardmode` becomes true. Previously the flag was set only via API.
- Test `killing_the_wall_of_flesh_enters_hardmode`: a dead boss is added to the world, a tick enables Hardmode.
- Spec docs/specs/hardmode_gating.md updated (the switch is tied to the boss).
- Verified: full `cargo test --workspace` green, clippy green.

## 2026-12-23 · M4: Lava Bat

- Lava Bat (original NPC 151): `NpcType::LavaBat = 219`, 22×18 (hitbox not published), 160 HP, damage 50, defense 16, KB resist 0.40; shared `Ai::Bat`.
- `requires_hardmode(LavaBat)` = true (the Hardmode enemy list was updated).
- Spawn: underground roster (Underworld not modeled); the id list in the spawn test was updated.
- Sprite: `NPC_151` (52×48, 4 frames).
- Spec: docs/specs/npc_lava_bat.md.
- Verified: `the_lava_bat_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox undocumented, KB resist interpretation not unified, the "after mechanical boss" condition not modeled.

## 2026-12-23 · M4: Ice Bat

- Ice Bat (original NPC 150): `NpcType::IceBat = 220`, 22×18 (hitbox not published), 30 HP, damage 18, defense 6, KB resist 0.20; shared `Ai::Bat`.
- Contact: 50% Chilled (15 s) and a separate 1/35 roll for Frozen (1 s).
- Spawn: underground roster (Snow biome not modeled); the id list in the spawn test was updated.
- Sprite: `NPC_150` (52×48, 4 frames; alpha matches Lava Bat).
- Spec: docs/specs/npc_ice_bat.md.
- Verified: `the_ice_bat_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox not published, exact spawn weight and light unconfirmed, frame semantics unproven.

## 2026-12-23 · M4: Jungle Bat

- Jungle Bat (original NPC 51): `NpcType::JungleBat = 221`, 22×18 (hitbox not published), 34 HP, damage 20, defense 4, KB resist 0.20; shared `Ai::Bat`.
- Feral Bite not added (Expert only; the project models Classic).
- Spawn: added to `JUNGLE_DAY` and `JUNGLE_NIGHT` (table lengths increased).
- Sprite: `NPC_51` (44×32, 5 frames; frame 4 unused).
- Spec: docs/specs/npc_jungle_bat.md.
- Verified: `the_jungle_bat_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox not published, spawn weights and animation rate unconfirmed.
## 2026-12-23 · M4: Spore Bat

- Spore Bat (original NPC 634): `NpcType::SporeBat = 222`, 22×18 (hitbox not published), 16 HP, damage 13, defense 2, KB resist 0.20; shared `Ai::Bat`.
- Feral Bite not added (Expert/Master only).
- Spawn: underground roster (Glowing Mushroom not modeled); the id list in the spawn test has been extended.
- Sprite: `NPC_634` (44×32, 5 frames; alpha does not match Cave/Jungle Bat).
- Spec: docs/specs/npc_spore_bat.md.
- Verified: `the_spore_bat_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox not published, light and spawn weights unconfirmed, frame timing not measured.

## 2026-12-23 · M4: Undead Miner

- Undead Miner (original NPC 44): `NpcType::UndeadMiner = 223`, 18×40 (hitbox not published), 70 HP, damage 22, defense 9, KB resist 0.50; shared `Ai::Skeleton`.
- Light from the Mining Helmet not implemented.
- Spawn: underground roster; the id list in the spawn test has been extended.
- Sprite: `NPC_44` (40×56, 15 frames).
- Spec: docs/specs/npc_undead_miner.md.
- Verified: `the_undead_miner_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox not published, speed/jump and frame timing unconfirmed, light not implemented.

## 2026-12-23 · M4: Werewolf

- Werewolf (original NPC 104): `NpcType::Werewolf = 224`, 38×52 (hitbox not published), 350 HP, damage 70, defense 38, KB resist 0.60; shared `Ai::Skeleton` (fighter with doors).
- Contact: 1/5 chance to inflict Bleeding (45 s); the match in `damage_player` is combined with Angler Fish.
- Spawn: added to `FOREST_NIGHT`, `requires_hardmode(Werewolf)` = true; moon phase not modeled.
- Sprite: `NPC_104` (40×56, 16 frames).
- Spec: docs/specs/npc_werewolf.md.
- Verified: `the_werewolf_matches_the_original`, full `cargo test --workspace` green (exit 0 per the log in the file), clippy green.
- Limitations: hitbox not published, acceleration/jump/lunge unconfirmed, full moon not modeled.

## 2026-12-23 · M4: Possessed Armor

- Possessed Armor (original NPC 140): `NpcType::PossessedArmor = 225`, 32×48 (hitbox not published), 260 HP, damage 55, defense 28, KB resist 0.60; shared `Ai::Skeleton` (fighter with doors).
- Spawn: added to `FOREST_NIGHT` and the underground roster, `requires_hardmode(PossessedArmor)` = true; the id list in the spawn test has been extended.
- Sprite: `NPC_140` (40×56, 15 frames).
- Spec: docs/specs/npc_possessed_armor.md.
- Verified: `the_possessed_armor_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox not published, per-NPC timings not measured separately, spawn weights not published.

## 2026-12-23 · M4: Armored Skeleton

- Armored Skeleton (original NPC 77): `NpcType::ArmoredSkeleton = 226`, 18×40 (skeleton convention), 260 HP, damage 40, defense 28, KB resist 0.60; shared `Ai::Skeleton`.
- Contact: 1/6 chance to inflict `BuffKind::BrokenArmor` (id 18) for 120 s; the effect is implemented in player damage calculation (defense halved).
- Spawn: underground roster, `requires_hardmode(ArmoredSkeleton)` = true; the id list in the spawn test has been extended.
- Sprite: `NPC_77` (40×56, 15 frames).
- Spec: docs/specs/npc_armored_skeleton.md.
- Verified: `the_armored_skeleton_matches_the_original`, `broken_armor_roundtrips`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox not published, door timings not published, Heavy Skeleton (−15) not implemented.

## 2026-12-23 · M4: Wandering Eye

- Wandering Eye (original NPC 133): `NpcType::WanderingEye = 227`, 46×32 (hitbox not published), 300 HP, damage 40, defense 20, KB resist 0.20; shared `Ai::Flying` (Demon Eye AI).
- Second form: `frame_override` returns frame 2 at life < 50% (second-form acceleration not implemented).
- Spawn: added to `FOREST_NIGHT`, `requires_hardmode(WanderingEye)` = true.
- Sprite: `NPC_133` (56×44, 4 frames: 0–1 first form, 2–3 mouth).
- Spec: docs/specs/npc_wandering_eye.md.
- Verified: `the_wandering_eye_matches_the_original` (including the form change), full `cargo test --workspace` green, clippy green.
- Limitations: hitbox and AI constants not published, second-form acceleration not implemented.

## 2026-12-23 · M4: Blood Squid

- Blood Squid (original NPC 619): `NpcType::BloodSquid = 228`, 40×60 (hitbox not public), 750 HP, damage 60, defense 16, KB resist 1.0.
- `Ai::BloodSquid { attack_timer, aiming }`: Flying AI via the shared `update_flying`, Blood Shot every 2 s when the target is within 25 tiles and in line of sight; a hit reduces the timer by 0.17 s.
- `ProjectileType::BloodShot = 47` (original projectile 811): hazard 12×12, 300 px/s, damage 70, collides with tiles.
- Spawn not added: in the original, Blood Squid does not spawn naturally (it is summoned by Dreadnautilus, which does not exist yet).
- Sprites: `NPC_619` (48×74, 6 frames), `Projectile_811` (72×72).
- Spec: docs/specs/npc_blood_squid.md; the projectile has been added to docs/specs/projectiles.md.
- Verified: `the_blood_squid_shoots_blood`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox and projectile parameters not public, frame semantics unconfirmed, Dreadnautilus not implemented.

## 2026-12-23 · M4: Blood Feeder

- Blood Feeder (original NPC 241): `NpcType::BloodFeeder = 229`, 32×24 (hitbox not public), 150 HP, damage 50, defense 20, KB resist 0; shared `Ai::Swimmer`.
- Spawn: underground roster, `requires_hardmode(BloodFeeder)` = true; the id list in the spawn test has been extended.
- Sprite: `NPC_241` (36×30, 6 frames; frames 0 and 2 are identical).
- Spec: docs/specs/npc_blood_feeder.md.
- Verified: `the_blood_feeder_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox not public, Swimming AI parameters unconfirmed, semantics of frames 4–5 unconfirmed.

## 2026-12-23 · M4: Nailhead

- Nailhead (original NPC 463): `NpcType::Nailhead = 230`, 18×40 (third-party source), 4000 HP, damage 100, defense 34, KB resist 0.90.
- `Ai::Nailhead { jump_timer, shots, attack_timer }`: slow fighter walking, on hit with a 1/3 chance queues 3–5 nails (SplitMix64 from id/position/life), a volley every 0.5 s.
- `ProjectileType::Nail = 48` (original projectile 498): hazard 6×6, 420 px/s, damage 30, collides with tiles, 3 s; 3 nails per volley with a spread of ±0.25 rad.
- Spawn: added to `SOLAR_ECLIPSE`, `requires_hardmode(Nailhead)` = true; sprites `NPC_463` (16 frames), `Projectile_498` (6×14).
- Spec: docs/specs/npc_nailhead.md; the projectile has been added to docs/specs/projectiles.md.
- Verified: `the_nailhead_shoots_nails_when_hit`, full `cargo test --workspace` green, clippy green.
- Limitations: hitboxes not published, nail speed and spread unconfirmed, gravity approximated.

## 2026-12-23 · M4: Psycho

- Psycho (original NPC 466): `NpcType::Psycho = 231`, 18×40, 550 HP, damage 70, defense 40, KB resist 0.50.
- AI: shared `Ai::AntlionCharger` via `update_ground_fighter` (no doors); stealth and a separate knife hitbox (+75% damage) not implemented.
- Spawn: added to `SOLAR_ECLIPSE`, `requires_hardmode(Psycho)` = true; the "single instance" limit not modeled.
- Sprite: `NPC_466` (64×46, 18 frames).
- Spec: docs/specs/npc_psycho.md.
- Verified: `the_psycho_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: stealth, the knife hitbox and exact AI constants are not implemented/unconfirmed.

## 2026-12-23 · M4: Reaper

- Reaper (original NPC 253): `NpcType::Reaper = 232`, 24×44 (third-party source), 700 HP, damage 80, defense 22, KB resist 0.40, `no_collision`.
- AI: shared `Ai::Wraith` (Hovering AI: hovers above blocks, passes through them); Wraith speed 120 px/s instead of the original 240 px/s for Reaper.
- Spawn: added to `SOLAR_ECLIPSE`, `requires_hardmode(Reaper)` = true; the "all three mech bosses" gate not modeled.
- Sprite: `NPC_253` (34×78, 3 frames).
- Spec: docs/specs/npc_reaper.md.
- Verified: `the_reaper_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: hitbox unconfirmed, speed not reproduced, frame timing unconfirmed.

## 2026-12-23 · M4: Butcher

- Butcher (original NPC 460): `NpcType::Butcher = 233`, 18×40, 700 HP, damage 70, defense 30, KB resist 0.75.
- `Ai::Butcher { jump_timer }`: `update_fighter` with a dynamic spec, `max_speed = 180 + 180·(1 − HP/max)` px/s (the speed cap grows as HP is lost).
- Chainsaw bonus (+35%) and hitting through a 1-tile wall not implemented.
- Spawn: added to `SOLAR_ECLIPSE`, `requires_hardmode(Butcher)` = true.
- Sprite: `NPC_460` (48×52, 16 frames).
- Spec: docs/specs/npc_butcher.md.
- Verified: `the_butcher_matches_the_original`, full `cargo test --workspace` green, clippy green.
- Limitations: exact AI constants and the chainsaw hitbox are not published, frame semantics unconfirmed.

## 2026-12-23 · M4: Deadly Sphere

- Deadly Sphere (original NPC 467): `NpcType::DeadlySphere = 234`, 34×34 (hitbox not published), 350 HP, damage 100, defense 80, KB resist 0.30.
- `Ai::DeadlySphere { timer, dashing }`: approach phase through blocks (100 px/s) and dash phase with tile collision (400 px/s, 0.5 s), switching at distance <150 px, pause 1.5 s; `no_collision` follows the phase.
- Spawn: added to `SOLAR_ECLIPSE`, `requires_hardmode(DeadlySphere)` = true.
- Sprite: `NPC_467` (46×46, 13 frames; sheet 46×598, 2×2 pixel duplication — measured from `NPC_467.xnb`).
- Spec: docs/specs/npc_deadly_sphere.md.
- Verified: `the_deadly_sphere_dashes_with_collision` (the collision-free approach phase gives way to a dash with collision), full `cargo test --workspace` green, clippy green.
- Limitations: hitbox and AI constants not published, animation unconfirmed.

## 2026-12-23 · M4: Dr. Man Fly

- Dr. Man Fly (original NPC 468, not 463): `NpcType::DrManFly = 235`, 18×40 (wiki module data), 500 HP, damage 65, defense 24, KB resist 0.40.
- `Ai::DrManFly { jump_timer, attack_timer, aiming }`: slow fighter (70 px/s); with the target within 400 px and in line of sight it stops and throws a flask on a 2 s timer.
- Projectiles: `ProjectileType::Flask` (gravity 720 px/s², damage 100) on hitting the player, a tile or on expiry leaves `ProjectileType::ToxicGas` (48×48, 2 s, damage 60).
- Spawn: added to `SOLAR_ECLIPSE`, `requires_hardmode(DrManFly)` = true.
- Sprites: `NPC_468` (40×52, 20 frames; sheet 40×1040, 2×2 duplication), Flask `Projectile_501` (14×14), gas `Projectile_510` (18×18, hypothesis).
- Spec: docs/specs/npc_dr_man_fly.md.
- Verified: `dr_man_fly_lobs_a_flask_and_plants_while_aiming`, full `cargo test --workspace` green, clippy green.
- Limitations: timings, projectile speed and gas damage are not published (design values), cloud id and debuff unconfirmed.

## 2026-12-23 · M4: The Possessed

- The Possessed (original NPC 469): `NpcType::Possessed = 236`, 18×40 (provisional, hitbox not published), 600 HP, damage 68, defense 28, KB resist 0.55.
- AI: shared `Ai::Climber` (Fighter AI on the ground, climbing background walls, like spiders); `POSSESSED_FIGHTER` (200 px/s) is used for it, the other climbers keep `CLIMBER_FIGHTER`.
- Spawn: added to `SOLAR_ECLIPSE`, `requires_hardmode(Possessed)` = true; the mechanical bosses gate not modeled.
- Sprite: `NPC_469` (52×60, 12 frames; sheet 52×720, 2×2 pixel duplication).
- Spec: docs/specs/npc_the_possessed.md.
- Verified: `the_possessed_matches_the_original_and_climbs_walls`, full `cargo test --workspace` green (888 tests), clippy green.
- Limitations: hitbox not published, speeds are secondary data, frame semantics unconfirmed, knockback immunity on a wall not implemented.

## 2026-12-23 · M4: Eyezor

- Eyezor (original NPC 251): `NpcType::Eyezor = 237`, 18×40 (secondary data), 1000 HP, damage 50, defense 30, KB resist 0.70.
- `Ai::Eyezor { jump_timer, attack_timer, aiming }`: fighter with `max_speed = 60 + 120·(1 − HP/max)` px/s (5→15 mph); fires Eye Laser (Projectile 83) when the target is within 700 px, in line of sight and `|vy| < 1`.
- Cooldown `0.25 + 15.5·HP/max` s as an approximation of the average random range 1.25–30.23 s, shrinking with damage.
- Projectile: hazard `ProjectileType::EyeLaser` (already existed), damage 60, 480 px/s (design value), hitbox 6×6.
- Spawn: added to `SOLAR_ECLIPSE`, `requires_hardmode(Eyezor)` = true.
- Sprite: `NPC_251` (34×48, 3 frames; sheet 34×144).
- Spec: docs/specs/npc_eyezor.md.
- Verified: `eyezor_matches_the_original_and_fires_a_laser`, full `cargo test --workspace` green (889 tests), clippy green.
- Limitations: laser speed not published, cooldown deterministic, frame semantics unconfirmed.

## 2026-12-23 · M4: Fritz

- Fritz (original NPC 462): `NpcType::Fritz = 238`, 18×30 (provisional, hitbox not published), 270 HP, damage 70, defense 14, KB resist 0.30.
- `Ai::Fritz { jump_timer }`: `update_ground_fighter` with the `FRITZ_FIGHTER` spec (240 px/s = 20 mph, acceleration 400); jumps at the player, no projectiles.
- Spawn: added to `SOLAR_ECLIPSE`, `requires_hardmode(Fritz)` = true.
- Sprite: `NPC_462` (34×38, 9 frames; sheet 34×342, 2×2 duplication).
- Spec: docs/specs/npc_fritz.md.
- Verified: `fritz_matches_the_original_and_runs_fast`, full `cargo test --workspace` green (890 tests), clippy green.
- Limitations: hitbox not published, speed is secondary data, frame semantics unconfirmed.

## 2026-12-23 · M4: Creature from the Deep

- Creature from the Deep (original NPC 461): `NpcType::CreatureFromTheDeep = 239`, 18×40 (provisional, hitbox not published), 400 HP, damage 60, defense 22, KB resist 0.60 (secondary sources give 0.70).
- `Ai::DeepCreature { jump_timer }`: in water it swims to the target at 312 px/s (≈26 mph); on land `update_ground_fighter` with `DEEP_FIGHTER` (120 px/s ≈ 10 mph).
- Spawn: added to `SOLAR_ECLIPSE`, `requires_hardmode(CreatureFromTheDeep)` = true.
- Sprite: `NPC_461` (46×50, 21 frames; sheet 46×1050, 2×2 duplication).
- Spec: docs/specs/npc_creature_from_the_deep.md.
- Verified: `the_creature_from_the_deep_swims_and_walks`, full `cargo test --workspace` green (891 tests), clippy green.
- Limitations: hitbox not published, KB resist differs, knockback immunity in water not implemented, frame semantics unconfirmed.
- The Solar Eclipse roster is fully covered: Mothron, Vampire, Frankenstein, Swamp Thing, Nailhead, Psycho, Reaper, Butcher, Deadly Sphere, Dr. Man Fly, The Possessed, Eyezor, Fritz, Creature from the Deep.

## 2026-12-23 · M4: Blue Armored Bones

- Blue Armored Bones (original NPC 273): `NpcType::BlueArmoredBones = 240`, 18×40 (provisional, hitbox not published), 500 HP, damage 45, defense 50, KB resist 0.85.
- `Ai::ArmoredBones { jump_timer }`: `update_fighter` with `CHARGER_FIGHTER`; opens doors and Tall Gates via the shared fighter code; no projectiles, the weapon in hand is just a sprite variant.
- Contact debuff: Broken Armor, 1/2 chance, 10 s.
- Spawn: added to `UNDERGROUND` (post-Plantera Dungeon in the original, gate not modeled), `requires_hardmode(BlueArmoredBones)` = true.
- Sprite: `NPC_273` (40×56, 15 frames; sheet 40×840, 2×2 duplication).
- Spec: docs/specs/npc_blue_armored_bones.md.
- Verified: `blue_armored_bones_matches_the_original_and_walks`, full `cargo test --workspace` green (892 tests), clippy green.
- The Arm Bones family has been researched in full (12 variants); 1 of 12 is implemented, the rest are described in the report and await their cycles.

## 2026-12-23 · M4: Mace Blue Armored Bones

- Mace Blue Armored Bones (original NPC 274): `NpcType::MaceBlueArmoredBones = 241`, 18×40 (provisional, hitbox not published), 350 HP, damage 65, defense 34, KB resist 0.60.
- Shared AI: `Ai::ArmoredBones { jump_timer }` (`update_fighter` with `CHARGER_FIGHTER`); the Broken Armor contact debuff is shared with Blue Armored Bones (1/2 chance, 10 s).
- Spawn: added to `UNDERGROUND`, `requires_hardmode(MaceBlueArmoredBones)` = true.
- Sprite: `NPC_274` (40×58, 15 frames; sheet 40×872, 2×2 duplication).
- Spec: docs/specs/npc_mace_blue_armored_bones.md.
- Verified: `mace_blue_armored_bones_matches_the_original`, full `cargo test --workspace` green (893 tests), clippy green.
- Armored Bones family: 2 of 12 variants implemented.

## 2026-12-23 · M4: Sword Blue Armored Bones

- Sword Blue Armored Bones (original NPC 276): `NpcType::SwordBlueArmoredBones = 242`, 18×40 (provisional, hitbox not published), 500 HP, damage 85 (highest among Blue), defense 54, KB resist 0.80.
- Shared AI: `Ai::ArmoredBones { jump_timer }`; the Broken Armor contact debuff is shared with the other Blue variants (1/2 chance, 10 s).
- Spawn: added to `UNDERGROUND`, `requires_hardmode(SwordBlueArmoredBones)` = true.
- Sprite: `NPC_276` (50×56, 15 frames; sheet 50×840, 2×2 duplication).
- Spec: docs/specs/npc_sword_blue_armored_bones.md.
- Verified: `sword_blue_armored_bones_matches_the_original`, 3 Armored Bones tests pass, full `cargo test --workspace` green (894 tests).
- Armored Bones family: 3 of 12 variants implemented.

## 2026-12-23 · M4: No Pants Blue Armored Bones

- No Pants Blue Armored Bones (original NPC 275): `NpcType::NoPantsBlueArmoredBones = 243`, 18×40 (provisional), 550 HP (the toughest Blue), damage 45, defense 50, KB resist 0.85.
- Shared AI: `Ai::ArmoredBones { jump_timer }`; the Broken Armor contact debuff is shared with the other Blue variants.
- Spawn: added to `UNDERGROUND`, `requires_hardmode(NoPantsBlueArmoredBones)` = true.
- Sprite: `NPC_275` (46×62, 16 frames; sheet 46×992, 2×2 duplication) — the only Blue with 16 frames.
- Spec: docs/specs/npc_no_pants_blue_armored_bones.md.
- Verified: `no_pants_blue_armored_bones_matches_the_original`, 4 Armored Bones tests pass, full `cargo test --workspace` green (895 tests), clippy green.
- Armored Bones family: 4 of 12 variants implemented (all Blue).

## 2026-12-23 · M4: Dungeon Spirit

- Dungeon Spirit (original NPC 288): `NpcType::DungeonSpirit = 244`, 20×20 (secondary source), 200 HP, damage 70, defense 30, KB resist 0.80, `no_collision`.
- `Ai::DungeonSpirit`: chase with inertia (acceleration 360 px/s², max 240 px/s), through blocks, bounded only by the world edges; parameters not published (design values).
- No natural spawn (as in the original): it appears from the remains of killed Dungeon enemies (1/13, Expert 1/9). The mechanic is not modeled — the project has no Dungeon biome definition; the NPC is available via `--spawn-npc`.
- Sprite: `NPC_288` (28×34, 3 frames; sheet 28×102, 2×2 duplication).
- Spec: docs/specs/npc_dungeon_spirit.md.
- Verified: `dungeon_spirit_matches_the_original_and_phases_through_blocks`, full `cargo test --workspace` green (896 tests), clippy green.
- Limitations: AI constants not published, hitbox is secondary, the appearance mechanic is not modeled, Ectoplasm drop not implemented.

## 2026-12-23 · M4: Axe Rusty Armored Bones

- Axe Rusty Armored Bones (original NPC 269): `NpcType::RustyArmoredBonesAxe = 245`, 18×40 (provisional), 550 HP, damage 70, defense 34, KB resist 0.70.
- Shared AI: `Ai::ArmoredBones { jump_timer }`.
- Contact debuff: Bleeding 1/3 (20 s), otherwise Slow 2/9 (5 s) — only one at a time.
- Spawn: added to `UNDERGROUND`, `requires_hardmode(RustyArmoredBonesAxe)` = true.
- Sprite: `NPC_269` (46×56, 15 frames; sheet 46×842, 2×2 duplication).
- Spec: docs/specs/npc_rusty_armored_bones_axe.md.
- Verified: `rusty_armored_bones_axe_matches_the_original`, full `cargo test --workspace` green (897 tests), clippy green.
- Armored Bones family: 5 of 12 variants implemented (4 Blue + 1 Rusty).

## 2026-12-23 · M4: Flail Rusty Armored Bones

- Flail Rusty Armored Bones (original NPC 270): `NpcType::RustyArmoredBonesFlail = 246`, 18×40 (provisional), 400 HP, damage 55, defense 50, KB resist 0.80.
- Shared AI: `Ai::ArmoredBones { jump_timer }`; the contact debuff is shared with Axe Rusty (Bleeding 1/3 20 s, otherwise Slow 2/9 5 s).
- Spawn: added to `UNDERGROUND`, `requires_hardmode(RustyArmoredBonesFlail)` = true.
- Sprite: `NPC_270` (46×56, 15 frames; sheet 46×842, 2×2 duplication).
- Spec: docs/specs/npc_rusty_armored_bones_flail.md.
- Verified: `rusty_armored_bones_flail_matches_the_original`, full `cargo test --workspace` green (898 tests), clippy green.
- Armored Bones family: 6 of 12 variants implemented (4 Blue + 2 Rusty).

## 2026-12-23 · M4: Sword Rusty Armored Bones

- Sword Rusty Armored Bones (original NPC 271): `NpcType::RustyArmoredBonesSword = 247`, 18×40 (provisional), 450 HP, damage 70, defense 40, KB resist 0.75.
- Shared AI: `Ai::ArmoredBones { jump_timer }`; the contact debuff is shared with the other Rusty variants (Bleeding 1/3 20 s, otherwise Slow 2/9 5 s).
- Spawn: added to `UNDERGROUND`, `requires_hardmode(RustyArmoredBonesSword)` = true.
- Sprite: `NPC_271` (40×58, 15 frames; sheet 40×872, 2×2 duplication).
- Spec: docs/specs/npc_rusty_armored_bones_sword.md.
- Verified: `rusty_armored_bones_sword_matches_the_original`, 3 Rusty tests pass, full `cargo test --workspace` green (899 tests), clippy green.
- Armored Bones family: 7 of 12 variants implemented (4 Blue + 3 Rusty).

## 2026-12-23 · M4: Sword No Armor Rusty Armored Bones

- Sword No Armor Rusty Armored Bones (original NPC 272): `NpcType::RustyArmoredBonesNoArmor = 248`, 18×40 (provisional), 400 HP, damage 75 (highest among Rusty), defense 28 (lowest), KB resist 0.65.
- Shared AI: `Ai::ArmoredBones { jump_timer }`; the contact debuff is shared with the other Rusty variants.
- Spawn: added to `UNDERGROUND`, `requires_hardmode(RustyArmoredBonesNoArmor)` = true.
- Sprite: `NPC_272` (46×58, 15 frames; sheet 46×870, 2×2 duplication).
- Spec: docs/specs/npc_rusty_armored_bones_no_armor.md.
- Verified: `rusty_armored_bones_no_armor_matches_the_original`, 4 Rusty tests pass, full `cargo test --workspace` green (900 tests), clippy green.
- Incidental: `damage_player` went over 100 lines — `#[allow(clippy::too_many_lines)]` was added with a justification (one branch per NPC type).
- Armored Bones family: 8 of 12 variants implemented (4 Blue + 4 Rusty).

## 2026-12-23 · M4: Hell Armored Bones

- Hell Armored Bones (original NPC 277): `NpcType::HellArmoredBones = 249`, 18×40 (provisional), 400 HP, damage 70, defense 32, KB resist 0.60.
- Shared AI: `Ai::ArmoredBones { jump_timer }`.
- Contact debuff: On Fire! guaranteed, 10 s (the only variant in the family with a 100% chance).
- Spawn: added to `UNDERGROUND`, `requires_hardmode(HellArmoredBones)` = true.
- Sprite: `NPC_277` (50×56, 15 frames; sheet 50×842, 2×2 duplication).
- Spec: docs/specs/npc_hell_armored_bones.md.
- Verified: `hell_armored_bones_matches_the_original`, full `cargo test --workspace` green (901 tests), clippy green.
- Armored Bones family: 9 of 12 variants implemented (4 Blue + 4 Rusty + 1 Hell).

## 2026-12-23 · M4: Spike Shield Hell Armored Bones

- Spike Shield Hell Armored Bones (original NPC 278): `NpcType::HellArmoredBonesSpikeShield = 250`, 18×40 (provisional), 450 HP, damage 65, defense 48 (highest among Hell), KB resist 0.70.
- Shared AI: `Ai::ArmoredBones { jump_timer }`; the On Fire! contact debuff is shared with Hell Armored Bones (100%, 10 s).
- Spawn: added to `UNDERGROUND`, `requires_hardmode(HellArmoredBonesSpikeShield)` = true.
- Sprite: `NPC_278` (46×58, 15 frames; sheet 46×870, 2×2 duplication).
- Spec: docs/specs/npc_hell_armored_bones_spike_shield.md.
- Verified: `hell_armored_bones_spike_shield_matches_the_original`, 2 Hell tests pass, full `cargo test --workspace` green (902 tests), clippy green.
- Armored Bones family: 10 of 12 variants implemented (4 Blue + 4 Rusty + 2 Hell).

## 2026-12-23 · M4: Mace Hell Armored Bones

- Mace Hell Armored Bones (original NPC 279): `NpcType::HellArmoredBonesMace = 251`, 18×40 (provisional), 500 HP, damage 40 (minimum among Hell), defense 54 (maximum in the family), KB resist 0.80.
- Shared AI: `Ai::ArmoredBones { jump_timer }`; the On Fire! contact debuff is shared with the other Hell variants.
- Spawn: added to `UNDERGROUND`, `requires_hardmode(HellArmoredBonesMace)` = true.
- Sprite: `NPC_279` (52×58, 15 frames; sheet 52×870, 2×2 duplication).
- Spec: docs/specs/npc_hell_armored_bones_mace.md.
- Verified: `hell_armored_bones_mace_matches_the_original`, 3 Hell tests pass, full `cargo test --workspace` green (903 tests), clippy green.
- Armored Bones family: 11 of 12 variants implemented (4 Blue + 4 Rusty + 3 Hell).

## 2026-12-23 · M4: Sword Hell Armored Bones

- Sword Hell Armored Bones (original NPC 280): `NpcType::HellArmoredBonesSword = 252`, 18×40 (provisional), 500 HP, damage 75 (maximum among Hell), defense 34, KB resist 0.60.
- Shared AI: `Ai::ArmoredBones { jump_timer }`; the On Fire! contact debuff is shared with the other Hell variants.
- Spawn: added to `UNDERGROUND`, `requires_hardmode(HellArmoredBonesSword)` = true.
- Sprite: `NPC_280` (44×58, 15 frames; sheet 44×870, 2×2 duplication).
- Spec: docs/specs/npc_hell_armored_bones_sword.md.
- Verified: `hell_armored_bones_sword_matches_the_original`, 4 Hell tests pass, full `cargo test --workspace` green (904 tests), clippy green.
- **Armored Bones family closed: all 12 variants implemented (4 Blue + 4 Rusty + 4 Hell).**

## 2026-12-23 · M4: Angry Nimbus

- Angry Nimbus (original NPC 250): `NpcType::AngryNimbus = 253`, 40×24 (provisional, hitbox not published), 300 HP, damage 50, defense 24, KB resist 0.70.
- `Ai::AngryNimbus { attack_timer, above }`: flies to a point 160 px (≈10 tiles) above the target at 160 px/s; with `|dx| < 40` and a 0.5 s timer it releases rain.
- Projectile: new `ProjectileType::RainNimbus` (Terraria Projectile 264), hazard 2×12, damage 40, 360 px/s downward.
- Spawn: added to the pool during rain on the surface (except Snow) in Hardmode — `enemy_type` takes the weather into account.
- Sprites: `NPC_250` (48×42, 4 frames, no 2×2 duplication), `Projectile_264` (2×40).
- Spec: docs/specs/npc_angry_nimbus.md.
- Verified: `angry_nimbus_matches_the_original_and_rains_from_above`, full `cargo test --workspace` green (905 tests), clippy green.
- Limitations: hitbox and AI parameters not published, the 2-instance limit not implemented, frame semantics unconfirmed.

## 2026-12-23 · M4: Ichor Sticker

- Ichor Sticker (original NPC 268): `NpcType::IchorSticker = 254`, 30×30 (provisional, hitbox not published), 340 HP, damage 55, defense 20, KB resist 0.40.
- `Ai::IchorSticker { attack_timer, aiming }`: Hovering AI (hovers toward the player without gravity, 120 px/s), casts when the target is ≤500 px away and in line of sight, 2 s interval.
- Projectile: `ProjectileType::GoldenShower` (Terraria Projectile 288), hazard 32×32, damage 80, Ichor debuff 15 s, 360 px/s.
- Spawn: added to `UNDERGROUND` (Underground Crimson in the original, biome not modeled), `requires_hardmode(IchorSticker)` = true.
- Sprites: `NPC_268` (72×86, 4 frames; 2×2 duplication), `Projectile_288` (10×16).
- Spec: docs/specs/npc_ichor_sticker.md.
- Verified: `ichor_sticker_matches_the_original_and_spews_ichor`, full `cargo test --workspace` green (906 tests), clippy green.
- Limitations: hitbox and projectile speed not published, frame semantics unconfirmed, drops not implemented.

## 2026-12-23 · M4: Floaty Gross

- Floaty Gross (original NPC 182): `NpcType::FloatyGross = 255`, 30×50 (provisional, hitbox not published), 240 HP, damage 65, defense 18, KB resist 0.30, `no_collision`.
- AI: shared `Ai::Wraith` (Hovering AI, passes through blocks) — behavior matches Wraith/Reaper.
- Contact debuff Weak (1/25 chance, 120 s); `BuffKind::Weak` (id 19, effect not wired up) and its name in the client were added.
- Spawn: added to `UNDERGROUND` (Underground Crimson in the original), `requires_hardmode(FloatyGross)` = true.
- Sprite: `NPC_182` (34×88, 5 frames; sheet 34×440).
- Spec: docs/specs/npc_floaty_gross.md.
- Verified: `floaty_gross_matches_the_original_and_phases_through_blocks`, full `cargo test --workspace` green (907 tests), clippy green.
- Limitations: hitbox and AI parameters not published, Weak has no effect, frame semantics unconfirmed.

## 2026-12-23 · M4: Fungi Bulb

- Fungi Bulb (original NPC 259): `NpcType::FungiBulb = 256`, 26×30 (provisional), 90 HP, damage 24, defense 4, KB resist 1.0, `no_collision`.
- AI: shared `Ai::Plant` with the anchor at the bottom center (like Man Eater); the exact 6.2/8.1 tile ranges not reproduced.
- Important research correction: Fungi Bulb **does not shoot spores** (that is Giant Fungi Bulb, NPC 260).
- Spawn: added to `UNDERGROUND` (Glowing Mushroom biome not modeled), no Hardmode gate (the surface mushroom biome is available before Hardmode).
- Sprite: `NPC_259` (28×32, 4 frames; sheet 28×128).
- Spec: docs/specs/npc_fungi_bulb.md.
- Verified: `fungi_bulb_matches_the_original_and_reaches`, full `cargo test --workspace` green (908 tests), clippy green.
- Limitations: hitbox not published, exact ranges and timings not reproduced, frame semantics unconfirmed.

## 2026-12-23 · M4: Corrupt Slime and Slimeling

- Corrupt Slime (original NPC 81): `NpcType::CorruptSlime = 257`, 44×33 (secondary data), 170 HP, damage 55, defense 20.
- Slimeling (child NPC): `NpcType::Slimeling = 258`, 24×18, 90 HP, damage 45, defense 10; both on the shared `Ai::Slime`.
- Contact debuff Darkness (1/4 chance, 15 s) for both.
- Splitting on death: 2–3 Slimelings; the "babies" mechanism in `game.rs` was generalized from a hard-coded tie to Baby Slime to `(NpcType, x, y)`.
- Spawn: Corrupt Slime added to `UNDERGROUND` + `requires_hardmode`; Slimeling — from the parent only.
- Sprites: both use `NPC_81` (44×34, 2 frames; sheet 44×68).
- Spec: docs/specs/npc_corrupt_slime.md.
- Verified: `corrupt_slime_and_slimeling_match_the_original`, `a_corrupt_slime_sheds_slimelings_on_death`, full `cargo test --workspace` green (910 tests), clippy green.
- Limitations: hitboxes are secondary, the 2 vs 3 distribution is not published, the 0.6 Slimeling scale is not applied.

## 2026-12-23 · M4: Mushi Ladybug

- Mushi Ladybug (original NPC 258): `NpcType::MushiLadybug = 259`, 30×24 (provisional), 220 HP, damage 60, defense 16, KB resist 0.70.
- `Ai::MushiLadybug { jump_timer }`: `update_fighter` with `MUSHI_FIGHTER` (150 px/s); the short flight is not implemented separately.
- Spawn: added to `UNDERGROUND` + `requires_hardmode` (the underground variant is Hardmode in the original; the surface pre-Hardmode one is not modeled).
- Sprite: `NPC_258` (46×38, 6 frames; sheet 46×228).
- Spec: docs/specs/npc_mushi_ladybug.md.
- Limitations: hitbox, speed and flight timings not published, frame semantics unconfirmed.

## 2026-12-23 · M4: NPC registry golden snapshots (Phase 0)

- Oracle designed a data-driven NPC registry: `macro_rules` as the single source of truth (id, name, constructor, hardmode, contact debuff) plus splitting `npc.rs` by family; build.rs and proc-macro rejected (Rust expressions are needed in entries, extra build steps and higher migration risk).
- Key finding: `from_id` and `requires_hardmode` end with `_ =>`, so the compiler does not catch a missing NPC there.
- Phase 0 completed: golden snapshot of the registry (216 types: id, name, dimensions, stats, loot, no_collision) and contact debuffs (19 types) — `crates/terka-entities/tests/golden/npc_registry.txt`; golden list of 70 Hardmode enemies — `crates/terka-server/tests/golden/hardmode_npcs.txt`.
- Regeneration: `UPDATE_GOLDEN=1 cargo test`.
- Verified: clippy green, full `cargo test --workspace` green (913 tests).
- Next: Phase 1 — move `npc.rs` into `npc/mod.rs` and a registry of all entries with differential tests.

## 2026-12-23 · M4: NPC registry (Phase 1)

- `npc.rs` moved to `npc/mod.rs` (`git mv`, behavior unchanged).
- New `npc/registry.rs`: `macro_rules! npc_registry` generates `NpcType`, `id`, `name`, `from_id`, `spawn` from 216 entries; `mod.rs` re-exports `NpcType`. The decision is recorded in ADR 0010.
- Entries were extracted by a script from the old enum/name/spawn: 216 variants, 216 names, 216 constructors (the block branch of Pigron handled separately); variant doc comments preserved.
- Differential check: the Phase 0 registry golden snapshot matched without regeneration; all entities tests and the full `cargo test --workspace` are green (913 tests), clippy green.
- Incidental: `#[allow(clippy::redundant_closure)]` on `spawn` — the closures are written uniformly on purpose.
- Next: Phase 2 — `requires_hardmode` into the registry (`NpcType::hardmode()`), then splitting behavior into family modules.

## 2026-12-23 · M4: NPC registry (Phase 2)

- Each of the 216 registry entries got an explicit `hardmode: true/false` flag (from the golden list `hardmode_npcs.txt`), the macro generates `NpcType::hardmode()`.
- `GameState::requires_hardmode` became a thin wrapper over `kind.hardmode()`; the manual list of 70 types from `game.rs` was removed.
- Differential check: the golden test `hardmode_enemies_match_the_golden_list` matched without regeneration; full `cargo test --workspace` green (913 tests), clippy green.
- Next: splitting behavior into family modules and implementing the report queue (Anomura Fungus, Giant Fungi Bulb, Clinger, Goblin Warlock).

## 2026-12-23 · M4: Anomura Fungus

- Anomura Fungus (original NPC 257): `NpcType::AnomuraFungus = 260`, 32×22 (provisional), 230 HP, damage 38, defense 24, KB resist 0.70.
- **First NPC added through the registry:** a single entry `AnomuraFungus = 260, "Anomura Fungus", ..., true;` instead of five match branches; `Ai::AnomuraFungus { jump_timer }` — a plain fighter (`ANOMURA_FIGHTER`, 120 px/s).
- Spawn: added to `UNDERGROUND`; the Hardmode flag is set in the registry entry rather than in `game.rs`.
- Sprite: `NPC_257` (54×42, 5 frames; sheet 54×210).
- Spec: docs/specs/npc_anomura_fungus.md.
- Verified: `anomura_fungus_matches_the_original`, the registry and Hardmode list golden snapshots regenerated and checked by diff (only the Anomura Fungus line), full `cargo test --workspace` green (914 tests), clippy green.

## 2026-12-23 · M4: Giant Fungi Bulb and Fungi Spore

- Giant Fungi Bulb (original NPC 260): `NpcType::GiantFungiBulb = 261`, 36×36 (secondary data), 300 HP, damage 70, defense 20, KB resist 1.0, `no_collision`.
- `Ai::Plant` extended with `attack_timer` and `aiming` fields (a common base for shooting plants, will be useful for Clinger); Man Eater, Angry Trapper and Fungi Bulb do not shoot.
- Shooting: target ≤448 px and line of sight → a spore every 2 s; a hit on the plant resets the cooldown via `take_ranged_attack`.
- Projectile: `ProjectileType::FungiSpore` (original NPC 261), hazard 12×12, damage 80, 120 px/s toward the player and 180 px/s downward; the `from_id` mapping was added too.
- Spawn: `UNDERGROUND` + `hardmode` in the registry entry.
- Sprites: `NPC_260` (46×46, 2 frames), the spore `NPC_261` (12×18).
- Spec: docs/specs/npc_giant_fungi_bulb.md.
- Incidental: found and fixed a gap: `ProjectileType::GoldenShower` had no mapping in `from_id`.
- Verified: `giant_fungi_bulb_matches_the_original_and_fires_spores`, golden snapshots regenerated (diff only the Giant Fungi Bulb line), full `cargo test --workspace` green (915 tests), clippy green.

## 2026-12-23 · M4: Clinger

- Clinger (original NPC 101): `NpcType::Clinger = 262`, 30×30 (provisional, hitbox not published), 320 HP, damage 70, defense 30, KB resist 0.80, `no_collision`.
- `Ai::Plant` (already with `attack_timer`/`aiming`) now shoots for Clinger too: target ≤448 px and line of sight → every 2 s.
- Projectile: `ProjectileType::CursedFlame` (texture Projectile_96), damage 44, 300 px/s, Cursed Inferno 2.5 s with an 11/16 chance (68.75%).
- Spawn: `UNDERGROUND` + `hardmode` in the registry entry.
- Sprite: `NPC_101` (62×42, 5 frames; sheet 62×210, frames 1≡3, 2≡4).
- Spec: docs/specs/npc_clinger.md.
- Verified: `clinger_matches_the_original_and_fires_cursed_flame`, golden snapshots regenerated (diff only the Clinger line), full `cargo test --workspace` green (916 tests), clippy green.
- Limitations: projectile speed and exact timings not published, the 2 s/0.33 s cooldown resets not implemented exactly.

## 2026-12-23 · M4: Goblin Warlock and Shadowflame Apparition

- Goblin Warlock (original NPC 471): `NpcType::GoblinWarlock = 263`, 18×40 (provisional), 2000 HP, damage 80, defense 26, KB resist 0.85, `no_collision`; `Ai::GoblinWarlock { attack_timer }` hovers 120 px above the player and fires every 0.5 s.
- Shadowflame Apparition (original NPC 472): `NpcType::ShadowflameApparition = 264`, 24×40, 180 HP, damage 50, defense 18, KB resist 1.0; reuses `Ai::DungeonSpirit`.
- Chaos Ball: hazard `ProjectileType::ChaosBall`, damage 20, 372 px/s. When the Warlock attacks, the server maintains one live Apparition.
- Spawn: Warlock added to `GOBLIN_ENEMIES`, Hardmode flag in the registry.
- **Found and fixed a bug:** the invasion spawn picked an enemy without a Hardmode filter (`allowed_spawns`), so the Warlock could appear before Hardmode; the test `invasion_spawns_goblins` caught it.
- Sprites: `NPC_471` (44×56, 20 frames), `NPC_472` (52×42, 6 frames).
- Spec: docs/specs/npc_goblin_warlock.md.
- Verified: `goblin_warlock_matches_the_original_and_casts`, `shadowflame_apparition_matches_the_original`, `invasion_spawns_goblins`, full `cargo test --workspace` green (918 tests), clippy green.
- Limitations: timings and trajectories not published, Chaos Ball id not published, the 1 Warlock limit not implemented.

## 2026-12-23 · M4: Spore Zombie

- Spore Zombie (original NPCs 254 Mushroom Zombie and 255 Hat Mushroom Zombie): `NpcType::SporeZombie = 265` (180 HP, damage 40, defense 10, KB 0.60) and `NpcType::HatSporeZombie = 266` (220 HP, damage 38, defense 16, KB 0.70), both 18×40 (provisional).
- `Ai::SporeZombie { jump_timer }`: `update_fighter` with `SPORE_FIGHTER` (`WALK_SPEED`) — always opens doors, spawns at any time of day.
- Spawn: both in `UNDERGROUND` without a Hardmode gate (Glowing Mushroom biome not modeled).
- Sprites: `NPC_254` (42×46, 3 frames), `NPC_255` (38×52, 3 frames).
- Spec: docs/specs/npc_spore_zombie.md.
- Verified: `spore_zombies_match_the_original`, golden snapshots regenerated (diff only the two Spore Zombie lines), full `cargo test --workspace` green (919 tests), clippy green.

## 2026-12-23 · M4: Lihzahrd and Crawler Form

- Lihzahrd (original NPC 198): `NpcType::Lihzahrd = 267`, 18×40 (secondary data), 400 HP, damage 38, defense 20, KB 0.60; Crawler Form (NPC 199): `NpcType::LihzahrdCrawler = 268`, 42×30, 400 HP, damage 60, defense 30, KB 1.0.
- `Ai::Lihzahrd { jump_timer }`: fighter; at HP < 55% form 198 turns into a Crawler (`transform`, life is kept), the Crawler is faster (240 px/s vs 96) and jumps lower.
- Spawn: both in `UNDERGROUND` without a Hardmode gate (Jungle Temple not modeled).
- Sprites: `NPC_198` (40×56, 16 frames), `NPC_199` (66×50, 8 frames).
- Spec: docs/specs/npc_lihzahrd.md.
- Verified: `lihzahrd_becomes_a_crawler_below_half_health`, golden snapshots regenerated (diff only the two Lihzahrd lines), full `cargo test --workspace` green (920 tests), clippy green.

## 2026-12-23 · M4: Sand Shark

- Sand Shark (original NPC 542): `NpcType::SandShark = 269`, 100×24 (secondary data), 360 HP, damage 50, defense 20, KB resist 0.10.
- `Ai::SandShark { dash_timer, dashing }`: cruise 120 px/s, dash 420 px/s for 0.4 s at distance <500 px, pause 1.6 s; in sand (block 53) it ignores collisions, otherwise the usual `move_x`/`move_y`.
- Spawn: added to `DESERT_DAY` and `DESERT_NIGHT` (Sandstorm not modeled), Hardmode flag in the registry.
- Sprite: `NPC_542` (120×74, 4 frames; sheet 120×296).
- Spec: docs/specs/npc_sand_shark.md.
- Verified: `sand_shark_matches_the_original_and_moves`, golden snapshots regenerated (diff only the Sand Shark line), full `cargo test --workspace` green (921 tests), clippy green.
- Limitations: "swimming" recognizes regular sand only, Sandstorm not modeled, variants 543–545 not implemented.

## 2026-12-23 · M4: Dreadnautilus

- Dreadnautilus (original NPC 618): `NpcType::Dreadnautilus = 270`, 120×100 (provisional, hitbox not published), 7000 HP, damage 55, defense 24, KB resist 1.0.
- `Ai::Dreadnautilus { phase, timer, fired }`: cycle charge (1.5 s, 120 px/s) → dash (1.0 s, 420 px/s) → spray (1.5 s); in the spray phase the attack fires once.
- Projectile: `ProjectileType::BloodNautilusShot` (Projectile 814), a fan of three, damage 60, 300 px/s, hitbox 10×10, through blocks; during the spray up to 3 Blood Squids are maintained (the existing `NpcType::BloodSquid`).
- Spawn: Blood Moon fishing not modeled, the NPC is available via `--spawn-npc`; Hardmode flag in the registry.
- Sprites: `NPC_618` (150×132, 4 frames), `Projectile_814` (72×72).
- Spec: docs/specs/npc_dreadnautilus.md.
- Verified: `dreadnautilus_matches_the_original_and_sprays`, golden snapshots regenerated (diff only the Dreadnautilus line), full `cargo test --workspace` green (922 tests), clippy green.
- Limitations: the attack sequence is simplified, projectile reflection during the charge is not implemented, fishing is not modeled.

## 2026-12-23 · M4: Blood Eel

- Blood Eel (original NPCs 621/622/623): `NpcType::BloodEelHead = 271`, `BloodEelBody = 272`, `BloodEelTail = 273`; 28×28, KB resist 1.0, `no_collision`; head 6000 HP / 90 damage, body defense 30 / 60 damage, tail defense 40 / 50 damage.
- `GameState::add_blood_eel`: 15 bodies and a tail (17 segments, shared head pool) via the existing `add_worm_chain`.
- Spawn: fishing not modeled; the worm is available via `add_blood_eel`, the registry entries are marked Hardmode.
- Sprites: `NPC_621`/`622`/`623` (38×74, single frame).
- Spec: docs/specs/npc_blood_eel.md.
- Verified: `blood_eel_segments_match_the_original`, `a_blood_eel_spawns_as_a_chain_with_a_tail`, golden snapshots regenerated (diff only the three Blood Eel lines), full `cargo test --workspace` green (924 tests), clippy green.

## 2026-12-23 · M4: Hemogoblin Shark

- Hemogoblin Shark (original NPC 620): `NpcType::HemogoblinShark = 274`, 80×50 (provisional), 5000 HP, damage 70, defense 30, KB resist 1.0.
- `Ai::HemogoblinShark { jump_timer, attack_timer, shots, firing }`: fast walker (480 px/s); with the target ≤600 px away, in line of sight and not in water, it fires 7 Blood Shots in ≈1 s, then a 2.5 s cooldown.
- Projectile: `ProjectileType::BloodShot`, damage 80, 300 px/s.
- Spawn: fishing not modeled, the NPC is available via `--spawn-npc`, Hardmode flag in the registry.
- Sprite: `NPC_620` (102×84, 21 frames; sheet 102×1764).
- Spec: docs/specs/npc_hemogoblin_shark.md.
- Verified: `hemogoblin_shark_matches_the_original_and_fires`, golden snapshots regenerated (diff only the Hemogoblin Shark line), full `cargo test --workspace` green (925 tests), clippy green.

## 2026-12-23 · M4: Zombie Merman

- Zombie Merman (original NPC 586): `NpcType::ZombieMerman = 275`, 18×40 (provisional), 400 HP, damage 40, defense 20, KB resist 1.0.
- `Ai::ZombieMerman { jump_timer }`: `update_fighter` with a dynamic spec `96 + 240·(1 − HP/max)` px/s (≈8→28 mph); swimming not implemented separately.
- Spawn: added to `BLOOD_MOON` (fishing not modeled, the blood moon table replaces it); the test `blood_moon_spawns_its_own_enemies` extended with id 275.
- Sprite: `NPC_586` (60×60, 14 frames — hypothesis from the sheet 60×840).
- Spec: docs/specs/npc_zombie_merman.md.
- Verified: `zombie_merman_matches_the_original_and_speeds_up_when_hurt`, `blood_moon_spawns_its_own_enemies`, golden snapshots regenerated (diff only the Zombie Merman line), full `cargo test --workspace` green (926 tests), clippy green.

## 2026-12-23 · M4: Granite Golem

- Granite Golem (original NPC 482): `NpcType::GraniteGolem = 276`, 28×48 (secondary data), 110 HP, damage 30, defense 18, KB resist 0.65.
- `Ai::GraniteGolem { jump_timer, shield_timer, shielded }`: fighter (96 px/s ≈ 8 mph) with a 2 s shield every 5 s (on the ground only). `take_damage` ignores damage while shielded and sets a 0.25 s cooldown on hit; `Npc::shielded()` added.
- Spawn: added to `UNDERGROUND` (Granite Cave not modeled).
- Sprite: `NPC_482` (48×56, 20 frames — hypothesis from the sheet 48×1120).
- Spec: docs/specs/npc_granite_golem.md.
- Verified: `granite_golem_shields_and_ignores_damage`, golden snapshots regenerated (diff only the Granite Golem line), full `cargo test --workspace` green (927 tests), clippy green.

## 2026-12-23 · M4: Gastropod

- Gastropod (original NPC 122): `NpcType::Gastropod = 277`, 20×20 (secondary data), 220 HP, damage 60, defense 22, KB resist 0.20.
- `Ai::Gastropod { attack_timer, aiming }`: Hovering AI (hovering toward the player without gravity, 90 px/s), fires every 2 s when the target is ≤600 px away and in line of sight; a hit on the NPC resets the timer.
- Projectile: `ProjectileType::PinkLaser` (Projectile 84), damage 50, 360 px/s.
- Spawn: added to `FOREST_NIGHT` (The Hallow not modeled), Hardmode flag in the registry; the night test allow-list extended.
- Sprites: `NPC_122` (48×42, 11 frames), `Projectile_84` (2×42).
- Spec: docs/specs/npc_gastropod.md.
- Verified: `gastropod_matches_the_original_and_fires_a_laser`, golden snapshots regenerated (diff only the Gastropod line), full `cargo test --workspace` green (928 tests), clippy green.

## 2026-12-23 · M4: Wandering Eye Fish

- Wandering Eye Fish (original NPC 587): `NpcType::WanderingEyeFish = 278`, 32×18 (secondary data), 300 HP, damage 35, defense 18, KB resist 1.0.
- AI: shared `Ai::Flying` (direct flight to the target with collision); the limited turn radius not implemented.
- Spawn: added to `BLOOD_MOON` (fishing not modeled), the blood moon test extended with id 278.
- Sprite: `NPC_587` (40×32, 4 frames; sheet 40×128).
- Spec: docs/specs/npc_wandering_eye_fish.md.
- Verified: `wandering_eye_fish_matches_the_original`, golden snapshots regenerated (diff only the Wandering Eye Fish line), full `cargo test --workspace` green (929 tests), clippy green.

## 2026-12-23 · M4: Squid

- Squid (original NPC 221): `NpcType::Squid = 279`, 20×24 (provisional), 30 HP, damage 20, defense 2; shared `Ai::Jellyfish { drift, vertical }`.
- Spawn: added to `UNDERGROUND` (Ocean not modeled).
- Sprite: `NPC_221` (40×44, 8 frames; sheet 40×352, the split was derived).
- Spec: docs/specs/npc_squid.md.
- Verified: `squid_matches_the_original`, golden snapshots regenerated (diff only the Squid line), full `cargo test --workspace` green (930 tests), clippy green.

## 2026-12-23 · M4: Sea Snail

- Sea Snail (original NPC 220): `NpcType::SeaSnail = 280`, 20×16 (provisional), 40 HP, damage 20, defense 10.
- `Ai::SeaSnail { jump_timer }`: `update_fighter` with `SEASNAIL_FIGHTER` (40 px/s, reduced jump).
- Spawn: added to `UNDERGROUND` (Ocean not modeled), no Hardmode gate (pre-Hardmode per the current wiki).
- Sprite: `NPC_220` (46×28, 2 frames; sheet 46×56).
- Spec: docs/specs/npc_sea_snail.md.
- Verified: `sea_snail_matches_the_original`, golden snapshots regenerated (diff only the Sea Snail line), full `cargo test --workspace` green (931 tests), clippy green.

## 2026-12-23 · M4: Truffle (spec; implementation blocked)

- Truffle (original NPC 160) researched: Town NPC, Hardmode, move-in only into a house in a Glowing Mushroom biome, shop (Mushroom Cap, Strange Glowing Mushroom, My Son, Dark Blue Solution, Mushroom Spear, Hammush, Autohammer, Pylon), defensive Truffle Spore attack (Projectile 590), texture 23 frames 32×60 (sheet 32×1380).
- Spec: docs/specs/npc_truffle.md.
- Implementation is blocked by the absence of a town NPC system; the oracle agent was tasked with designing a minimal system (passive AI, housing/move-in, shop, synchronization) in phases with green tests.

## 2026-12-23 · M4: Fishing (spec)

- Clean-room research of the fishing mechanic is saved in docs/specs/fishing.md: bobber cycle, catch counter, Fishing Power (time/weather/moon/water body/Chum Bucket/items), catch quality, crates, Blood Moon fishing (1/6 → enemy distribution).
- What already exists: weather/rain, approximate biomes, Blood Moon, registered fishing enemies, `use_time`/`cooldown`.
- What is missing: bobber, water bodies, Fishing Power, bait, crates, catch logic.
- Implementation not started: this is a multi-phase system; the oracle is designing the town NPC system for Truffle in parallel.

## 2026-12-23 · M4: Town NPCs, Phase 1 (Truffle)

- ADR 0011 (docs/adr/0011-town-npcs.md) fixed the architecture: reusing `Npc` with `Ai::TownNpc(TownState)` instead of a separate entity; phases 0–5.
- New `npc/town.rs` (`TownState { home, wander, attack }`, house boundary check).
- `NpcType::Truffle = 281` (Hardmode), `Npc::truffle`: 24×40 (provisional), 250 HP, 10 damage, def 15, KB 50%.
- Passive AI: walking 32 px/s with turning at a timer/wall/house boundary, a small jump over a step, no chasing the player.
- `is_town_npc()`, no contact damage to the player in `damage_player`, town NPCs excluded from `despawn_npcs`.
- Sprite: `NPC_160` (32×60, 23 frames).
- Verified: `truffle_is_a_friendly_town_npc` (does not chase the player and does not damage it), golden regenerated (diff only the Truffle line), full `cargo test --workspace` green (932 tests), clippy green.
- Next: Phase 2 (housing, move-in, passing Hardmode from the save), 3 (shop), 4 (network), 5 (Truffle Spore).

## 2026-12-23 · M4: Town NPCs, Phase 2a (housing)

- `npc/town.rs`: `House` (room bounds in tiles, `rect()` in pixels, intersection), `find_house` (bounded flood fill: room 60–750 tiles, walls ≥50%, entrance-door/platform, rectangularity, skip occupied houses), `mushroom_tiles` (counting Mushroom Grass around the house for Truffle).
- Fixed a bug: boundary tiles are no longer marked `seen` — otherwise the outer traversal "ate" the room door and the room was rejected.
- Verified: 5 unit tests (valid room with a door; rejection without an entrance; rejection of a tiny room; skipping an occupied house; counting mushroom tiles), full `cargo test --workspace` green (937 tests), clippy green.
- Next: Phase 2b — move-in in `GameState` (5 s timer, spawn in the house, `set_hardmode` for passing it from the save).

## 2026-12-23 · M4: Town NPCs, Phase 2b (move-in)

- `GameState`: `town_timer` field, check every 5 s (`update_town_npcs` in `tick`).
- Move-in: for each available town species (Hardmode gate from the registry, no live instance) a house is searched within 100×70 tiles around the player; occupied houses are excluded; Truffle requires ≥100 Mushroom Grass around the house (margin 12).
- `Npc::set_town_home` / `Npc::town_home`; `npc::town` became a public module.
- `set_hardmode` already existed; passing Hardmode from the loaded world (`LoadedWorld` → host) is not done yet.
- Verified: `a_truffle_moves_into_a_mushroom_house` (a room with a door and a mushroom biome → Truffle moves in), 5 housing unit tests, full `cargo test --workspace` green (938 tests), clippy green.

## 2026-12-23 · M4: Town NPCs, Phase 2c (passing Hardmode)

- `LoadedWorld` got `hard_mode` from `.wld` (`info.hard_mode()`), for generated worlds — `false`.
- `EmbeddedServer::start` accepts `hard_mode`, the host calls `GameState::set_hardmode`, and `app.rs` passes the loaded world's value.
- Verified: clippy green, full `cargo test --workspace` green (938 tests). The positive path (a real hardmode save) is not covered by a test: there is no hardmode `.wld` sample in the repository; flag parsing is covered by `terka-saves` tests.
- Next: Phase 3 (Truffle shop), Phase 4 (network), Phase 5 (Truffle Spore).

## 2026-12-23 · M4: Town NPCs, Phase 3a (shop data)

- `npc/town.rs`: `items` module (coins and Truffle goods), coin denominations (`COPPER`/`SILVER`/`GOLD`/`PLATINUM`), `ShopCondition`, `ShopEntry`, `ShopProgress`, `ShopOffer`, `TRUFFLE_SHOP` (7 rows: 4 always, 2 after a mech boss, 1 after Plantera; Pylon deferred), `shop_entries`, `resolve_shop`, `pay_coins` (payment in higher denominations with change).
- `item.rs`: 11 new `ItemDefinition` (ids 119–129) — coins (copper/silver/gold/platinum) and shop goods.
- Verified: 8 town unit tests (progress filter, payment with change, insufficient coins), full `cargo test --workspace` green (941 tests), clippy green.
- Next: Phase 3b — local shop UI (`shop.rs`, opening by clicking on the NPC).

## 2026-12-23 · M4: Town NPCs, Phase 3b (shop UI)

- New `crates/terka-client/src/shop.rs`: panel layout, atomic purchase (inventory clone → payment → grant), price formatting; 4 unit tests.
- `app.rs`: `open_shop` state (NPC net_id), opening by right-clicking a town NPC with a non-empty shop, auto-closing when the NPC leaves (30 tiles), Escape, clicking rows, panel and "Shop" text with names and prices; the text was moved into `shop_text` so that `hud_text` stays under the complexity limit.
- World progress for shop rows is not tracked by the client yet: only always-available rows are shown (`ShopProgress::default()`).
- Incidental: found the cause of hanging background builds: accumulated cargo/rustc processes competed for the target directory lock; the processes were stopped.
- Verified: 4 shop tests, full `cargo test --workspace` green (945 tests), clippy green.

## 2026-12-23 · M4: Town NPCs, Phase 5 (Truffle Spore)

- `Npc::take_town_attack` (2.5 s cooldown in `TownState`) and `Hazard { friendly, owner_npc }` fields: friendly hazards hit hostile NPCs but not players, not town NPCs and not the owner.
- `ProjectileType::TruffleSpore` (Projectile 590, 96×20) and server spawn: every 2.5 s Truffle looks for the nearest hostile NPC within 40 tiles and fires a spore (damage 20 — design value, 240 px/s).
- Sprite: `Projectile_590` (96×20, measured).
- Verified: `the_truffle_defends_itself_with_spores` (a slime takes damage), full `cargo test --workspace` green (946 tests), clippy green.
- Remaining per ADR 0011: Phase 4 (networked shop).

## 2026-12-23 · M4: Flying Snake

- Flying Snake (original NPC 226): `NpcType::FlyingSnake = 282`, 32×20 (provisional, hitbox not published), 260 HP, damage 85, defense 28, KB resist 0.35.
- AI: shared `Ai::Bat { timer }` (Bat AI, a "jerky" flight to the player) — matches the original aiStyle 14.
- Spawn: added to `UNDERGROUND` (Jungle Temple not modeled), no Hardmode gate.
- Sprite: `NPC_226` (64×62, 4 frames; sheet 64×248).
- Spec: docs/specs/npc_flying_snake.md.
- Verified: `flying_snake_matches_the_original`, golden snapshots regenerated (diff only the Flying Snake line), full `cargo test --workspace` green (947 tests), clippy green.

## 2026-12-23 · M4: Antlion Larva

- Antlion Larva (original NPC 582): `NpcType::AntlionLarva = 283`, 18×14 (provisional, hitbox not published), 30 HP, damage 10, defense 2, KB resist 0.25.
- `Ai::AntlionLarva { jump_timer }`: `update_fighter` with `LARVA_FIGHTER` (180 px/s, high jump).
- Spawn: not added to the tables (in the original only from Antlion Eggs), available via `--spawn-npc`; hardmode flag in the registry `false`.
- Sprite: `NPC_582` (34×36, 4 frames; sheet 34×144).
- Spec: docs/specs/npc_antlion_larva.md.
- Verified: `antlion_larva_matches_the_original`, golden snapshots regenerated (diff only the Antlion Larva line), full `cargo test --workspace` green (948 tests), clippy green.

## 2026-12-23 · M4: Angry Dandelion

- Angry Dandelion (original NPC 628): `NpcType::AngryDandelion = 284`, 22×40 (secondary data), 50 HP, damage 15, defense 0, KB resist 1.0; immobile.
- `Ai::AngryDandelion { attack_timer, aiming }`: aims within a 62.5×12.5 tile rectangle with line of sight and fires every 0.67 s (one seed; the original releases 1–3).
- Projectile: `ProjectileType::DandelionSeed` (Projectile 836, 4×4), damage 14, 240 px/s, only if the wind is not against the target.
- Spawn: added to `FOREST_DAY` (Windy Day not modeled), the day test allow-list extended.
- Sprites: `NPC_628` (70×46, 17 frames), `Projectile_836` (14×20).
- Spec: docs/specs/npc_angry_dandelion.md.
- Verified: `angry_dandelion_matches_the_original_and_fires_seeds`, golden snapshots regenerated (diff only the Angry Dandelion line), full `cargo test --workspace` green (949 tests), clippy green.

## 2026-12-23 · M4: Beetles (Cochineal/Cyan/Lac Beetle)

- Beetle family (original NPCs 217/218/219): `NpcType::CochinealBeetle = 285`, `CyanBeetle = 286`, `LacBeetle = 287`; all 28×20 (secondary data), 40 HP, damage 20, defense 10.
- Shared `Ai::Beetle { jump_timer }`: `update_fighter` with `BEETLE_FIGHTER` (100 px/s).
- Spawn: all three in `UNDERGROUND` (Cavern/Ice/Jungle not modeled), Hardmode flag `false`.
- Sprites: `NPC_217` (34×24, 2 frames), `NPC_218` (34×22, 2), `NPC_219` (32×28, 2).
- Spec: docs/specs/npc_beetles.md.
- Verified: `beetles_match_the_original`, golden snapshots regenerated (diff only the three beetle lines), full `cargo test --workspace` green (950 tests), clippy green.

## 2026-12-23 · M4: Yeti

- Yeti (original NPC 343): `NpcType::Yeti = 288`, 38×48 (provisional), 3500 HP, damage 140, defense 50, KB resist 100%.
- `Ai::Yeti { jump_timer }`: `update_fighter` with `YETI_FIGHTER` (120 px/s).
- Spawn: added to `FROST_MOON_ENEMIES`, Hardmode flag in the registry.
- Sprite: `NPC_343` (82×90, 10 frames; sheet 82×900).
- Spec: docs/specs/npc_yeti.md.
- Verified: `yeti_matches_the_original`, golden snapshots regenerated, full `cargo test --workspace` green (951 tests), clippy green.

## 2026-12-23 · M4: Nutcracker

- Nutcracker (original NPC 348/349): `NpcType::Nutcracker = 289` (1800 HP, damage 80, defense 26, KB 0.60) and `NpcType::SpinningNutcracker = 290` (1800 HP, damage 100, defense 42, KB 0.90), both 24×56 (provisional).
- `Ai::Nutcracker { jump_timer }`: at HP < 55%, form 348 transforms into 349 (`transform`, health preserved); speeds 120 and 372 px/s.
- Spawn: added to `FROST_MOON_ENEMIES`, Hardmode flag in the registry.
- Sprites: `NPC_348` (9 frames of 66×98), `NPC_349` (8 frames of 66×98).
- Spec: docs/specs/npc_nutcracker.md.
- Verified: `nutcracker_becomes_a_spinning_form_below_half_health`, full `cargo test --workspace` green (952 tests), clippy green.

## 2026-12-23 · M4: Krampus

- Krampus (original NPC 351): `NpcType::Krampus = 291`, 18×90 (secondary data), 2500 HP, damage 100, defense 40, KB resist 0.90.
- `Ai::Krampus { jump_timer }`: `update_fighter` with `KRAMPUS_FIGHTER` (120 px/s).
- Spawn: added to `FROST_MOON_ENEMIES` (5 entries), Hardmode flag in the registry.
- Sprite: `NPC_351` (82×134, 10 frames; sheet 82×1340).
- Spec: docs/specs/npc_krampus.md.
- Verified: `krampus_matches_the_original`, golden snapshots regenerated, full `cargo test --workspace` green (953 tests), clippy green.

## 2026-12-23 · M4: Elf Archer

- Elf Archer (original NPC 350): `NpcType::ElfArcher = 292`, 18×40 (provisional), 900 HP, damage 70, defense 30, KB resist 0.55.
- AI: reused `Ai::SkeletonArcher { jump_timer, attack_timer, aiming }` (fighter-archer).
- Projectile: the server branch for Elf Archer fires `ProjectileType::Arrow`, damage 90, 480 px/s (projectile), On Fire! 7 s in 1/3 of cases.
- Spawn: added to `FROST_MOON_ENEMIES` (6 entries), Hardmode flag in the registry.
- Sprites: `NPC_350` (46×48, 20 frames), `Projectile_82` (14×32, the shared Arrow mapping is already in the sprite).
- Spec: docs/specs/npc_elf_archer.md.
- Verified: `elf_archer_matches_the_original_and_fires`, golden snapshots regenerated, full `cargo test --workspace` green (954 tests), clippy green.

## 2026-12-23 · M4: Present Mimic

- Present Mimic (original NPC 341): `NpcType::PresentMimic = 293`, 24×24 (secondary data), 900 HP, damage 100, defense 32, KB resist 0.75; reuses `Ai::Mimic`.
- `frame_override` is type-aware: Present Mimic shows frame 0 while disguised and frames 1–5 when revealed; the regular Mimic is unchanged.
- Spawn: added to `FROST_MOON_ENEMIES` (7 entries), Hardmode flag in the registry.
- Sprite: `NPC_341` (32×32, 9 frames; sheet 32×288).
- Spec: docs/specs/npc_present_mimic.md.
- Verified: `present_mimic_matches_the_original`, golden snapshots regenerated, full `cargo test --workspace` green (955 tests), clippy green.

## 2026-12-23 · M4: Santa-NK1

- Santa-NK1 (original NPC 346): `NpcType::SantaNK1 = 294`, 112×140 (secondary data), 18000 HP, damage 120, defense 56, KB resist 1.0.
- `Ai::SantaNK1 { attack_timer }`: hovers toward the player (80 px/s), attack interval `0.13 + 0.14·HP/max` s.
- Server: weighted selection of one of four weapons per attack (bullet/rocket/present/spike) with damage 72/84/100/160, 360 px/s. New `ProjectileType::Missile` (58), `Present` (59), `Spike` (60); `DeadeyeBullet` already uses `Projectile_180`.
- Spawn: `FROST_MOON_ENEMIES` (8 entries), Hardmode flag in the registry.
- Sprites: `NPC_346` (hypothesis: 8 frames of 126×180), `Projectile_350` (16×32), `351` (46×58, 2 frames), `352` (30×30).
- Spec: docs/specs/npc_santa_nk1.md.
- Verified: `santa_nk1_matches_the_original_and_attacks`, golden snapshots regenerated, full `cargo test --workspace` green (956 tests), clippy green.

## 2026-12-23 · M4: Flocko

- Flocko (original NPC 352): `NpcType::Flocko = 295`, 24×24 (provisional), 450 HP, damage 75, defense 8, KB resist 0.60.
- AI: shared `Ai::Flying` (direct flight to the target with collision).
- Spawn: added to `FROST_MOON_ENEMIES` (9 entries), Hardmode flag in the registry.
- Sprite: `NPC_352` (58×58, 6 frames; sheet 58×348).
- Spec: docs/specs/npc_flocko.md.
- Verified: `flocko_matches_the_original`, golden snapshots regenerated, full `cargo test --workspace` green (957 tests), clippy green.

## 2026-12-23 · M4: Mourning Wood

- Mourning Wood (original NPC 325): `NpcType::MourningWood = 296`, 60×80 (provisional), 14000 HP, damage 120, defense 34, KB resist 1.0.
- `Ai::MourningWood { attack_timer }`: walks at 60 px/s with gravity, no jumps, attacks once every 1.5 s.
- Projectiles: new `ProjectileType::FlamingWood` (61) and `GreekFire` (62); the server picks 50/50, damage 100/80, 300 px/s, Greek Fire has gravity 720.
- Spawn: `PUMPKIN_MOON_ENEMIES` (4 entries), Hardmode flag in the registry.
- Sprite: `NPC_325` (hypothesis: 8 frames of 248×235; sheet 248×1880).
- Spec: docs/specs/npc_mourning_wood.md.
- Verified: `mourning_wood_matches_the_original_and_attacks`, full `cargo test --workspace` green (958 tests), clippy green.

## 2026-12-23 · M4: Headless Horseman

- Headless Horseman (original NPC 315): `NpcType::HeadlessHorseman = 297`, 60×50 (provisional), 5000 HP, damage 130, defense 40, KB resist 1.0.
- `Ai::HeadlessHorseman { jump_timer, attack_timer }`: Unicorn AI via `update_ground_fighter` with `HORSEMAN_FIGHTER` (300 px/s); attacks once every 3 s.
- Projectile: `ProjectileType::PumpkinHead` (Projectile 1001, 26×28), damage 80, 240 px/s; homing and wave trajectory are not implemented.
- Spawn: `PUMPKIN_MOON_ENEMIES` (5 entries), Hardmode flag in the registry.
- Sprite: `NPC_315` (116×90, 11 frames; sheet 116×990).
- Spec: docs/specs/npc_headless_horseman.md.
- Verified: `headless_horseman_matches_the_original`, golden snapshots regenerated, full `cargo test --workspace` green (959 tests), clippy green.

## 2026-12-23 · M4: Elf Copter

- Elf Copter (original NPC 347): 50×50 (secondary data), 1200 HP, damage 60, defense 28, KB resist 0.60, `no_collision`.
- `Ai::ElfCopter { attack_timer, aiming }`: flies toward the player through blocks (140 px/s), shoots once every 0.6 s when the target is ≤700 px and in line of sight.
- Projectile: `ProjectileType::DeadeyeBullet` (Projectile 180), damage 64, 480 px/s.
- Spawn: `FROST_MOON_ENEMIES` (10 entries), Hardmode flag in the registry.
- Sprite: `NPC_347` (84×60, 8 frames; sheet 84×480).
- Spec: docs/specs/npc_elf_copter.md.
- Verified: `elf_copter_matches_the_original_and_fires`, golden snapshots regenerated, full `cargo test --workspace` green (960 tests), clippy green.

## 2026-12-23 · M4: Pirate Captain and Parrot

- Pirate Captain (original NPC 216): `NpcType::PirateCaptain = 299`, 18×40 (provisional), 3000 HP, damage 70, defense 30, KB resist 1.0.
- `Ai::PirateCaptain { jump_timer, attack_timer }`: fighter + attack once every 1 s; the server alternates Deadeye Bullet (damage 30, 480 px/s) and Cannonball (damage 200, 300 px/s).
- Parrot (original NPC 252): `NpcType::Parrot = 300`, 32×32 (secondary data), 100 HP, damage 80, defense 12, KB resist 0.30; shared `Ai::Flying`.
- Spawn: both added to `PIRATE_ENEMIES` (4 entries), Hardmode flag in the registry.
- Sprites: `NPC_216` (60×60, 20 frames), `NPC_252` (44×44, 5 frames).
- Specs: docs/specs/npc_pirate_captain.md, docs/specs/npc_parrot.md.
- Verified: `pirate_captain_matches_the_original`, `parrot_matches_the_original`, golden snapshots regenerated, full `cargo test --workspace` green (962 tests), clippy green.

## 2026-12-23 · M4: Town NPCs, Phase 4a (shop protocol)

- New `crates/terka-net/src/shop_sync.rs`: extension message `SHOP_SYNC` (id 255; 254 is taken by chests) with kinds OPEN/CONTENTS/BUY/CLOSE, `ShopRow { item, price }` (price in copper, `u32`), limit of 64 rows, validation of kind and of rows with a price but no item; 7 unit tests.
- Registered in `terka-net/src/lib.rs`.
- Verified: `cargo test -p terka-net shop_sync` (7 tests), full `cargo test --workspace` green (969 tests), clippy green.
- Next: server-side handling of SHOP_OPEN/BUY and the client shop in connected mode.

## 2026-12-23 · M4: Crimslime, Toxic Sludge and Umbrella Slime

- Crimslime (original NPC 183): `NpcType::Crimslime = 301`, 44×33 (secondary data), 200 HP, damage 60, defense 26, KB resist 0.
- Toxic Sludge (original NPC 141): `NpcType::ToxicSludge = 302`, 37×30 (secondary data, scale 1.1), 150 HP, damage 50, defense 18, KB resist 0.20.
- Umbrella Slime (original NPC 225): `NpcType::UmbrellaSlime = 303`, 24×18 (provisional), 35 HP, damage 10, defense 5, KB resist 0.25.
- All three use the shared `Ai::Slime`; contact debuffs: Crimslime — Darkness 25% for 15 s, Toxic Sludge — Poisoned 50% for 10 s, Umbrella Slime — no debuff.
- Spawn: Crimslime and Toxic Sludge added to `UNDERGROUND` (142 entries; Crimson/Corruption are not modeled), Umbrella Slime is added to the pool when raining on the surface. Hardmode flags: Crimslime and Toxic Sludge — true, Umbrella Slime — false.
- Sprites: `NPC_183` (44×34, 2 frames), `NPC_141` (60×36, 3 frames), `NPC_225` (24×30, 2×4 grid — inferred by analogy).
- Specs: docs/specs/npc_crimslime.md, docs/specs/npc_toxic_sludge.md, docs/specs/npc_umbrella_slime.md.
- Verified: `crimslime_matches_the_original`, `toxic_sludge_matches_the_original`, `umbrella_slime_matches_the_original`, golden snapshots regenerated, full `cargo test --workspace` green (972 tests), clippy green.

## 2026-12-23 · M4: Town NPCs, Phase 4b (server shop)

- `terka-net`: queue of `SHOP_SYNC` from clients (`take_pending_shops`, limit 1024), `ServerMessage::Shop`, `send_shop` on the client and split sender.
- `terka-entities`: shared `town::buy` (atomic purchase via an inventory clone); client `shop::buy` delegates to it.
- `terka-server`: `apply_shop_sync` — SHOP_OPEN responds with SHOP_CONTENTS rows from the server table `shop_entries`/`resolve_shop`; SHOP_BUY validates the NPC by net_id, takes the price only from the server, deducts coins and grants the item, then sends the client the updated inventory with a new sequence.
- Client: connected mode opens the shop via SHOP_OPEN, shows the server rows, buys via SHOP_BUY and closes via SHOP_CLOSE; local purchase remains for single-player.
- Limitation: there is no distance check to the NPC (same as for chests), and world progression for shop rows is not modeled.
- Verified: TCP test `shop_rows_are_requested_and_bought` (server returns Truffle rows, buying Mushroom Cap for 2 gold deducts coins and grants the item), full `cargo test --workspace` green (973 tests), clippy green.

## 2026-12-23 · M4: Goblin Archer and Frost Legion (Snowman Gangsta, Mister Stabby, Snow Balla)

- Goblin Archer (original NPC 111): `NpcType::GoblinArcher = 304`, 17×36 (secondary data), 80 HP, damage 20, defense 6, KB resist 0.30; reused `Ai::SkeletonArcher`; the server fires a wooden arrow (`ProjectileType::Arrow`, damage 22, 360 px/s).
- Snowman Gangsta (NPC 143): `NpcType::SnowmanGangsta = 305`, 26×40 (provisional), 200 HP, damage 50, defense 20, KB resist 0.40; bullet `ProjectileType::SnowmanBullet` (65) flies strictly horizontally, damage 50 (not published), 360 px/s.
- Mister Stabby (NPC 144): `NpcType::MisterStabby = 306`, 26×40 (provisional), 240 HP, damage 65, defense 26, KB resist 0.40; shared `Ai::Skeleton`.
- Snow Balla (NPC 145): `NpcType::SnowBalla = 307`, 26×40 (secondary data), 220 HP, damage 55, defense 22, KB resist 0.40; snowball `ProjectileType::SnowBall` (64), damage 70, 300 px/s, gravity 720.
- Frost Legion as an event is not implemented: snowmen currently have no natural spawn (documented in the specs). Goblin Archer added to `GOBLIN_ENEMIES` (4 entries); test `invasion_spawns_goblins` generalized to any goblin species.
- Sprites: `NPC_111` (56×56, 21 frames), `NPC_143` (32×58, 8), `NPC_144` (70×58, 5), `NPC_145` (28×58, 14), `Projectile_109` (14×14), `Projectile_110` (2×20).
- Specs: docs/specs/npc_goblin_archer.md, npc_snowman_gangsta.md, npc_mister_stabby.md, npc_snow_balla.md.
- Verified: full `cargo test --workspace` green (980 tests), clippy green.

## 2026-12-23 · M4: Martian Officer, Gigazapper and Martian Walker

- Martian Officer (original NPC 383): `NpcType::MartianOfficer = 308`, 28×42 (provisional), 300 HP, damage 75, defense 50, KB resist 0.75; `Ai::MartianOfficer` with Bubble Shield (1000 HP, defense 20, restored 3 s after destruction; while the shield is up, the officer is invulnerable).
- Gigazapper (NPC 389): `NpcType::Gigazapper = 309`, 30×44 (provisional), 600 HP, damage 75, defense 38, KB resist 0.70; shared `Ai::SkeletonArcher`; spear `ProjectileType::GigazapperSpear` (66) with `Projectile_437` (14×16), damage 50, 360 px/s, Electrified 6 s.
- Martian Walker (NPC 520): `NpcType::MartianWalker = 310`, 60×90 (provisional), 2000 HP, damage 60, defense 40, KB resist 1.0; `Ai::MartianWalker` — fighter at 240 px/s and a laser once every 0.25 s when the target is ≤700 px, in line of sight and on the ground; `ProjectileType::MartianWalkerLaser` (67) with `Projectile_592` (6×46), damage 70, 600 px/s.
- `BuffKind::Electrified` added (id 20); the "moving hurts" effect is not wired.
- Spawn: all three in `MARTIAN_MADNESS_ENEMIES` (4 entries), Hardmode flags in the registry.
- Sprites: `NPC_383` (32×46, 9 frames), `NPC_389` (42×46, 9), `NPC_520` (100×114, 8), `Projectile_437` (14×16), `Projectile_592` (6×46).
- Specs: docs/specs/npc_martian_officer.md, npc_gigazapper.md, npc_martian_walker.md.
- Verified: full `cargo test --workspace` green (983 tests), clippy green.

## 2026-12-23 · M4: Scutlix and Scutlix Gunner (mount + rider pair)

- Scutlix (original NPC 391): `NpcType::Scutlix = 311`, 60×40 (secondary data), 600 HP, damage 85, defense 30, KB resist 0.90; `Ai::ScutlixMount` (fighter).
- Scutlix Gunner (NPC 390): `NpcType::ScutlixGunner = 312`, 18×40 (secondary data), 350 HP, damage 65, defense 30, KB resist 0; `Ai::ScutlixGunner` with a laser (`ProjectileType::ScutlixLaser` (68) with `Projectile_438`, 6×46), damage 60, 600 px/s, interval 0.67 s (extrapolated from Ray Gunner).
- Linkage per the oracle's ADR decision: `MountPair { mount, rider }` in `GameState` modeled after `prime_arms`; `add_npc` creates a rider when Scutlix spawns, `update_mounts` pins it to the mount and removes the pair when either side dies (`dismount()` leaves the survivor independent). Networking unchanged: each half is synced by its own `NpcSync`.
- Spawn: `Scutlix` in `MARTIAN_MADNESS_ENEMIES` (5 entries); the rider is created by the link and does not count as a separate event point.
- Sprites: `NPC_391` (90×81, 4 frames), `NPC_390` (32×52, 5 frames).
- Spec: docs/specs/npc_scutlix.md.
- Verified: `scutlix_pair_matches_the_original`, `a_rider_sits_on_its_mount`, `a_scutlix_spawns_with_its_gunner_and_stays_mounted`, `killing_a_mount_frees_its_gunner`, golden snapshots regenerated, full `cargo test --workspace` green (987 tests), clippy green.

## 2026-12-23 · M4: Tesla Turret and Gray Grunt

- Tesla Turret (original NPC 387): `NpcType::TeslaTurret = 313`, 20×50 (secondary data), 200 HP, damage 10, defense 40, KB resist 1.0; `Ai::TeslaTurret` — stationary, 2 s deployment with invulnerability, bolt every 3 s; a hit schedules the next bolt in 1.5 s.
- Electric Bolt: `ProjectileType::ElectricBolt` (69) with `Projectile_435` (34×64), damage 70, 360 px/s, Electrified 5 s with 2/3 chance.
- Gray Grunt (NPC 385): `NpcType::GrayGrunt = 314`, 26×44 (provisional), 750 HP, damage 80, defense 30, KB resist 1.0; shared `Ai::Skeleton`.
- Spawn: Gray Grunt added to `MARTIAN_MADNESS_ENEMIES` (6 entries); Tesla Turret does not spawn from the event (in the original it is built by an engineer), Hardmode flag in the registry.
- Sprites: `NPC_387` (32×52, 2 frames), `NPC_385` (28×44, 9 frames), `Projectile_435` (34×64).
- Specs: docs/specs/npc_tesla_turret.md, docs/specs/npc_gray_grunt.md.
- Verified: full `cargo test --workspace` green (989 tests), clippy green.

## 2026-12-23 · M4: Martian Engineer

- Martian Engineer (original NPC 386): `NpcType::MartianEngineer = 315`, 18×40 (secondary data), 400 HP, damage 40, defense 34, KB resist 0.60.
- `Ai::MartianEngineer { jump_timer, build_timer }`: fighter; every 3 s it looks for a turret spot (3×4 free and no lava above solid floor in a 5×5 rectangle) and leaves a `turret_request`; a hit sets the timer to 1 s.
- `GameState::build_engineer_turrets` creates Tesla Turrets with a limit of `TURRETS_PER_ENGINEER = 4` per living engineer.
- Spawn: `MARTIAN_MADNESS_ENEMIES` (7 entries), Hardmode flag in the registry.
- Sprite: `NPC_386` (32×46, 11 frames).
- Spec: docs/specs/npc_martian_engineer.md.
- Limitation: NPCs have no debuffs, so Confused rules are documented but not modeled.
- Verified: `martian_engineer_matches_the_original`, `a_martian_engineer_builds_a_tesla_turret`, golden snapshots regenerated, full `cargo test --workspace` green (991 tests), clippy green.

## 2026-12-23 · M4: Martian Probe and Ray Gunner

- Martian Probe (original NPC 399): `NpcType::MartianProbe = 316`, 30×30 (provisional), 500 HP, damage 5, defense 5, KB resist 1.0.
- `Ai::MartianProbe { escape_timer, detected }`: flies; with the player within 800 px (radius not published) and in line of sight, it switches to fleeing — `no_collision`, climb 240 px/s, timer 3 s or world top → `probe_escape`. `GameState::apply_probe_escapes` starts Martian Madness (if the event is not active), and the probe disappears.
- Ray Gunner (NPC 382): `NpcType::RayGunner = 317`, 18×40 (secondary data), 350 HP, damage 50, defense 25, KB resist 0.65; reused `Ai::ScutlixGunner` in on-foot mode (laser every 0.67 s) — in the original the Scutlix rider literally turns into a Ray Gunner.
- Spawn: Ray Gunner in `MARTIAN_MADNESS_ENEMIES` (8 entries); natural probe spawning is not wired (its Space/outer-thirds conditions are not modeled), Hardmode flags in the registry.
- Sprites: `NPC_399` (42×80, 8 frames), `NPC_382` (40×46, 9 frames).
- Specs: docs/specs/npc_martian_probe.md, docs/specs/npc_ray_gunner.md.
- Verified: `martian_probe_matches_the_original`, `a_martian_probe_escape_starts_martian_madness`, `ray_gunner_matches_the_original_and_fires`, golden snapshots regenerated, full `cargo test --workspace` green (994 tests), clippy green.

## 2026-12-23 · M4: Brain Scrambler

- Brain Scrambler (original NPC 381): `NpcType::BrainScrambler = 318`, 18×40 (secondary data), 350 HP, damage 50, defense 25, KB resist 0.65; reused the on-foot `Ai::ScutlixGunner` (bolt every 0.67 s).
- Brain Scrambling Bolt: `ProjectileType::BrainScramblingBolt` (70) with `Projectile_436` (26×56), damage 48, 360 px/s (speed not published), Confused 5 s with 3/5 chance.
- Spawn: `MARTIAN_MADNESS_ENEMIES` (9 entries), Hardmode flag in the registry.
- Sprite: `NPC_381` (40×48, 9 frames).
- Spec: docs/specs/npc_brain_scrambler.md.
- Verified: `brain_scrambler_matches_the_original_and_fires`, golden snapshots regenerated, full `cargo test --workspace` green (995 tests), clippy green.

## 2026-12-23 · M4: Fishing, foundation (Fishing Power and bite math)

- New `terka-entities::fishing`: `FishingGear { rod, bait, item_bonus, chum }`, `FishingContext { time, raining, cloudy, moon, blood_moon, water_tiles, liquid }`, `MoonPhase` (8-night cycle, multipliers ×1.1/×1.05/×1.0/×0.95/×0.9).
- `clock_hour` maps the project's compressed cycle onto the original's hours (day 4:30–19:30, night 19:30–4:30); `time_multiplier` reproduces the wiki windows (×1.3 morning/evening, ×0.8 daytime and deep night).
- `weather_multiplier` (Cloudy ×1.1, Rain ×1.2 are additive), `size_factor` (linear penalty: 75 tiles → 0.25, 300+ → 1.0 for water; 50/200 for honey), `can_fish` (minimum 75/50; Shimmer and lava cancel).
- `fishing_power` = gear × time × weather × moon (Blood Moon replaces the phase) × size + Chum Bucket × size.
- `catch_counter_gain`, `bite_chance` (clamp 100), `reel_time`, `bait_loss_chance` (Tackle Box), `line_break_chance` (High Test Fishing Line), `water_body_tiles` (flood fill of connected liquid, cap 4096).
- 10 unit tests; `docs/specs/fishing.md` moved to "partial" status.
- Verified: `cargo test -p terka-entities fishing` (10 tests), full `cargo test --workspace` green (1005 tests), clippy green.

## 2026-12-23 · M4: Fishing, bobber state machine and catch categories

- `Bobber` (power, high_test_line, seed) in `terka-entities::fishing`: states Idle/Waiting/Biting/Caught/Lost; the counter grows by `2.5 + 23·FP/600`, at >660 a `(75+FP)/2 %` check is performed with the counter reset.
- Bite: 2–3 "tugs", window `reel_timer = FP + 91..240`, decreases by 1–3 per tick; missing the window → Lost. `reel()` during a bite → Caught, but without High Test Fishing Line there is a 1/7 chance of snapping.
- `CatchQuality` (Ord) and `CatchKind { Junk, Crate, Fish(quality) }`; `junk_chance` = ((49−FP)/50)² only with a size penalty and FP < 49; `quality_denominator` (150/300/1050/2250/4500, divided by FP), `crate_denominator` (10 or 4 with Crate Potion); `catch_kind` checks junk → crate → qualities from rarest to common.
- 7 new unit tests (17 in the module).
- Verified: full `cargo test --workspace` green (1012 tests), clippy green.

## 2026-12-23 · M4: Fishing, crates and Blood Moon

- `CatchBiome` (12 groups) and `CrateType` (11 families): `crate_type` picks the biome family of the crate (Jungle, Corrupt, Crimson, Hallowed, Dungeon, Frozen, Oasis, Ocean, Obsidian, Wooden by default); the standard Wooden/Iron/Golden tiers are not modeled.
- `BloodMoonCatch` and `blood_moon_catch(rng, hardmode, chum_caster)`: 1/6 chance of an enemy (1/3 with Chum Caster); Pre-Hardmode — Zombie Merman or Wandering Eye Fish (50/50); Hardmode — Dreadnautilus 1/10, otherwise four enemies equally.
- `docs/specs/fishing.md` expanded with clean-room tables: 11 rods with power, 46 baits (key ones with power), accessories and bonuses, fish by biome, crates, quest fish, junk and the Blood Moon substitution.
- 2 new unit tests (19 in the module).
- Verified: full `cargo test --workspace` green (1014 tests), clippy green.

## 2026-12-23 · M4: Fishing, client slice (items and session)

- Item space: `Wood Fishing Pole` (130), `Worm` (131), fish Bass/Trout/Salmon/Neon Tetra/Ebonkoi/Princess Fish (132–137), `Wooden Crate` (138), `Old Shoe` (139) in the shared `ItemRegistry::prototype`.
- `terka-entities::fishing`: `pole_power` (Wood 5), `bait_power` (Worm 25), `catch_item` (quality → fish, crate/junk).
- New `terka-client::fishing::FishingSession`: power from rod/bait/time/water body size, `can_cast_at`, bobber advancement, `reel` → `Catch { item, bait_consumed }`.
- `app.rs`: `fishing` state; RMB with a rod near water casts a bobber into the cursor's tile (requires ≥75 connected tiles), a second RMB during a bite pulls the catch into the inventory and consumes bait with a chance; the bobber is drawn as an overlay (red during a bite); a rod and 20 worms are added to the starting inventory; fishing is currently disabled in connected mode (no network protocol).
- `docs/specs/fishing.md`: added tackle (11 rods, baits, accessories) and a fish-by-biome table.
- Verified: `a_cast_in_water_builds_power`, `small_water_cannot_be_fished`, `a_bite_can_be_reeled_into_a_catch`, `fishing_items_are_known`, full `cargo test --workspace` green (1018 tests), clippy green.

## 2026-12-23 · M4: Fishing, Angler quests (data)

- `terka-entities::fishing`: `QuestPlace` (18 fishing spots), `QuestFish { name, place }`, `QUEST_FISH` (all 41 quest fish in the original table order) and `daily_quest(rng, corruption)` — selects the quest of the day, never assigning fish from an absent "evil" biome (Corruption ↔ Crimson).
- `docs/specs/fishing.md`: Angler section (rescue and move-in, daily quest at 4:30, fish holding limit, fixed and random rewards, accessories, coin formula, bait).
- 2 new unit tests (22 in the fishing module).
- Verified: `every_quest_fish_is_listed`, `daily_quests_skip_the_absent_evil_biome`, full `cargo test --workspace` green (1020 tests), clippy green.

## 2026-12-23 · M4: Fishing, Angler quest state

- `QuestState { day, fish, delivered }`: `new` (first quest), `advance` (reroll only when the day changes), `can_catch` (quest not turned in and fish not yet in the inventory), `deliver` (turn-in strictly one-time).
- 2 new unit tests (24 in the fishing module).
- Verified: `quests_advance_once_per_day`, `a_quest_fish_is_delivered_once`, full `cargo test --workspace` green (1022 tests), clippy green.

## 2026-12-23 · M4: Angler as a town NPC

- Angler (original NPC 369): `NpcType::Angler = 319`, 24×40 (provisional), 250 HP, damage 10, defense 15, KB resist 0.50, `Ai::TownNpc`, pre-Hardmode.
- `update_town_npcs` now iterates `[Truffle, Angler]`; a bug was also fixed along the way: an occupied house is immediately added to `occupied`, otherwise two NPCs could get the same house.
- Sprite: `NPC_369` (40×58, 23 frames by sheet arithmetic 40×1334; grid not published).
- Spec: docs/specs/npc_angler.md; Sleeping Angler, rescue from the Ocean and throwing Frost Daggerfish are not implemented.
- Verified: `an_angler_moves_into_a_house`, `a_truffle_moves_into_a_mushroom_house`, golden snapshots regenerated, full `cargo test --workspace` green (1023 tests), clippy green.

## 2026-12-23 · M4: Fishing, Angler rewards

- `FixedReward`/`fixed_reward`: milestones 5 (Fuzzy Carrot), 10 (Angler Hat), 15 (Angler Vest), 20 (Angler Pants), 25 (Bottomless Water Bucket), 30 (Golden Fishing Rod).
- `coin_units`/`coin_reward`: exact wiki formula `floor(floor(floor((Quests+50)/2) · R · 0.0015) · 1.5)` with R = 50–200, ×2 in Hardmode, ×2 in Expert. Conversion of "units" to copper is not published: in the project 1 unit = 1 silver, cap 99 silver below 100 units and 10 gold above.
- `QuestBait`/`bait_reward`: Master Bait 1/15, otherwise Journeyman 1/5, otherwise Apprentice; 1–7 pieces.
- 3 new unit tests (27 in the fishing module).
- Verified: `fixed_rewards_land_on_milestones`, `coin_rewards_grow_and_scale`, `bait_rewards_cover_every_kind`, full `cargo test --workspace` green (1026 tests), clippy green.

## 2026-12-23 · M4: Fishing, Angler reward pools and quest panel

- Item space: 24 new entries 140–163 (Golden Fishing Rod, Hotline Fishing Hook, Fin Wings, Bottomless Water Bucket, Super Absorbant Sponge, Golden Bug Net, Fish Hook, Minecarp, Mermaid and Fish Costume sets, 7 accessories, Fishing/Sonar/Crate Potion); `pole_power`: Golden 50, Hotline 45.
- `ACCESSORY_POOL` (7 items) and `MainReward { Item, Set, Potions }` with `main_reward`: conditional rewards by the wiki's base chances in its order; accessories as one branch at 1/35 with a uniform pick among those not yet owned; otherwise potions 2–5 each. Exact chances of individual accessories are not published.
- Client: Angler quest panel on clicking the NPC (fish of the day and fishing spot, deterministic by world day), closes on click or Escape, background via `quest_hud`.
- 3 new unit tests (30 in the fishing module).
- Verified: `angler_main_rewards_respect_conditions`, `owned_accessories_are_never_rewarded`, `potion_fallback_comes_in_twos_to_fives`, full `cargo test --workspace` green (1029 tests), clippy green.

## 2026-12-23 · M4: Fishing, quest fish and quest delivery

- Item space: 48 new entries 164–211 (41 quest fish, Apprentice/Journeyman/Master Bait, Fuzzy Carrot and three Angler armor pieces) via the `simple` helper.
- `terka-entities::fishing`: `QUEST_FISH_ITEMS` (parallel to `QUEST_FISH`) and `quest_fish_item`; `bait_power` for the three Angler baits; `QuestBait::item`, `FixedReward::item`; `QuestState::can_catch`/`deliver` now work by item id.
- `terka-client::fishing::quest_reward_items`: milestone `fixed_reward`, main reward `main_reward`, coins `coin_reward` as coin items and bait `bait_reward`.
- `app.rs`: the Angler panel delivers fish from the inventory strictly through `QuestState`, counts completed quests and grants rewards into the inventory; the panel shows the turn-in status for today.
- 2 new unit tests in entities (31 in the fishing module) and 1 in the client (149 in the client library).
- Verified: `quest_items_and_rewards_are_mapped`, `a_delivered_quest_grants_rewards`, full `cargo test --workspace` green (1031 tests), clippy green.

## 2026-12-23 · M4: Fishing, pure biome catch table

- `CatchLayer` (Any/Underground), `CatchEntry { item, quality, chance, layer }`, `catch_table` and `pick_catch`: quality slots are checked independently from rarest to common, group rows in table order, underground rows only apply underground.
- `PURE_CATCHES`: underground Specular Fish (Plentiful 33%, Uncommon 25%), Armored Cavefish (Uncommon 75%), Stinkfish (Rare 100%), Rockfish (Very Rare 50%), Golden Carp (Extremely Rare 67%); everywhere Bass (Plentiful 100%) and Salmon (Common 50%).
- Item space: 6 new fish 212–217 (Specular Fish, Armored Cavefish, Rockfish, Stinkfish, Golden Carp, Green Jellyfish).
- 3 new unit tests (34 in the fishing module).
- Verified: `pure_catches_always_land_something`, `underground_rows_need_the_underground_layer`, `catch_tables_have_a_plentiful_row`, full `cargo test --workspace` green (1034 tests), clippy green.

## 2026-12-23 · M4: Fishing, tables of the remaining biomes

- `SNOW_CATCHES`, `JUNGLE_CATCHES`, `OCEAN_CATCHES`, `CORRUPTION_CATCHES`, `CRIMSON_CATCHES`, `HALLOW_CATCHES`, `HONEY_CATCHES`, `DUNGEON_CATCHES`; `catch_table` now covers all groups except Desert/Mushroom/Lava (empty).
- Item space: 24 new items 218–241 (fish, pink jellyfish bait, Dungeon furniture).
- Fix from the report: `quality_denominator` applies the original's caps (Common 1/2, Uncommon 1/3, Rare 1/4, Very Rare 1/5, Extremely Rare 1/6) instead of dividing to zero at high Fishing Power.
- 1 new unit test and an expanded denominator test (35 in the fishing module).
- Verified: `biome_tables_only_yield_their_rows`, full `cargo test --workspace` green (1035 tests), clippy green.

## 2026-12-23 · M4: Fishing, network synchronization

- New `terka-net::fishing_sync`: extension message `FISHING_SYNC` (id 237) with kinds CAST/REEL/BITE/CAUGHT/LOST and validation of kind, finite position and rod on cast; 5 unit tests.
- Plumbing: client message queue in `terka-net::server` (`take_pending_fishing`), `ServerMessage::Fishing`, `send_fishing` on the client and split sender, wrapper in `Multiplayer`.
- Server is authoritative: `ServerFishing` per slot (Bobber, position, power, bait); `cast_fishing` checks the rod and bait in the inventory, water at the cast point and computes Fishing Power from time/weather/moon/water body size; `reel_fishing` picks the catch itself, grants the item, consumes bait with a chance and sends the updated inventory; `tick_fishing` broadcasts BITE/LOST. High Test Fishing Line in the inventory disables snapping.
- Client in connected mode sends CAST/REEL and displays the remote bobber from server events.
- TCP test `a_cast_bites_and_reels_a_catch` (cast into a 300-tile water body, bite, reel in the item).
- Verified: full `cargo test --workspace` green (1041 tests), clippy green.

## 2026-12-23 · M4: Goblins (Thief, Scout, Warrior)

- Goblin Thief (original NPC 27): `NpcType::GoblinThief = 320`, 17×36 (unofficial data), 80 HP, damage 20, defense 6, KB resist 0.30; shared `Ai::Skeleton`.
- Goblin Scout (NPC 73): `NpcType::GoblinScout = 321`, 17×36 (provisional), 80 HP, damage 20, defense 6, KB resist 0.30; spawn conditions (world edges, day, surface) are not modeled.
- Goblin Warrior (NPC 28): `NpcType::GoblinWarrior = 322`, 17×36 (provisional), 110 HP, damage 25, defense 8, KB resist 0.50.
- Spawn: Thief and Warrior added to `GOBLIN_ENEMIES` (6 entries), Hardmode flags false.
- Sprites: `NPC_27` (40×56, 16 frames), `NPC_73` (40×56, 16), `NPC_28` (40×56, 16).
- Specs: docs/specs/npc_goblin_thief.md, npc_goblin_scout.md, npc_goblin_warrior.md.
- Verified: `goblin_thief_matches_the_original`, `goblin_scout_matches_the_original`, `goblin_warrior_matches_the_original`, golden snapshots regenerated, full `cargo test --workspace` green (1044 tests), clippy green.

## 2026-12-23 · M4: Pirates (Crossbower, Deadeye, Pirate's Curse)

- Pirate Crossbower (original NPC 215): `NpcType::PirateCrossbower = 324`, 18×40 (provisional), 350 HP, damage 35, defense 20, KB resist 0.65; shared `Ai::SkeletonArcher`; fire arrow via `Arrow` (damage 70, 360 px/s, On Fire! 7 s with 1/3 chance).
- Pirate Deadeye (NPC 214): `NpcType::PirateDeadeye = 325`, 18×40 (provisional), 225 HP, damage 30, defense 14, KB resist 0.70; bullet `DeadeyeBullet` (damage 50, 360 px/s).
- Pirate's Curse (NPC 662): `NpcType::PiratesCurse = 323`, 24×40 (provisional), 500 HP, damage 75, defense 22, KB resist 0.80, no collision, AI `Flying`; on death of Pirate Captain it is added to `babies` and spawned.
- "Pirate Mate" does not exist in the original (it is Pirate Deckhand, already covered); the report confirmed this.
- Spawn: Crossbower and Deadeye in `PIRATE_ENEMIES` (6 entries), Hardmode flags in the registry.
- Sprites: `NPC_215` (60×60, 20 frames), `NPC_214` (60×60, 20), `NPC_662` (50×58, 4).
- Specs: docs/specs/npc_pirate_crossbower.md, npc_pirate_deadeye.md, npc_pirates_curse.md.
- Verified: `pirate_crossbower_matches_the_original_and_fires`, `pirate_deadeye_matches_the_original_and_fires`, `pirates_curse_matches_the_original`, `a_dead_pirate_captain_leaves_a_curse`, golden snapshots regenerated, full `cargo test --workspace` green (1048 tests), clippy green.

## 2026-12-23 · M4: Snow batch (Spiked Ice Slime, Wolf, Snow Flinx, Ice Mimic)

- Spiked Ice Slime (original NPC 184): `NpcType::SpikedIceSlime = 326`, 24×18 (provisional), 60 HP, damage 12, defense 8, KB resist 0; shared `Ai::SpikedSlime`; spike `IceSpike` (damage 18, 240 px/s); contact Chilled 20 s and Frozen 1 s with 1/15 chance.
- Wolf (NPC 155): `NpcType::Wolf = 327`, 60×40 (provisional), 300 HP, damage 65, defense 30, KB resist 0.70; shared `Ai::Skeleton` (Unicorn AI dash not modeled).
- Snow Flinx (NPC 185): `NpcType::SnowFlinx = 328`, 24×16 (provisional), 70 HP, damage 26, defense 12, KB resist −0.10 (takes 110% knockback).
- Ice Mimic (NPC 629): `NpcType::IceMimic = 329`, uses Mimic stats and AI (500 HP, damage 80, defense 30, KB resist 0.70), differs only by sheet.
- Spawn: Spiked Ice Slime and Snow Flinx in `UNDERGROUND` (144 entries; Snow biome not modeled), Wolf in `SNOW_NIGHT` (5 entries); rare Ice Mimic spawn (1/75) not modeled.
- Sprites: `NPC_184` (48×32, 2), `NPC_155` (90×52, 13), `NPC_185` (34×36, 12), `NPC_629` (32×46, 6).
- Specs: docs/specs/npc_spiked_ice_slime.md, npc_wolf.md, npc_snow_flinx.md, npc_ice_mimic.md.
- Verified: `the_spiked_ice_slime_shoots_ice_spikes`, `wolf_matches_the_original`, `snow_flinx_takes_extra_knockback`, `ice_mimic_matches_the_mimic`, golden snapshots regenerated, full `cargo test --workspace` green (1052 tests), clippy green.

## 2026-12-23 · M4: Hallow batch (Pixie, Chaos Elemental, Unicorn, Rainbow Slime)

- Pixie (original NPC 75): `NpcType::Pixie = 330`, 20×20 (provisional), 150 HP, damage 55, defense 20, KB resist 0.40; shared `Ai::Flying`; contact Silenced 7 s (1/10) and Slow 15 s (1/8).
- Chaos Elemental (NPC 120): `NpcType::ChaosElemental = 331`, 18×40 (provisional), 370 HP, damage 40, defense 30, KB resist 0.60; `Ai::ChaosElemental { jump_timer, teleport_timer }` — every 5 s, if standing or stuck, looks for a free 3×4 spot 10–30 tiles from the player and teleports.
- Unicorn (NPC 86): `NpcType::Unicorn = 332`, 46×42 (secondary data), 400 HP, damage 65, defense 30, KB resist 0.70; shared `Ai::Skeleton`.
- Rainbow Slime (NPC 244): `NpcType::RainbowSlime = 333`, 24×18 (provisional), 400 HP, damage 85, defense 26, KB resist 0.70; shared `Ai::Slime`.
- Spawn: Hallow biome not modeled, spawn tables unchanged; Hardmode flags in the registry.
- Sprites: `NPC_75` (54×34, 4), `NPC_120` (38×48, 15), `NPC_86` (126×82, 16), `NPC_244` (74×52, 4).
- Specs: docs/specs/npc_pixie.md, npc_chaos_elemental.md, npc_unicorn.md, npc_rainbow_slime.md.
- Verified: `pixie_matches_the_original`, `chaos_elemental_teleports_toward_the_player`, `unicorn_matches_the_original`, `rainbow_slime_matches_the_original`, golden snapshots regenerated, full `cargo test --workspace` green (1056 tests), clippy green.

## 2026-12-23 · M4: Graveyard batch (Ghost, Raven, Hoppin' Jack, Maggot Zombie)

- Ghost (original NPC 316): `NpcType::Ghost = 334`, 24×36 (provisional), 50 HP, damage 15, defense 4, KB resist 0.50, no collision; `Ai::Wraith` (as in the original).
- Raven (NPC 301): `NpcType::Raven = 335`, 30×24 (provisional), 35 HP, damage 12, defense 2, KB resist 0.15; reused `Ai::Vulture` (sits → flies → dives).
- Hoppin' Jack (NPC 304): `NpcType::HoppinJack = 336`, 37×30 (secondary data), 175 HP, damage 80, defense 20, KB resist 0.50; shared `Ai::Slime`.
- Maggot Zombie (NPC 632): `NpcType::MaggotZombie = 337`, 18×40 (provisional), 45 HP, damage 14, defense 6, KB resist 0.50.
- Spawn: Graveyard biome not modeled, spawn tables unchanged; Hardmode flags in the registry (Hoppin' Jack true).
- Sprites: `NPC_316` (40×56, 4), `NPC_301` (44×54, 5), `NPC_304` (48×40, 2), `NPC_632` (36×50, 16).
- Specs: docs/specs/npc_ghost.md, npc_raven.md, npc_hoppin_jack.md, npc_maggot_zombie.md.
- Verified: `ghost_matches_the_original`, `raven_matches_the_original`, `hoppin_jack_matches_the_original`, `maggot_zombie_matches_the_original`, golden snapshots regenerated, full `cargo test --workspace` green (1060 tests), clippy green.

## 2026-12-23 · M4: Town NPCs, batch 1 (Guide, Merchant, Nurse, Demolitionist)

- Guide (original NPC 22): `NpcType::Guide = 341`, 24×40 (provisional), 250 HP, damage 8, defense 30 (1.4.5+), KB resist 0.50; no shop.
- Merchant (NPC 17): `NpcType::Merchant = 338`, 250 HP, damage 12, defense 15, KB resist 0.50; shop `MERCHANT_SHOP` (Torch 50C, Lesser Healing Potion 3S, Copper Pickaxe 5S).
- Nurse (NPC 18): `NpcType::Nurse = 339`, 250 HP, damage 8, defense 15; moves in when the player's max HP > 100 and Merchant is alive; healing service not implemented.
- Demolitionist (NPC 38): `NpcType::Demolitionist = 340`, 250 HP, damage 20, defense 15; moves in when Merchant is present (explosives as an item not modeled).
- All via `Ai::TownNpc`; move-in list: `[Truffle, Angler, Merchant, Nurse, Demolitionist, Guide]`.
- Sprites: `NPC_22` (26 frames), `NPC_17` (25), `NPC_18` (23), `NPC_38` (25), all 56 px tall.
- Specs: docs/specs/npc_guide.md, npc_merchant.md, npc_nurse.md, npc_demolitionist.md.
- Verified: `the_merchant_sells_basic_goods`, town tests (9), server tests (131), golden snapshots regenerated, full `cargo test --workspace` green (1061 tests), clippy green.

## 2026-12-23 · M4: Town NPCs, batch 2 (Arms Dealer, Dryad, Wizard, Mechanic)

- Arms Dealer (original NPC 19): `NpcType::ArmsDealer = 342`, 250 HP, damage 24, defense 15, KB resist 0.50; weapon shop not set up (no item entries).
- Dryad (NPC 20): `NpcType::Dryad = 343`, 250 HP, damage 0, defense 15, KB resist 0.50; world status/Ward not implemented.
- Wizard (NPC 108): `NpcType::Wizard = 344`, Hardmode, 250 HP, damage 18, defense 15, KB resist 0.50; Bound Wizard not implemented.
- Mechanic (NPC 124): `NpcType::Mechanic = 345`, 250 HP, damage 11, defense 15, KB resist 0.50; `MECHANIC_SHOP` (Red/Blue/Green/Yellow Wrench 2G, Lever 30S, 1 Second Timer 1G).
- Sprite grids checked via the alpha channel through System.Drawing: Wizard `NPC_108` 40×64 × 23 frames, Mechanic `NPC_124` 40×58 × 23 frames (the reports' arithmetic guesses were wrong).
- All via `Ai::TownNpc`; move-in list extended (Nurse/Demolitionist/Arms Dealer/Dryad/Wizard/Mechanic).
- Sprites: `NPC_19` (25), `NPC_20` (21), `NPC_108` (23), `NPC_124` (23).
- Specs: docs/specs/npc_arms_dealer.md, npc_dryad.md, npc_wizard.md, npc_mechanic.md.
- Verified: town tests (9), golden snapshots regenerated, full `cargo test --workspace` green (1061 tests), clippy green.

## 2026-12-23 · M4: Town NPCs, batch 3 (Steampunker, Party Girl, Tavernkeep, Witch Doctor)

- Steampunker (original NPC 178): `NpcType::Steampunker = 346`, Hardmode, 250 HP, damage 10, defense 15, KB resist 0.50.
- Party Girl (NPC 208): `NpcType::PartyGirl = 347`, 250 HP, damage 30, defense 15, KB resist 0.50.
- Tavernkeep (NPC 550): `NpcType::Tavernkeep = 348`, 250 HP, damage 24, defense 15, KB resist 0.50.
- Witch Doctor (NPC 228): `NpcType::WitchDoctor = 349`, 250 HP, damage 20, defense 15, KB resist 0.50.
- The shops of these NPCs are empty: their goods are not in the project's item space (except for the already registered ones).
- Witch Doctor grid checked via the alpha channel through System.Drawing: `NPC_228` 50×56 × 26 frames (not 23/56 from the report's arithmetic).
- All via `Ai::TownNpc`; move-in list extended.
- Sprites: `NPC_178` (23), `NPC_208` (23), `NPC_550` (25), `NPC_228` (26).
- Specs: docs/specs/npc_steampunker.md, npc_party_girl.md, npc_tavernkeep.md, npc_witch_doctor.md.
- Verified: town tests (9), golden snapshots regenerated, full `cargo test --workspace` green (1061 tests), clippy green.

## 2026-12-23 · M4: Town NPCs, batch 4 (Clothier, Painter, Stylist, Dye Trader)

- Clothier (original NPC 54): `NpcType::Clothier = 350`, 250 HP, damage 16, defense 15, KB resist 0.50.
- Painter (NPC 227): `NpcType::Painter = 351`, 250 HP, damage 8, defense 15, KB resist 0.50.
- Stylist (NPC 353): `NpcType::Stylist = 352`, 250 HP, damage 10, defense 15, KB resist 0.50.
- Dye Trader (NPC 207): `NpcType::DyeTrader = 353`, 250 HP, damage 11, defense 15, KB resist 0.50.
- Shops are empty: these NPCs' goods (clothing, paints, dyes, hair dye) are not in the item space; move-in conditions (Skeletron, 8/N townsfolk, dye + 4 townsfolk) are not modeled.
- All via `Ai::TownNpc`; move-in list extended.
- Sprites: `NPC_54` (23), `NPC_227` (25), `NPC_353` (23), `NPC_207` (25).
- Specs: docs/specs/npc_clothier.md, npc_painter.md, npc_stylist.md, npc_dye_trader.md.
- Verified: town tests (9), golden snapshots regenerated, full `cargo test --workspace` green (1061 tests), clippy green.

## 2026-12-23 · M4: Town NPCs, batch 5 (Princess, Golfer, Cyborg, Zoologist)

- Princess (original NPC 663): `NpcType::Princess = 354`, Hardmode, 250 HP, damage 10, defense 15, KB resist 0.50.
- Golfer (NPC 588): `NpcType::Golfer = 355`, 250 HP, damage 10, defense 15, KB resist 0.50; hitbox 18×40 published.
- Cyborg (NPC 209): `NpcType::Cyborg = 356`, Hardmode, 500 HP and defense 30, KB resist 0.75 (1.4.5+ values), hitbox 18×40.
- Zoologist (NPC 633): `NpcType::Zoologist = 357`, 250 HP, damage 15, defense 15, KB resist 0.50.
- Sprite grids checked via the alpha channel with System.Drawing: Princess `NPC_663` 40×56 × 23, Golfer `NPC_588` 42×56 × 25 (the report assumed 35 frames of 40 px).
- All via `Ai::TownNpc`; move-in list extended.
- Sprites: `NPC_663` (23), `NPC_588` (25), `NPC_209` (26), `NPC_633` (23).
- Specs: docs/specs/npc_princess.md, npc_golfer.md, npc_cyborg.md, npc_zoologist.md.
- Verified: town tests (9), golden snapshots regenerated, full `cargo test --workspace` green (1061 tests), clippy green.

## 2026-12-23 · M4: Town NPCs, batch 6 (Santa Claus, Tax Collector, Traveling Merchant, Skeleton Merchant)

- Santa Claus (original NPC 142): `NpcType::SantaClaus = 358`, Hardmode, 250 HP, damage 10, defense 15, KB resist 0.50; Christmas season and Frost Legion are not modeled.
- Tax Collector (NPC 441): `NpcType::TaxCollector = 359`, Hardmode, 250 HP, damage 10, defense 15, KB resist 0.50, hitbox 18×40; tax collection not implemented.
- Traveling Merchant (NPC 368): `NpcType::TravelingMerchant = 360`, 250 HP, damage 10, defense 15, KB resist 0.50, hitbox 18×40; not included in move-in (guest without a house).
- Skeleton Merchant (NPC 453): `NpcType::SkeletonMerchant = 361`, 250 HP, damage 10, defense 30, KB resist 0.50; it is not a town NPC and is not included in move-in.
- Santa grid checked via the alpha channel with System.Drawing: `NPC_142` 42×56 × 25.
- Sprites: `NPC_142` (25), `NPC_441` (25), `NPC_368` (26), `NPC_453` (26).
- Specs: docs/specs/npc_santa_claus.md, npc_tax_collector.md, npc_traveling_merchant.md, npc_skeleton_merchant.md.
- Verified: town tests (9), golden snapshots regenerated, full `cargo test --workspace` green (1061 tests), clippy green.

## 2026-12-23 · M4: Critters (Bird, Squirrel, Mouse, Frog)

- New `Ai::Bird { timer }`: hovers with a bob, and when the player is within a 10-tile radius it flies upward away from them.
- Bird (original NPC 74): `NpcType::Bird = 362`, 20×20 (provisional), 5 HP, damage 0, defense 0, KB resist 0.20; spawn in `FOREST_DAY` (4 entries).
- Squirrel (NPC 299): `NpcType::Squirrel = 363`, 20×16 (provisional), 5 HP, 0, 0; `FOREST_DAY`, shared `Ai::Critter`.
- Mouse (NPC 300): `NpcType::Mouse = 364`, 16×12 (provisional), 5 HP, 0, 0.
- Frog (NPC 361): `NpcType::Frog = 365`, 20×16 (provisional), 5 HP, 0, 0.
- Sprites: `NPC_74` (30×30, 4), `NPC_299` (50×32, 6), `NPC_300` (20×16, 6), `NPC_361` (26×22, 13).
- Specs: docs/specs/npc_bird.md, npc_squirrel.md, npc_mouse.md, npc_frog.md.
- Verified: `critters_are_harmless`, `a_bird_flees_upward_from_the_player`, golden snapshots regenerated, full `cargo test --workspace` green (1063 tests), clippy green.

## 2026-12-23 · M4: Special zombies (The Groom, Doctor Bones, The Bride, Raincoat Zombie)

- The Groom (original NPC 53): `NpcType::TheGroom = 366`, 18×40 (provisional), 200 HP, damage 14, defense 8, KB resist 0.50.
- Doctor Bones (NPC 52): `NpcType::DoctorBones = 367`, 18×40 (provisional), 500 HP, damage 20, defense 10, KB resist 0.50.
- The Bride (NPC 536): `NpcType::TheBride = 368`, 18×40 (secondary data), 200 HP, damage 14, defense 8, KB resist 0.50.
- Raincoat Zombie (NPC 223): `NpcType::RaincoatZombie = 369`, 18×40 (provisional), 50 HP, damage 16, defense 8, KB resist 0.55.
- All use the shared `Ai::Skeleton`; rare variants are not added to spawn tables.
- Sheet grids checked via the alpha channel with System.Drawing: `NPC_53` 34×54 × 3, `NPC_52` 34×52 × 3, `NPC_536` 34×52 × 3, `NPC_223` 34×48 × 3 (the reports' arithmetic guesses were different).
- Sprites: `NPC_53`, `NPC_52`, `NPC_536`, `NPC_223`.
- Specs: docs/specs/npc_the_groom.md, npc_doctor_bones.md, npc_the_bride.md, npc_raincoat_zombie.md.
- Verified: `special_zombies_match_the_original`, golden snapshots regenerated, full `cargo test --workspace` green (1064 tests), clippy green.

## 2026-12-23 · M4: Ocean (Sea Turtle, Dolphin, Crab, Seahorse)

- Sea Turtle (original NPC 625): `NpcType::SeaTurtle = 370`, 30×18 (provisional), 5 HP, damage 0, defense 0, KB resist 0.50; `Ai::Swimmer`; not catchable with a bug net in the original.
- Dolphin (NPC 615): `NpcType::Dolphin = 371`, 40×20 (provisional), 5 HP, 0, 0, KB resist 0.50; `Ai::Swimmer`; not catchable in the original.
- Crab (NPC 67): `NpcType::Crab = 372`, 28×20 (unofficial data), 40 HP, damage 20, defense 10, KB resist 0; it is an enemy, not a critter; `Ai::Skeleton`; ocean spawning is not modeled.
- Seahorse (NPC 626): `NpcType::Seahorse = 373`, 14×18 (provisional), 5 HP, 0, 0, KB resist 0; `Ai::Swimmer`.
- Sprites: `NPC_625` (56×30, 12), `NPC_615` (66×42, 5), `NPC_67` (44×34, 8), `NPC_626` (20×22, 6).
- Specs: docs/specs/npc_sea_turtle.md, npc_dolphin.md, npc_crab.md, npc_seahorse.md.
- Verified: `critters_are_harmless` (extended), `crab_matches_the_original`, golden snapshots regenerated, full `cargo test --workspace` green (1065 tests), clippy green.

## 2026-12-23 · M4: Flying weapons and Blazing Wheel (Enchanted Sword, Blazing Wheel, Crimson Axe, Cursed Hammer)

- Enchanted Sword (original NPC 84): `NpcType::EnchantedSword = 374`, 40×40 (provisional), 200 HP, damage 80, defense 18, KB resist 0.60, no collision, `Ai::Flying`; contact Cursed 4 s with 1/3 chance.
- Blazing Wheel (NPC 72): `NpcType::BlazingWheel = 375`, 40×40 (secondary data), 100 HP, damage 24, defense 100 (models invulnerability), KB resist 1.0, `Ai::Climber`.
- Crimson Axe (NPC 179): `NpcType::CrimsonAxe = 376`, 40×40 (provisional), 200 HP, damage 80, defense 18, KB resist 0.60, no collision.
- Cursed Hammer (NPC 83): `NpcType::CursedHammer = 377`, 40×40 (provisional), 200 HP, damage 80, defense 18, KB resist 0.60, no collision.
- Shared contact Cursed branch (1/3, 4 s) for Enchanted Sword, Crimson Axe and Cursed Hammer.
- Sprites: `NPC_84` (82×82, 6), `NPC_72` (34×36, 4), `NPC_179` (68×66, 5), `NPC_83` (82×82, 6).
- Specs: docs/specs/npc_enchanted_sword.md, npc_blazing_wheel.md, npc_crimson_axe.md, npc_cursed_hammer.md.
- Verified: `hallow_and_dungeon_weapons_match_the_original`, golden snapshots regenerated, full `cargo test --workspace` green (1066 tests), clippy green.

## 2026-12-23 · M4: Hell critters (Hell Butterfly, Truffle Worm, Magma Snail, Lavafly)

- Hell Butterfly (original NPC 653): `NpcType::HellButterfly = 378`, 16×16 (provisional), 5 HP, damage 0, defense 0; `Ai::Bird`.
- Truffle Worm (NPC 374): `NpcType::TruffleWorm = 379`, 24×12 (provisional), 5 HP, 0, 0; no collision (burrows), `Ai::Critter`; as bait 666 it works only for Duke Fishron in the ocean (not implemented).
- Magma Snail (NPC 655): `NpcType::MagmaSnail = 380`, 20×14 (provisional), 5 HP, 0, 0; `Ai::Critter`.
- Lavafly (NPC 654): `NpcType::Lavafly = 381`, 14×14 (provisional), 5 HP, 0, 0; `Ai::Bird`.
- Sprites: `NPC_653` (24×24, 3), `NPC_374` (38×36, 4), `NPC_655` (42×24, 6), `NPC_654` (14×16, 4).
- Specs: docs/specs/npc_hell_butterfly.md, npc_truffle_worm.md, npc_magma_snail.md, npc_lavafly.md.
- Verified: `critters_are_harmless` (extended), golden snapshots regenerated, full `cargo test --workspace` green (1066 tests), clippy green.

## 2026-12-23 · M4: Lunar Events (Nebula Floater, Alien Queen, Crawltipede, Star Cell)

- New shared `Ai::FlyingShooter { attack_timer, aiming }`: flight to the player without the NPC's own collision, shot once every 1 s when the target is within ranger range and in line of sight.
- Nebula Floater (original NPC 420): `NpcType::NebulaFloater = 382`, 40×40 (provisional), 1300 HP, damage 75, defense 20, KB resist 0.50, no collision; laser `ProjectileType::NebulaLaser` (71) with `Projectile_576` (2×42), damage 130, 600 px/s.
- Alien Queen (NPC 426): `NpcType::AlienQueen = 383`, 60×60 (provisional), 1000 HP, damage 100, defense 44, KB resist 0.70; goop `ProjectileType::AlienGoop` (72) with `Projectile_581` (16×16), damage 120, 480 px/s (Distorted not registered).
- Crawltipede Head/Body/Tail (NPC 412–414): `NpcType::CrawltipedeHead/Body/Tail = 384–386`, 20×20, 10000 HP, damage 120/80/50, defense 1000/1000/0; the tail takes ×10 damage in `take_damage`; spawns via `add_worm_chain`.
- Star Cell / Mini Star Cell (NPC 405/406): `NpcType::StarCell/MiniStarCell = 387/388`, 40×40 and 20×20 (provisional), 300 HP, damage 120/70, defense 50/0, KB resist 0.70/0.60; on Star Cell death the server spawns 2 mini cells (growing back not implemented).
- Sprites: `NPC_420` (44×52, 6), `NPC_426` (66×70, 15), `NPC_412/413/414` (44×60, 1), `NPC_405` (52×54, 4), `NPC_406` (30×30, 2).
- Specs: docs/specs/npc_nebula_floater.md, npc_alien_queen.md, npc_crawltipede.md, npc_star_cell.md.
- Verified: `nebula_floater_matches_the_original_and_fires`, `the_crawltipede_tail_takes_tenfold_damage`, `a_star_cell_splits_into_minis`, golden snapshots regenerated, full `cargo test --workspace` green (1069 tests), clippy green.

## 2026-12-23 · M4: Lunar Events, batch 2 (Stargazer, Selenian, Drakanian, Corite)

- Stargazer (original NPC 411): `NpcType::Stargazer = 389`, 18×40 (provisional), 700 HP, damage 80, defense 34, KB resist 0.60; `Ai::SkeletonArcher`; beam `ProjectileType::StardustLaser` (73) with `Projectile_537` (26×78), damage 90, 600 px/s.
- Selenian (NPC 419): `NpcType::Selenian = 390`, 18×40 (provisional), 800 HP, damage 90, defense 30, KB resist 0.60.
- Drakanian (NPC 518): `NpcType::Drakanian = 391`, 18×40 (provisional), 1000 HP, damage 80, defense 28, KB resist 0.60.
- Corite (NPC 418): `NpcType::Corite = 392`, 38×38 (secondary data), 600 HP, damage 70, defense 26, KB resist 0.80, no collision, `Ai::Flying`.
- Sprite grids checked via the alpha channel with System.Drawing: `NPC_411` 46×66 × 11, `NPC_419` 76×72 × 17 (the report assumed 18×68), `NPC_518` 128×68 × 10.
- Sprites: `NPC_411`, `NPC_419`, `NPC_518`, `NPC_418` (52×52, 8).
- Specs: docs/specs/npc_stargazer.md, npc_selenian.md, npc_drakanian.md, npc_corite.md.
- Verified: `stargazer_matches_the_original_and_fires`, `solar_warriors_match_the_original`, `corite_matches_the_original`, golden snapshots regenerated, full `cargo test --workspace` green (1072 tests), clippy green.

## 2026-12-23 · M4: Desert (Sand Slime, Angry Tumbler, Flesh Reaver)

- Sand Slime (original NPC 537): `NpcType::SandSlime = 426`, 24×18 (provisional), 50 HP, damage 15, defense 5, KB resist 0.30; `Ai::Slime`.
- Angry Tumbler (NPC 546): `NpcType::AngryTumbler = 427`, 30×30 (unofficial data), 50 HP, damage 30, defense 6, KB resist 0.20; `Ai::Skeleton` (wind acceleration not modeled).
- Flesh Reaver (NPC 544): `NpcType::FleshReaver = 428`, 100×24 (secondary data), 400 HP, damage 64, defense 22, KB resist 0.20; shared `Ai::SandShark`.
- Sprites: `NPC_537` (38×42, 2), `NPC_546` (42×42, 1), `NPC_544` (120×74, 4).
- Specs: docs/specs/npc_sand_slime.md, npc_angry_tumbler.md, npc_flesh_reaver.md.
- Verified: `sand_slime_matches_the_original`, `desert_dwellers_match_the_original`, golden snapshots regenerated, full `cargo test --workspace` green (1090 tests), clippy green.

## 2026-12-23 · M4: Old One's Army (Eternia Crystal, Dark Mage, Ogre, Betsy)

- Eternia Crystal (original NPC 548): `NpcType::EterniaCrystal = 429`, Tier 1: 1000 HP, damage 0, defense 14, KB resist 1.0, 40×30 (provisional), stationary (`Ai::Pillar`).
- Dark Mage T1/T3 (NPC 564/565): `NpcType::DarkMageT1/T3 = 431/432`, 800/4000 HP, damage 40/90, defense 18/38, KB resist 1.0, `Ai::Flying`.
- Ogre T2/T3 (NPC 576/577): `NpcType::OgreT2/T3 = 433/434`, 5000/13000 HP, damage 70/90, defense 34/40, KB resist 1.0, `Ai::Skeleton`.
- Betsy (NPC 551): `NpcType::Betsy = 430`, 150×100 (provisional), 50000 HP, damage 80, defense 38, KB resist 1.0, `Ai::Flying`.
- Sprites: `NPC_548` (58×44, 1), `NPC_564/565` (120×108, 5×9 grid inferred), `NPC_576/577` (232×174, 5 columns × 10 rows), `NPC_551` (302×170, 11).
- Spec: docs/specs/npc_old_ones_army.md (family spec).
- Verified: `eternia_crystal_is_stationary`, `bets_army_boss_matches_the_original`, `dark_mages_match_the_original`, `ogres_match_the_original`, golden snapshots regenerated, full `cargo test --workspace` green (1094 tests), clippy green.

## 2026-12-23 · M4: Critters, batch 3 (Penguin, Duck, Owl, Turtle)

- Penguin (original NPC 148/149): `NpcType::Penguin = 435`, 16×20 (provisional), 5 HP, 0, 0, KB resist 0; `Ai::Critter`; Blue variant sprite `NPC_148` (28×28, 18 frames).
- Duck (NPC 362–365): `NpcType::Duck = 436`, 22×26 (secondary data), 5 HP, 0, 0; `Ai::Critter`; sprite `NPC_362` (52×40, 15 frames).
- Owl (NPC 611): `NpcType::Owl = 437`, 18×34 (secondary data), 5 HP, 0, 0, KB resist 0.20; `Ai::Critter`; sprite `NPC_611` (40×40, 13 frames).
- Turtle (NPC 616): `NpcType::Turtle = 438`, 22×20 (secondary data), 5 HP, 0, 0, KB resist 0.50; `Ai::Critter`; sprite `NPC_616` (50×26, 14 frames).
- Specs: docs/specs/npc_penguin.md, npc_duck.md, npc_owl.md, npc_turtle.md.
- Verified: `critters_are_harmless` (extended), golden snapshots regenerated, full `cargo test --workspace` green (1094 tests), clippy green.

## 2026-12-23 · M4: Special slimes and Torch God (Golden Slime, Torch God, Slimer, Pinky)

- Golden Slime (original NPC 667): `NpcType::GoldenSlime = 439`, 24×18 (provisional), 300 HP, damage 5, defense 5, KB resist −0.40; `Ai::Slime`; sprite `NPC_667` (32×26, 2 frames).
- Torch God (NPC 664): `NpcType::TorchGod = 440`, 14×18 (provisional), 20 HP, damage 0, defense 0; dummy `Ai::Pillar`; sprite `NPC_664` (14×18, 10 frames — grid not published).
- Slimer (NPC 121): `NpcType::Slimer = 441`, 40×24 (provisional), 60 HP, damage 45, defense 20, KB resist 0.20; `Ai::Bat`; sprite `NPC_121` (90×42, 4 frames).
- Pinky (NPC "−4"): `NpcType::Pinky = 442`, 14×10 (secondary data), 150 HP, damage 5, defense 5, KB resist −0.40; `Ai::Slime`; shared sheet `NPC_1`.
- Specs: docs/specs/npc_golden_slime.md, npc_torch_god.md, npc_slimer.md, npc_pinky.md.
- Verified: `special_slimes_match_the_original`, golden snapshots regenerated, full `cargo test --workspace` green (1095 tests), clippy green.

## 2026-12-23 · M4: Boss parts (Servant of Cthulhu, Golem Fist, Skeletron Hand)

- Servant of Cthulhu (original NPC 5): `NpcType::ServantOfCthulhu = 443`, 20×20 (secondary data), 8 HP, damage 12, defense 0, KB resist 0, no collision, `Ai::Flying`; sprite `NPC_5` (20×32, 2 frames).
- Golem Fist Left/Right (NPC 247/248): `NpcType::GolemFistLeft/Right = 444/445`, 50×40 (provisional), 10000 HP, damage 59, defense 28, KB resist 1.0, no collision; sprites 50×40, 1 frame each.
- Skeletron Hand (NPC 36): `NpcType::SkeletronHand = 446`, 40×40 (provisional), 600 HP, damage 20, defense 14, KB resist 1.0, no collision; sprite `NPC_36` (58×78, 2 frames).
- Separately researched Phantasmal Eye/Sphere/Deathray/Bolt: these are Moon Lord projectiles (damage 60/80/150, infinite pierce), not NPCs; Moon Lord is already implemented in the project, no separate projectiles were added.
- Spec: docs/specs/npc_boss_parts.md (family spec).
- Verified: `boss_parts_match_the_original`, `skeletron_hand_matches_the_original`, golden snapshots regenerated, full `cargo test --workspace` green (1097 tests), clippy green.

## 2026-12-23 · M4: Lunar Events, batch 3 (Predictor, Vortexian, Storm Diver, Twinkle Popper, Twinkle)

- Predictor (original NPC 424): `NpcType::Predictor = 393`, 18×40 (provisional), 700 HP, damage 80, defense 30, KB resist 0.40; `Ai::SkeletonArcher`; projectile `ProjectileType::NebulaPiercer` (74) with `Projectile_573` (14×26), damage 120, 480 px/s.
- Vortexian (NPC 429): `NpcType::Vortexian = 394`, 22×56 (secondary data), 700 HP, damage 90, defense 34, KB resist 0.40; post-death lightning portal not implemented.
- Storm Diver (NPC 425): `NpcType::StormDiver = 395`, 18×40 (provisional), 800 HP, damage 100, defense 40, KB resist 0.60; `ProjectileType::VortexLaser` (75) with `Projectile_577` (2×42), damage 150, 600 px/s.
- Twinkle Popper (NPC 409) and Twinkle (NPC 410): `NpcType::TwinklePopper = 396` (34×42, 800 HP, damage 70, defense 40, KB 0.60) and `NpcType::Twinkle = 397` (22×22, 200 HP, damage 80, defense 10, KB 0.70); spawning offspring and spark explosion not implemented.
- Sprite grids checked via the alpha channel with System.Drawing: `NPC_425` 52×70 × 13, `NPC_409` 46×38 × 11, `NPC_410` 26×20 × 5.
- Sprites: `NPC_424` (50×66, 12), `NPC_429` (46×66, 10), `NPC_425`, `NPC_409`, `NPC_410`.
- Specs: docs/specs/npc_predictor.md, npc_vortexian.md, npc_storm_diver.md, npc_twinkle_popper.md.
- Verified: `pillar_soldiers_match_the_original`, `stardust_spiders_match_the_original`, golden snapshots regenerated, full `cargo test --workspace` green (1074 tests), clippy green.

## 2026-12-23 · M4: Lunar Events, batch 4 (Alien Larva, Alien Hornet, Brain Suckler, Evolution Beast)

- Alien Larva (original NPC 428): `NpcType::AlienLarva = 398`, 20×14 (provisional), 200 HP, damage 50, defense 6, KB resist 0; `Ai::Skeleton`.
- Alien Hornet (NPC 427): `NpcType::AlienHornet = 399`, 24×20 (provisional), 500 HP, damage 75, defense 20, KB resist 0.50; `Ai::Flying`.
- Brain Suckler (NPC 421): `NpcType::BrainSuckler = 400`, 26×22 (provisional), 330 HP, damage 70, defense 34, KB resist 0.50, no collision; contact applies the new `BuffKind::Obstructed` (id 21) for 15 s (darkening effect not wired).
- Evolution Beast (NPC 423): `NpcType::EvolutionBeast = 401`, 50×44 (secondary data), 850 HP, damage 90, defense 46, KB resist 0.80; `Ai::SkeletonArcher`; sphere `ProjectileType::NebulaSphere` (76) with `Projectile_575` (36×36, 4 frames), damage 100, 300 px/s (homing not implemented).
- `NPC_423` grid checked via the alpha channel: 68×54 × 12 frames.
- Sprites: `NPC_428` (5), `NPC_427` (9), `NPC_421` (6), `NPC_423` (12).
- Specs: docs/specs/npc_alien_larva.md, npc_alien_hornet.md, npc_brain_suckler.md, npc_evolution_beast.md.
- Verified: `vortex_and_nebula_insects_match_the_original`, golden snapshots regenerated, full `cargo test --workspace` green (1075 tests), clippy green.

## 2026-12-23 · M4: Cavern/Lunar batch (Rock Golem, Flow Invader, Gnome, Milkyway Weaver)

- Rock Golem (original NPC 631): `NpcType::RockGolem = 402`, 40×50 (provisional), 1000 HP, damage 85, defense 35, KB resist 0.90; `Ai::SkeletonArcher`; rock `ProjectileType::Rock` (77) with `Projectile_909` (22×22, 6 frames), damage 40, 300 px/s.
- Flow Invader (NPC 407): `NpcType::FlowInvader = 403`, 30×30 (provisional), 1500 HP, damage 70, defense 38, KB resist 0.97, no collision, `Ai::Flying`.
- Gnome (NPC 624): `NpcType::Gnome = 404`, 16×24 (provisional), 25 HP, damage 10, defense 0, KB resist 0; `Ai::Skeleton`.
- Milkyway Weaver Head/Body/Tail (NPC 402–404): `NpcType::MilkywayWeaverHead/Body/Tail = 405–407`, 20×18/20×18/20×22, 1200 HP, damage 80/0/0, defense 10/0/0; via `add_worm_chain`.
- Sprites: `NPC_631` (21), `NPC_407` (5), `NPC_624` (14), `NPC_402/403/404` (1 frame each).
- Specs: docs/specs/npc_rock_golem.md, npc_flow_invader.md, npc_gnome.md, npc_milkyway_weaver.md.
- Verified: `cavern_and_lunar_oddities_match_the_original`, golden snapshots regenerated, full `cargo test --workspace` green (1076 tests), clippy green.

## 2026-12-23 · M4: Celestial Pillars (Solar, Nebula, Vortex, Stardust)

- New `Ai::Pillar`: the pillar never moves (branch merged with `WormSegment`/`PrimeArm`).
- Solar Pillar (original NPC 517): `NpcType::SolarPillar = 408`; Nebula Pillar (507): `NebulaPillar = 409`; Vortex Pillar (422): `VortexPillar = 410`; Stardust Pillar (493): `StardustPillar = 411`.
- All: 130×270 (secondary data), 20000 HP, damage 0, defense 20, KB resist 1.0, no collision, `Ai::Pillar`.
- Sprites: `NPC_517`, `NPC_507`, `NPC_422`, `NPC_493` — 174×364 each, 1 frame.
- Specs: docs/specs/npc_solar_pillar.md, npc_nebula_pillar.md, npc_vortex_pillar.md, npc_stardust_pillar.md.
- Limitation: the shield (100 kills, 50 after Moon Lord), the pillars' own attacks and spawning of minions are documented but not implemented.
- Verified: `celestial_pillars_are_stationary`, golden snapshots regenerated, `cargo test --workspace` green (1077 tests), clippy green.

## 2026-12-23 · M4: Critters, batch 2 (Firefly, Lightning Bug, Glowing Snail, Jungle Turtle)

- Firefly (original NPC 355): `NpcType::Firefly = 415`, 10×10 (secondary data), 5 HP, damage 0, defense 0, KB resist 0; `Ai::Bird`.
- Lightning Bug (NPC 358): `NpcType::LightningBug = 412`, 12×12 (secondary data), 5 HP, 0, 0; `Ai::Bird`.
- Glowing Snail (NPC 360): `NpcType::GlowingSnail = 413`, 20×14 (provisional), 5 HP, 0, 0; `Ai::Critter`.
- Jungle Turtle (NPC 617): `NpcType::JungleTurtle = 414`, 22×20 (secondary data), 5 HP, 0, 0, KB resist 0.50; `Ai::Critter`.
- Sprites: `NPC_355` (10×8, 4), `NPC_358` (14×16, 4), `NPC_360` (42×24, 6), `NPC_617` (50×52, 7).
- Specs: docs/specs/npc_firefly.md, npc_lightning_bug.md, npc_glowing_snail.md, npc_jungle_turtle.md.
- Verified: `critters_are_harmless` (extended), golden snapshots regenerated, full `cargo test --workspace` green (1077 tests), clippy green.

## 2026-12-23 · M4: Biome Mimics (Corrupt, Crimson, Hallowed, Jungle)

- Hallowed Mimic (original NPC 475): `NpcType::HallowedMimic = 416`.
- Crimson Mimic (NPC 474): `NpcType::CrimsonMimic = 417`.
- Corrupt Mimic (NPC 473): `NpcType::CorruptMimic = 418`.
- Jungle Mimic (NPC 476): `NpcType::JungleMimic = 419`.
- All four: 28×44 (provisional/secondary data), 3500 HP, damage 90, defense 34, KB resist 0.90, `Ai::Mimic`; sprites `NPC_473/474/475/476` (60×60, 14 frames).
- Spec: docs/specs/npc_biome_mimics.md (shared for the family).
- Limitation: dash/pound/closing phases, projectile reflection and the Jungle Mimic's "stuff cannon" are not modeled.
- Verified: tests on the stats of the four Mimics, golden snapshots regenerated, full `cargo test --workspace` green (1081 tests), clippy green.

## 2026-12-23 · M4: Solar riders (Sroller, Drakomire, Drakomire Rider)

- Sroller (original NPC 417): `NpcType::Sroller = 420`, 40×40 (provisional), 700 HP, damage 80, defense 34, KB resist 1.0; Tortoise AI (curling and spinning share the common AI with Giant/Ice Tortoise).
- Drakomire (NPC 415): `NpcType::Drakomire = 421`, 60×40 (provisional), 800 HP, damage 55, defense 32, KB resist 0.80; archer AI; Solar Flare as a separate hazard not registered.
- Drakomire Rider (NPC 416): `NpcType::DrakomireRider = 422`, 60×40 (provisional), 800 HP, damage 80, defense 28, KB resist 0.80; the rider link and Drakanian healing are not implemented.
- Sprites: `NPC_417` (56×72, 15), `NPC_415` (102×56, 10), `NPC_416` (138×80, 10).
- Spec: docs/specs/npc_solar_riders.md.
- Also completed a clean-room study of `.plr`: AES-128-CBC format with the publicly known key `h3y_gUyZ` (UTF-16LE), no official specification exists; this is the basis for the next step in `terka-saves`.
- Verified: `solar_riders_match_the_original`, golden snapshots regenerated, full `cargo test --workspace` green (1082 tests), clippy green.

## 2026-12-23 · M4: Jungle (Snatcher, Jungle Slime, Dragonfly)

- Snatcher (original NPC 56): `NpcType::Snatcher = 423`, 30×30 (provisional), 60 HP, damage 25, defense 10, KB resist 1.0; shared `Ai::Plant` with an anchor.
- Jungle Slime (original variant "-10"): `NpcType::JungleSlime = 425`, 24×18 (provisional), 60 HP, damage 18, defense 6; `Ai::Slime`; shared sheet `NPC_1` (variant tint not implemented).
- Dragonfly (NPC 595–601): `NpcType::Dragonfly = 424`, 12×12 (provisional), 5 HP, damage 0, defense 0; `Ai::Bird`; sprite `NPC_597` (green variant, 20×12, 4 frames).
- Sprites: `NPC_56` (52×36, 3), `NPC_1` (same as Slime), `NPC_597` (20×12, 4).
- Specs: docs/specs/npc_snatcher.md, npc_jungle_slime.md, npc_dragonfly.md.
- Verified: `snatcher_matches_the_original`, `jungle_plants_and_critters_match_the_original`, golden snapshots regenerated, full `cargo test --workspace` green (1084 tests), clippy green.

## 2026-12-23 · M2: .plr, header and metadata

- New `terka-saves::plr`: public key/IV `h3y_gUyZ` in UTF-16 LE, `decrypt`/`encrypt` on AES-128-CBC with PKCS7, `parse` → `PlrHeader { version, file_type, revision, favorite }`.
- For `version >= 135` a metadata block is read: magic `relogic` (validated), file type (3 for player, validated), `revision` u32, `favorite` bool; for older versions there is no metadata.
- Added dependencies `aes` and `cbc` (`Cargo.lock` updated).
- `SaveError`: `BadPlayerMagic`, `BadPlayerFileType`, `BadPadding`.
- 4 unit tests: roundtrip of the modern header, old format, non-player, garbage.
- Spec: docs/specs/player_save.md; ROADMAP: `.plr` moved to partial status (header done, character sections and writing not yet).
- Verified: `cargo test -p terka-saves plr` (4 tests), full `cargo test --workspace` green (1088 tests), clippy green.

## 2026-12-23 · M2: .plr, character core

- `plr::parse` now returns `PlrFile`: name, difficulty (byte for v≥17, bool earlier), play time (v≥138), hair/hairDye/team/skin, four stats, flags (extra accessory, biome torches, aegis fruit, etc.), seven colors and for v≥124: 20 equipment slots (favorite from v≥322), 10 dyes and 58 inventory slots (stack, favorite from v≥114).
- Layout verified against the public community parser TEdit (`PlayerFile.cs`, `PlayerConstants.cs`): padding is zero (`NoPadding`), and `favorite` is bit 0 of the u64 flags; the previous PKCS7 implementation was replaced.
- Tests: `character_core_roundtrips` (synthetic v326 payload checking all fields), non-player, garbage and old v40 format.
- Spec docs/specs/player_save.md and ROADMAP updated.
- Verified: `cargo test -p terka-saves plr` (4 tests), full `cargo test --workspace` green (1088 tests), clippy green.

## 2026-12-23 · M2: .plr, banks, buffs, spawn points

- `PlrFile` extended: misc equipment and dyes (5 slots, favorite from v≥322; slot 1 skipped before v136), banks 1–4 with 40 slots each (favorite only in bank 4 from v≥255), Void Vault (v≥199), buffs (44/22/10 slots depending on version) and spawn points (up to 200, terminator -1).
- Misc state is skipped with exact gates: hbLocked, hide info (13), angler quests, dpad (4), builder accessories (8/10/11/12), bartender, dead + respawn, last save time, golfer score.
- Layout verified against the public TEdit parser (`PlayerFile.cs`, `PlayerConstants.cs`); `PlrSpawnPoint` added.
- Tests: v326 payload extended with banks/buffs/spawn points/misc, the old v40 format supplemented with buffs and terminators.
- Limitation: Journey powers, super cart, loadouts, voice, crafting refunds and one-time dialogues are not parsed (Journey encoding is not publicly confirmed).
- Verified: `cargo test -p terka-saves plr` (4 tests), full `cargo test --workspace` green (1088 tests), clippy green.

## 2026-12-23 · M2: .plr, Journey powers, loadouts and file tail

- New `PlrPower { id, value }` (boolean powers as 0/1) and `PlrLoadout { armor, dye, hide }`; `PlrFile` extended with fields `powers`, `super_cart`, `loadouts`, `crafting_refunds`, `dialogues`.
- Journey powers encoding taken from TEdit's public `CreativePowers.cs`: loop `bool present → u16 id → value` (f32 for ids 8/12/14, bool for 0/5/9/10/11/13), terminator `false`; an unknown id yields `SaveError::UnsupportedCreativePower`.
- After Journey, the reader reads super cart (v≥253), current and three loadouts (v≥262), voice variant/pitch (v≥280/281, skipped), crafting refunds (v≥300) and one-time dialogues (v≥310).
- `PlrFile` is now `PartialEq` without `Eq` (Journey powers contain f32). The test payload is extended with the corresponding sections and checks.
- Limitation: writing (round-trip) is not implemented yet; reading covers the entire documented file.
- Verified: `cargo test -p terka-saves plr` (4 tests), full `cargo test --workspace` green (1088 tests), clippy green.

## 2026-12-23 · M2: .plr, round-trip writing

- New `plr::write(&PlrFile) -> Vec<u8>` mirrors `parse` across fields and version gates.
- To make writing real, all previously skipped fields are now stored in `PlrFile`: team, hide_visual/hide_misc, extra_accessory, biome torches, artisan-bread, reserved, crystals, DD2, tax money, PvE/PvP deaths, hotbar-locked, hide_info, angler quests, dpad, builder states, bartender, dead/respawn, last save, golf score, current loadout, voice variant and pitch.
- Test `character_core_roundtrips` additionally verifies byte-for-byte equality `write(parse(x)) == x` for a v326 payload.
- `PlrFile` is now `PartialEq` without `Eq` (f32 in Journey powers); `#[allow(clippy::struct_excessive_bools)]` added for the bool cluster.
- Limitation: writing is fully supported for v≥124 (old layouts are not parsed); verification against a real save file has not been performed yet.
- Verified: `cargo test -p terka-saves plr` (4 tests), full `cargo test --workspace` green (1088 tests), clippy green.

## 2026-12-24 · Release preparation: clean-room docs, GitHub packaging, Windows mini launcher

- **Documentation:** all 318 Markdown files under `docs/` translated to English (main docs, ADRs, references, specs, full 8132-line checkpoint log); README rewritten for onboarding; added `docs/LAUNCHER.md`, `docs/RELEASE.md`, `docs/RELEASE_NOTES_TEMPLATE.md`, `CONTRIBUTING.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`, `CHANGELOG.md`, `THIRD_PARTY_NOTICES.md` and bundled font license texts in `licenses/fonts/`. Workspace `rust-version` raised to 1.95 (required by eframe 0.37).
- **Mini launcher (`tools/terka-launcher`, 9 tests):** eframe/egui Windows GUI plus library modules `detect`, `extract`, `build`, `launch`, `config`.
  - Discovery: `TERRARIA_DIR`, Windows registry Steam path, common Steam roots and all `steamapps/libraryfolders.vdf` libraries (modern `"path"` and legacy numeric formats).
  - License gate: `TerrariaInstall::open` plus manifest `appid` check, `Terraria.exe`, `Content/Images/NPC_1.xnb` and `Content/Sounds`; fixed `TerrariaInstall::open` to find `steamapps/appmanifest_105600.acf` in the standard `steamapps/common/Terraria` layout.
  - Extraction: decodes all `Content` files to local `extracted/` (ignored by git). Verified on the installed 1.4.6.2 copy: 16008 files processed, 15134 textures, 797 font pages, 863 sounds, 3 effects, 3 XACT files copied, 0 failed, 0 unsupported, 383.9 s; manifest written (16,801 output files, 1.15 GB).
  - Build: finds Cargo (`CARGO`, `PATH`, `~/.cargo/bin`, rustup toolchains) and runs `cargo build --release -p terka-client` with streamed logs. Verified through the launcher: exit 0, built `target/release/terka-client.exe`.
  - Launch: discovers `Documents/My Games/Terraria/Worlds/*.wld`, supports a numeric seed, starts the client with `--install` and `--world` or `--generate`, redirects client output to `%TEMP%\terka-client.log`. Verified: client process and window `Terka-RS` stay alive on seed 123; log reports the generated world and loaded audio.
  - Headless CLI (`--check`, `--extract`, `--build`, `--launch-world`, `--launch-seed`, `--report`) and JSON settings in `%APPDATA%\Terka\launcher.json`.
- **Release hygiene:** `scripts/check_repo_hygiene.ps1` passes; no game assets, binaries, saves or C# sources are tracked now or in git history; MIT LICENSE verified; dependency audit over 350 crates found permissive licenses only (dual-licensed `r-efi` and `self_cell` used under MIT/Apache-2.0; OFL/UFL font texts bundled). Added `.gitattributes`, expanded `.gitignore`, GitHub Actions CI and tag release workflows, issue/PR templates.
- **Artifacts:** release binaries built in `target/release/` (`terka-launcher.exe` 6,823,936 bytes, `terka-client.exe` 9,958,400 bytes, `terka-tools.exe` 1,198,592 bytes); local bundle `dist/terka-windows-x64.zip` (7,426,815 bytes) with SHA-256 `6B568B60D13BA79314999EF3DFFEE667F601D446075C1DA54B74A0CCC6680F94`.
- **Verified:** `cargo fmt --all --check` exit 0; `cargo clippy --workspace --all-targets --locked -- -D warnings` exit 0; `cargo test --workspace --locked` exit 0 with **1106 tests** (including 9 launcher tests); launcher GUI opens window `Terka-RS Launcher`; headless `--check` auto-detected the real Steam installation with manifest app id checked (the old output wording `license evidence: OK` was replaced in the 2026-12-24 audit by `installation detected; ownership not independently verified`).
- **Limitations:** launcher installation check is structural layout detection (not ownership verification); no Steamworks SDK is bundled; extraction is single-threaded (~6.4 min for the full installation); full game parity remains unproven.

## 2026-12-24 · Renamed the project to Terka-RS

- Renamed the project brand from the working name Terraria-RS to **Terka-RS** to avoid using the TERRARIA trademark as a product/repository name:
  - GitHub repository target: `terka-rs` (the local checkout has no git remote; rename the repository on GitHub separately);
  - Cargo workspace `terka` (`[workspace.metadata] name = "terka"`), packages and crate directories `terka-core`, `terka-assets`, `terka-saves`, `terka-world`, `terka-entities`, `terka-audio`, `terka-net`, `terka-server`, `terka-client`, `terka-tools`, `terka-parity`, `terka-launcher`; Rust imports `terka_*`;
  - binaries `terka-client.exe`, `terka-launcher.exe`, `terka-tools.exe`; client window `Terka-RS`; launcher window `Terka-RS Launcher`;
  - launcher settings `%APPDATA%\Terka\launcher.json`, client log `%TEMP%\terka-client.log`, source-checkout env var `TERKA_ROOT`, output archive `terka-windows-x64.zip`.
- README now opens with the exact project description: "Terka-RS is an independent, non-commercial, clean-room reimplementation of Terraria written in Rust. It requires a legally acquired copy of Terraria to obtain game assets locally. No original game assets are distributed with this repository."
- Added `TRADEMARK.md` and expanded `docs/LEGAL.md` Trademark section: Terraria is a trademark of Re-Logic, Inc.; Terka-RS is unaffiliated; Terraria is referenced only nominatively for compatibility/original files. Functional references (`TERRARIA_DIR`, `TERRARIA_WORLD`, `Terraria.exe`, `TerrariaInstall`, `Content/...`) intentionally remain.
- Updated `LICENSE`, `CHANGELOG.md`, contributing/security/conduct docs, launcher/release docs, release-notes template, CI/release workflows, issue templates, scripts and all documentation. Previous checkpoint artifact sizes/hash describe the pre-rename build and were superseded by this entry.
- **Verified:** `cargo fmt --all --check` exit 0; `cargo clippy --workspace --all-targets --locked -- -D warnings` exit 0; `cargo test --workspace --locked` exit 0 with **1106 tests**; release build `terka-launcher.exe` 6,823,936 bytes, `terka-client.exe` 9,978,880 bytes, `terka-tools.exe` 1,198,592 bytes; launcher `--check` reports structural installation detection; ownership not independently verified (old wording `license evidence: OK` was removed in the 2026-12-24 audit); launcher `--build` rebuilds and reports `built ...\terka-client.exe`; launcher launch with seed 123 starts client window `Terka-RS` and writes `%TEMP%\terka-client.log`; GUI opens window `Terka-RS Launcher` and writes `%APPDATA%\Terka\launcher.json`; local bundle `dist/terka-windows-x64.zip` (7,442,325 bytes), SHA-256 `F1B3C17A2BD35FDE8A750FA2D0EC2D81B97BCD13F8D63E31D10D8925E2AA189C`.

## 2026-12-24 · Source-backed legal audit and Terka-RS publication gate

- Added `docs/legal/LEGAL_REVIEW.md`: source-backed research memorandum (research, not legal advice) covering US 17 U.S.C. §§101–102/106–107/117/1201, EU Directive 2009/24/EC Arts. 1/4/5/6/8(2), Russian Civil Code Arts. 1259/1270/1280, Steam Subscriber Agreement (updated 2026-09-10), tModLoader Terms of Service (2020-03-27), Re-Logic official forum/team statements, GitHub DMCA/Trademark policies and dated trademark-register checks. Risk matrix and open questions for an IP lawyer included.
- **Implementation audit corrections:** launcher/tools no longer claim to verify licenses or ownership. `terka-assets` exposes `InstallEvidence`/`MissingInstallMarker`; launcher uses `DetectedInstall`/`InstallationReport`/`check_install`; UI button is **Check installation**; status and headless/tools output read `installation detected; ownership not independently verified`. `README.md`, `docs/LEGAL.md`, `docs/LAUNCHER.md`, `docs/RELEASE.md`, `docs/RELEASE_NOTES_TEMPLATE.md`, `docs/GOAL.md`, `TRADEMARK.md`, `THIRD_PARTY_NOTICES.md` and `CHANGELOG.md` updated. Launcher UI adds non-affiliation and local-assets warnings. `LICENSE` clarifies MIT covers only original project code/documentation, not Terraria/assets. `docs/CLEANROOM.md` prohibits decompiled-code sourcing; the historical decompiled-reference citation in `docs/specs/npc_sprites.md` is flagged in the review, not deleted.
- **Trademark name finding (publication blocker):** TMview official EUIPO/TMDN query on 2026-12-24 found live exact `TERKA` registration CN 61865118 (`CN500006186511809`) in Nice class 9 in China covering downloadable software, mobile apps and downloadable computer game software; also CN marks in classes 16/35, live Ukrainian exact `terka`/`terka` marks in class 35 (288637/288638/362046), expired/cancelled CZ/DE exact marks and an ended RU `TYORKA` record. Third-party exact uses: PyPI `terka` (v3.0.1, earliest release 2023-01-21), Google Play `Terka - Trivia Harian` (`com.khifrandev.terka`, updated 2026-08-04), Russian «Tyorka» service (OOO Bitbarrel Media). Exact conflicts in relevant classes are **HIGH/UNRESOLVED**; no publication under Terka-RS was performed and no alternative name was chosen.
- **GitHub state:** public API confirms `MLNekit/Terka-RS` exists (empty, default branch `main`, description "Unofficial community Rust reimplementation of Terraria.", created 2026-12-24T07:49:48Z; `MLNekit/terka-rs` resolves to it). This checkout has no git remote and `gh auth status` reports not logged in; ownership/permission to push was not verified. Publication is on hold for the name conflict and missing authenticated remote.
- **Audit evidence:** no game assets, saves, original binaries or C# sources tracked or in git history; local `dist` archive has 15 entries and 0 forbidden asset files; no network/upload/Steamworks/DRM-bypass code in launcher/assets crates; launcher `--check` output includes `installation detected; ownership not independently verified`.
- **Verified after changes:** `cargo fmt --all --check` exit 0; `cargo clippy --workspace --all-targets --locked -- -D warnings` exit 0; `cargo test --workspace --locked` exit 0 with **1106 tests**; release build `terka-launcher.exe` 6,824,960 bytes, `terka-client.exe` 9,957,888 bytes, `terka-tools.exe` 1,198,592 bytes; local validation bundle `dist/terka-windows-x64.zip`, SHA-256 `D03EE8495D9F21E39822CBE2F77976AC5CCCBCA5B1A08E5346D92D32118AA4D1`; GUI window `Terka-RS Launcher` opens.
