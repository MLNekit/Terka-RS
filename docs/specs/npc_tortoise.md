# Giant Tortoise and Ice Tortoise

Status: research (public wiki + 1.4.6.2 installation read-only).
Implementation: `Npc::giant_tortoise`/`ice_tortoise`, `Ai::Tortoise`.

## Characteristics (Classic)

| property | Giant Tortoise | Ice Tortoise |
|---|---|---|
| Terraria NPC id | 153 | 154 |
| AI | Tortoise AI (style 39) | same |
| Max Life | 470 | 400 |
| Contact damage | 80 | 55 |
| Dash damage | 160 | 110 |
| Defense | 30 (60 while dashing) | 28 (56 while dashing) |
| KB resist | 70% | 70% |
| Hitbox | 46×32 | 46×32 |
| Spawn | Hardmode, Jungle / Underground Jungle | Hardmode, Ice biome (underground snow) |
| Drops | Turtle Shell 8.33%, coins | Frozen Turtle Shell 2%, Ice Sickle 1%, Milkshake 1.33%, coins |

## AI: dash cycle

- States: walking and turning toward the player → retracting into the shell (0.5 s) →
  spinning/dashing (1.5 s, direction is fixed at the moment of retraction) →
  braking to a stop → coming out of the shell (0.5 s) → cooldown.
- Default cooldown 6.67 s; 1.33 s at distance > 12.5 tiles and direct
  line of sight; 0.61 s at > 37.5 tiles. A hit on the NPC resets the cooldown and
  cancels the dash.
- In water, after a dash the cycle starts again without a pause.
- Dash speed/acceleration are not publicly documented.

## Textures

- NPC_153 and NPC_154: 72×384 each, 8 frames of 72×48.
- Frames 0–5 walking, 6 partial retraction, 7 full shell (for spinning).

## Implementation

- Hitbox 46×32, Classic stats, KB resist 0.70, `Ai::Tortoise(TortoisePhase)`
  with states Walk/Retract/Charge/Recover.
- Walk: crawls toward the target at 60 px/s; once the cooldown expires it fixes
  the direction toward the target and switches to Retract. Charge: 240 px/s in the fixed
  direction (neither speed is documented), then Recover.
- The cooldown is recalculated by distance and line of sight at the start of the dash.
- A hit cancels the dash and resets the cooldown.
- NPC_153/154 sheets (8 frames), underground spawn table (Jungle/Ice as biomes
  are not modelled).
- Verified: `the_tortoise_leaps_at_the_target` (within 500 ticks the speed
  exceeds 200 px/s, i.e. the dash happened); workspace tests and clippy are green.

## Limitations

- Double defense and double damage during the dash are not implemented.
- Exact speed/acceleration, mid-air correction and behavior in water are not
  implemented.
