# Beetles: Cochineal, Cyan and Lac Beetle

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::CochinealBeetle` (internal id 285),
`NpcType::CyanBeetle` (286), `NpcType::LacBeetle` (287), shared `Ai::Beetle`.

## Stats (Terraria NPC 217/218/219, Classic)

| variant | biome | drop | sprite |
|---|---|---|---|
| Cochineal Beetle (217) | Cavern | Red Husk | `NPC_217`, 34×24, 2 frames |
| Cyan Beetle (218) | Ice cavern | Cyan Husk | `NPC_218`, 34×22, 2 frames |
| Lac Beetle (219) | Underground Jungle (on Jungle Grass) | Violet Husk | `NPC_219`, 32×28, 2 frames |

Shared stats: 40 HP, contact damage 20, defense 10, KB resist 0%; hitbox
28×20 (secondary wiki module data). Immunity to Confused. No projectiles
and no contact debuff.

Coins: 60C in Classic, 1S 50C in Expert, 2S 40C in Expert+Hardmode.
Expert/Master: stats only (KB resist 10/20%); in Hardmode defense 20.

## AI

- Fighter AI: walks on the ground, jumps over obstacles, chases the
  player. No phases, timers or teleports.
- Speed and timings are not published.

## Spawn

- Cavern (Cochineal, not in a snow biome), Ice cavern (Cyan),
  Underground Jungle (Lac).
- Roll chance ≈1/60 (secondary data); weights and limits are not published.

## Textures

- `NPC_217`: **34×48** → 2 frames of 34×24 (split by transparent rows).
- `NPC_218`: **34×44** → 2 frames of 34×22.
- `NPC_219`: **32×56** → 2 frames of 32×28.

## Project implementation

- `Npc::cochineal_beetle`, `Npc::cyan_beetle`, `Npc::lac_beetle`:
  28×20 (secondary data), 40 HP, damage 20, defense 10.
- `Ai::Beetle { jump_timer }`: `update_fighter` with `BEETLE_FIGHTER`
  (100 px/s; speed is not documented).
- Spawn: all three are added to `UNDERGROUND` (biomes are not modeled),
  Hardmode flag `false`.
- Sprites: `NPC_217`, `NPC_218`, `NPC_219`.

## Limitations and open questions

- Hitbox is secondary data.
- Speed and timings are not published.
- Biomes (Cavern/Ice/Jungle) are not modeled.
- Frame splitting is derived from transparent rows, not officially documented.
