# Mummy

Status: research (public wiki + 1.4.6.2 installation + behavior reference).
Implementation: `NpcType::Mummy` / `DarkMummy` / `LightMummy` / `BloodMummy`
(internal ids 166–169), `Ai::Skeleton` (shared fighter).

## Variants

| variant | id | biome/condition | HP | damage | def | KB | debuffs |
|---|---|---|---|---|---|---|---|
| Mummy | 78 | Underground Desert, Sand | 130 | 50 | 16 | 40% | Slow 1/8, 15 s |
| Dark Mummy | 79 | Ebonsand (Corruption) | 180 | 60 | 18 | 50% | Silenced 1/5 7 s + Darkness 1/4 15 s |
| Light Mummy | 80 | Pearlsand (Hallow) | 200 | 55 | 18 | 45% | Confused 1/14, 5 s |
| Blood Mummy | 630 | Crimsand (Crimson) | 180 | 60 | 18 | 50% | Silenced + Darkness |

All: Hardmode, Fighter AI, 18×40 hitbox, separate banners.
Note: Light Mummy is NPC 80 (81 is Corrupt Slime).

## AI

- Fighter AI: walks on the ground toward the player, jumps over obstacles.
- Acceleration 0.05 px/tick², max speed 1 px/tick (60 px/s);
  below 50% HP acceleration 0.1 and speed 2. Dark/Blood — speed ×1.5.
- Braking ×0.7 on the ground when exceeding the limit.
- Gravity 0.3 px/tick² (scaled by depth), max fall
  10 px/tick.
- Opens regular doors and tall gates.
- No projectiles; contact attack.

## Spawn

- Hardmode, Underground Desert; Mummy 1/3 on Sand, Dark/Light/Blood 1/2
  on the corresponding sand (1/3 during a sandstorm).
- No separate limit; shared NPC limit.

## Textures

- `NPC_78/79/80/630`: sheets **40×896**, **16 frames of 40×56** (1 column).
- Useful area up to 40×54; the 18×40 hitbox is noticeably narrower than the frame.
- Frame semantics: 16-frame walk cycle driven by |vx| (hypothesis).

## Implementation in the project

- `Npc::mummy`/`dark_mummy`/`light_mummy`/`blood_mummy`: 18×40, stats from
  the table, shared `Ai::Skeleton` (opens doors).
- Contact debuffs in `damage_player`: Slow 1/8; Silenced 1/5 and Darkness
  1/4 (two independent rolls); Confused 1/14. Rolls are a deterministic
  `SplitMix64` from the player position and NPC id.
- `BuffKind::Silenced` (id 11) and `Darkness` (id 12): the type and timer exist,
  but the mechanical effect is not wired up yet.
- Spawn: all four variants in the underground roster (sand types are not
  modeled).
- Sprites: `NPC_78/79/80/630`, frame 40×56; animation idle 0, walk 2–15,
  air 1.

## Limitations

- Acceleration/speed and low-HP acceleration are shared with the skeleton fighter;
  Dark/Blood ×1.5 is not implemented.
- Silenced and Darkness effects are not implemented (type and timer only).
- The semantics of the 16 frames are unconfirmed.
