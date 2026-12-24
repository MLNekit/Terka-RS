# Pinky

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Pinky` (internal id 442), shared `Ai::Slime`.

## Characteristics (Terraria NPC "−4", Classic)

| property | value | confidence |
|---|---|---|
| Type | Slime, Forest/Underground/Cavern/Jungle/Slime Rain | high |
| AI | Slime AI | high |
| Max Life | 150 | high |
| Contact damage | 5 | high |
| Defense | 5 | high |
| KB resist | −40% | high |
| Hitbox | 14×10 (secondary data), scale 0.6 | medium |

Coins 1G. Drops: Pink Gel 25–50 (100%, the only source),
Slime Staff 1%, banner. Immunities: Bleeding, Hemorrhage, Poisoned.

## Spawn

- Replaces regular slimes with a 1/180 chance; can hang from a Windy Balloon.
  The banner/Bestiary require 25 kills.

## Texture

- No separate texture: base type 1 (the same sheet as the Blue Slime,
  `NPC_1` 32×26 × 2); the pink color is set by a runtime tint.

## Implementation in the project

- `Npc::pinky`: 14×10 (secondary data), 150 HP, damage 5, defense 5,
  KB resist −0.40, `Ai::Slime`.
- Sprite: `NPC_1` (shared slime sheet); the pink tint is not implemented.

## Limitations and open questions

- The exact tint, jump timings and spawn weights are not published.
