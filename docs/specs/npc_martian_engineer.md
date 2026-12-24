# Martian Engineer

Status: research (public wiki + install 1.4.6.2).
Implementation: `NpcType::MartianEngineer` (internal id 315), `Ai::MartianEngineer`.

## Stats (Terraria NPC 386, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Martian Madness, Hardmode | high |
| AI | Fighter AI | high |
| Max Life | 400 | high |
| Contact damage | 40 | high |
| Defense | 34 | high |
| KB resist | 60% (raw field 0.4) | high |
| Hitbox | 18×40 (secondary data) | medium-high |
| Debuff | none | high |
| Coins | 12S | high |

Drops: Martian Conduit Plating 8–20 (12.5%), Laser Drill / Anti-Gravity
Hook / Charged Blaster Cannon at 0.13% each, Martian Uniform (3 pieces at 0.5% each),
banner. Immune to Shimmering. No projectiles of its own.

## AI and turret building

- Normal Fighter AI; does not open doors or Tall Gates. No phases.
- Builds a Tesla Turret (NPC 387):
  - within a 5×5 tile rectangle around itself;
  - requires a solid tile with 3×4 tiles of open space and no lava above;
  - no more than 4 turrets per living engineer (shared limit);
  - 3 s pause after building; taking damage resets it to 1 s;
  - does not build under Confused, and after the debuff there is a 1.5 s pause.
- Movement and animation timings are not published.
- Expert/Master: stat scaling only.

## Spawn

- Martian Madness only: 209/3150 (groups A and C) or 1/14 (B and D).

## Texture

- `NPC_386`: sheet **32×506**, **11 frames of 32×46** (1 column; inferred
  from the dimensions).

## Implementation in the project

- `Npc::martian_engineer`: 18×40 (secondary data), 400 HP, damage 40,
  defense 34, KB resist 0.60.
- `Ai::MartianEngineer { jump_timer, build_timer }`: fighter; every 3 s it looks
  for a spot (3×4 free and no lava above a solid floor within a 5×5 radius) and leaves
  a `turret_request`; a hit sets the timer to 1 s.
- `GameState::build_engineer_turrets` spawns a Tesla Turret while respecting the limit
  of 4 × the number of living engineers.
- Sprite: `NPC_386` (32×46, 11 frames).
- Spawn: `MARTIAN_MADNESS_ENEMIES` (7 entries), Hardmode flag.

## Limitations and open questions

- NPCs in the project have no debuffs, so the Confused rules are not modeled.
- The exact timings of building attempts and movement are not published.
