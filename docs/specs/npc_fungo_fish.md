# Fungo Fish

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::FungoFish` (internal id 211), shared
`Ai::Jellyfish` via `Npc::jellyfish`.

## Characteristics (Terraria NPC 256, Classic)

| property | value | confidence |
|---|---|---|
| Type | Aquatic, Hardmode | high |
| AI | Jellyfish AI | high |
| Max Life | 140 | high |
| Contact damage | 90 | high |
| Defense | 20 | high |
| KB resist | 0% | high |
| Immunities | Confused | high |
| Debuff | none | high |
| Hitbox | not specified (26×26 in the implementation, like the family) | hypothesis |
| Coins | 12S | high |

Drops: coins and banner only.

## AI

- Jellyfish AI: in water moves toward the player in bursts; does not move out of water.
- Can leap out of the water toward the player.
- **Does not become electrified** (the only exception among jellyfish).
- Dash speed/decay for Fungo Fish are unconfirmed (common 7 px/tick,
  ×0.98/tick per the related species' spec).
- Emits soft light (color not published).

## Spawn

- Glowing Mushroom biome, on Mushroom grass blocks submerged more than
  1 tile of water.
- Hardmode required.
- Weights and limits are not published.

## Texture

- `NPC_256`: sheet **34×172**, **4 frames of 34×43** (1 column).
- Useful frame area ~30×38–40; frame 2 is a compressed dome.
- Semantics: normal pulse cycle 0–3; there are no electrified frames.

## Implementation in the project

- `Npc::fungo_fish`: 26×26, 140 HP, damage 90, defense 20, KB resist 0
  (shared `Npc::jellyfish`).
- AI: shared `Ai::Jellyfish { drift, vertical }`.
- Electrification is not modeled in the project at all, so the Fungo Fish exception
  requires no separate code.
- Spawn: underground roster (Glowing Mushroom biome and water are not modeled).

## Limitations and open questions

- Hitbox is unconfirmed.
- Dash speed, decay, and animation timings are unconfirmed.
- Light color and intensity are unconfirmed.
- Spawn weight and limits are not published.
