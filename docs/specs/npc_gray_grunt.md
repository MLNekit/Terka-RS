# Gray Grunt

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::GrayGrunt` (internal id 314), shared `Ai::Skeleton`.

## Stats (Terraria NPC 385, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Martian Madness, Hardmode | high |
| AI | Fighter AI | high |
| Max Life | 750 | high |
| Contact damage | 80 | high |
| Defense | 30 | high |
| KB resist | 100% | high |
| Hitbox | not published (project uses 26×44 provisional) | low |
| Debuff | none | medium |
| Coins | 6S | high |

Drops: Martian Conduit Plating 8–20 (12.5%), Laser Drill / Anti-Gravity
Hook / Charged Blaster Cannon 0.13% each, Martian Costume (3 pieces 0.5% each),
banner. Immune to Shimmering. No projectiles.

## AI

- Standard Fighter AI: pursues on the ground, jumps over obstacles,
  contact damage. Due to 100% KB resist it is not knocked back.
- No phases; speeds and timings are not published.
- Expert/Master: stat scaling only.

## Spawn

- Martian Madness only: shares by group A 44/315, B 1/7, C 176/945,
  D 4/21.

## Texture

- `NPC_385`: sheet **28×396**, **9 frames 28×44** (1 column; frame boundaries
  by transparent rows).

## Implementation in the project

- `Npc::gray_grunt`: 26×44 (provisional), 750 HP, damage 80, defense 30,
  KB resist 1.0.
- AI: `Ai::Skeleton` reused (ground fighter with jumps).
- Sprite: `NPC_385` (28×44, 9 frames).
- Spawn: `MARTIAN_MADNESS_ENEMIES`, Hardmode flag.

## Limitations and open questions

- Hitbox, speeds and timings are not published.
