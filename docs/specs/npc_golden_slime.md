# Golden Slime

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::GoldenSlime` (internal id 439), shared `Ai::Slime`.

## Characteristics (Terraria NPC 667, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Slime, Forest/Underground/Cavern | high |
| AI | Slime AI (jumps more often than normal) | high |
| Max Life | 300 | high |
| Contact damage | 5 | high |
| Defense | 5 | high |
| KB resist | −40% | high |
| Hitbox | not published (24×18 in the project) | low |

Coins: 15G (the largest coin drop among enemies). No other drops,
no Bestiary entry and no banner. Immune to Shimmering. Royal Gel makes it passive.

## Spawn

- Special seeds Celebration Mk10/Zenith only: 1/180 chance to replace a regular slime.
  Appears in Forest/Underground/Cavern.

## Texture

- `NPC_667`: sheet **32×52**, **2 frames of 32×26** (standard slime layout).

## Implementation in the project

- `Npc::golden_slime`: 24×18 (provisional), 300 HP, damage 5, defense 5,
  KB resist −0.40, `Ai::Slime`.
- Sprite: `NPC_667` (32×26, 2 frames).

## Limitations and open questions

- Hitbox and spawn weights are not published; coins and golden sparks are not implemented.
