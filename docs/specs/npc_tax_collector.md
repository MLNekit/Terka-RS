# Tax Collector

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::TaxCollector` (internal id 359), shared `Ai::TownNpc`.

## Stats (Terraria NPC 441, Classic)

| property | value | confidence |
|---|---|---|
| Type | Town NPC, Hardmode, Underworld origin | high |
| AI | Passive AI (Classy Cane) | high |
| Max Life | 250 | high |
| Damage | 10 | high |
| Defense | 15 | high |
| KB resist | 50% | high |
| Hitbox | 18×40 | high |

On death 12.5% chance to drop the Classy Cane. Immune to lava.

## Tax collection

- 50 copper per real minute for each NPC with a house (except Old Man,
  Traveling/Skeleton Merchant and pets), cap 25G; happiness changes the rate
  and cap; in multiplayer taxes are calculated separately for each player.
  Not implemented.

## Moving in

- A valid house; rescued by purifying the Tortured Soul in the Underworld after
  Wall of Flesh (not modeled, Hardmode flag).

## Texture

- `NPC_441`: sheet **42×1400**, **25 frames 42×56** (1 column; 1400/56 = 25,
  the same sheet size as Santa's, where the step of 56 is verified).

## Implementation in the project

- `Npc::tax_collector`: 18×40 (published hitbox), 250 HP, damage 10,
  defense 15, KB resist 0.50, `Ai::TownNpc`.
- Sprite: `NPC_441` (42×56, 25 frames).

## Limitations and open questions

- Tax collection, Tortured Soul and the shop (it has none) are not implemented.
