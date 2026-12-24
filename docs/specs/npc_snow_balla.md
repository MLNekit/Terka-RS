# Snow Balla

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::SnowBalla` (internal id 307), shared `Ai::SkeletonArcher`.

## Stats (Terraria NPC 145, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Frost Legion, Hardmode | high |
| AI | Snowman AI (38) + snowball throw | high |
| Max Life | 220 | high |
| Contact damage | 55 | high |
| Defense | 22 | high |
| KB resist | 40% | high |
| Hitbox | 26×40 (secondary data) | medium |
| Debuff | none ("cold" damage, Warmth helps) | medium |
| Coins | 4S | high |

Drops: Snow Block 5–10 (100%), banner. Immunities: Poisoned, Frostburn,
Bleeding, Frostbite, Hemorrhage.

## Projectiles

- Snow Ball (hostile), Projectile 109: damage 70, flies along an arc; on hitting
  a block it creates a Snow Block (`Projectile_109` measured: **14×14**).
- Speed, gravity and throw interval are not published.

## AI

- Jumps/runs toward the player and periodically throws a snowball.
- Does not drop through platforms. No phases.
- Expert/Master: stat scaling only.

## Spawn

- Frost Legion only: share 1/7 among the event's enemies. The event is not
  yet implemented in the project, so there is no natural spawn.

## Texture

- `NPC_145`: sheet **56×406**, grid 2×7 → **14 frames of 28×58** (derived from dimensions).

## Project implementation

- `Npc::snow_balla`: 26×40 (secondary data), 220 HP, damage 55, defense 22,
  KB resist 0.40.
- AI: reused `Ai::SkeletonArcher`; the server throws
  `ProjectileType::SnowBall` (damage 70, 300 px/s, gravity 720).
- Sprites: `NPC_145` (28×58, 14 frames), `Projectile_109` (14×14).

## Limitations and open questions

- Timings and ballistics are not published.
- Creating a Snow Block on hit is not modeled.
- Frost Legion is not implemented; Block drops are not modeled.
