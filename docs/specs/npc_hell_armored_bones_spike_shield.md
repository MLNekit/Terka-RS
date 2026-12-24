# Spike Shield Hell Armored Bones

Status: research (public wiki + install 1.4.6.2; the family is described in the report
on Armored Bones).
Implementation: `NpcType::HellArmoredBonesSpikeShield` (internal id 250),
`Ai::ArmoredBones`.

## Stats (Terraria NPC 278, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Undead), Dungeon, Hardmode, post-Plantera | high |
| AI | Fighter AI | high |
| Max Life | 450 | high |
| Contact damage | 65 | high |
| Defense | 48 — the highest among Hell | high |
| KB resist | 70% | high |
| Hitbox | not published (18×40 in the implementation) | unconfirmed |
| Debuff | On Fire!, 100%, 10 s | high |
| Coins | 10S | high |

Family drops (Bone Feather 0.33%, Wisp in a Bottle 0.25%, Magnet Sphere
0.33%, Keybrand 0.5%, Morning Star 0.5%); banner after 50 kills.

## AI

- Fighter AI: chases the player, jumps, walks along platforms, opens
  doors and Tall Gates.
- The spiked shield in hand is a sprite variant, there is no separate attack.
- Expert/Master: stats only, KB resist 73/76%, debuff duration.
- No projectiles.

## Spawn

- Hardmode Dungeon, only after Plantera; Hell more often near tiled walls.
- Spawn weight and limits are not published.

## Texture

- `NPC_278`: sheet **46×870**, **15 frames of 46×58** (1 column) — measured by
  decoding `NPC_278.xnb`.
- 2×2 pixel duplication (logical frame 23×29).
- Frame semantics are not confirmed.

## Implementation in the project

- `Npc::hell_armored_bones_spike_shield`: 18×40 (provisional), 450 HP,
  damage 65, defense 48, KB resist 0.70.
- `Ai::ArmoredBones { jump_timer }`: `update_fighter` with the spec
  `CHARGER_FIGHTER`.
- The contact debuff On Fire! is shared with Hell Armored Bones (100%, 10 s).
- Spawn: added to `UNDERGROUND`,
  `requires_hardmode(HellArmoredBonesSpikeShield)` = true.
- Sprite: `NPC_278` (46×58, 15 frames).

## Limitations and open questions

- The hitbox is not published.
- Walk speed, spawn weight and limits are not published.
- The animation frame semantics are not confirmed.
