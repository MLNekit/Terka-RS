# Angry Dandelion

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::AngryDandelion` (internal id 284), `Ai::AngryDandelion`.

## Characteristics (Terraria NPC 628, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Windy Day | high |
| AI | Angry Dandelion AI (style 119), stationary | high |
| Max Life | 50 | high |
| Contact damage | 15 | high |
| Dandelion Seed damage | 14 | high |
| Defense | 0 | high |
| KB resist | 100% | high |
| Hitbox | 22×40 (secondary data) | medium |
| Debuff | none (immune to Confused) | high |
| Coins | 50C | medium |

Drops: Daybloom 1–2 (50%), banner.

## Projectile

- Dandelion Seed (Terraria Projectile 836): damage 14/28/42, hitbox 4×4,
  no debuff.
- Speed and trajectory are not published.

## AI

- Stationary: once every 40 ticks (0.67 s) it fires 1–3 seeds at the player.
- Fires only in the wind direction; targets players inside a
  rectangle of 62.5×12.5 tiles.
- Expert/Master: stat scaling only.
- Animation timings are not published.

## Spawn

- Windy Day (wind ≥20 mph, 7:30–16:30), during the day, on grass with no
  background wall above the block, on the windward side of the player.
- Weights and limits are not published.

## Texture

- `NPC_628`: sheet **70×782**, **17 frames 70×46** (1 column) — measured;
  frames 13–15 correspond to the attack state.

## Implementation in the project

- `Npc::angry_dandelion`: 22×40 (secondary data), 50 HP, 15 damage,
  defense 0, KB resist 1.0; immobile.
- `Ai::AngryDandelion { attack_timer, aiming }`: aiming when the target is within
  31.25×6.25 tiles on each axis (i.e. a 62.5×12.5 rectangle) and there is a clear
  line of sight; one shot every 0.67 s.
- Server: `ProjectileType::DandelionSeed` (internal id 57, 4×4, damage 14,
  240 px/s) is fired only if the wind is not against the target.
- Spawn: added to `FOREST_DAY` (Windy Day is not modelled), the day-test
  allow-list was extended.
- Sprites: `NPC_628` (70×46, 17 frames), `Projectile_836` (14×20, the first
  of 4 horizontal frames).

## Limitations and open questions

- Seed speed and trajectory are not published.
- The number of seeds per volley (1–3) is not modelled: one is fired.
- The exact bounds of the 62.5×12.5 window are treated as full dimensions.
- Windy Day is not modelled; the wind check is approximate.
- The semantics of the animation frames are not confirmed.
