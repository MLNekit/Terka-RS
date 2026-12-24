# Arms Dealer

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::ArmsDealer` (internal id 342), shared `Ai::TownNpc`.

## Stats (Terraria NPC 19, Classic)

| property | value | confidence |
|---|---|---|
| Type | Town NPC, weapon vendor | high |
| AI | Passive AI (fires Bullet) | high |
| Max Life | 250 | high |
| Damage | 24 (15 in Hardmode with Minishark) | high |
| Defense | 15 | high |
| KB resist | 50% | high |

## Shop

Musket Ball 7C, Silver/Tungsten Bullet, Unholy Arrow, Flintlock Pistol 5G,
Minishark 35G, Illegal Gun Parts 20G (at night), Shotgun 25G (Hardmode),
Ammo Box 10G, Empty Bullet and conditional ammo, Nurse costume on Halloween.
These items do not exist in the project, so the shop is empty.

## Move-in

- Valid house and a bullet or bullet-firing weapon in the inventory
  (not modeled: no such items exist in the item space).

## Texture

- `NPC_19`: sheet **40×1400**, **25 frames of 40×56** (1 column).

## Project implementation

- `Npc::arms_dealer`: 24×40 (provisional), 250 HP, damage 24, defense 15,
  KB resist 0.50, `Ai::TownNpc`, move-in via `update_town_npcs`.
- Sprite: `NPC_19` (40×56, 25 frames).

## Limitations and open questions

- The weapon shop and move-in condition are not implemented (no item records).
