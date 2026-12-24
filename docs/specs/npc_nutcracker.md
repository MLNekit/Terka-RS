# Nutcracker and Spinning Nutcracker

Status: research (public wiki + install 1.4.6.2).
Implementation: `NpcType::Nutcracker` (internal id 289),
`NpcType::SpinningNutcracker` (290), shared `Ai::Nutcracker`.

## Stats (Terraria NPC 348/349, Classic)

| form | Life | Damage | Defense | KB resist | Sprite |
|---|---|---|---|---|---|
| Nutcracker (348) | 1800 | 80 | 26 | 60% | `NPC_348`, 66×98, 9 frames |
| Spinning Nutcracker (349) | 1800 | 100 | 42 | 90% | `NPC_349`, 66×98, 8 frames |

- Type: Enemy, Frost Moon, Hardmode, post-Plantera, Fighter AI.
- Hitbox is not published (24×56 in the implementation).
- Coins: 15S. Drops: banner only. Immune to Confused.
- No contact debuff is published.

## AI

- The first form walks at ≈10 mph and jumps over obstacles.
- At HP below 55% it transforms into the second form: ≈31 mph, higher damage
  and defense, KB resist ≈90%.
- Exact jump, acceleration and animation parameters are not published.
- Expert/Master: stat scaling only.

## Spawn

- Frost Moon, waves 3, 5, 6, 8, 9, 18 (first appearance — wave 3).
- Weights and limits are not published.

## Textures

- `NPC_348`: **66×882**, 9 frames of 66×98 (1 column) — measured.
- `NPC_349`: **66×784**, 8 frames of 66×98 (1 column) — measured.

## Implementation in the project

- `Npc::nutcracker`: 24×56 (provisional), 1800 HP, damage 80, defense 26,
  KB resist 0.60.
- `Npc::spinning_nutcracker`: 24×56, 1800 HP, damage 100, defense 42,
  KB resist 0.90.
- `Ai::Nutcracker { jump_timer }`: at HP < 55% form 348 transforms
  into 349 via `transform` (life is preserved); specs
  `NUTCRACKER_FIGHTER` (120 px/s) and `SPINNING_NUTCRACKER_FIGHTER` (372 px/s).
- Spawn: added to `FROST_MOON_ENEMIES`, Hardmode flag in the registry.
- Sprites: `NPC_348` (9 frames), `NPC_349` (8 frames).

## Limitations and open questions

- The hitbox is not published.
- The wave binding is not modeled (shared event table).
- The exact transformation mechanics (HP recalculation, frames, sound) are not confirmed.
- The animation frame semantics are not confirmed.
