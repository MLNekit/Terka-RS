# Giant Bat and Giant Flying Fox

Status: research (public wiki + read-only 1.4.6.2 install).
Implementation: `Npc::giant_bat`, `Npc::giant_flying_fox` on the shared `Ai::Bat`.

## Stats (Classic)

| property | Giant Bat | Giant Flying Fox |
|---|---|---|
| Terraria NPC id | 93 | 152 |
| AI | Bat AI (style 14) | Bat AI |
| Max Life | 100 | 220 |
| Contact damage | 45 | 80 |
| Defense | 16 | 24 |
| KB resist | 25% | 35% |
| Immunities | Bleeding, Confused, Poisoned, Hemorrhage | none specifically listed |
| Spawn | Cavern, Hardmode, any time | Jungle surface, night, Hardmode |
| Drops | coins, Depth Meter 1%, Trifold Map 1%, Bat Bat 0.33% | coins, Grapes 2.5%, Bat Bat 0.33% |

Both inflict Feral Bite in Expert; Giant Bat also inflicts Confused (7.14%, 5 s).

## AI

- The same Bat AI as the regular cave bat: chaotic flight toward the player, bumps into
  obstacles, does not enter water.
- There is no separate AI for Giant Bat/Fox: the difference is in stats and sprite size.
- Exact speed/acceleration/dashes are not publicly described.

## Textures

- Giant Bat: NPC_93, 44×128, 4 frames of 44×32.
- Giant Flying Fox: NPC_152, 80×184, 4 frames of 80×46.

## Implementation

- `NpcType::GiantBat = 130`, `GiantFlyingFox = 131`; hitboxes 40×22 and 76×40
  (preliminary, from frame content), Classic stats, KB resist 0.25/0.35,
  `Ai::Bat`.
- Spawn: Giant Bat is in the underground table; Giant Flying Fox is not in the table yet
  (the night jungle branch has not been refined).
- NPC_93/152 sheets (4 frames).
- Verified: `giant_bat_stats_match_the_original`; workspace tests and clippy
  are green.

## Limitations

- Hitboxes are not officially published.
- Debuff application (Confused, Feral Bite) is not implemented.
- Giant Flying Fox has no entry in the spawn table.
