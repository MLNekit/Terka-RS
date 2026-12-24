# Meteor Head

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::MeteorHead` (internal id 165), `Ai::Flying` with
`no_collision`.

## Stats (Terraria NPC 23, Classic)

| property | value | confidence |
|---|---|---|
| Type | Flying Enemy | high |
| AI | Flying AI (style 5) | high |
| Max Life | 26 | high |
| Contact damage | 40 | high |
| Defense | 6 | high |
| KB resist | 60% | high |
| Hitbox | ~22×22 (datamine, not officially published) | low |
| Immunities | Poisoned, Hemorrhage, On Fire!, Hellfire, Bleeding, Confused | high |
| Debuff | On Fire!, 33% chance, 7 s | high |
| Coins | 80C | medium |
| Drops | Meteorite 2%, The Sea of Silence 1% | high |

## AI

- Flies, ignores gravity, **passes through solid blocks**.
- Homes in on the player and drifts slowly toward them; its face is turned toward the target.
- Acceleration, max speed and timings are **not published**.
- No projectiles; contact attack. Visual fire trail (Dust 25);
  trail damage is unconfirmed.

## Spawn

- Meteorite biome (≥75 Meteorite blocks), any depth.
- Pre-Hardmode enemy, continues to spawn in Hardmode.
- Meteor Head overrides the biome's other spawns except Ocean.
- Spawn rate and max spawns depend on layer (e.g., Cavern: 1/96, max 9
  in pre-Hardmode).

## Texture

- `NPC_23`: sheet **26×56**, **2 frames of 26×28** (1 column).
- Two-frame flame animation: 48 of 728 px differ, all in the upper
  "fiery" part; the body is identical. Period is unknown.

## Project implementation

- `Npc::meteor_head`: 22×22, 26 HP, damage 40, defense 6, KB resist 0.60,
  `no_collision = true`, AI — shared `Ai::Flying` (target pursuit).
- Contact On Fire!: 1/3 chance for 7 s (deterministic `SplitMix64`).
- Spawn: added to the underground roster (the meteorite biome is not modeled).
- Sprite: `NPC_23`, 26×28 frame, flicker between frames 0–1.

## Limitations and open questions

- The 22×22 hitbox from a third-party datamine is unconfirmed.
- Flight speeds/acceleration are unknown; the shared `Ai::Flying` speed
  (80 px/s) is used.
- Fire trail is not implemented (only the contact debuff).
- Meteorite biome, spawn rate and caps are not modeled.
- The two-frame animation period is unconfirmed.
