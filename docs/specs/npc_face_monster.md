# Face Monster

Status: research (public wiki + 1.4.6.2 installation read-only).
Implementation: `Npc::face_monster` and the shared `Ai::FaceMonster` in `terraria-entities`.

## Stats

| property | value | confidence |
|---|---|---|
| Terraria NPC id | 181 | high |
| AI | Fighter AI (style 3) | high |
| Max Life | 70 (Classic) | high |
| Contact damage | 25 (Classic) | high |
| Defense | 10 | high |
| KB resist | 60% | high |
| Immunities | Bleeding, Hemorrhage, Poisoned | high |
| Max speed | 8 mph ≈ 1.5 px/tick ≈ 90 px/s | high |
| Acceleration | not published | unknown |
| Jumps | yes, over obstacles and up to the player's height | high |
| Through blocks | no, normal collision | high |
| Doors | opens regular doors and Tall Gates | high |
| Gap it fits through | 3 tiles | high |

The Face Monster has no separate "charge": it is a regular melee enemy with
contact damage.

## Spawn and drops

- Biome: The Crimson and Underground Crimson, any depth and time of day.
- Drops: Vertebra 33.33%, Tentacle Spike 0.19%, Monster Meat 0.07%.
- Texture: NPC_181, 34×1056, 16 frames of 34×66 (single column).
- Comparison with the wiki GIF (15 frames): the order is inconsistent, frames
  2 and 13 repeat; sheet frames 1, 8 and 14 do not occur in the GIF (8 and 14
  are pixel-identical to 2 and 13). The implementation currently cycles all 16
  frames; the exact order is not confirmed.
- Hitbox: 18×44 per a community secondary database (not official).

## Implementation

- `FighterSpec` (speed, acceleration, jump, short jump) generalizes the
  humanoid fighter AI; the skeleton uses its own spec, Face Monster uses
  90 px/s and acceleration 252 px/s² (unconfirmed).
- The shared AI chases the target, jumps over walls and opens doors.
- The prototype has no Crimson biome, so it was added to the underground spawn
  table.
- The 18×44 hitbox is marked as preliminary.

## Open questions

- Exact Fighter AI acceleration.
- Official hitbox.
- Meaning of the individual sheet frames (16 frames, probably a walk cycle).
