# Lava Slime

Status: research (public wiki + 1.4.6.2 installation read-only).
Implementation: `Npc::lava_slime` on the shared `Ai::Slime`.

## Characteristics (Classic)

| property | value |
|---|---|
| Terraria NPC id | 59 |
| AI | Slime |
| Max Life | 50 |
| Contact damage | 15 |
| Defense | 10 |
| KB resist | 0% |
| Immunities | Poisoned, On Fire!, Hellfire, Bleeding, Hemorrhage |
| Lava immunity | yes, floats on it |
| Hitbox | not officially published (24×18 provisionally in the implementation) |

## Behavior

- Slime AI: two normal jumps (up to 3.56 tiles), then a high one (10.11), cooldown
  0.67 / 1.12 s.
- On death:
  - **Classic: leaves no lava.**
  - Expert/Master: leaves 19.6–58.4% of a lava tile (a liquid tile, not a projectile).
  - Skyblock threshold: 4/6/9 full tiles regardless of difficulty.
  - Remix: does not create lava.

## Spawn and drops

- The Underworld, any time, all difficulties. The depth of hell depends on the world
  size (~650/1000/1500 tiles from the surface).
- Drops: coins (1 silver 20 copper base), Gel does not drop, banner after 50 kills.

## Texture

- NPC_59, 32×52, 2 frames of 32×26 (1 column).

## Implementation

- `NpcType::LavaSlime = 132`, 24×18 provisional hitbox, 50 HP, damage 15,
  defense 10, `Ai::Slime`.
- NPC_59 sheet (2 frames), underground spawn table (Underworld is not modelled).
- Verified: `lava_slime_stats_match_the_original`; workspace tests and clippy
  are green.

## Limitations

- Leaving lava on death is not implemented: it exists only in
  Expert/Master (and Skyblock), while the difficulty modes in the project are not
  modelled yet; the Classic behavior (no lava) matches the current model.
- Lava immunity is not modelled (nor is lava damage in the game loop).
- Hitbox is not published.
