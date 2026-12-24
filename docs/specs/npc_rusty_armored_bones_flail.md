# Flail Rusty Armored Bones

Status: research (public wiki + 1.4.6.2 installation; the family is described
in the Armored Bones report).
Implementation: `NpcType::RustyArmoredBonesFlail` (internal id 246), `Ai::ArmoredBones`.

## Stats (Terraria NPC 270, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Undead), Dungeon, Hardmode, post-Plantera | high |
| AI | Fighter AI | high |
| Max Life | 400 | high |
| Contact damage | 55 | high |
| Defense | 50 | high |
| KB resist | 80% | high |
| Hitbox | not published (implementation 18×40) | unconfirmed |
| Debuff | Bleeding 33%, 20 s or Slow 22%, 5 s — only one | high |
| Coins | 10S | high |

Family drops (Bone Feather 0.33%, Wisp in a Bottle 0.25%, Magnet Sphere
0.33%, Keybrand 0.5%, Morning Star 0.5%), Rusty additionally Adhesive
Bandage 1%; banner after 50 kills.

## AI

- Fighter AI: chases the player, jumps, walks on platforms, opens doors and
  Tall Gates.
- The chain in its hands is a sprite variant, there is no separate attack.
- Expert/Master: stats only, KB resist 82/84%, debuff durations.
- No projectiles.

## Spawn

- Hardmode Dungeon, only after Plantera; Rusty more often at slab walls.
- Spawn weight and limits are not published.

## Texture

- `NPC_270`: sheet **46×842**, **15 frames 46×56** (1 column) — measured by
  decoding `NPC_270.xnb`.
- 2×2 pixel duplication (logical frame 23×28).
- Frame semantics not confirmed.

## Implementation in the project

- `Npc::rusty_armored_bones_flail`: 18×40 (provisional), 400 HP, damage 55,
  defense 50, KB resist 0.80.
- `Ai::ArmoredBones { jump_timer }`: `update_fighter` with the `CHARGER_FIGHTER`
  spec.
- Contact debuff shared with Axe Rusty: Bleeding 1/3 (20 s), otherwise Slow
  2/9 (5 s).
- Spawn: added to `UNDERGROUND`,
  `requires_hardmode(RustyArmoredBonesFlail)` = true.
- Sprite: `NPC_270` (46×56, 15 frames).

## Limitations and open questions

- Hitbox is not published.
- Walking speed, spawn weight and limits are not published.
- Frame animation semantics not confirmed.
