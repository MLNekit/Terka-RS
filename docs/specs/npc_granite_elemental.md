# Granite Elemental

Status: research (public wiki + 1.4.6.2 installation + a ~1.4.4.9 behavior
reference).
Implementation: `NpcType::GraniteElemental` (internal id 142),
`Ai::GraniteElemental { wander }`.

## Stats (Terraria NPC 483, Classic)

| property | value | confidence |
|---|---|---|
| Max Life | 40 | high |
| Contact damage | 24 | high |
| Defense | 8 | high |
| KB resist | 40% | high |
| Hitbox | 20×30 | medium |
| Coins | 10S | high |
| Immunities | Poisoned, Bleeding, On Fire, Hellfire, Confused | medium |

Drops: Granite Block 5–10 (100%), Geode 5%, Night Vision Helmet 3.3%,
Spaghetti 2%, Snapping Stone 1.25%.

## AI (aiStyle 91)

- No gravity; block collision exists (does not fly through walls).
- Chases the nearest player: desired speed `2 + distance/200` px/tick,
  smoothing 1/50 per tick.
- On collision it bounces (×−0.8) and "wanders" for a while.
- No projectiles; contact attack only.

### Shield (closed shell)

| property | value | confidence |
|---|---|---|
| When | Expert/Master only, 1/6 chance when taking a hit | high |
| Duration | 120 ticks (2 s) of complete invulnerability | high |
| Mechanics | `dontTakeDamage`, gravity is enabled, the NPC falls | high |
| Defense | unchanged (damage is blocked by the flag) | medium |
| Classic | shield does not activate | high |

## Spawn

- Granite Cave (a Granite Block is required next to or below the player),
  Cavern layer.
- Hardmode not required; no event.
- At most one Granite Elemental at a time; slot weight 0.5.

## Texture

- `NPC_483`: sheet **60×1320**, **22 frames 60×60** (1 column).
- Frames 0–11 — hover cycle (5 ticks/frame), 12 unused, 13–21 — shield
  animation (Expert/Master only).
- The useful frame area is shifted to the right (x≈10–51).

## Implementation in the project

- `Npc::granite_elemental`: 20×30, 40 HP, damage 24, defense 8, KB resist 0.40.
- `Ai::GraniteElemental { wander }`: hover without gravity, smooth chase of
  the target (120 px/s + 0.3·distance), bounce off tiles ×−0.8 with 0.5 s of
  wandering, containment within the world by collision.
- Client animation: `Anim` extended with the `walk_end` and `flying` fields;
  for the elemental the frame cycle 0–11 runs 5 ticks per frame regardless of
  `on_ground`.
- Spawn: added to the underground roster (Granite Cave and the one-instance
  limit are not modeled).
- Sprite: `NPC_483`, frame 60×60, 22 frames.

## Limitations and open questions

- Shield (Expert/Master) is not implemented: difficulty modes are not yet
  modeled in the project; in Classic it does not activate anyway.
- Exact AI numbers are taken from the ~1.4.4.9 reference and not confirmed by
  a 1.4.6.2 capture.
- No dust, no sprite rotation by velocity, and no shield animation.
- The 20×30 hitbox is not publicly confirmed.
