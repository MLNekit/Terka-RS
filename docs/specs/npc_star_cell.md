# Star Cell

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::StarCell` and `NpcType::MiniStarCell` (internal ids
387/388), `Ai::FlyingShooter` and `Ai::Critter`.

## Stats (Terraria NPC 405/406, Classic)

| parameter | Star Cell (405) | Mini (406) |
|---|---|---|
| Max Life | 300 | 300 |
| Contact damage | 120 | 70 |
| Defense | 50 | 0 |
| KB resist | 70% | 60% |

No coins; banners. Immunities: Confused, Shimmering. No projectiles.

## AI

- Star Cell flies without gravity or collision, drifts slowly toward the player,
  speeds up when chasing.
- On death it splits into Mini Star Cells (the number depends on the number of living
  cells: 4 at 0–3, 3 at 4–6, 2 at 7–9, 1 at ≥10).
- The Mini is immobile and after a few seconds grows back into a Star Cell.

## Spawn

- Stardust Pillar zone: a 1/8 share, no limit.

## Texture

- `NPC_405`: **52×54**, 4 frames; `NPC_406`: **30×30**, 2 frames.

## Implementation in the project

- `Npc::star_cell`: 40×40 (provisional), 300 HP, damage 120, defense 50,
  KB resist 0.70, no collision, `Ai::FlyingShooter`.
- `Npc::mini_star_cell`: 20×20 (provisional), 300 HP, damage 70, KB resist 0.60,
  `Ai::Critter`.
- On Star Cell death the server spawns 2 Mini Star Cells (simplified formula).
- Sprites: `NPC_405` (52×54, 4), `NPC_406` (30×30, 2).

## Limitations and open questions

- The Mini growing back into a Star Cell is not implemented.
- Hitbox and exact timings are not published.
