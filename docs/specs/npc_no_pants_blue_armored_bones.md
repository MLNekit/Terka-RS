# No Pants Blue Armored Bones

Status: research (public wiki + 1.4.6.2 install; the family is described in the
Armored Bones report).
Implementation: `NpcType::NoPantsBlueArmoredBones` (internal id 243), `Ai::ArmoredBones`.

## Stats (Terraria NPC 275, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Undead), Dungeon, Hardmode, post-Plantera | high |
| AI | Fighter AI | high |
| Max Life | 550 — the toughest Blue variant | high |
| Contact damage | 45 | high |
| Defense | 50 | high |
| KB resist | 85% | high |
| Hitbox | not published (18×40 in implementation) | unconfirmed |
| Debuff | Broken Armor, 50% chance, 10 s | high |
| Coins | 10S | high |

Drops are the same as Blue Armored Bones (Bone Feather 0.33%, Wisp in a Bottle
0.25%, Magnet Sphere 0.33%, Keybrand 0.5%, Morning Star 0.5%, Armor Polish
1%), plus a banner for 50 kills.

## AI

- Fighter AI: pursues the player, jumps, walks on platforms, opens
  doors and Tall Gates.
- No special attacks; the missing piece of armor is only a sprite variant.
- Expert/Master: stats only, KB resist 87/88%, debuff duration.
- No projectiles.

## Spawn

- Hardmode Dungeon, only after Plantera; Blue are more common at brick walls.
- Spawn weight and caps are not published.

## Texture

- `NPC_275`: sheet **46×992**, **16 frames of 46×62** (1 column) — measured
  by decoding `NPC_275.xnb` (the only Blue variant with 16 frames).
- 2×2 pixel duplication (logical frame 23×31).
- Frame semantics are unconfirmed.

## Project implementation

- `Npc::no_pants_blue_armored_bones`: 18×40 (provisional), 550 HP, damage 45,
  defense 50, KB resist 0.85.
- `Ai::ArmoredBones { jump_timer }`: `update_fighter` with the
  `CHARGER_FIGHTER` spec.
- Contact debuff Broken Armor is shared with the other Blue variants.
- Spawn: added to `UNDERGROUND`,
  `requires_hardmode(NoPantsBlueArmoredBones)` = true.
- Sprite: `NPC_275` (46×62, 16 frames).

## Limitations and open questions

- Hitbox is not published.
- Walk speed, spawn weight and caps are not published.
- Semantics of the 16 animation frames are unconfirmed.
