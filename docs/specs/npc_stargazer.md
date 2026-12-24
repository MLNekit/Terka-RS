# Stargazer

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Stargazer` (internal id 389), shared `Ai::SkeletonArcher`.

## Characteristics (Terraria NPC 411, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Lunar Events (Stardust), Hardmode | high |
| AI | Fighter AI + cosmic beam | high |
| Max Life | 700 | high |
| Contact damage | 80 | high |
| Beam damage | 90 | high |
| Defense | 34 | high |
| KB resist | 60% | high |
| Hitbox | not published (18×40 in the project) | low |

No coins; banner only. Immune to Shimmering.

## AI

- Walks slowly (~10 mph); with a target within ≤43.75 tiles and line of sight,
  stops and fires a beam once every 5.5 s (the first is faster,
  after a hit the cooldown is 2.33 s). Does not fire while jumping.
- Expert/Master: stat scaling only.

## Spawn

- Stardust Pillar zone: share 3/8, no limit.

## Texture

- `NPC_411`: sheet **46×726**, **11 frames of 46×66** (verified by alpha channel:
  11 bands with a step of 66).
- `Projectile_537`: **26×78**, Color.

## Implementation in the project

- `Npc::stargazer`: 18×40 (provisional), 700 HP, damage 80, defense 34,
  KB resist 0.60.
- AI: `Ai::SkeletonArcher` (stops and fires with the target in line of sight);
  the project's rate is the archer's shared one (1.17 s), not 5.5 s.
- Server: `ProjectileType::StardustLaser` (73) using `Projectile_537` (26×78),
  damage 90, 600 px/s.
- Sprite: `NPC_411` (46×66, 11 frames).

## Limitations and open questions

- Exact beam timings (charge-up, freeze) and the hitbox are not published;
  charge-up phases are not implemented.
