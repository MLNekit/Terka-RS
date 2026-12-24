# Moth

Status: research (public wiki + install 1.4.6.2).
Implementation: `NpcType::Moth` (internal id 195), shared `Ai::Flying`.

## Stats (Terraria NPC 205, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Hardmode | high |
| AI | Flying AI (type 5) | high |
| Max Life | 1000 | high |
| Contact damage | 70 | high |
| Defense | 28 | high |
| KB resist | 60% | high |
| Immunities | Bleeding, Confused, Poisoned, Hemorrhage | high |
| Debuff | none | high |
| Hitbox | not documented (78×64 in the implementation, from visible content) | unconfirmed |
| Coins | 6S | medium-high |

Drops: Butterfly Dust 50% (after defeating at least one mechanical boss),
banner (after 25 kills).

## AI

- Flying AI: flies, turns toward the player and chases him; Moth
  is noted as flying **very slowly**.
- No gravity; normal collision with tiles.
- Contact damage only, no special attacks or projectiles.
- Acceleration, max speed and timings are not documented.

## Spawn

- Underground Jungle, spawns on Jungle Grass, Hardmode only, below
  `worldSurface`.
- Conditional chance ~1/150 (`2/3 × 1/100`); the actual one is lower due to earlier
  spawn branches.
- Weights and limits are not documented.

## Texture

- `NPC_205`: sheet **80×198**, **3 frames of 80×66** (1 column).
- Content area: frame 0 78×64, frame 1 74×52, frame 2 74×34.
- Semantics: wing stroke 0 → 1 → 2. The sprite is built on a 2 px grid.

## Implementation in the project

- `Npc::moth`: 78×64, 1000 HP, damage 70, defense 28, KB resist 0.60.
- AI: shared `Ai::Flying` (target pursuit, 80 px/s; the original's "very slow"
  speed is not documented numerically).
- Spawn: underground roster (Underground Jungle and Hardmode are not modeled).
- Sprite: `NPC_205`, frame 80×66, 3 frames.

## Limitations and open questions

- The hitbox is not documented.
- The numeric Flying AI parameters for Moth are not confirmed.
- The order and speed of the 3-frame animation are not confirmed.
- Spawn weights and the coin breakdown by difficulty are not confirmed.
