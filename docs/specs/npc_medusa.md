# Medusa and petrification (Stoned)

Status: research (wiki + 1.4.6.2 installation; some numbers are from the 1.4.5.6 reference,
marked). Implementation: `Npc::medusa`, `Ai::Medusa`, `BuffKind::Stoned`.

## Medusa (Terraria NPC 480)

| property | value |
|---|---|
| AI | Fighter AI (ground, walks/jumps) |
| Max Life | 400 (Classic) |
| Contact damage | 30 |
| Defense | 20 |
| KB resist | 85% |
| Immunities | Confused |
| Hitbox | 18×40 (from the 1.4.5.6 reference, not officially published) |
| Speed | 1.5 px/tick at full HP, up to 3.5 before death |

## Petrification

- Attack start: player strictly < 900 px, direct line of sight, Medusa on the ground and
  facing the player.
- Windup 20 ticks, then a gaze window of 180 ticks (240 at HP < 1/3).
- Application every tick of the window: player < 700 px, within ±45° of horizontal
  (or < 30 px), the player looks at Medusa, Medusa looks at the player, a line of
  sight exists.
- Debuff **Stoned** (buff id 156), duration `60 + remaining gaze` ticks
  (at HP < 1/3 `90 + remaining`), damage on application 20.
- Stoned blocks movement, jumping and item use, but gravity
  still applies; fall damage is increased.
- Cooldown after the gaze 300 ticks (240 at HP < 1/3), after a reset 180;
  a hit resets the attack.

## Spawn and drops

- Hardmode, Marble Cave in the Cavern layer; one natural Medusa at a time.
- Drops: Medusa Head 4%, Pocket Mirror 2.5% (5% Expert), Pizza 2%, coins.

## Texture

- NPC_480, 46×1550, 25 frames of 46×62.
- Frames: idle 0–7, air 8, walking 10–20, attack/gaze 21–24.

## Implementation

- `NpcType::Medusa = 133`, 18×40, 400 HP, damage 30, defense 20, KB resist 0.85.
- `Ai::Medusa { phase, timer, cooldown, gaze }` with phases Idle/Windup/Gaze:
  walking at a speed based on HP, windup 20 ticks, gaze window 3/4 s, check of
  distance and the ±45° cone with line of sight, cooldown 5 s, a hit resets it.
- `Npc::take_gaze() -> Option<f32>` returns the petrification duration; the server
  applies Stoned to the nearest player looking at Medusa and deals
  20 damage; in single-player the client does the same.
- `BuffKind::Stoned` (id 4) blocks player input.
- NPC_480 sheet (25 frames), underground spawn table (Marble Cave is not modelled).
- Verified: `medusa_petrifies_a_target_in_front` (the gaze is applied,
  duration 1–4 s), `stoned_blocks_movement`; workspace tests and clippy are green.

## Limitations

- The player's gaze angle is approximated by their facing direction (the original takes into account
  the mouse look direction).
- Fall damage under Stoned is not increased; the visual "stone" look of the player
  is not implemented.
- Exact timings and the hitbox from version 1.4.5.6 have not been checked against 1.4.6.2.
