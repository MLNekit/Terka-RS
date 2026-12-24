# Crimera

Status: research (public wiki + install 1.4.6.2 read-only).
Implementation: `Npc::crimera` on the shared `Ai::Flying`.

## Stats (Classic)

| property | value |
|---|---|
| Terraria NPC id | 173 (variants −22 Little, −23 Big) |
| AI | Flying AI (style 5), the same procedure as Eater of Souls |
| Max HP | 40 |
| Contact damage | 22 |
| Defense | 8 |
| KB resist | 50% Classic (55% Expert, 60% Master) |
| Immunities | Confused |
| Hitbox | 30×30 |
| Gravity / collision | no gravity / collides with blocks |

## Variants

| variant | id | scale | HP | damage | defense |
|---|---|---|---|---|---|
| Crimera | 173 | 1.00 | 40 | 22 | 8 |
| Little Crimera | −22 | 0.85 | 34 | 18 | 6 |
| Big Crimera | −23 | 1.15 | 46 | 25 | 9 |

## AI

- Pursues the nearest player with oscillating drift; within 150 px
  it adds 0.007×direction toward the target.
- Max speed 4 px/tick (240 px/s), acceleration 0.02 px/tick².
- Difference from Eater of Souls: in Expert the Eater's acceleration rises to 0.035,
  while Crimera stays at 0.02.
- Bounces off blocks with a factor of 0.4; in water it rises upward.
- No daytime despawn; contact-only attack.

## Spawn and drops

- The Crimson / Underground Crimson on Crimson tiles, any depth and time.
- Drops: coins, Vertebra 33.33%, Burger 1%, Tentacle Spike 0.19%,
  Monster Meat 0.07%, banner; Ancient Shadow armor does not drop.

## Texture

- NPC_173, 42×160, 2 frames of 42×80 (4 transparent rows between frames).
- Animation: 8 ticks per frame, cycle 0↔1; variants use the same sheet
  with scaling.

## Implementation

- `NpcType::Crimera = 120`, 30×30, 40 HP, damage 22, defense 8, KB resist 0.50,
  `Ai::Flying` (direct pursuit).
- Sheet NPC_173, underground spawn table (Crimson as a biome is not modeled).
- Little/Big variants are not added: the NPC model has no scale.
- Verified: `crimera_stats_match_the_original`, the updated underground
  spawn roster; workspace tests and clippy are green.
