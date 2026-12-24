# Antlion Swarmer

Status: research (public wiki + install 1.4.6.2).
Implementation: `NpcType::AntlionSwarmer` / `GiantAntlionSwarmer` (internal ids
188/189), shared `Ai::Flying`.

## Variants

| variant | Terraria NPC id | HP | damage | def | KB | sheet |
|---|---|---|---|---|---|---|
| Antlion Swarmer | 581 | 60 | 29 | 8 | 50% | `NPC_581`, 100×378, 9 frames 100×42 |
| Giant Antlion Swarmer | 509 | 90 | 34 | 12 | 70% | `NPC_509`, 138×522, 9 frames 138×58 |

Both: Flying Enemy, Flying Fish AI (aiStyle 44), same drops
(Antlion Mandible 33.3%, Banana Split 2%, Mandible Blade 2%).
509 is the original variant, 581 was added in 1.4.0.1.

## AI

- Free flight without gravity, flies straight at the player.
- Contact attack; no projectiles.
- At max speed — a visual afterimage (not damage).
- Exact acceleration/max speed/oscillation are not published.
- Whether it passes through blocks is not confirmed (the implementation uses normal collision).

## Spawn

- Underground Desert (normal), surface desert during a Sandstorm.
- Pre-Hardmode (stats scale in Hardmode).
- Weights and limits are not published; on the surface it requires natural desert walls.

## Textures

- 581: sheet 100×378, frame 100×42; 509: sheet 138×522, frame 138×58.
- 9 frames: a wing-flap cycle (alternating tall and wide silhouettes).
- The sprite is not centered: the content is pressed against the right edge.

## Implementation in the project

- `Npc::antlion_swarmer`: 70×36, 60 HP, damage 29, defense 8, KB resist 0.50.
- `Npc::giant_antlion_swarmer`: 100×52, 90 HP, damage 34, defense 12, KB 0.70.
  Hitboxes follow the visible content (the original ones are not published).
- AI: shared `Ai::Flying` (target pursuit, 80 px/s).
- Spawn: both variants in the underground roster (biomes and Sandstorm are not modeled).
- Sprites: `NPC_581`/`NPC_509`, 9 frames, flight cycle.

## Limitations and open questions

- Hitboxes are not published.
- AI 44 constants are not confirmed; the shared `Ai::Flying` speed is used.
- Immunities, spawn weights and frame semantics are not confirmed.
- The afterimage at max speed is not reproduced.
