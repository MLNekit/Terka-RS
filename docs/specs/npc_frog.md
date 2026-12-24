# Frog

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Frog` (internal id 365), shared `Ai::Critter`.

## Stats (Terraria NPC 361, Classic)

| property | value | confidence |
|---|---|---|
| Type | Critter, Jungle | high |
| AI | Passive AI (jumps, swims) | high |
| Max Life | 5 | high |
| Damage | 0 | high |
| Defense | 0 | high |
| KB resist | 0% | high |

Variants: Gold Frog (445, 1/400), Mystic Frog (687, 1/30).
Caught with Bug Net; cage Frog Cage; not used as bait.

## Spawn

- Jungle at any time (×3 chance at night); more common in a town on Jungle grass.
  Does not spawn in water, although it swims.

## Texture

- `NPC_361`: sheet **26×286**, **13 frames 26×22** (by alpha channel).

## Implementation in the project

- `Npc::frog`: 20×16 (provisional), 5 HP, damage 0, defense 0.
- AI: shared `Ai::Critter`.
- Sprite: `NPC_361` (26×22, 13 frames).

## Limitations and open questions

- Spawning, catching and variants are not implemented; swimming is not modeled.
