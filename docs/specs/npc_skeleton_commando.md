# Skeleton Commando and the rocket

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::SkeletonCommando` (internal id 177), `Ai::SkeletonCommando`,
`ProjectileType::Rocket` (internal id 38).

## Characteristics (Terraria NPC 293, Classic)

| property | value | confidence |
|---|---|---|
| AI | Fighter AI | high |
| Max Life | 400 | high |
| Contact damage | 60 | high |
| Defense | 28 | high |
| KB resist | 60% | high |
| Immunities | Bleeding, Hemorrhage, Poisoned | high |
| Hitbox | 18×40 | medium-high |
| Coins | 10S | high |

Drops: Rocket Launcher 5.56%, BBQ Ribs 4.76%, banner.

## AI

- Fighter AI: walks toward the player, jumps over obstacles.
- Attack range 700 px with direct line of sight; stops on the ground.
- Cooldown 90 ticks (1.5 s), first shot after 45 ticks (0.75 s);
  a hit on the NPC resets the cooldown to 75 ticks (1.25 s).
- Does not fire while jumping/falling.

## Rocket (hostile, Projectile 303)

| property | value | confidence |
|---|---|---|
| Texture | `Projectile_303` → 14×20, 1 frame | measured |
| Hitbox | 14×14 | high |
| Speed | 12 px/tick = 720 px/s | high |
| Gravity | 0 | high from IL |
| Blocks | collides, explodes on contact | high |
| Explosion | 128×128 px, area damage | high |
| Damage | wiki: 120 Classic; 60 is passed to `NewProjectile` | conflict |
| On Fire | probably none | medium |
| Rotation | `atan2(vy,vx) + 90°` | high |

## Spawn

- Dungeon, Hardmode + Plantera; Dungeon Bricks with Brick Wall; chance 1/15.
- `npcSlots` 1; no separate limit.

## NPC texture

- `NPC_293`: sheet **60×1200**, **20 frames 60×60** (1 column).
- Useful area X 6–53, Y 10–57.
- Semantics by Fighter convention: 0 idle, 1 air, 2–19 walking
  (medium confidence).

## Implementation in the project

- `Npc::skeleton_commando`: 18×40, 400 HP, damage 60, defense 28, KB resist 0.60.
- `Ai::SkeletonCommando { jump_timer, attack_timer, aiming }`: fighter walking;
  on the ground, with the target within 700 px and in line of sight, it stands and fires.
- `ProjectileType::Rocket`: hazard 14×14, 720 px/s, collides with tiles,
  no gravity; on collision it explodes: 120 damage to all players in
  a 128×128 square.
- Damage taken as 120 (wiki); the discrepancy with the IL number 60 is noted.
- Spawn: added to the underground roster (post-Plantera is not modelled).
- Sprites: `NPC_293` (20 frames), `Projectile_303` (14×20, rotation +90°).

## Limitations and open questions

- Rocket damage 120 vs 60 in IL: according to a clarification from the Sniper
  Bullet research, these are the same accounting for the ×2 multiplier for hostile projectiles
  in Classic (internal base 60).
- On Fire is not applied; a direct hit on a player does not create an explosion
  (only contact with a wall) — an approximation.
- The NPC hitbox is not published by the wiki.
- Frame semantics are not confirmed frame by frame.
