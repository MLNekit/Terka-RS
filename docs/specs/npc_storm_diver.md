# Storm Diver

Status: research (public wiki + install 1.4.6.2).
Implementation: `NpcType::StormDiver` (internal id 395), shared `Ai::SkeletonArcher`.

## Stats (Terraria NPC 425, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Lunar Events (Vortex), Hardmode | high |
| AI | Fighter AI + shotgun | high |
| Max Life | 800 | high |
| Contact damage | 100 | high |
| Laser damage | 150 | high |
| Defense | 40 | high |
| KB resist | 60% | high |
| Hitbox | not published (18×40 in the project) | low |

No coins; banner only. Immune to Shimmering.

## AI

- Walks, when needed takes off and hovers at the player's level, firing
  several Vortex Lasers in a narrow spread. Since 1.4.5.7 it does not fly or
  shoot under Confused.
- Expert/Master: stat scaling only.

## Spawn

- Vortex Pillar zone: 2/9 chance, maximum 3.

## Texture

- `NPC_425`: sheet **52×910**, **13 frames of 52×70** (verified by the alpha channel:
  13 bands with a step of 70).

## Implementation in the project

- `Npc::storm_diver`: 18×40 (provisional), 800 HP, damage 100, defense 40,
  KB resist 0.60.
- AI: `Ai::SkeletonArcher`; hovering flight and spread are not modeled.
- Server: `ProjectileType::VortexLaser` (75) using `Projectile_577` (2×42),
  damage 150, 600 px/s.
- Sprite: `NPC_425` (52×70, 13 frames).

## Limitations and open questions

- The hitbox and shooting timings are not published.
