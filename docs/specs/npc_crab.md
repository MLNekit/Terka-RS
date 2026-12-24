# Crab

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Crab` (internal id 372), shared `Ai::Skeleton`.

Note: in the original, Crab is an **enemy**, not a critter, so net catching,
the cage, and bait power do not apply to it.

## Characteristics (Terraria NPC 67, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Ocean, pre-Hardmode | high |
| AI | Fighter AI | high |
| Max Life | 40 | high |
| Contact damage | 20 | high |
| Defense | 10 | high |
| KB resist | 0% | high |
| Hitbox | 28×20 (unofficial data; 28×20 in the project) | medium |
| Debuff | none; immune to Confused | high |
| Coins | 60C | high |

Drops: Shrimp Po' Boy 2%, Crab Banner. No projectiles.

## AI

- Crawls along the ocean floor, occasionally jumps; can walk on land.
- Timings are not published.
- Expert/Master: stat scaling.

## Spawn

- Ocean; also Crab Statue (such crabs do not drop anything). Exact weights
  are not published.

## Texture

- `NPC_67`: sheet **44×272**, **8 frames of 44×34** (272/8 = 34).

## Implementation in the project

- `Npc::crab`: 28×20, 40 HP, damage 20, defense 10, KB resist 0 (by default),
  `Ai::Skeleton`.
- Sprite: `NPC_67` (44×34, 8 frames).

## Limitations and open questions

- Ocean spawn is not modeled; drops are not added.
