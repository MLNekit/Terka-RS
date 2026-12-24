# Deadly Sphere

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::DeadlySphere` (internal id 234), `Ai::DeadlySphere`.

## Stats (Terraria NPC 467, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Solar Eclipse, Hardmode | high |
| AI | flying AI with approach and dash phases (aiStyle 85) | medium |
| Max Life | 350 | high |
| Contact damage | 100 | high |
| Defense | 80 | high |
| KB resist | 30% | high |
| Hitbox | not published (implementation uses 34×34) | unconfirmed |
| Debuff | none applied | medium |
| Coins | 9S | high |

Drops: Deadly Sphere Staff 3.33%, banner (25 kills).

## AI

- Flies without gravity.
- Approach phase: moves toward the player, **passing through blocks**.
- Dash phase: when close it accelerates and performs a fast dash at the player;
  in this phase it does not pass through blocks and tries to stay above the player.
- Exact timings, acceleration, speed and detection radius are not published.
- Does not fire projectiles (spikes are part of the animation).

## Spawn

- Solar Eclipse, surface, Hardmode, after Plantera.
- Spawn weight and instance limit are not published.

## Texture

- `NPC_467`: sheet **46×598**, **13 frames 46×46** (1 column) — measured by
  decoding `NPC_467.xnb` as `46x598 frames=13`.
- 2×2 pixel duplication (logical frame 23×23) — verified on the first
  frame.
- Splitting frames into the used form and the second form (7 + 6) is unconfirmed.

## Implementation in the project

- `Npc::deadly_sphere`: 34×34, 350 HP, damage 100, defense 80, KB resist 0.30,
  `no_collision` by default.
- `Ai::DeadlySphere { timer, dashing }`:
  - approach: smoothly pulls toward the target at 100 px/s, through blocks;
  - dash: at distance <150 px accelerates to 400 px/s for 0.5 s with
    tile collision, then a 1.5 s pause;
  - `no_collision` is set according to the phase.
- Spawn: added to `SOLAR_ECLIPSE`, `requires_hardmode(DeadlySphere)` = true.
- Sprite: `NPC_467`, frame 46×46, 13 frames.

## Limitations and open questions

- Hitbox is not published.
- AI constants (approach speed, dash acceleration, interval, detection
  radius) are unconfirmed — project values are used.
- Speed and order of the 13-frame animation are unconfirmed.
- Spawn weight and instance limit are not published.
