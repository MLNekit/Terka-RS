# Hoplite and Javelin

Status: research (public wiki + 1.4.6.2 install + behavior reference).
Implementation: `NpcType::Hoplite` (internal id 141), `Ai::Hoplite`,
`ProjectileType::Javelin` (internal id 30).

## Stats (Terraria NPC 481 "GreekSkeleton", Classic)

| property | value | confidence |
|---|---|---|
| AI | Fighter AI (aiStyle 3) + ranged Javelin | high |
| Max Life | 70 | high |
| Contact damage | 22 | high |
| Defense | 10 | high |
| KB resist | 60% | high |
| Immunities | Bleeding, Hemorrhage, Poisoned | medium |
| Hitbox | 18×40 | high (reference) |
| Coins | 3S | high |

Drops: Javelin 40–80 (50%), Gladiator pieces (4.76% each), Gladius 5%,
Hook 4%, Pizza 2%, Stress Ball 1%.

## AI

- Ground fighter: walks toward the player, jumps over obstacles.
- Speed 1 px/tick (60 px/s), acceleration 0.07 px/tick².
- Attack range **400 px** with direct line of sight.
- On the ground and with a target: stops, turns around, starts a
  100-tick throw animation; the Javelin is released on the **50th tick** (0.83 s).
- A hit cancels the animation (`ai[1] = 30`, `ai[2] = 0`) — a stun-lock.
- There is no separate shield mechanic that changes defense: the shield only appears in
  animation frames 15–18.

## Javelin (hostile, Projectile 508)

| property | value | confidence |
|---|---|---|
| Texture | `Projectile_508` → 16×68 (logically 8×34) | measured |
| Frames | 1 | high |
| Collision | 4×4 | high |
| Speed | 8 px/tick ≈ 480 px/s | high |
| Damage | 18 passed at spawn; wiki: 36 Classic | conflict |
| Rotation | velocity angle + 90° | high |
| Piercing | penetrate −1 (does not disappear on hit) | high |
| Gravity | branch `ai[0] > 60`; accumulation of `ai[0]` for 508 not found | open question |

Hoplite aiming: at the player's center, launch point 14 px above the NPC center,
vertical correction `|dx|·rand(-10..11)·0.0035`, spread ±16 px on X and Y.

## Spawn

- Marble Cave (requires a Marble Block nearby), Underground/Cavern.
- Hardmode is not required, no event; chance to enter the Marble pool 75%.
- In Hardmode the Marble pool goes to Medusa (5/6 if she is not yet present), otherwise
  Hoplite. NPC slot 1. Hoplite Statue also spawns.

## NPC texture

- `NPC_481`: sheet 40×1254 (2×2 pixel duplication, logically 20×627),
  **19 frames 40×66**. Semantics: 0 — air, 1 — idle, 2–14 — walking,
  15–18 — throwing (15 at `ai[1] ≥ 40`, 16 at 34–39, 17 at 28–33,
  18 at 22–27).

## Implementation in the project

- `Npc::hoplite`: 18×40, 70 HP, damage 22, defense 10, KB resist 0.60.
- `Ai::Hoplite { jump_timer, attack_timer, thrown, aiming }`: shared fighter
  with walking/jumping, stops and a 100-tick animation when a target is within
  400 px and in line of sight; throws exactly once on the 50th tick
  (`take_ranged_attack`), a hit cancels the throw and applies a 0.5 s stun.
- `ProjectileType::Javelin`: hazard 4×4, damage 18, 480 px/s, spread ±16 px
  around the target, no gravity; a hit consumes the projectile (simplification).
- Spawn: Hoplite added to the underground roster (Marble Cave is not modeled).
- Sprites: `NPC_481` (19 frames; idle animation 1, air 0, walk from 2),
  `Projectile_508` (16×68, rotation +90°).

## Limitations and open questions

- Javelin damage: 18 (code) vs 36 (wiki) — 18 was accepted, needs in-game verification.
- Javelin gravity is not implemented (behavior unconfirmed).
- Piercing is not implemented: the hazard disappears on hit.
- Marble Cave, statues, and progression gating are not modeled.
- Attack frames 15–18 are not played separately (generic walking animation).
