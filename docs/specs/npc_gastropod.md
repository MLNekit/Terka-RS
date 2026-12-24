# Gastropod

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Gastropod` (internal id 277), `Ai::Gastropod`.

## Characteristics (Terraria NPC 122, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Slime, Flying), The Hallow, night, Hardmode | high |
| AI | Hovering AI (style 22) | high |
| Max Life | 220 | high |
| Contact damage | 60 | high |
| Pink Laser damage | 50 | high |
| Defense | 22 | high |
| KB resist | 20% | high |
| Hitbox | 20×20 (secondary data) | medium |
| Debuff | not specified | medium |
| Coins | 6S | high |

Drops: Gel (100%), Chocolate Chip Cookie 1.33%, banner for 50 kills.
Immunities: Bleeding, Confused, Poisoned, Hemorrhage.

## Projectile

- Pink Laser (Terraria Projectile 84): damage 50/100/150, very fast,
  debuff not specified.
- The aim is locked at the start of the firing animation; a hit during
  the wind-up cancels the shot.

## AI

- Hovering AI: hovers in the air and chases the player.
- A short shell-opening animation precedes the shot.
- Enters water and continues firing underwater.
- With Royal Gel it becomes passive (like a slime).
- Expert/Master: stat scaling only.
- Exact timings and speed are not published.

## Spawn

- The Hallow, surface, night, Hardmode only. Spawns frequently,
  several at once.
- Spawn weights and limits are not published.

## Textures

- `NPC_122`: sheet **48×462**, **11 frames of 48×42** (1 column) — measured.
- `Projectile_84`: **2×42**, a single gradient beam — measured.

## Implementation in the project

- `Npc::gastropod`: 20×20, 220 HP, damage 60, defense 22, KB resist 0.20.
- `Ai::Gastropod { attack_timer, aiming }`: hovers toward the player without gravity
  (90 px/s); with a target within ≤600 px and line of sight, fires once every 2 s.
  A hit on the NPC resets the timer to 2 s.
- Projectile: hazard `ProjectileType::PinkLaser` (texture `Projectile_84`),
  damage 50, 360 px/s.
- Spawn: added to `FOREST_NIGHT` (The Hallow is not modeled),
  Hardmode flag in the registry entry; the night test allow-list is extended (277).
- Sprite: `NPC_122` (48×42, 11 frames).

## Limitations and open questions

- Hitbox is secondary.
- Laser speed and timings are not published.
- Cancelling the shot on hit is implemented as a timer reset rather than cancelling
  the current animation.
- Behavior in water is not modeled.
- Animation frame semantics are unconfirmed.
