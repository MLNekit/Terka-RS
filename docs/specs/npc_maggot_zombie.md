# Maggot Zombie

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::MaggotZombie` (internal id 337), shared `Ai::Skeleton`.

## Characteristics (Terraria NPC 632, Classic)

| property | value | confidence |
|---|---|---|
| Type | Undead Enemy, Graveyard | high |
| AI | Fighter AI | high |
| Max Life | 45 | high |
| Contact damage | 14 | high |
| Defense | 6 | high |
| KB resist | 50% | high |
| Hitbox | not published (18×40 in the project) | low |
| Debuff | none | medium |
| Coins | 60C | high |

No item drops; on death spawns up to three Maggots (NPC 606,
critter bait 22%). Shares the Zombie Banner. Immune to Confused.
No projectiles.

## AI

- Fighter AI: walks toward the player, jumps, opens doors and Tall Gates at any
  time (unlike regular zombies outside a Blood Moon).
- Speeds and timings are not published.
- Expert/Master: stat scaling and KB resist.

## Spawn

- Graveyard only (from 7 tombstones in a 170×125 area around the player),
  day and night. Weights and limits are not published.

## Texture

- `NPC_632`: sheet **36×800**, **16 frames of 36×50** (1 column; boundaries
  by transparent rows every 50).

## Implementation in the project

- `Npc::maggot_zombie`: 18×40 (provisional), 45 HP, damage 14, defense 6,
  KB resist 0.50.
- AI: `Ai::Skeleton` reused.
- Sprite: `NPC_632` (36×50, 16 frames).
- Spawn: Graveyard biome is not modeled; Hardmode flag false.

## Limitations and open questions

- Hitbox and timings are not published.
- Maggots do not spawn on death (the Maggot critter is not implemented).
