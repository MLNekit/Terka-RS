# Martian Officer

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::MartianOfficer` (internal id 308), `Ai::MartianOfficer`.

## Stats (Terraria NPC 383, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Martian Madness, Hardmode | high |
| AI | Fighter AI | high |
| Max Life | 300 | high |
| Contact damage | 75 | high |
| Defense | 50 | high |
| KB resist | 75% | high |
| Hitbox | not published (28×42 provisional in the project) | low |
| Debuff | none | medium |
| Coins | 12S | high |

Drops: Martian Conduit Plating 8–20 (12.5%), Laser Drill 0.13%,
Anti-Gravity Hook 0.13%, Charged Blaster Cannon 0.13%, Martian Uniform
(3 pieces at 0.5% each), banner. No projectiles.

## Bubble Shield (NPC 384)

- Separate shield NPC: 1000 HP, defense 20, damage 0, KB resist 0%,
  immune to almost all debuffs, no Expert buff.
- While the shield is intact, the officer is invulnerable (immune to lava and knockback).
- After the shield is destroyed the officer is vulnerable; if it is not killed within ~3 s,
  the shield is fully restored, while the officer's HP is not restored.

## AI

- On-foot fighter: chases the player, jumps over obstacles.
- No boss-like phases; all the specifics are the shield cycle.
- Expert/Master: stat scaling only; the shield is not strengthened.

## Spawn

- Martian Madness only, post-Golem. Shares by groups: A 44/315,
  B 1/7, C 176/945, D 4/21.

## Texture

- `NPC_383`: sheet **32×414**, frame height 46 → **9 frames 32×46**
  (1 column; the frame grid is not published).
- `NPC_384` (shield): 48×52, semi-transparent disc.

## Implementation in the project

- `Npc::martian_officer`: 28×42 (provisional), 300 HP, damage 75, defense 50,
  KB resist 0.75.
- The shield is modeled by the `Ai::MartianOfficer { shield_life, shield_timer,
  shielded }` state: 1000 HP, defense 20, restoration 3 s after destruction.
- Sprite: `NPC_383` (32×46, 9 frames); the shield is not drawn separately.
- Spawn: `MARTIAN_MADNESS_ENEMIES`, Hardmode flag.

## Limitations and open questions

- The officer's and shield's hitboxes are not published; Fighter AI timings neither.
- The shield does not exist as a separate NPC with a separate sprite.
- The exact delay before reactivation in the current version is unknown (3 s).
