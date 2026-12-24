# Guide

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Guide` (internal id 341), shared `Ai::TownNpc`.

## Stats (Terraria NPC 22, Classic)

| property | value | confidence |
|---|---|---|
| Type | Town NPC, starting | high |
| AI | Passive AI (defends with a bow) | high |
| Max Life | 250 | high |
| Damage | 8 (arrows) | high |
| Defense | 30 (since 1.4.5.0; previously 15) | high |
| KB resist | 50% | high |
| Shop | none | high |

## Behavior

- "Help" gives progression advice, "Crafting" shows item recipes.
- The Guide Voodoo Doll allows attacking him; death in the Underworld
  summons the Wall of Flesh.
- Appears when the world is created; moves into any valid house.

## Texture

- `NPC_22`: sheet **40×1456**, **26 frames of 40×56** (1 column; by transparent rows).

## Project implementation

- `Npc::guide`: 24×40 (provisional), 250 HP, damage 8, defense 30,
  KB resist 0.50, `Ai::TownNpc`.
- Settlement: shared `update_town_npcs` (last in the list so as not to occupy
  houses in the Truffle/Angler tests).
- Sprite: `NPC_22` (40×56, 26 frames).
- The starting NPC next to the player is not created automatically.

## Limitations and open questions

- Dialogue, advice, recipes and the Wall of Flesh via the doll are not implemented.
- Hitbox is not published.
