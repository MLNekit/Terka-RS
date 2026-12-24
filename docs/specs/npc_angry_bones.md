# Angry Bones

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::AngryBones` / `BigAngryBones` / `BigMuscleBones` /
`BigHelmetBones` (internal ids 154–157) on the shared `Ai::Skeleton`.

## Variants

| variant | Terraria NPC id | texture | stats (HP/damage/def/KB) |
|---|---|---|---|
| Angry Bones | 31 | NPC_31 | 80 / 26 / 8 / 20% |
| Short Bones | −13 | NPC_31 (scale ~0.9) | 72 / 23 / 7 / 20% |
| Big Boned | −14 | NPC_31 (scale ~1.15) | 101 / 32 / 9 / 32% |
| Big Angry Bones | 294 | NPC_294 | 70 / 34 / 6 / 10% |
| Big Muscle Angry Bones | 295 | NPC_295 | 70 / 28 / 12 / 30% |
| Big Helmet Angry Bones | 296 | NPC_296 | 120 / 24 / 14 / 40% |

All: Undead Enemy, Dungeon, Fighter AI, immunities to Bleeding/Hemorrhage/
Poisoned. Short/Big Boned are internal variants of NPC 31 with negative ids
and a sprite scale; they are not implemented in the project (see "Limitations").

## AI

- Fighter AI: walks toward the player, jumps over obstacles and up to the
  player's height.
- Occasionally performs a leaping dash toward a nearby or high player (timings
  not published).
- Opens doors in 1 hit, Tall Gates in 2 (an exception for Angry Bones).
- No projectiles; speed/acceleration/jump not published.

## Spawn

- Dungeon, pre-Hardmode; continues to spawn in Hardmode.
- Condition: Dungeon Brick/Ancient Dungeon Brick, with a wall directly above
  the tile.
- Variant weights not published; Big Boned has an effective NPC count of 2.

## Textures

| variant | sheet | frame | frames |
|---|---|---|---|
| 31 | 40×840 | 40×56 | 15 |
| 294 | 40×896 | 40×56 | 16 |
| 295 | 40×840 | 40×56 | 15 |
| 296 | 40×840 | 40×56 | 15 |

Semantics: frame 0 — idle, 1 — airborne, then the walk cycle (project
convention; not confirmed for Angry Bones).

## Implementation in the project

- `Npc::dungeon_bones` + four constructors: 18×40, hitbox following the
  skeleton convention (the original is not published).
- AI: shared `Ai::Skeleton { jump_timer }` (fighter with jumps and doors).
- Spawn: all four variants in the underground roster (the Dungeon in the
  prototype is part of the shared underground pool).
- Sprites: `NPC_31/294/295/296`, frame 40×56; idle animation 0, airborne 1,
  walking from frame 2 onward.

## Limitations and open questions

- Short Bones (−13) and Big Boned (−14) are not implemented: negative ids and
  the sprite scale (0.9/1.15) are not supported in the current model.
- Hitbox not published; 18×40 is the skeleton convention.
- Speed/jump/"leap" not confirmed.
- Spawn weights and limits not published.
- The semantics of frame 1 and the 16th frame of NPC_294 are not confirmed.
