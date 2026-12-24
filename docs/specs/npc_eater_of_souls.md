# Eater of Souls

Status: research (public wiki + 1.4.6.2 installation, read-only).
Implementation: `Npc::eater_of_souls` with flying AI.

## Characteristics (Classic)

| property | value |
|---|---|
| Terraria NPC id | 6 (variants −11 Little Eater, −12 Big Eater) |
| AI | Flying AI (style 5) |
| Max HP | 40 |
| Contact damage | 22 |
| Defense | 8 |
| KB resist | 50% |
| Immunities | Confused |
| Hitbox | 30×30 |
| Gravity | no |
| Block collision | yes (does not pass through blocks) |

## AI

- Flies toward the player, circles around and lunges for a contact attack.
- Maximum speed 4.0 (≈240 px/s) and acceleration 0.02/tick (0.035 in Expert) —
  from an open AI reconstruction, not officially published.
- Variants: Little Eater (34 HP, 0.85 scale), Big Eater (46 HP, 1.15).
- Crimera (the Crimson analogue, NPC 173) behaves the same, differing in biome and drops.

## Spawn and drops

- The Corruption, including Underground Corruption; any time of day; Ebonstone
  and Corrupt grass.
- Drops: coins, Rotten Chunk 33.33%, Burger 1%, Ancient Shadow (one of three
  items at 0.19% each), Tentacle Spike 0.19%, Monster Meat 0.07%, banner.

## Texture

- NPC_6, 42×160, 2 frames of 42×80 (vertical strip; content 42×78).
- Both frames are the flight animation; there are no separate idle/attack frames.
- Variants −11/−12 use the same file with scaling.

## Implementation

- `NpcType::EaterOfSouls = 109` (internal space), 30×30, 40 HP,
  damage 22, defense 8, KB resist 0.5, no gravity, normal collision,
  `Ai::Flying` (direct chase).
- NPC_6 sheet (2 frames), underground spawn table (Corruption as a biome is
  not modelled).
- Verified: `the_eater_of_souls_chases_but_cannot_pass_walls` (flies toward the target
  but stops at a wall); workspace tests and clippy are green.

## Limitations

- Circling/lunging and exact accelerations are not implemented (the numbers are not official).
- The Little/Big Eater variants and Crimera are not added.
