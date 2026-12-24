# Architecture

## Principles

1. **Assets are not in the repository.** The game reads the original files from the installed
   copy after first verifying the license. Only our own code goes into git.
2. **Total parsers.** Any external bytes are read through checked reads
   (`ByteReader`); library code does not panic on corrupted data.
3. **Deterministic core.** World simulation and world generation are reproducible: identical
   inputs and seed produce an identical result.
4. **Compatibility through format versions.** Saves and network packets are parsed with
   awareness of the version; migration is by copy only, originals are never overwritten.
5. **Game constants are extracted from data.** Item/NPC/tile tables are taken from
   installed assets and dumps, not rewritten from memory.
6. **Crate boundaries = responsibility boundaries.** No cycles in the dependency graph.
7. **Behavioral identity, not structural copying.** We reproduce the
   observed behavior of the original, but build our own architecture; the internal
   structure of Terraria is not a template (ADR 0008).

## Crate Graph

Current crates: `terraria-core`, `terraria-assets`, `terraria-saves`,
`terraria-world`, `terraria-entities`, `terraria-audio`, `terraria-net`,
`terraria-server`, `terraria-client`, `terraria-tools`. The rest
are planned.

```
                         ┌──────────────────────────┐
                         │     terraria-client      │  window, input, UI, scenes
                         └───┬──────────────────┬───┘
                             │                  │
                  ┌──────────▼────┐     ┌───────▼───────┐
                  │terraria-render│     │terraria-audio │
                  └──────┬────────┘     └───────┬───────┘
                         │                      │
   terraria-server ──┐   │                      │
                     ▼   ▼                      ▼
                 ┌──────────────────────────────────┐
                 │          terraria-world          │  world simulation, worldgen
                 └───────────────┬──────────────────┘
                                 │
   terraria-net ◄───────────────┤
                                 │
                 ┌───────────────▼──────────────────┐
                 │           terraria-core          │  types, math, IDs, RNG
                 └─────▲────────────────▲───────────┘
                       │                │
          terraria-saves      terraria-assets
                                 (XNB, XACT, license)
```

| Crate | Responsibility | State |
|---|---|---|
| `terraria-core` | shared types, math, deterministic RNG, ID registries | M3: `Tile`, `LiquidKind` |
| `terraria-assets` | installation/license verification, XNB, XACT, asset catalog | M1 |
| `terraria-saves` | `.plr`, `.wld`, `.map`: reading, writing, migration | M2: `.wld` v329; `.map` read/write |
| `terraria-world` | world model, tiles, liquids, light, time, spawning | M3: chunk storage, lighting, deterministic generation |
| `terraria-entities` | player, NPCs, projectiles, items, buffs, physics | M4: physics, property registry, NPCs, projectiles, damage, inventory |
| `terraria-net` | Terraria protocol, packet serialization, client/server | M6: frame codec, handshake, TCP smoke |
| `terraria-render` | wgpu renderer, sprite batching, lighting | plan (M5) |
| `terraria-audio` | XACT banks, mixing, music | M5: XNB sound decode, mixer, cpal; XACT music pending |
| `terraria-ui` | interface, menus, inventory | plan (M5) |
| `terraria-client` | application assembly, scenes, input | M5 prototype: winit+wgpu, camera, textured tile/wall quads |
| `terraria-server` | dedicated server | M6: `GameState::tick`, NPC spawning, loot drops and multi-client publication |
| `terraria-modloader` | tModLoader compatibility (`.tmod`, C# bridge) | plan (M9) |
| `terraria-tools` | CLI: installation check, unpacking, conversion, parity | M1 + image diff |

The first vertical slice renders tiles and walls as textured quads
inside `terraria-client`. Extraction of `terraria-render` will happen when
atlas batching and lighting appear.

## Asset Data Flow (implemented in M1)

```
Terraria install (license)
   │  TerrariaInstall::open: steam_appid / appmanifest / exe / Content
   ▼
Content/**/*.xnb ──► Xnb::parse ──► LZX decoder (lzxd, 64 KiB window)
   │                                 │
   │                                 ▼
   │                          reader table
   ▼                                 │
Texture2DReader ──► Texture2D ◄──────┘
DynamicSpriteFontReader ──► DynamicSpriteFont
SoundEffectReader ──► SoundEffect
EffectReader ──► Effect
AssetCatalog (Content tree) ──► AssetCache ──► Arc<Asset>
XACT: TerrariaMusic.xgs + Sound Bank.xsb + Wave Bank.xwb (M1, later)
```

## Code Invariants

- `#![forbid(unsafe_code)]` in all crates.
- No `unwrap`/`expect`/`panic!` in library code; errors are reported via `thiserror` enums.
- No allocations based on a size from an untrusted header without an upper bound.
- All public items are documented.
- Real game data is used in tests only via an explicit path (`TERRARIA_DIR`);
  a test without data is skipped correctly.

## Threads and Performance (plan)

- Main thread: window, rendering, input.
- World tick: fixed step; heavy subsystems (lighting, liquids) run in parallel per chunk.
- Assets: lazy loading + cache; texture decoding in a worker pool.
- Network: a separate thread/runtime, without blocking the main loop.

## Decisions

Recorded in [adr/](adr/): crate layout, asset policy, XNB/LZX,
save compatibility, network, tModLoader, rendering/audio.
