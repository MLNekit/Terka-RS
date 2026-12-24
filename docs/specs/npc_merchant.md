# Merchant

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Merchant` (internal id 338), shared `Ai::TownNpc`.

## Stats (Terraria NPC 17, Classic)

| property | value | confidence |
|---|---|---|
| Type | Town NPC, merchant | high |
| AI | Passive AI (throws Throwing Knife) | high |
| Max Life | 250 | high |
| Damage | 12 | high |
| Defense | 15 | high |
| KB resist | 50% | high |

## Shop

The full wiki assortment is huge (Mining Helmet, Piggy Bank, Iron Anvil, Bug
Net, Copper Pickaxe/Axe, Torch, potions, arrows, Shuriken, Rope, Sickle and
conditional goods). In the project only existing items are modeled:

| Item | Price |
|---|---|
| Torch (2) | 50C |
| Lesser Healing Potion (16) | 3S |
| Copper Pickaxe (13) | 5S |

## Move-in

- Requires a valid house and a total of > 50 silver among the players (the condition
  is not modeled: the house decides).

## Texture

- `NPC_17`: sheet **40×1400**, **25 frames 40×56** (1 column; inferred from 1400/56).

## Implementation in the project

- `Npc::merchant`: 24×40 (provisionally), 250 HP, damage 12, defense 15,
  KB resist 0.50, `Ai::TownNpc`.
- Shop: `MERCHANT_SHOP` (3 rows) via `shop_entries`.
- Move-in: `update_town_npcs`.
- Sprite: `NPC_17` (40×56, 25 frames).

## Limitations and open questions

- Most goods do not have item entries; the coin-based move-in condition
  and Throwing Knife are not implemented.
