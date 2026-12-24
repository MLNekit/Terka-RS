# Sword Blue Armored Bones

Status: research (public wiki + 1.4.6.2 install; the family is described in the
Armored Bones report).
Implementation: `NpcType::SwordBlueArmoredBones` (internal id 242), `Ai::ArmoredBones`.

## Stats (Terraria NPC 276, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Undead), Dungeon, Hardmode, post-Plantera | high |
| AI | Fighter AI | high |
| Max Life | 500 | high |
| Contact damage | 85 — the highest among Blue | high |
| Defense | 54 | high |
| KB resist | 80% | high |
| Hitbox | not published (18×40 in implementation) | unconfirmed |
| Debuff | Broken Armor, 50% chance, 10 s | high |
| Coins | 10S | high |

Drops are the same as Blue Armored Bones (Bone Feather 0.33%, Wisp in a Bottle
0.25%, Magnet Sphere 0.33%, Keybrand 0.5%, Morning Star 0.5%, Armor Polish
1%), plus a banner for 50 kills.

## AI

- Fighter AI: pursues the player, jumps, walks on platforms, opens
  doors and Tall Gates.
- The sword in hand is a sprite variant, there is no separate attack.
- Expert/Master: stats only, KB resist 82/84%, debuff duration.
- No projectiles.

## Spawn

- Hardmode Dungeon, only after Plantera; Blue are more common at brick walls.
- Spawn weight and caps are not published.

## Texture

- `NPC_276`: sheet **50×840**, **15 frames of 50×56** (1 column) — measured
  by decoding `NPC_276.xnb`.
- 2×2 pixel duplication (logical frame 25×28).
- Frame semantics are unconfirmed.

## Project implementation

- `Npc::sword_blue_armored_bones`: 18×40 (provisional), 500 HP, damage 85,
  defense 54, KB resist 0.80.
- `Ai::ArmoredBones { jump_timer }`: `update_fighter` with the
  `CHARGER_FIGHTER` spec.
- Contact debuff Broken Armor is shared with the other Blue variants.
- Spawn: added to `UNDERGROUND`,
  `requires_hardmode(SwordBlueArmoredBones)` = true.
- Sprite: `NPC_276` (50×56, 15 frames).

## Limitations and open questions

- Hitbox is not published.
- Walk speed, spawn weight and caps are not published.
- Animation frame semantics are unconfirmed.
