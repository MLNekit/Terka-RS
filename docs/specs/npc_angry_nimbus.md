# Angry Nimbus

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::AngryNimbus` (internal id 253), `Ai::AngryNimbus`.

## Stats (Terraria NPC 250, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Flying), Rain, Surface, Hardmode | high |
| AI | Angry Nimbus AI (style 49) | high |
| Max Life | 300 | high |
| Contact damage | 50 | high |
| Rain damage | 40 | high |
| Defense | 24 | high |
| KB resist | 70% | high |
| Hitbox | not published (implementation uses 40×24) | unconfirmed |
| Debuff | none listed | unconfirmed |
| Coins | 3S | medium |

Drops: Nimbus Rod 6.67%, banner at 50 kills. Immunities: Bleeding,
Confused, Poisoned, Hemorrhage.

## Projectile

- Rain (hostile), Terraria Projectile **264** (`RainNimbus`), damage 40/80/120.
- Debuff, speed, gravity and lifetime are undocumented.

## AI

- Hovers directly above the player (usually ≈10 tiles) and fires rain downward;
  pursues the player across the map.
- At most two individuals in the world at the same time.
- Timings, acceleration and movement speed are not published.
- Expert/Master: only stats and KB resist 73/76%.

## Spawn

- Hardmode, during rain, surface, any biome except Snow (snowstorm there);
  also possible during a rainy Blood Moon.
- Spawn weight/chance are not published; limit 2.

## Texture

- `NPC_250`: sheet **48×168**, **4 frames 48×42** (1 column), without
  2×2 duplication — measured by decoding.
- `Projectile_264`: **2×40**, no duplication, vertical gradient.
- Semantics of the 4 frames are unconfirmed.

## Implementation in the project

- `Npc::angry_nimbus`: 40×24 (provisional), 300 HP, damage 50, defense 24,
  KB resist 0.70.
- `Ai::AngryNimbus { attack_timer, above }`: flies to a point 160 px above
  the target at 160 px/s; attacks when `|dx| < 40` and the timer (0.5 s) elapses.
- Projectile: hazard `ProjectileType::RainNimbus` (2×12), damage 40, 360 px/s downward.
- Spawn: added to the pool during rain on the surface (except Snow) in Hardmode.
- Sprites: `NPC_250` (48×42, 4 frames), `Projectile_264` (2×40).

## Limitations and open questions

- Hitbox is not published.
- Exact AI parameters and projectile parameters are not published.
- The limit of 2 individuals is not implemented.
- Frame animation semantics are unconfirmed.
- Nimbus Rod drop is not implemented.
