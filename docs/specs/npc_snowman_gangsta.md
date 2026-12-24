# Snowman Gangsta

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::SnowmanGangsta` (internal id 305), shared `Ai::SkeletonArcher`.

## Stats (Terraria NPC 143, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Frost Legion, Hardmode | high |
| AI | Snowman AI (38): jumps and runs toward the player like a Fighter | high |
| Max Life | 200 | high |
| Contact damage | 50 | high |
| Defense | 20 | high |
| KB resist | 40% | high |
| Hitbox | not published (26×40 provisional in the project) | low |
| Debuff | none | medium |
| Coins | 4S | medium |

Drops: Snow Block 5–10 (100%), banner. Immunities: Poisoned, Frostburn,
Bleeding, Frostbite, Hemorrhage.

## Projectiles

- Snowman Bullet, Projectile 110: flies only horizontally left/right.
- Damage, speed, and lifetime are not published (damage 50 in the project).

## AI

- Jumps/runs toward the player and occasionally fires horizontally; staying above/below
  the snowman is safe.
- Does not drop through platforms. Firing timings are not published.
- Expert/Master: stats scaling only.

## Spawn

- Frost Legion only: a 2/7 share among the event's enemies. The event is not yet
  implemented in the project, so there is no natural spawn.

## Texture

- `NPC_143`: sheet **64×232**, grid 2×4 → **8 frames 32×58** (inferred from sizes).
- `Projectile_110`: **2×20**, Color.

## Implementation in the project

- `Npc::snowman_gangsta`: 26×40 (provisional), 200 HP, damage 50, defense 20,
  KB resist 0.40.
- AI: reused `Ai::SkeletonArcher`; the server fires
  `ProjectileType::SnowmanBullet` strictly horizontally, damage 50, 360 px/s.
- Sprites: `NPC_143` (32×58, 8 frames), `Projectile_110` (2×20).

## Limitations and open questions

- Hitbox, bullet damage, and speed are not published.
- Frost Legion is not implemented; Block drops are not modeled.
