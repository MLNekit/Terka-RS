# Angry Tumbler

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::AngryTumbler` (internal id 427), shared `Ai::Skeleton`.

## Stats (Terraria NPC 546, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Desert/Sandstorm | high |
| AI | Unicorn AI (charge and jumps) | high |
| Max Life | 50 | high |
| Contact damage | 30 | high |
| Defense | 6 | high |
| KB resist | 20% | high |
| Hitbox | 30×30 (unofficial data) | low |

Coins 1S. Drops: Nachos 3.33%, banner. Immune to Confused.
No projectiles.

## AI

- Rolls toward the player, speeding up with the wind (Mighty Wind) and
  slowing down against it.
- Despawns if the nearest player is outside the Desert.
- Exact speeds and timings are not published.
- Expert/Master: stat scaling.

## Spawn

- Surface Desert during a Sandstorm (wind ≥ 30 mph, ≥ 40
  connected sand blocks in 9×9). Weight is not published.

## Texture

- `NPC_546`: **42×42**, one frame.

## Project implementation

- `Npc::angry_tumbler`: 30×30, 50 HP, damage 30, defense 6, KB resist 0.20,
  `Ai::Skeleton` (wind acceleration not modeled).
- Sprite: `NPC_546` (42×42, 1 frame).

## Limitations and open questions

- Wind, biome despawn and spawn weight are not implemented.
