# Nebula Floater

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::NebulaFloater` (internal id 382), `Ai::FlyingShooter`
without collision.

## Stats (Terraria NPC 420, Classic)

| property | value | confidence |
|---|---|---|
| Type | Flying Enemy, Lunar Events (Nebula), Hardmode | high |
| AI | Nebula Floater AI (eyes + lasers, teleport) | high |
| Max Life | 1300 | high |
| Contact damage | 75 | high |
| Laser damage | 130 | high |
| Defense | 20 | high |
| KB resist | 50% | high |
| Hitbox | not published (project uses 40×40) | low |

No coins; drop — banner only. Immunities: Confused, Shimmering.

## AI

- Creates up to 3 Nebula Eyes that fire lasers with direct line of sight,
  stays ~25 tiles away, teleports once every ~7 s (on hit 1/6).
- Moves through blocks without collision. No more than 3 at once.
- Expert/Master: stat scaling.

## Spawn

- Nebula Pillar zone (radius ~250 tiles): chance 2/11, maximum 3.

## Texture

- `NPC_420`: sheet **44×312**, **6 frames 44×52** (1 column).

## Implementation in the project

- `Npc::nebula_floater`: 40×40 (provisional), 1300 HP, damage 75, defense 20,
  KB resist 0.50, no collision.
- AI: `FlyingShooter { attack_timer, aiming }` (shared with Alien Queen):
  flies toward the player, shoots when the target is within ranged-attacker
  range and with line of sight once every 1 s.
- Server: `ProjectileType::NebulaLaser` (71) using `Projectile_576` (2×42),
  damage 130, 600 px/s.
- Sprite: `NPC_420` (44×52, 6 frames).

## Limitations and open questions

- Eyes, teleport, hitbox and spawn weights are not published; eyes and teleport
  are not implemented.
