# Sword Rusty Armored Bones

Status: research (public wiki + 1.4.6.2 install; the family is described in the
Armored Bones report).
Implementation: `NpcType::RustyArmoredBonesSword` (internal id 247), `Ai::ArmoredBones`.

## Stats (Terraria NPC 271, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Undead), Dungeon, Hardmode, post-Plantera | high |
| AI | Fighter AI | high |
| Max Life | 450 | high |
| Contact damage | 70 | high |
| Defense | 40 | high |
| KB resist | 75% | high |
| Hitbox | not published (18×40 in implementation) | unconfirmed |
| Debuff | Bleeding 33%, 20 s or Slow 22%, 5 s — only one | high |
| Coins | 10S | high |

Family drops (Bone Feather 0.33%, Wisp in a Bottle 0.25%, Magnet Sphere
0.33%, Keybrand 0.5%, Morning Star 0.5%); Rusty additionally drops Adhesive
Bandage 1%; banner for 50 kills.

## AI

- Fighter AI: pursues the player, jumps, walks on platforms, opens
  doors and Tall Gates.
- The sword in hand is a sprite variant, there is no separate attack.
- Expert/Master: stats only, KB resist 78/80%, debuff durations.
- No projectiles.

## Spawn

- Hardmode Dungeon, only after Plantera; Rusty are more common at slab walls.
- Spawn weight and caps are not published.

## Texture

- `NPC_271`: sheet **40×872**, **15 frames of 40×58** (1 column) — measured
  by decoding `NPC_271.xnb`.
- 2×2 pixel duplication (logical frame 20×29).
- Frame semantics are unconfirmed.

## Project implementation

- `Npc::rusty_armored_bones_sword`: 18×40 (provisional), 450 HP, damage 70,
  defense 40, KB resist 0.75.
- `Ai::ArmoredBones { jump_timer }`: `update_fighter` with the
  `CHARGER_FIGHTER` spec.
- The contact debuff is shared with the other Rusty variants (Bleeding 1/3 20 s,
  otherwise Slow 2/9 5 s).
- Spawn: added to `UNDERGROUND`,
  `requires_hardmode(RustyArmoredBonesSword)` = true.
- Sprite: `NPC_271` (40×58, 15 frames).

## Limitations and open questions

- Hitbox is not published.
- Walk speed, spawn weight and caps are not published.
- Animation frame semantics are unconfirmed.
