# Giant Shelly

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::GiantShelly` / `GiantShellyOrange` (internal ids
150/151), `Ai::GiantShelly { phase }` using the shared `TortoisePhase` types.

## Identification

| variant | Terraria NPC id | texture |
|---|---|---|
| purple (primary) | 496 | `NPC_496` |
| orange | 497 | `NPC_497` |

Identical stats, only the palette differs. AI: Tortoise AI (aiStyle 39).

## Stats (Classic)

| property | value | confidence |
|---|---|---|
| Max Life | 50 | high |
| Contact damage | 16 (24 while rolling) | high |
| Defense | 12 (24 while rolling) | high |
| KB resist | 25% | high |
| Immunities | Confused | high |
| Debuff | none | high |
| Hitbox | not published (40×30 in implementation from the frame) | unconfirmed |
| Coins | 1S 20C | medium |

Drops: Rally 6.5%, Potato Chips 1.33%, Depth Meter 1.25%, Compass 1.23%.

## AI

- Crawls slowly along the ground (gravity and collision, does not fall
  through platforms).
- On cooldown it curls up: **1 s** retract → **1.5 s** rolling toward the
  player → **1 s** emerging from the shell. While rolling, defense and
  contact damage are doubled.
- Default cooldown 6.67 s; 2.22 s at distance >12.5 tiles with line of sight;
  1.33 s at >37.5 tiles.
- Any damage cancels the roll and resets the cooldown.
- Roll direction is fixed at the moment of retracting based on the player's
  position.
- No projectiles.

## Spawn

- Cavern (underground layer), pre-Hardmode; no events.
- The world picks only two types of the trio Crawdad / Giant Shelly /
  Salamander — the third does not spawn.
- Spawn weight is not published.

## Texture

- `NPC_496`/`NPC_497`: sheets **40×360**, **12 frames of 40×30** (1 column).
- Frames 0–3 — walk cycle, 5–10 — spinning in the shell, 4 and 11 —
  transitional (hypothesis). Usable area up to x=0..37.

## Project implementation

- `Npc::giant_shelly`: 40×30, 50 HP, damage 16, defense 12, KB resist 0.25.
- `Ai::GiantShelly { phase }`: cycle Walk → Retract (1 s) → Charge (1.5 s) →
  Recover (1 s) with cooldowns 6.67/2.22/1.33; in Charge defense 24 and
  damage 24, otherwise 12/16. Damage cancels the roll.
- `frame_override` returns frames 5–10 during the roll; walking is animated
  with the 0–3 cycle.
- Spawn: both variants added to the underground roster (trio exclusivity is
  not modeled).
- Sprites: `NPC_496`/`NPC_497`, frame 40×30, 12 frames.

## Limitations and open questions

- Walking and rolling speeds, acceleration/deceleration and frame timings are
  not documented (partly hypotheses).
- Hitbox is not published.
- The semantics of frames 4–11 is partly derived from silhouettes.
- The coin mechanic in the infobox is ambiguous; spawn exclusivity is not
  modeled.
