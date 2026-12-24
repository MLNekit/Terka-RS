# Dye Trader

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::DyeTrader` (internal id 353), shared `Ai::TownNpc`.

## Stats (Terraria NPC 207, Classic)

| property | value | confidence |
|---|---|---|
| Type | Town NPC, dye trader | high |
| AI | Passive AI (Exotic Scimitar) | high |
| Max Life | 250 | high |
| Damage | 11 | high |
| Defense | 15 | high |
| KB resist | 50% | high |

On death, 12.5% chance to drop Exotic Scimitar.

## Shop

Dye Vat 5G, Silver/Brown Dye 1G, Team Dye 1G, Shadow/Negative Dye 3G75S
(full moon), Fogbound/Bloodbath Dye 7G50S (Graveyard/Blood Moon),
Easter Block 2S, Halloween costume 3G, pylons. The project has no dyes, so
the shop is empty. In Hardmode trades Strange Plant for rare dyes.

## Move-in

- Valid house, a dye/dye plant/Dye Vat in the inventory and at least 4 other
  town NPCs (not modeled).

## Texture

- `NPC_207`: sheet **40×1600**, **25 frames 40×64** (boundaries confirmed by
  a study of empty rows).

## Implementation in the project

- `Npc::dye_trader`: 24×40 (provisional), 250 HP, damage 11, defense 15,
  KB resist 0.50, `Ai::TownNpc`.
- Sprite: `NPC_207` (40×64, 25 frames).

## Limitations and open questions

- The shop, Strange Plant trading and the move-in condition are not implemented.
