# Dark Caster and Water Sphere

Status: research (public wiki + read-only 1.4.6.2 install).
Implementation: `NpcType::DarkCaster` (internal id 96), `Ai::DarkCaster`,
`ProjectileType::WaterSphere` (internal id 5).

## Stats (Terraria NPC 32, Classic)

| property | value | confidence |
|---|---|---|
| AI | Caster AI (aiStyle 8) | high |
| Max Life | 50 | high |
| Contact damage | 20 | high |
| Defense | 2 | high |
| KB resist | 40% | high |
| Immunities | Bleeding, Confused, Poisoned, Hemorrhage | high |
| Hitbox | not published (18×40 in the implementation) | unconfirmed |
| Coins | 1S 40C (Classic) | medium |

## AI

- A caster only teleports, does not walk or jump (plus knockback).
- Cycle: teleport → volley of 3 Water Spheres → pause → teleport.
- Teleport point in vanilla: a random valid position in a 41×41 tile square
  around the player's position (predicted 20 ticks ahead), no closer than 4–5
  tiles, a 3×4 tile platform above solid support; in the Dungeon natural
  Dungeon Brick Wall is required. Our implementation: a deterministically
  shuffled scan of the same 41×41 square (SplitMix64 from the NPC state),
  minimum 4 tiles, a 3×4 platform above solid support with no lava directly above it,
  Dungeon wall (id 7–9 or 17–19).
- The volley requires no line of sight; spheres pass through blocks.
- A hit during firing interrupts it; a hit during the pause resets the pause.
- Dark Caster timings are not publicly published. Reference from neighboring casters
  (Fire Imp, Goblin Sorcerer): first teleport 150 ticks, interval 650,
  windup ~100–120, 250 after a hit. In the project implementation the interval between
  shots is 1.6 s and 3 shots before a teleport (unconfirmed).

## Water Sphere (NPC 33)

| property | value | confidence |
|---|---|---|
| Type | "projectile NPC", not a projectile: Terraria NPC 33 | high |
| Texture | `Images/NPC_33.xnb`, 16×16, 1 frame | measured |
| Max Life | 1 | high |
| Damage | 20 (Classic) | high |
| Defense / KB resist | 0 / 100% | high |
| Speed | 22.5 tiles/s ≈ 360 px/s | high |
| Gravity | none, uniform straight line | high |
| Blocks | passes through any | high |
| Light | emits light | high |
| Destruction | any weapon hit (1 HP) | high |

## Spawn and drops

- Dungeon, regular spawn, pre-Hardmode; no special limit.
- Red Hat Dark Caster is summoned by Red Hat Skeletron (up to 4).
- Drops: Bone 1–3 (97.09%), Golden Key 1.52%, Tally Counter 1%,
  Bone Wand 0.4%, Dark Forebodings 0.67%, Clothier Voodoo Doll 0.33%,
  Ancient Necro Helmet 0.22%.

## Textures

- `NPC_32`: sheet 40×336, 6 frames 40×56 (1 column). Useful area
  x=4..33; frames 0–2 lower (46 px of content), 3–5 higher (52 px) — frame
  semantics unconfirmed.
- `NPC_33`: 16×16, one frame, no transparent strips.

## Implementation in the project

- `Npc::dark_caster`: 18×40, 50 HP, damage 20, defense 2, KB resist 0.40.
- `Ai::DarkCaster { attack_timer, casts, aiming }`: fires once every 1.6 s,
  3 shots, then teleport; range 640 px.
- Teleport looks for a point in a 41×41 tile square around the target (deterministic
  permutation via `SplitMix64`), minimum 4 tiles from the target, a 3×4 platform above
  solid support with no lava, Dungeon wall in the platform area.
- `NpcType::DarkCaster` is included in the Dungeon spawn table.
- Water Sphere: projectile speed fixed from 180 to 360 px/s, texture
  fixed from `Projectile_27` (Water Bolt) to `NPC_33`.
- NPC sprites: `NPC_32`, frame 40×56, 6 frames, animation 0..2 with step 8.

## Limitations and open questions

- The player's position is not predicted 20 ticks ahead (the AI API carries no
  player velocity): the square is built around the current position.
- Support is not checked for an actuator (the bit is not decoded in the world).
- Both wall variants are accepted, unsafe 7–9 and safe 17–19; which of them are
  natural is unconfirmed.
- Exact timings (interval, windup, cooldown after a hit) are unconfirmed.
- Dark Caster and Water Sphere hitboxes are not published.
- The semantics of the 6 `NPC_32` frames are unconfirmed.
