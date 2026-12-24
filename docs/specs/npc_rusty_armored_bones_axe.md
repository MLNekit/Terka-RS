# Axe Rusty Armored Bones

Status: research (public wiki + 1.4.6.2 installation; the family is described in the report
on Armored Bones).
Implementation: `NpcType::RustyArmoredBonesAxe` (internal id 245), `Ai::ArmoredBones`.

## Stats (Terraria NPC 269, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Undead), Dungeon, Hardmode, post-Plantera | high |
| AI | Fighter AI | high |
| Max Life | 550 | high |
| Contact damage | 70 | high |
| Defense | 34 | high |
| KB resist | 70% | high |
| Hitbox | not published (18×40 in the implementation) | unconfirmed |
| Debuff | Bleeding 33%, 20 s or Slow 22%, 5 s — only one | high |
| Coins | 10S | high |

Family drops (Bone Feather 0.33%, Wisp in a Bottle 0.25%, Magnet Sphere
0.33%, Keybrand 0.5%, Morning Star 0.5%), the Rusty one additionally Adhesive
Bandage 1%; banner for 50 kills.

## AI

- Fighter AI: chases the player, jumps, walks on platforms, opens
  doors and Tall Gates.
- The axe in hand is a sprite variant, there is no separate attack.
- Expert/Master: stats only, KB resist 73/76%, debuff durations.
- No projectiles.

## Spawn

- Hardmode Dungeon, only after Plantera; Rusty is more common at slab walls.
- Spawn weight and limits are not published.

## Texture

- `NPC_269`: sheet **46×842**, **15 frames 46×56** (1 column) — measured by
  decoding `NPC_269.xnb`.
- 2×2 pixel duplication (logical frame 23×28).
- Frame semantics are unconfirmed.

## Implementation in the project

- `Npc::rusty_armored_bones_axe`: 18×40 (provisional), 550 HP, damage 70,
  defense 34, KB resist 0.70.
- `Ai::ArmoredBones { jump_timer }`: `update_fighter` with the
  `CHARGER_FIGHTER` spec.
- Contact debuff: Bleeding with chance 1/3 (20 s), otherwise Slow with chance 2/9
  (5 s) — only one at a time.
- Spawn: added to `UNDERGROUND`,
  `requires_hardmode(RustyArmoredBonesAxe)` = true.
- Sprite: `NPC_269` (46×56, 15 frames).

## Limitations and open questions

- Hitbox is not published.
- Walk speed, spawn weight and limits are not published.
- Animation frame semantics are unconfirmed.
