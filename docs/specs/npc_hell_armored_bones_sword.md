# Sword Hell Armored Bones

Status: research (public wiki + 1.4.6.2 installation; the family is described in the report
on Armored Bones).
Implementation: `NpcType::HellArmoredBonesSword` (internal id 252),
`Ai::ArmoredBones`.

## Stats (Terraria NPC 280, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Undead), Dungeon, Hardmode, post-Plantera | high |
| AI | Fighter AI | high |
| Max Life | 500 | high |
| Contact damage | 75 — the highest among Hell | high |
| Defense | 34 | high |
| KB resist | 60% | high |
| Hitbox | not published (18×40 in the implementation) | unconfirmed |
| Debuff | On Fire!, 100%, 10 s | high |
| Coins | 10S | high |

Family drops (Bone Feather 0.33%, Wisp in a Bottle 0.25%, Magnet Sphere
0.33%, Keybrand 0.5%, Morning Star 0.5%); banner for 50 kills.

## AI

- Fighter AI: chases the player, jumps, walks on platforms, opens
  doors and Tall Gates.
- The sword in its hands is a sprite variant, there is no separate attack.
- Expert/Master: only stats, KB resist 64/68%, debuff duration.
- No projectiles.

## Spawn

- Hardmode Dungeon, only after Plantera; Hell more often at tiled walls.
- Spawn weight and limits are not published.

## Texture

- `NPC_280`: sheet **44×870**, **15 frames 44×58** (1 column) — measured
  by decoding `NPC_280.xnb`.
- 2×2 pixel duplication (logical frame 22×29; the only non-uniform
  block in the sheet).
- The semantics of the frames are unconfirmed.

## Implementation in the project

- `Npc::hell_armored_bones_sword`: 18×40 (provisionally), 500 HP, damage 75,
  defense 34, KB resist 0.60.
- `Ai::ArmoredBones { jump_timer }`: `update_fighter` with the spec
  `CHARGER_FIGHTER`.
- Contact debuff On Fire! is shared with the other Hell variants.
- Spawn: added to `UNDERGROUND`,
  `requires_hardmode(HellArmoredBonesSword)` = true.
- Sprite: `NPC_280` (44×58, 15 frames).

## Limitations and open questions

- Hitbox is not published.
- Walk speed, spawn weight and limits are not published.
- The semantics of the animation frames are unconfirmed.
