# Pirate Captain

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::PirateCaptain` (internal id 299), `Ai::PirateCaptain`.

## Stats (Terraria NPC 216, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Pirate Invasion, Hardmode | high |
| AI | Fighter AI + shooting | high |
| Max Life | 3000 | high |
| Contact damage | 70 | high |
| Defense | 30 | high |
| KB resist | 100% | high |
| Hitbox | not published (18×40 in the implementation) | unconfirmed |
| Debuff | not specified | medium |
| Coins | 5G | high |

Drops: Coin Gun 0.1%, Barrel Launcher 2%, Lucky Coin 0.2%,
Discount Card 0.4%, Pirate Staff 0.4%, Gold Ring 0.8%, Cutlass 2%;
banner for 25 kills. Immunity to Confused.

## Projectiles

- Deadeye Bullet (Projectile 180): damage 30, a burst of 20 bullets
  with a 9-tick interval.
- Cannonball (hostile, Projectile 240): damage 200, explosion 6×6 tiles.
- Exact speeds and spread are not published.

## AI

- Fighter AI: walks (max 5 mph), shoots only if the player is within
  43.75 tiles and there is direct line of sight.
- Cycle: bullet burst (20 × 0.15 s) → pause → one cannonball (charge 1.5 s,
  cooldown 1.43 s) → bullets again.
- Hits interrupt the attack for 0.5 s and reduce the cannon charge/cooldown
  by 10 ticks (minimum 30/26).
- On death spawns Pirate's Curse (not modeled).
- Expert/Master: only stat scaling.

## Spawn

- Pirate Invasion, at most one at a time; share in enemy selection ≈3.2%.
- Weights and limits are not published.

## Texture

- `NPC_216`: sheet **60×1200**, **20 frames 60×60** (1 column) — measured.

## Implementation in the project

- `Npc::pirate_captain`: 18×40 (provisionally), 3000 HP, damage 70, defense 30,
  KB resist 1.0.
- `Ai::PirateCaptain { jump_timer, attack_timer }`: `update_fighter`
  (`CHARGER_FIGHTER`) plus an attack once per 1 s.
- Server: alternates Deadeye Bullet (damage 30, 480 px/s) and Cannonball
  (existing `ProjectileType::Cannonball`, damage 200, 300 px/s).
- Spawn: added to `PIRATE_ENEMIES` (4 entries); a Hardmode flag in the registry.
- Sprite: `NPC_216` (60×60, 20 frames).

## Limitations and open questions

- Hitbox is not published.
- The burst of 20 bullets and the cannon cycle are simplified to alternating two shots.
- The 6×6 cannonball explosion is not implemented (a regular hazard).
- Pirate's Curse is not spawned on death.
- Exact projectile speeds are not published.
- The semantics of the animation frames are unconfirmed.
