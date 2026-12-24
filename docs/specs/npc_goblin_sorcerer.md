# Goblin Sorcerer

Status: research (public wiki + 1.4.6.2 installation, read-only).
Implementation: `Npc::goblin_sorcerer`, `Ai::Caster`, `ProjectileType::ChaosBall`.

## Characteristics (Terraria NPC 29, Classic)

| property | value |
|---|---|
| AI | Caster AI (style 8) |
| Max HP | 40 |
| Contact damage | 20 |
| Defense | 2 |
| KB resist | 40% (takes 60%) |
| Immunity | Confused |
| Hitbox | 18×38 |
| Gravity / collision | yes / yes |

## AI

- Walks slowly on the ground, does not pursue on foot.
- Teleports to the player: first after 2.5 s, then every 10.83 s;
  taking a hit resets the cooldown to 4.17 s.
- After teleporting, casts three Chaos Ball with a ~1.67 s wind-up.
- Teleport point: solid support, 3×4 free space, 41×41 square around the player,
  no closer than 5 tiles; line of sight is not required for the balls.

## Chaos Ball (NPC 30, not a projectile)

| property | value |
|---|---|
| Texture | NPC_30, 16×16, 1 frame |
| Damage | 20 (Classic) |
| Speed | 31 mph ≈ 364 px/s |
| Properties | 1 HP, straight-line movement, passes through blocks, glows |
| Debuff | applies none |

## Role in the Goblin invasion

- Goblin Army event: progress by kill count (80 + 40 per player), no waves.
- Sorcerer gives 1 kill; spawn chance ~10–11%, roughly every ninth goblin.
- In Hardmode, Goblin Warlock appears (shoots the same Chaos Ball, no more than
  one).

## Drops

Spiky Ball 1–5 (49.75%), Harpoon 0.5%, banner for 50 kills, coins.

## Texture

- NPC_29, 40×168, 3 frames of 40×56.
- Frame content 34×40, columns 4–37.

## Implementation

- `Ai::FireImp` renamed to `Ai::Caster` (shared Caster AI for Fire Imp and Goblin
  Sorcerer): teleport, timer, volley of three projectiles.
- `NpcType::GoblinSorcerer = 138`, 18×38, 40 HP, damage 20, defense 2,
  KB resist 0.40, NPC_29 sheet (3 frames).
- `ProjectileType::ChaosBall = 27`; the server sends a hazard at 364 px/s with damage 20,
  sprite from NPC sheet 30.
- Goblin Sorcerer added to the Goblin invasion roster (`GOBLIN_ENEMIES`).
- Verified: `the_goblin_sorcerer_casts_three_chaos_balls` (≥3 balls fired in 12 s);
  workspace tests and clippy are green.

## Limitations

- Teleport timings from 1.4.5.x have not been re-checked on 1.4.6.2.
- Exact color/intensity of Chaos Ball light are not implemented (NPCs do not glow in
  our model).
