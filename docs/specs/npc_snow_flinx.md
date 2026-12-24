# Snow Flinx

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::SnowFlinx` (internal id 328), shared `Ai::Skeleton`.

## Stats (Terraria NPC 185, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Ice biome (Cavern), pre-Hardmode | high |
| AI | Fighter AI | high |
| Max Life | 70 | high |
| Contact damage | 26 | high |
| Defense | 12 | high |
| KB resist | −10% (takes more knockback) | high |
| Hitbox | not published (project uses 24×16 provisional) | low |
| Debuff | none | high |
| Coins | 2S | high |

Drops: Flinx Fur 1–2 (100%), Snowball Launcher 4%, Compass 2%, banner.
Immunities: Frostburn, Frostbite. No projectiles.

## AI

- Fighter AI: walks toward the player, jumps; does not open doors.
- Very weak knockback resistance.
- Speeds and timings are not published.
- Expert/Master: stat scaling.

## Spawn

- Ice biome, Cavern layer, more often on blocks that are not Ice/Snow/Thin Ice.
  Weights and limits are not published.

## Texture

- `NPC_185`: sheet **34×432**; frame slicing is not published
  (project uses 12 frames 34×36 — unverified arithmetic).

## Implementation in the project

- `Npc::snow_flinx`: 24×16 (provisional), 70 HP, damage 26, defense 12,
  KB resist −0.10 (110% knockback).
- AI: `Ai::Skeleton` reused.
- Spawn: `UNDERGROUND` (Ice biome is not modeled).
- Sprite: `NPC_185` (34×36, 12 frames).

## Limitations and open questions

- Hitbox and texture slicing are not published.
- Flinx Fur and other drops are not added.
