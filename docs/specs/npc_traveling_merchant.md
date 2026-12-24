# Traveling Merchant

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::TravelingMerchant` (internal id 360), shared
`Ai::TownNpc`; **not included** in move-in.

## Stats (Terraria NPC 368, Classic)

| property | value | confidence |
|---|---|---|
| Type | merchant NPC without a house | high |
| AI | Passive AI (Revolver / Pulse Bow) | high |
| Max Life | 250 | high |
| Damage | 10 | high |
| Defense | 15 | high |
| KB resist | 50% | high |
| Hitbox | 18×40 | high |

On death he always drops the Peddler's Hat.

## Appearance and stock

- Requires at least 2 other NPCs; spawns 4:30–12:00 with a ≈22% chance per day;
  leaves at 18:00 when off-screen.
- Stock is random (4–10 items, always one painting), rarity groups
  1/(100×slot); exact chances are not published.
- Does not move into a house and does not occupy a resident slot.

## Texture

- `NPC_368`: sheet **40×64**, **26 frames** (1664/64; verified by transparent
  rows in research).

## Project implementation

- `Npc::traveling_merchant`: 18×40 (published hitbox), 250 HP,
  damage 10, defense 15, KB resist 0.50, `Ai::TownNpc`, without a house.
- Sprite: `NPC_368` (40×64, 26 frames).

## Limitations and open questions

- Appearance/departure, random stock and shop are not implemented.
