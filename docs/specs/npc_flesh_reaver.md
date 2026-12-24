# Flesh Reaver

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::FleshReaver` (internal id 428), shared `Ai::SandShark`.

## Characteristics (Terraria NPC 544, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Crimson Desert + Sandstorm, Hardmode | high |
| AI | Sand Shark AI (hides in sand, performs a dash) | high |
| Max Life | 400 | high |
| Contact damage | 64 | high |
| Defense | 22 | high |
| KB resist | 20% | high |
| Hitbox | 100×24 (secondary data) | medium |

Coins 4S. Drops: Nachos 3.33%, Shark Fin 12.5%, Sand Shark Kite 4%
(wind ≥ 20 mph), Dark Shard 4%, banner. Immune to Confused.
No projectiles.

## AI

- Swims through sand and sandstone, collides with other blocks;
  surfaces and lunges at the player. In water it behaves like a swimmer,
  but always chases the player.
- Expert/Master: stat scaling.

## Spawn

- Hardmode, Sandstorm, Crimson Desert (type is set by the sand under the
  spawn point), ≥ 40 sand blocks in 9×9, player above the surface.
  Weight is not published.

## Texture

- `NPC_544`: sheet **120×296**, **4 frames of 120×74** (1 column; 296/4 = 74).

## Implementation in the project

- `Npc::flesh_reaver`: 100×24 (secondary data), 400 HP, damage 64,
  defense 22, KB resist 0.20, `Ai::SandShark`.
- Sprite: `NPC_544` (120×74, 4 frames).

## Limitations and open questions

- Spawn weight and exact dash timings are not published; drops are not added.
