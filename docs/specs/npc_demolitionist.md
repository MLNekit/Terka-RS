# Demolitionist

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Demolitionist` (internal id 340), shared `Ai::TownNpc`.

## Characteristics (Terraria NPC 38, Classic)

| property | value | confidence |
|---|---|---|
| Type | Town NPC, explosives merchant | high |
| AI | Passive AI (throws grenades) | high |
| Max Life | 250 | high |
| Damage | 20 (grenade) | high |
| Defense | 15 | high |
| KB resist | 50% | high |

## Shop

Grenade 75C, Bomb 3S, Dynamite 20S, Hellfire Arrow 1S (Hardmode),
Land Mine 5G, Explosive Powder 12S, Portable Kiln/Mitey-Titey 25G,
pylons and conditional bombs. In the project these items are not defined yet, so the
shop is empty.

## Move-in

- Requires a valid house, explosives in the player's inventory and the Merchant.
- In the project explosives as an item are absent, so only the
  presence of the Merchant is checked (documented simplification).

## Texture

- `NPC_38`: sheet **52×1400**, **25 frames 52×56** (1 column; inferred from 1400/56).

## Implementation in the project

- `Npc::demolitionist`: 24×40 (provisional), 250 HP, damage 20, defense 15,
  KB resist 0.50, `Ai::TownNpc`.
- Move-in: `update_town_npcs` (the explosives condition is not modelled).
- Sprite: `NPC_38` (52×56, 25 frames).

## Limitations and open questions

- The explosives and grenade shop is not implemented: there are no item entries.
