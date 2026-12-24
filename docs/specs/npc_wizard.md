# Wizard

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Wizard` (internal id 344), shared `Ai::TownNpc`.

## Characteristics (Terraria NPC 108, Classic)

| property | value | confidence |
|---|---|---|
| Type | Town NPC, magic vendor, Hardmode | high |
| AI | Passive AI (Ball of Fire) | high |
| Max Life | 250 | high |
| Damage | 18 | high |
| Defense | 15 | high |
| KB resist | 50% | high |

Bound Wizard (NPC 106) — the bound form in the Cavern, freed by interacting with it.

## Shop

Crystal Ball 10G, Ice Rod 50G, Greater Mana Potion 5S, Bell 1G, Harp 1G,
Spell Tome 5G, Book 15S, Music Box 10G, Empty Dropper 1S, Killing Deck 20G
(Blood Moon), Wizard's Hat 3G (Halloween), pylons. The project has none of
these items, so the shop is empty.

## Housing

- A valid house; appears in Hardmode only (after Wall of Flesh) as
  Bound Wizard in the Cavern. In the project Bound Wizard is not implemented: the Wizard
  moves in according to the registry Hardmode flag.

## Texture

- `NPC_108`: sheet **40×1472**, **23 frames 40×64** (verified via the
  System.Drawing alpha channel: 23 opaque strips with a 64 step).

## Implementation in the project

- `Npc::wizard`: 24×40 (provisional), 250 HP, damage 18, defense 15,
  KB resist 0.50, `Ai::TownNpc`, housing via `update_town_npcs`.
- Sprite: `NPC_108` (40×64, 23 frames).

## Limitations and open questions

- Bound Wizard, the shop and fireballs are not implemented.
