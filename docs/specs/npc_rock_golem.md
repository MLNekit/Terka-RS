# Rock Golem

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::RockGolem` (internal id 402), shared `Ai::SkeletonArcher`.

## Characteristics (Terraria NPC 631, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Cavern, Hardmode | high |
| AI | Fighter AI + rock throw | high |
| Max Life | 1000 | high |
| Contact damage | 85 | high |
| Rock damage | 40 | high |
| Defense | 35 | high |
| KB resist | 90% | high |
| Hitbox | not published (40×50 in the project) | low |

Coins 2G50S. Drops: Stone Block 10–20 (100%), Rock Golem Head 33.33%,
banner. Immunities: Poisoned, Hemorrhage, On Fire!, Hellfire, Bleeding,
Confused.

## AI

- Walks on the ground; when the player is within sight but outside contact
  range, throws rocks. It is not "stun-locked" by continuous damage.
- Throw timings are not published.
- Expert/Master: stat scaling only.

## Spawn

- Cavern, Hardmode, on Stone Blocks with 3×4 of space; not in the Ice biome.
  Weights are not published.

## Texture

- `NPC_631`: sheet **60×1554**, **21 frames of 60×74** (1 column).
- `Projectile_909`: **22×132** (6 frames of 22×22).

## Implementation in the project

- `Npc::rock_golem`: 40×50 (provisional), 1000 HP, damage 85, defense 35,
  KB resist 0.90.
- AI: `Ai::SkeletonArcher`.
- Server: `ProjectileType::Rock` (77), damage 40, 300 px/s.
- Sprite: `NPC_631` (60×74, 21 frames).

## Limitations and open questions

- Hitbox and throw timings are not published; the Boulder on death
  (For the Worthy) is not implemented.
