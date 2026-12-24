# Hellbat

Status: research (public wiki + 1.4.6.2 installation + 1.4.6.2 reference).
Implementation: `NpcType::Hellbat` (internal id 217), shared `Ai::Bat`.

## Stats (Terraria NPC 60, Classic)

| property | value | confidence |
|---|---|---|
| Type | Flying Enemy, The Underworld | high |
| AI | Bat AI (type 14) | high |
| Max Life | 46 | high |
| Contact damage | 35 | high |
| Defense | 8 | high |
| KB resist | 20% | high |
| Hitbox | 22×18 | high (reference) |
| Draw scale | 1.1 | high |
| Immunities | On Fire!, Hellfire; immune to lava | high |
| Debuff | none | high |
| Coins | 1S 20C | high |
| npcSlots | 0.5 | high |

Drops: Magma Stone 0.67%, Bat Bat 0.33%, banner.

## AI

- Bat AI: erratic flight toward the nearest player without gravity,
  tile collision, bounce off walls (`vx = oldVx × −0.5`, minimum 2 px/tick)
  and off the floor/ceiling (`vy × −0.5`, minimum 1).
- "Chaotic" phase after ~200 ticks, reset on line of sight or by timer.
- In liquid, constant upward rise with damping.
- No projectiles; visual fire trail (Torch dust).

## Spawn

- The Underworld (below `maxTilesY − 190`), any time, Hardmode not required.
- Branch fallback enemy: ~45% of attempts before Hardmode, ~9% after a
  mechanical boss (Lava Bat appears).

## Texture

- `NPC_60`: sheet **44×160**, **5 frames of 44×32** (1 column).
- Frames 0–3 are used (6 ticks per frame); frame 4 is unused.
- Silhouette/alpha matches Cave Bat, only the palette differs.

## Project implementation

- `Npc::hellbat`: 22×18, 46 HP, damage 35, defense 8, KB resist 0.20.
- AI: shared `Ai::Bat { timer }`.
- Spawn: underground roster (Underworld is not modeled).
- Sprite: `NPC_60`, frame 44×32, cycle 0–3.

## Limitations and open questions

- Exact Bat AI speeds for bats are derived from the reference and not measured
  in game.
- The exact hitbox offset relative to the frame was not measured.
- The meaning of the additional coin values on the wiki is unclear.
- Banner chance and frame semantics are unconfirmed.
