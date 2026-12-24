# Lamia

Status: research (public wiki + 1.4.6.2 install + behavior reference).
Implementation: `NpcType::LamiaLight` / `LamiaDark` (internal ids 159/160),
`Ai::Lamia { jump_timer }`.

## Variants

| variant | Terraria NPC id | biome |
|---|---|---|
| Lamia Light | 528 | Underground Desert (normal or Hallow) |
| Lamia Dark | 529 | Underground Desert (Corruption or Crimson) |

Stats, hitbox, AI and sounds are identical; they differ in palette, biome and the
mask in the drop table.

## Stats (Classic)

| property | value | confidence |
|---|---|---|
| AI | Fighter AI (aiStyle 3) | high |
| Max Life | 350 | high |
| Contact damage | 52 | high |
| Defense | 28 | high |
| KB resist | 65% | high |
| Hitbox | 24×44 | high (reference) |
| Immunities | Shimmering | high |
| Debuff | none | high |
| Coins | 6S | high |

Drops: Sun Mask 4% (528) / Moon Mask 4% (529); one of Lamia Mask /
Wraps / Tail 2.5% (0.83% each); Snake Band 2.5%.

## AI

- Ground fighter: walks toward the player, turns at walls, jumps over
  obstacles. No dashes or special attacks.
- Speed 3 px/tick (180 px/s), acceleration 0.07 px/tick² (252 px/s²),
  gravity 0.3 px/tick², max fall speed 10 px/tick.
- Jump height depends on the obstacle (6/7/8 px/tick), a jump into a pit
  and an Expert jump toward a player above.
- **Does not open doors** (neither doors nor tall gates): bumps into them and jumps.
- No separate attack timer; no projectiles.

## Spawn

- Hardmode required; Underground Desert; Sandstorm not required.
- Hardmode branch 4/5, weight 1 out of 5; Light in normal/Hallow, Dark in
  Corruption/Crimson. No per-species cap.

## Textures

- `NPC_528`/`NPC_529`: sheets **50×558**, **9 frames of 50×62** (1 column).
- Usable area x=4..47; frame 0 — idle, 1–7 — walking, 8 — air/jump.
- The sprite (50×62) is wider and taller than the hitbox (24×44); the exact draw offset
  has not been verified.

## Project implementation

- `Npc::lamia`: 24×44, 350 HP, damage 52, defense 28, KB resist 0.65.
- `Ai::Lamia { jump_timer }`: its own `update_lamia` — fighter walking
  at 180 px/s with 252 px/s² acceleration, jumping over obstacles,
  **no door logic**.
- Spawn: both variants in the underground roster (Underground Desert and Hardmode
  are not modeled).
- Sprites: `NPC_528`/`NPC_529`, 50×62 frame; idle animation 0, walking 1–7,
  air 8 (added `Anim::walking`).

## Limitations and open questions

- The project's shared gravity (1500 px/s²) is used instead of 0.3 px/tick²
  (1080 px/s²), and the jump constants are the shared skeleton ones; this diverges
  from the original.
- The exact sprite offset relative to the hitbox has not been verified.
- Palette differences between variants were not measured pixel-by-pixel in the client.
