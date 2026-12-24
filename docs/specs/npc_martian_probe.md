# Martian Probe

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::MartianProbe` (internal id 316), `Ai::MartianProbe`.

## Stats (Terraria NPC 399, Classic)

| property | value | confidence |
|---|---|---|
| Type | Flying Enemy, Hardmode (post-Golem), does not attack | high |
| AI | Martian Probe AI (aiStyle 80) | high |
| Max Life | 500 | high |
| Contact damage | 5 | high |
| Defense | 5 | high |
| KB resist | 100% | high |
| Hitbox | not published (project 30×30 provisional) | low |
| Debuff | not published | low |
| Coins/drops | not published | low |

Immunities: Poisoned, Bleeding/Hemorrhage, Confused, Shimmering.
No projectiles; the scanning beam is a visual effect.

## AI

- Flies with a light-green beam. On detecting the player the beam turns red,
  the probe gains pass-through-blocks and tries to fly upward.
- "Escape" is counted if it has survived 3 s after detection or reached the
  top of the world. It then disappears and triggers Martian Madness.
- Attacking it does not trigger detection; only direct scanning with the beam
  does.
- Expert/Master: health and damage scaling only.

## Spawn

- Above the surface in the outer two-thirds of the world, more often in Space;
  at most one at a time. Does not spawn during a boss, invasions, Lunar Events,
  etc. Effective NPC count = 0. Chances (secondary data): 1/100 before the
  event and 1/400 after it above the surface; in Space 1/8 and 1/30.
- The project does not hook up natural probe spawning: it can be created
  manually/via an event.

## Texture

- `NPC_399`: sheet **42×640**, **8 frames 42×80** (1 column; 4 green and 4 red
  detection states) — inferred from the visual sequence.

## Implementation in the project

- `Npc::martian_probe`: 30×30 (provisional), 500 HP, damage 5, defense 5,
  KB resist 1.0.
- `Ai::MartianProbe { escape_timer, detected }`: flies (`update_flying`);
  with the player within 800 px (50 tiles; radius not published) and line of
  sight, switches to escape: `no_collision`, ascent 240 px/s, a 3 s timer or
  the top of the world → `probe_escape`.
- `GameState::apply_probe_escapes` starts Martian Madness if the event is not
  already active; the probe disappears.
- Sprite: `NPC_399` (42×80, 8 frames).

## Limitations and open questions

- Exact radius/beam length, hitbox and timings are not published.
- Spawn chances and Space/outer-two-thirds conditions are not modeled.
