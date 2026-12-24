# Creature from the Deep

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::CreatureFromTheDeep` (internal id 239), `Ai::DeepCreature`.

## Characteristics (Terraria NPC 461, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Aquatic), Solar Eclipse, Hardmode | high |
| AI | Fighter AI + swimming | high |
| Max Life | 400 | high |
| Contact damage | 60 | high |
| Defense | 22 | high |
| KB resist | 60% (secondary sources give 70%) | medium |
| Hitbox | not published (18×40 in the implementation) | unconfirmed |
| Debuff | not listed | unconfirmed |
| Coins | 10S | high |

Drop: Neptune's Shell 2% (3.96% in Expert). Immune to Confused.
Banner for 50 kills.

## AI

- On land — Fighter AI, but it can swim: in water its speed and maneuverability
  increase sharply (≈26 mph vs ≈10 mph on land), and in water it is completely immune
  to knockback.
- Can leap out of water at the player.
- No projectiles; contact attack only.
- Expert/Master: stat scaling only and KB resist 64/68%.

## Spawn

- Solar Eclipse, surface, Hardmode; no separate post-Plantera gate.
- Spawn weight and limits are not published.

## Texture

- `NPC_461`: sheet **46×1050**, **21 frames 46×50** (1 column) — measured
  by decoding `NPC_461.xnb`.
- 2×2 pixel duplication (logical frame 23×25).
- Semantics: frames 0–15 are presumably walking/idle, 16–20 — swimming
  (unconfirmed).

## Implementation in the project

- `Npc::creature_from_the_deep`: 18×40 (provisional), 400 HP, damage 60,
  defense 22, KB resist 0.60.
- `Ai::DeepCreature { jump_timer }`: in water it swims toward the target at
  312 px/s (≈26 mph); on land `update_ground_fighter` with `DEEP_FIGHTER`
  (120 px/s = 10 mph).
- Spawn: added to `SOLAR_ECLIPSE`,
  `requires_hardmode(CreatureFromTheDeep)` = true.
- Sprite: `NPC_461` (46×50, 21 frames).

## Limitations and open questions

- Hitbox is not published.
- KB resist differs between sources (60/64/68 vs 70/73/76).
- The speeds are secondary, exact AI timings are not published.
- Knockback immunity in water is not implemented.
- The semantics of the animation frames are not confirmed.
- Spawn weight and limits are not published.
