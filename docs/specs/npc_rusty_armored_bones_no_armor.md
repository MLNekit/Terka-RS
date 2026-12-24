# Sword No Armor Rusty Armored Bones

Status: research (public wiki + 1.4.6.2 installation; the family is described in the
Armored Bones report).
Implementation: `NpcType::RustyArmoredBonesNoArmor` (internal id 248),
`Ai::ArmoredBones`.

## Characteristics (Terraria NPC 272, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Undead), Dungeon, Hardmode, post-Plantera | high |
| AI | Fighter AI | high |
| Max Life | 400 | high |
| Contact damage | 75 — the highest among Rusty | high |
| Defense | 28 — the lowest among Rusty | high |
| KB resist | 65% | high |
| Hitbox | not published (18×40 in the implementation) | unconfirmed |
| Debuff | Bleeding 33%, 20 s or Slow 22%, 5 s — only one | high |
| Coins | 10S | high |

Family drops (Bone Feather 0.33%, Wisp in a Bottle 0.25%, Magnet Sphere
0.33%, Keybrand 0.5%, Morning Star 0.5%), Rusty additionally Adhesive
Bandage 1%; banner for 50 kills.

## AI

- Fighter AI: chases the player, jumps, walks on platforms, opens
  doors and Tall Gates.
- The lack of armor is just a sprite variant; there is no separate attack.
- Expert/Master: stats only, KB resist 69/72%, debuff durations.
- No projectiles.

## Spawn

- Hardmode Dungeon, only after Plantera; Rusty more often at slab walls.
- Spawn weight and limits are not published.

## Texture

- `NPC_272`: sheet **46×870**, **15 frames of 46×58** (1 column) — measured
  by decoding `NPC_272.xnb`.
- 2×2 pixel duplication (logical frame 23×29).
- Frame semantics are unconfirmed.

## Implementation in the project

- `Npc::rusty_armored_bones_no_armor`: 18×40 (provisional), 400 HP, damage 75,
  defense 28, KB resist 0.65.
- `Ai::ArmoredBones { jump_timer }`: `update_fighter` with the
  `CHARGER_FIGHTER` spec.
- Contact debuff is shared with the other Rusty variants.
- Spawn: added to `UNDERGROUND`,
  `requires_hardmode(RustyArmoredBonesNoArmor)` = true.
- Sprite: `NPC_272` (46×58, 15 frames).

## Limitations and open questions

- Hitbox is not published.
- Walk speed, spawn weight, and limits are not published.
- Animation frame semantics are unconfirmed.
