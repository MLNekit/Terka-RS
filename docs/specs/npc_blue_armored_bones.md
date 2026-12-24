# Blue Armored Bones

Status: research (public wiki + 1.4.6.2 installation; the family is described in the report
on Armored Bones).
Implementation: `NpcType::BlueArmoredBones` (internal id 240), `Ai::ArmoredBones`.

## Characteristics (Terraria NPC 273, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Undead), Dungeon, Hardmode, post-Plantera | high |
| AI | Fighter AI | high |
| Max Life | 500 | high |
| Contact damage | 45 | high |
| Defense | 50 | high |
| KB resist | 85% | high |
| Hitbox | not published (18×40 in the implementation) | unconfirmed |
| Debuff | Broken Armor, 50% chance, 10 s | high |
| Coins | 10S | high |

Family drops: Bone Feather 0.33%, Wisp in a Bottle 0.25%, Magnet Sphere
0.33%, Keybrand 0.5%, Morning Star 0.5%; Blue additionally Armor Polish 1%.
Banner after 50 kills.

## AI

- Fighter AI: chases the player, jumps, walks along platforms, opens
  doors (2 "hits") and Tall Gates (5).
- No separate attacks or phases: the weapon in hand (sword, mace, axe, flail) is
  a visual sprite variant, not a separate attack.
- Expert/Master: stats only, KB resist 87/88%, debuff duration.
- No projectiles.

## Spawn

- Hardmode Dungeon, only after Plantera; Blue most often at brick walls.
- Spawn weight and limits are not published.

## Texture

- `NPC_273`: sheet **40×840**, **15 frames of 40×56** (1 column) — measured
  by decoding `NPC_273.xnb`.
- 2×2 pixel duplication (logical frame 20×28).
- Frame semantics (walk/jump) are unconfirmed.

## Implementation in the project

- `Npc::blue_armored_bones`: 18×40 (provisional), 500 HP, damage 45,
  defense 50, KB resist 0.85.
- `Ai::ArmoredBones { jump_timer }`: `update_fighter` with the
  `CHARGER_FIGHTER` spec (walk speed is not published).
- Contact debuff: Broken Armor, chance 1/2, 10 s (in `damage_player`).
- Spawn: added to `UNDERGROUND`, `requires_hardmode(BlueArmoredBones)` = true.
- Sprite: `NPC_273` (40×56, 15 frames).
- The remaining 11 family variants (Rusty and Hell, weapon variants) are
  described in the report but not yet implemented.

## Limitations and open questions

- Hitbox is not published.
- Walk speed, spawn weight, and limits are not published.
- Animation frame semantics are unconfirmed.
- No behavioral differences between weapon variants are publicly described.
