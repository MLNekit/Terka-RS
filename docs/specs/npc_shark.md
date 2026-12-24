# Shark

Status: research (public wiki + install 1.4.6.2 read-only).
Implementation: `Npc::shark` on the shared `Ai::Swimmer`.

## Stats (Classic)

| property | value |
|---|---|
| Terraria NPC id | 65 |
| AI | Swimming AI (type 16) |
| Max Life | 300 |
| Contact damage | 40 |
| Defense | 2 |
| KB resist | 30% |
| Immunities | Confused |
| Hitbox | not published (100×36 provisional in the implementation) |

## AI

- Swims, chases the player only when he is submerged in at least 1 tile of water.
- Dash toward the player: "can move faster than most players", exact speed
  not published.
- Out of water it does not die and is less dangerous; there is no flop behavior.
- In Hardmode an Orca (NPC 692) spawns nearby.

## Spawn and drops

- Ocean: only within 250 tiles of the map edge (or a statue).
- Drops: coins, Shark Fin 95%, Diving Helmet 5% (a group: always one of
  the two), Shark Kite 4% when windy, Shrimp Po' Boy 2%, banner.

## Texture

- NPC_65, 120×192, 4 frames of 120×48 (1 column).
- Face to the left; animation timing is not confirmed.

## Implementation

- `NpcType::Shark = 129`, hitbox 100×36 (preliminary), 300 HP, damage 40,
  defense 2, KB resist 0.30, `Ai::Swimmer`.
- Swim speed 150 px/s versus 90 px/s for other swimmers ("faster than the player",
  the exact number is not confirmed).
- Sheet NPC_65 (4 frames), underground spawn table (Ocean as a biome is not
  modeled).
- Verified: `the_shark_swims_faster_than_a_piranha` (in the same time
  the shark swims farther), stats; workspace tests and clippy are green.

## Limitations

- The exact hitbox, Swimming AI numbers, frame timing and minimum water depth
  are not confirmed.
- Orca is implemented: `docs/specs/npc_orca.md`.
