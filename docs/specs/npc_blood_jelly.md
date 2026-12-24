# Blood Jelly

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::BloodJelly` (internal id 212), shared
`Ai::Jellyfish` via `Npc::jellyfish`.

## Stats (Terraria NPC 242, Classic)

| property | value | confidence |
|---|---|---|
| Type | Aquatic, Hardmode | high |
| AI | Jellyfish AI | high |
| Max Life | 150 | high |
| Contact damage | 75 | high |
| Defense | 20 | high |
| KB resist | 0% | high |
| Immunities | Confused | high |
| Debuff | none (only Green applies Silenced) | high |
| Hitbox | not published (implementation 26×26 family default; visual up to 46×50) | hypothesis |
| Coins | 8S (20S probably Expert) | medium |

Drops: Monster Meat 0.07% (0.2% in The Constant), banner. Does not drop
Glowstick/Jellyfish Necklace.

## AI

- Jellyfish AI: dashes toward the center of the visible player; speed decays
  by ×0.98/tick, and when speed is low a dash is performed.
- Cannot move/chase out of water, does not die.
- Can leap out of water toward the player.
- Electrification (Expert+): 120 ticks of invulnerability and ×1.3 counter-damage.
- Dash speed for Blood Jelly is not published separately (7 px/tick for the
  family; 9 for Green).
- Light: emits light (color not published).

## Spawn

- Underground Crimson; Ocean + The Crimson.
- Hardmode required; blocks must be submerged more than 1 tile of water,
  Crimson blocks underwater are not required (the player being in the Crimson
  is enough).
- Weights and limits not published.

## Texture

- `NPC_242`: sheet **50×392**, **7 frames 50×56** (1 column).
- Frames 0–3 — normal pulsation, 4–6 — electrification (tentacles wider).

## Implementation in the project

- `Npc::blood_jelly`: 26×26, 150 HP, damage 75, defense 20, KB resist 0
  (shared `Npc::jellyfish`).
- AI: shared `Ai::Jellyfish { drift, vertical }`.
- Electrification is not modeled (Classic).
- Monster Meat not added: the item id is not registered in the project.
- Spawn: underground roster (Crimson and water are not modeled).

## Limitations and open questions

- Hitbox not published.
- Dash speed, damping and frame timing not confirmed.
- Light color not confirmed.
- The wiki's coin row is ambiguous.
- Monster Meat is not implemented.
