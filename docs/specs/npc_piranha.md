# Piranha

Status: research (public wiki + install 1.4.6.2 read-only).
Implementation: `Npc::piranha`, `Ai::Swimmer`.

## Stats (Classic)

| property | value |
|---|---|
| Terraria NPC id | 58 |
| AI | Swimming AI |
| Max Life | 30 |
| Contact damage | 25 |
| Defense | 2 |
| KB resist | 0% |
| Immunities | Confused |

## Behavior

- Swims horizontally in water with a tail zigzag, turns around at a wall.
- Chases the player only when the player is in water.
- Out of water it "flops" while remaining dangerous; there is no death from lack of water in the sources.
- The speed and acceleration of Swimming AI are not publicly described.
- In Hardmode ~2/3 of spawns are replaced by Angler Fish.

## Spawn and drops

- Cavern, Jungle, Underground Jungle; water bodies; any time of day.
- Drops: coins, Compass 1.33%, Robot Hat 0.4%, Hook 3.3%, banner.

## Texture

- NPC_58, 38×168, 6 frames of 38×28 (1 column).
- All frames differ; the sprite is drawn facing left.
- The hitbox is not published.

## Implementation

- `NpcType::Piranha = 116`, 28×22 (preliminary hitbox), 30 HP,
  damage 25, defense 2, `Ai::Swimmer`.
- `Ai::Swimmer`: in water it moves toward the target at 90 px/s plus a Y zigzag
  (speed not documented); out of water it applies gravity and bounces
  on the floor.
- Water check: the tile at the NPC's center with `liquid > 0` and water.
- Sheet NPC_58 (6 frames), underground spawn table (water bodies are not modeled).
- Verified: `the_piranha_swims_in_water_and_falls_on_land` (falls without water,
  swims sideways in a flooded world while holding depth); workspace tests and clippy
  are green.

## Limitations

- The exact water check in the original (liquid level above the hitbox) is not confirmed.
- The hitbox and speed are not published; texture scaling (2×2 pixel duplication) is not accounted for.
