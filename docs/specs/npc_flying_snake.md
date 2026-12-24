# Flying Snake

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::FlyingSnake` (internal id 282), shared `Ai::Bat`.

## Characteristics (Terraria NPC 226, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Flying), Jungle Temple | high |
| AI | Bat AI (style 14) | high |
| Max Life | 260 | high |
| Contact damage | 85 | high |
| Defense | 28 | high |
| KB resist | 35% | high |
| Hitbox | not published (32×20 in the implementation) | not confirmed |
| Debuff | none (immune to Confused) | high |
| Coins | 4S | medium |

Drops: Lizard Egg 0.1%, Lihzahrd Power Cell 2%, Solar Tablet Fragment 14.29%;
banner.

## AI

- Bat AI: flies "erratically" toward the player in dashes, like a bat;
  attacks with contact damage.
- Speeds and timings are not published.
- Expert/Master: only stat scaling and KB resist 42/48%.
- No projectiles.

## Spawn

- Jungle Temple at unsafe Lihzahrd Brick Wall; Hardmode not required.
- Selection order in the temple: Flying Snake first (1/3), then Lihzahrd.
- Spawn weights and limits are not published.

## Texture

- `NPC_226`: sheet **64×248**, **4 frames 64×62** (1 column) — measured
  by decoding.

## Implementation in the project

- `Npc::flying_snake`: 32×20 (provisional), 260 HP, damage 85, defense 28,
  KB resist 0.35; reuses `Ai::Bat { timer }`.
- Spawn: added to `UNDERGROUND` (Jungle Temple is not modelled),
  with no Hardmode gate.
- Sprite: `NPC_226` (64×62, 4 frames).

## Limitations and open questions

- Hitbox is not published.
- Speeds and timings of Bat AI are not published.
- Spawn weight and limits are not published.
- Animation frame semantics are not confirmed.
