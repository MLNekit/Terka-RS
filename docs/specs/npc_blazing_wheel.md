# Blazing Wheel

Status: research (public wiki + install 1.4.6.2).
Implementation: `NpcType::BlazingWheel` (internal id 375), shared `Ai::Climber`.

## Stats (Terraria NPC 72, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Invincible, Dungeon | high |
| AI | Blazing Wheel AI: rolls along walls/floor/ceiling | high |
| Max Life | 100 | high |
| Contact damage | 24 | high |
| Defense | 100 | high |
| KB resist | 100% | high |
| Hitbox | 40×40 (secondary data: 40×40 in the project) | medium |
| Debuff | none (does not even apply On Fire!) | high |

No coins or drops. No projectiles. It is invincible in the original.

## AI

- Rolls along the surface of solid blocks at high speed, passes
  through open doors, and falls through platforms.
- It despawns when there are 2–3 tiles of free space; if all blocks
  under it are removed, it flies to the nearest solid surface.
- Not restricted to the Dungeon biome; Expert/Master only change life/damage.

## Spawn

- Dungeon, more often in areas with tiled walls. Weights are not published.

## Texture

- `NPC_72`: sheet **34×144**, **4 frames of 34×36** (by the opaque-row profile).

## Implementation in the project

- `Npc::blazing_wheel`: 40×40, 100 HP, damage 24, defense 100, KB resist 1.0,
  `Ai::Climber`.
- Invincibility is modeled with very high defense (not complete
  invincibility) — a simplification.
- Sprite: `NPC_72` (34×36, 4 frames).

## Limitations and open questions

- Rolling along surfaces and despawning in tight spaces are simplified
  to Climber behavior; exact speeds are not published.
