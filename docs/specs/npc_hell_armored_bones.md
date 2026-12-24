# Hell Armored Bones

Status: research (public wiki + 1.4.6.2 installation; the family is described in the report
on Armored Bones).
Implementation: `NpcType::HellArmoredBones` (internal id 249), `Ai::ArmoredBones`.

## Characteristics (Terraria NPC 277, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Undead), Dungeon, Hardmode, post-Plantera | high |
| AI | Fighter AI | high |
| Max Life | 400 | high |
| Contact damage | 70 | high |
| Defense | 32 | high |
| KB resist | 60% | high |
| Hitbox | not published (18×40 in the implementation) | unconfirmed |
| Debuff | On Fire!, 100%, 10 s | high |
| Coins | 10S | high |

Family drops (Bone Feather 0.33%, Wisp in a Bottle 0.25%, Magnet Sphere
0.33%, Keybrand 0.5%, Morning Star 0.5%); banner for 50 kills.

## AI

- Fighter AI: chases the player, jumps, walks along platforms, opens
  doors and Tall Gates.
- Expert/Master: stats only, KB resist 64/68%, debuff duration.
- No projectiles.

## Spawn

- Hardmode Dungeon, only after Plantera; Hell more often at tiled walls.
- Spawn weight and limits are not published.

## Texture

- `NPC_277`: sheet **50×842**, **15 frames of 50×56** (1 column) — measured
  by decoding `NPC_277.xnb`.
- 2×2 pixel duplication (logical frame 25×28).
- Frame semantics are unconfirmed.

## Implementation in the project

- `Npc::hell_armored_bones`: 18×40 (provisional), 400 HP, damage 70,
  defense 32, KB resist 0.60.
- `Ai::ArmoredBones { jump_timer }`: `update_fighter` with the
  `CHARGER_FIGHTER` spec.
- Contact debuff: On Fire! with a guaranteed chance, 10 s.
- Spawn: added to `UNDERGROUND`,
  `requires_hardmode(HellArmoredBones)` = true.
- Sprite: `NPC_277` (50×56, 15 frames).

## Limitations and open questions

- Hitbox is not published.
- Walk speed, spawn weight, and limits are not published.
- Animation frame semantics are unconfirmed.
