# Painter

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Painter` (internal id 351), shared `Ai::TownNpc`.

## Characteristics (Terraria NPC 227, Classic)

| property | value | confidence |
|---|---|---|
| Type | Town NPC, paint vendor | high |
| AI | Passive AI (Paintball) | high |
| Max Life | 250 | high |
| Damage | 8 (pre-HM) / 10 (HM) | high |
| Defense | 15 | high |
| KB resist | 50% | high |

## Shop

Two menus: Shop (Paintbrush/Roller/Scraper 1G, 16 basic paints 25C,
Shadow Paint 50C, Negative Paint 75C, Illuminant/Echo Coating 2S) and
Decor (paintings 1G each subject to biome/moon/weather conditions, wallpapers 75C).
The project has none of these items, so the shop is empty.

## Housing

- A valid house and 8 other town NPCs in the world (not modelled).

## Texture

- `NPC_227`: sheet **46×1400**, **25 frames 46×56** (1 column; 1400/56 = 25).

## Implementation in the project

- `Npc::painter`: 24×40 (provisional), 250 HP, damage 8, defense 15,
  KB resist 0.50, `Ai::TownNpc`.
- Sprite: `NPC_227` (46×56, 25 frames).

## Limitations and open questions

- The shop and the housing condition are not implemented.
