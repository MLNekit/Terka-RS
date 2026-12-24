# Magma Snail

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::MagmaSnail` (internal id 380), shared `Ai::Critter`.

## Characteristics (Terraria NPC 655, Classic)

| property | value | confidence |
|---|---|---|
| Type | Critter, The Underworld | high |
| AI | Snail AI | high |
| Max Life | 5 | high |
| Damage | 0 | high |
| Defense | 0 | high |
| KB resist | 0% | high |

Can be caught only with the Lavaproof/Golden Bug Net; bait power 35 (allows fishing
in lava); Magma Snail Cage (Terrarium + snail); sells for 50S.

## Spawn

- Underworld; when shaking an Ash tree. Effective NPC count 0.5.
  Exact weights are not published.

## Texture

- `NPC_655`: sheet **42×144**, **6 frames 42×24** (1 column).

## Implementation in the project

- `Npc::magma_snail`: 20×14 (provisional), 5 HP, damage 0, defense 0,
  `Ai::Critter`.
- Sprite: `NPC_655` (42×24, 6 frames).

## Limitations and open questions

- Catching, the cage and the bait are not implemented.
