# Mother Slime and Baby Slime

Status: research (public wiki + 1.4.6.2 installation, read-only).
Implementation: `Npc::mother_slime`, `Npc::baby_slime` on the existing
`Ai::Slime`; spawning babies on death is handled by the server.

## Mother Slime

| property | value |
|---|---|
| Terraria NPC id | 16 |
| AI | Slime |
| Max Life | 90 (Classic) |
| Contact damage | 20 |
| Defense | 7 |
| KB resist | 40% |
| Immunities | Bleeding, Hemorrhage, Poisoned |
| Spawn | Cavern layer, any difficulty (rare in Hardmode) |
| Drops | Gel 1–2 (100%), Slime Staff 0.01%, Compass 2%, coins |

## Baby Slime

| property | value |
|---|---|
| Terraria NPC id | −5 |
| Max Life | 30 |
| Contact damage | 13 |
| Defense | 4 |
| KB resist | 5% |
| Spawn | only from the death of Mother Slime |
| Drops | Gel, Slime Staff 0.01%, bonus drop 5%, coins |

## Behavior

- Both use Slime AI: jump toward the player, rest after a jump, accelerate in water.
- On death Mother Slime spawns **1–3 Baby Slime** with an offset (exact
  offsets and count distribution are not documented; the wiki says 1–3,
  the Slimes table simplifies it to three).
- Inheritance of stats/size/color by the babies is unconfirmed.

## Textures

- Mother Slime: NPC_16, 44×68, 2 frames of 44×34.
- Baby Slime: there is no separate `NPC_-5.xnb` asset in the installation; the geometry
  matches the top rows of the NPC_1 (Blue Slime) frame. The implementation
  reuses the NPC_1 sheet (frame 32×26) until the original mapping is confirmed.
- Hitboxes are not officially published: 44×34 and 32×24 in the implementation by frames.

## Implementation

- `NpcType::MotherSlime = 114`, `BabySlime = 115`; Mother Slime is in the underground
  spawn table, Baby Slime does not spawn naturally.
- On the death of Mother Slime the server spawns 1–3 Baby Slime (deterministically
  from `spawn_rng`) with an offset of −20/0/+20 px.
- Verified: `a_mother_slime_sheds_baby_slimes_on_death` (1–3 babies,
  the mother is gone), updated underground spawn roster; workspace tests and
  clippy are green.

## Open questions

- Exact offsets and distribution of the number of babies.
- Whether the babies inherit anything from the mother.
- Official hitboxes and the exact Baby Slime asset.
