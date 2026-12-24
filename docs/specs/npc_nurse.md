# Nurse

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Nurse` (internal id 339), shared `Ai::TownNpc`.

## Stats (Terraria NPC 18, Classic)

| property | value | confidence |
|---|---|---|
| Type | Town NPC, healer | high |
| AI | Passive AI (syringes) | high |
| Max Life | 250 | high |
| Damage | 8 | high |
| Defense | 15 | high |
| KB resist | 50% | high |
| Shop | none (healing service) | high |

## Healing

- Full HP restoration and debuff removal for coins:
  1 copper per HP + 1 silver per debuff, × happiness coefficient (75–150%),
  ×2 Expert/Master, × world progression modifier (3×…200×).
- Does not remove Potion Sickness, Water Candle and Creative Shock.

## Settlement

- Requires a valid house, player max HP > 100 and the presence of the Merchant.

## Texture

- `NPC_18`: sheet **40×1288**, **23 frames of 40×56** (1 column; derived from 1288/56).

## Project implementation

- `Npc::nurse`: 24×40 (provisional), 250 HP, damage 8, defense 15,
  KB resist 0.50, `Ai::TownNpc`.
- Settlement: `update_town_npcs` with conditions (max HP > 100 and a living Merchant).
- Sprite: `NPC_18` (40×56, 23 frames).

## Limitations and open questions

- The healing service and syringes are not implemented; the price formula is
  described but not wired up.
