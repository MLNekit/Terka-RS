# Predictor

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Predictor` (internal id 393), shared `Ai::SkeletonArcher`.

## Characteristics (Terraria NPC 424, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Lunar Events (Nebula), Hardmode | high |
| AI | Fighter AI + Nebula Piercer | high |
| Max Life | 700 | high |
| Contact damage | 80 | high |
| Projectile damage | 120 | high |
| Defense | 30 | high |
| KB resist | 40% | high |
| Hitbox | not published (18×40 in the project) | low |

No coins; banner only. Immune to Shimmering.

## AI

- Walks slowly (~5 mph); with a target at ≤43.75 tiles and a clear line of sight
  it stops and once every 3 s fires 4–5 Piercers (sources
  disagree), in a narrow cone. A hit resets the cooldown to 0.52 s.
  Does not fire while jumping. The only Nebula enemy fully
  blocked by walls.
- Expert/Master: stat scaling only.

## Spawn

- Nebula Pillar zone: chance 3/11, maximum 3.

## Texture

- `NPC_424`: sheet **50×792**, **12 frames 50×66** (1 column).

## Implementation in the project

- `Npc::predictor`: 18×40 (provisional), 700 HP, damage 80, defense 30,
  KB resist 0.40.
- AI: `Ai::SkeletonArcher` (shared archer cadence, not 3 s).
- Server: `ProjectileType::NebulaPiercer` (74) using `Projectile_573` (14×26),
  damage 120, 480 px/s.
- Sprite: `NPC_424` (50×66, 12 frames).

## Limitations and open questions

- Hitbox and exact timings are not published; the multi-projectile cone
  is not implemented (one projectile per shot).
