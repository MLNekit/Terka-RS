# Ichor Sticker

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::IchorSticker` (internal id 254), `Ai::IchorSticker`.

## Characteristics (Terraria NPC 268, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Flying), Underground Crimson, Hardmode | high |
| AI | Hovering AI (style 22) | high |
| Max Life | 340 | high |
| Contact damage | 55 | high |
| Golden Shower damage | 80 | high |
| Defense | 20 | high |
| KB resist | 40% | high |
| Hitbox | not published (30×30 in the implementation) | unconfirmed |
| Contact debuff | not documented | medium |
| Coins | 4S 50C | high |

Drops: Ichor 2–5 (100%), Monster Meat 0.07%, Eater of Life 0.5%; banner for
50 kills. Immunities: Broken Armor, Hemorrhage, Bleeding, Ichor, Poisoned.

## Projectile

- Golden Shower (hostile), Terraria Projectile **288**
  (`GoldenShowerHostile`).
- Damage 80/160/240; applies Ichor (Buff 69) for 15/30/37.5 s, 100% chance.
- Speed and exact pattern are not published.

## AI

- Hovering AI: copies Fighter AI but hovers above the ground instead of jumping;
  follows the player.
- Spits a stream of ichor while tracking the player.
- Per a wiki tip, a pit ≥4 tiles deep practically immobilizes it (but
  it can still shoot with line of sight).
- Timings and speeds are not published.
- Expert/Master: stats only and KB resist 46/52%.

## Spawn

- Underground Crimson, Hardmode only.
- Spawn weight, spawn rate, and limits are not published.

## Texture

- `NPC_268`: sheet **72×344**, **4 frames of 72×86** (1 column), 2×2 duplication
  (logical frame 36×43) — measured by decoding.
- `Projectile_288`: **10×16**, 2×2 duplication (logically 5×8).
- Semantics of the 4 hovering animation frames are unconfirmed.

## Implementation in the project

- `Npc::ichor_sticker`: 30×30 (provisional), 340 HP, damage 55, defense 20,
  KB resist 0.40.
- `Ai::IchorSticker { attack_timer, aiming }`: hovers toward the player without gravity
  (120 px/s), casts when the target is within 500 px and in direct line of sight,
  interval 2 s.
- Projectile: hazard `ProjectileType::GoldenShower`, damage 80, Ichor debuff 15 s,
  360 px/s, hitbox 32×32.
- Spawn: added to `UNDERGROUND`, `requires_hardmode(IchorSticker)` = true.
- Sprites: `NPC_268` (72×86, 4 frames), `Projectile_288` (10×16).

## Limitations and open questions

- Hitbox is not published.
- Projectile speed and pattern are not published.
- Immobilization by a pit is not modeled separately (hovering with collision
  approximates the behavior).
- Animation frame semantics are unconfirmed.
- Drops are not implemented.
