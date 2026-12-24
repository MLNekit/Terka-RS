# Antlion

Status: research (public wiki + 1.4.6.2 installation read-only).
Implementation: `Npc::antlion`, `Ai::Antlion` in `terraria-entities`; spawns on
the desert surface during the day.

## Stats

| property | value | confidence |
|---|---|---|
| Terraria NPC id | 69 | high |
| AI | Antlion AI (id 19) | high |
| Max Life | 45 (Classic) | high |
| Contact damage | 10 (Classic) | high |
| Defense | 6 | high |
| KB resist | 100% | high |
| Immunity | Confused | high |
| Hitbox | only the head deals/receives damage; body is decorative | high |

## Behavior

- Sits "buried" in the ground, does not patrol; turns toward the player.
- Fires Sand Ball once every 200 ticks (3.33 s), only upward within ±45°,
  with line of sight.
- Does not fly, is tied to the ground; on a slope slowly climbs toward the player.
- Sand Ball (projectile 31, 14×14) flies along an arc and turns into
  a sand block on hit. Projectile damage ~10 (from wiki history).

## Spawn and drops

- Desert (surface) during the day and Underground Desert at any time.
- Drops: coins, Antlion Mandible 33.3%, Banana Split 2%.

## Texture

- Head: NPC_69, 36×200, 5 frames of 36×40 (1 column).
- Frames 0–3 are the idle cycle, frame 4 is presumably attack/open mandibles
  (unconfirmed).
- Body: separate file `AntlionBody.xnb` (36×28, 1 frame), drawn behind
  the head at `(centerX, hitbox bottom + 14)` with origin (18, 14), never
  mirrored, with counter-rotation `−0.3 × head rotation`. Not drawn in the
  implementation yet: the NPC currently has a single sprite per NPC.
- Hitbox: **24×24** (official), the 36×40 head frame is centered on it:
  6 px to each side and 8 px up and down; the body is outside the hitbox.
- Head frames: idle — 0; when moving along X cycles 2→3→4→2, frame 1 is not
  used. Frame 4 is not tied to firing.

## Head and body rotation

| property | value |
|---|---|
| `rotation` | `atan2(player.position.Y − centerY, player.center.X − centerX) + π/2` |
| Condition | only if the player's center is above the NPC's center; otherwise rotation is frozen |
| Clamp | ±0.8 rad (≈ ±45.8°) |
| Fire threshold | pre-clamp angle within ±1.2 rad, plus distance and line of sight |
| Head pivot | origin (18,28); anchor point (centerX, centerY + 8) |
| Body | pivot (18,14) at (centerX, centerY + 26), rotation −0.3 × head rotation, always unmirrored, drawn before the head |

Clarification: in the Y formula the player's hitbox top is used, while the "above"
condition is evaluated by centers. Our implementation uses the player's center for both steps.

## Implementation

- Hitbox 24×24, 45 HP, damage 10, defense 6, KB resist 1.0; head sprite
  shifted 4 px up from the hitbox center.
- `Ai::Antlion { attack_timer, aiming }`: stationary, faces the target,
  shoots via `take_ranged_attack` only with line of sight and the target above.
- Server projectile: `ProjectileType::SandBall` (Projectile_31, sprite 14×14,
  hitbox 10×10): launches from the hitbox center (12,12) at 720 px/s,
  gravity 720 px/s², max fall speed 600 px/s, lifetime 5 s.
  On tile collision places sand (tile 53) into a free tile and disappears.
- Spawn: DESERT_DAY.

## Open questions

- Exact hit spread (±15% damage) and the "mouth" position.
- Head frame timing.
- Drawing the Antlion body in the client.
