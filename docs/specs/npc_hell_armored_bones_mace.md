# Mace Hell Armored Bones

Status: research (public wiki + 1.4.6.2 installation; the family is described in the
Armored Bones report).
Implementation: `NpcType::HellArmoredBonesMace` (internal id 251),
`Ai::ArmoredBones`.

## Characteristics (Terraria NPC 279, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Undead), Dungeon, Hardmode, post-Plantera | high |
| AI | Fighter AI | high |
| Max Life | 500 | high |
| Contact damage | 40 — the lowest among Hell | high |
| Defense | 54 — the highest in the family | high |
| KB resist | 80% | high |
| Hitbox | not published (18×40 in the implementation) | unconfirmed |
| Debuff | On Fire!, 100%, 10 s | high |
| Coins | 10S | high |

Family drops (Bone Feather 0.33%, Wisp in a Bottle 0.25%, Magnet Sphere
0.33%, Keybrand 0.5%, Morning Star 0.5%); banner for 50 kills.

## AI

- Fighter AI: chases the player, jumps, walks on platforms, opens
  doors and Tall Gates.
- The mace in hand is a sprite variant, not a separate attack.
- Expert/Master: stats only, KB resist 82/84%, debuff duration.
- No projectiles.

## Spawn

- Hardmode Dungeon, only after Plantera; Hell more often at tiled walls.
- Spawn weight and limits are not published.

## Texture

- `NPC_279`: sheet **52×870**, **15 frames of 52×58** (1 column) — measured
  by decoding `NPC_279.xnb`.
- 2×2 pixel duplication (logical frame 26×29).
- Frame semantics are unconfirmed.

## Implementation in the project

- `Npc::hell_armored_bones_mace`: 18×40 (provisional), 500 HP, damage 40,
  defense 54, KB resist 0.80.
- `Ai::ArmoredBones { jump_timer }`: `update_fighter` with the
  `CHARGER_FIGHTER` spec.
- Contact debuff On Fire! is shared with the other Hell variants.
- Spawn: added to `UNDERGROUND`,
  `requires_hardmode(HellArmoredBonesMace)` = true.
- Sprite: `NPC_279` (52×58, 15 frames).

## Limitations and open questions

- Hitbox is not published.
- Walk speed, spawn weight, and limits are not published.
- Animation frame semantics are unconfirmed.
