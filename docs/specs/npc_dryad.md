# Dryad

Status: research (public wiki + install 1.4.6.2).
Implementation: `NpcType::Dryad` (internal id 343), shared `Ai::TownNpc`.

## Stats (Terraria NPC 20, Classic)

| property | value | confidence |
|---|---|---|
| Type | Town NPC | high |
| AI | Passive AI | high |
| Max Life | 250 | high |
| Damage | 0 | high |
| Defense | 15 | high |
| KB resist | 50% | high |
| Hitbox | not published (community 18×40) | medium |

## Behavior

- "Status" shows the world's Corruption/Crimson/Hallow percentage.
- Dryad's Ward: spinning leaves, the Dryad's Blessing buff for allies and Bane
  for enemies.
- Joja Cola → "Purify" with Junimo/Stardrop.
- Shop: Purification Powder 75C, seeds, Sunflower, Acorn, Dirt Rod 5G,
  Pumpkin Seed, Planter Boxes, walls, pylons.

## Moving in

- A valid house and defeating one of Eye of Cthulhu / Eater of Worlds /
  Brain of Cthulhu / Skeletron (no boss-defeat tracker is kept in the project,
  so the condition is not modeled).

## Texture

- `NPC_20`: sheet **40×1176**, **21 frames of 40×56** (1 column; by transparent rows).

## Implementation in the project

- `Npc::dryad`: 24×40 (provisional), 250 HP, damage 0, defense 15,
  KB resist 0.50, `Ai::TownNpc`, moving in via `update_town_npcs`.
- Sprite: `NPC_20` (40×56, 21 frames).

## Limitations and open questions

- World status, Ward and the shop are not implemented; the moving-in condition is not modeled.
