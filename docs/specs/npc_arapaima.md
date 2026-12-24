# Arapaima

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Arapaima` (internal id 202), shared `Ai::Swimmer`.

## Characteristics (Terraria NPC 157, Classic)

| property | value | confidence |
|---|---|---|
| Type | Aquatic | high |
| AI | Swimming AI | high |
| Max Life | 200 | high |
| Contact damage | 75 | high |
| Defense | 30 | high |
| KB resist | 0% | high |
| Immunities | Confused | high |
| Debuff | none | high |
| Hitbox | not published (60×24 in the implementation) | unconfirmed |
| Coins | 5S | high |

Drops: coins and the Arapaima Banner only.

## AI

- Swimming AI: swims in water, noticeably faster than most fish.
- Able to leap out of water and attack the player on land near water.
- Chases the player in water; less effective on land.
- Acceleration, maximum speed and timings are not publicly described.
- No projectiles; contact damage only.

## Spawn

- Hardmode, Jungle and Underground Jungle, water bodies are required.
- Spawn weights, limits and minimum water depth are not documented.

## Texture

- `NPC_157`: sheet **84×168**, **6 frames 84×28** (1 column).
- Usable frame area: up to 84×26 (the bottom 2 rows are empty).
- Semantics: a 6-frame swimming cycle (tail swing, body shift).

## Implementation in the project

- `Npc::arapaima`: 60×24, 200 HP, damage 75, defense 30, KB resist 0.
- AI: shared `Ai::Swimmer { timer }` (same as Piranha/Shark).
- Spawn: underground roster (Jungle, Hardmode and water bodies are not modelled).
- Sprite: `NPC_157`, 84×28 frame, 6 frames.

## Limitations and open questions

- Hitbox is not published.
- The numeric Swimming AI parameters and frame rate are not confirmed.
- Leaping out of water is not implemented separately (shared Swimmer).
- Spawn weights, limits and water body requirements are not documented.
