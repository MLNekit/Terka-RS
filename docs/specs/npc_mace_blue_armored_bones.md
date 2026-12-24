# Mace Blue Armored Bones

Status: research (public wiki + 1.4.6.2 installation; the family is described
in the Armored Bones report).
Implementation: `NpcType::MaceBlueArmoredBones` (internal id 241), `Ai::ArmoredBones`.

## Stats (Terraria NPC 274, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Undead), Dungeon, Hardmode, post-Plantera | high |
| AI | Fighter AI | high |
| Max Life | 350 | high |
| Contact damage | 65 | high |
| Defense | 34 | high |
| KB resist | 60% | high |
| Hitbox | not published (18×40 in implementation) | unconfirmed |
| Debuff | Broken Armor, 50% chance, 10 s | high |
| Coins | 10S | high |

Drops are the same as Blue Armored Bones (Bone Feather 0.33%, Wisp in a Bottle
0.25%, Magnet Sphere 0.33%, Keybrand 0.5%, Morning Star 0.5%, Armor Polish
1%), plus a banner for 50 kills.

## AI

- Fighter AI: chases the player, jumps, walks on platforms, opens
  doors and Tall Gates.
- The mace in its hands is a sprite variant; there is no separate attack.
- Expert/Master: stats only, KB resist 64/68%, debuff duration.
- No projectiles.

## Spawn

- Hardmode Dungeon, only after Plantera; Blue is more common at brick walls.
- Spawn weight and limits are not published.

## Texture

- `NPC_274`: sheet **40×872**, **15 frames of 40×58** (1 column) — measured by
  decoding `NPC_274.xnb`.
- 2×2 pixel duplication (logical frame 20×29).
- Frame semantics are unconfirmed.

## Project implementation

- `Npc::mace_blue_armored_bones`: 18×40 (provisional), 350 HP, damage 65,
  defense 34, KB resist 0.60.
- `Ai::ArmoredBones { jump_timer }`: `update_fighter` with the
  `CHARGER_FIGHTER` spec.
- The contact debuff Broken Armor is shared with Blue Armored Bones (chance 1/2, 10 s).
- Spawn: added to `UNDERGROUND`,
  `requires_hardmode(MaceBlueArmoredBones)` = true.
- Sprite: `NPC_274` (40×58, 15 frames).

## Limitations and open questions

- Hitbox is not published.
- Walk speed, spawn weight and limits are not published.
- Animation frame semantics are unconfirmed.
