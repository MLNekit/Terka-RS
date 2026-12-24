# Evolution Beast

Status: research (public wiki + install 1.4.6.2).
Implementation: `NpcType::EvolutionBeast` (internal id 401), shared `Ai::SkeletonArcher`.

## Stats (Terraria NPC 423, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Lunar Events (Nebula), Hardmode | high |
| AI | Unicorn AI (ramming) + Nebula Sphere | high |
| Max Life | 850 | high |
| Contact damage | 90 | high |
| Sphere damage | 100 | high |
| Defense | 46 | high |
| KB resist | 80% | high |
| Hitbox | 50×44 (secondary data) | medium |

No coins; banner only. Debuff is not documented.

## AI

- Ramming run along the ground (like Unicorn/Wolf) and periodic firing of
  the Nebula Sphere.
- Nebula Sphere (Projectile 575): a slow homing sphere,
  passes through blocks, is not destroyed by attacks, lives for a few seconds,
  and deals damage multiple times.
- Timings and homing are not published.
- Expert/Master: stat scaling only.

## Spawn

- Nebula Pillar zone: 3/11 chance, maximum 3.

## Texture

- `NPC_423`: sheet **68×648**, **12 frames of 68×54** (verified by the alpha channel:
  12 bands with a step of 54).
- `Projectile_575`: **36×144** (4 frames of 36×36).

## Implementation in the project

- `Npc::evolution_beast`: 50×44 (secondary data), 850 HP, damage 90,
  defense 46, KB resist 0.80.
- AI: `Ai::SkeletonArcher`; the Unicorn AI ramming is not modeled.
- Server: `ProjectileType::NebulaSphere` (76) using `Projectile_575`, damage 100,
  300 px/s; homing is not implemented (a regular hazard).
- Sprite: `NPC_423` (68×54, 12 frames).

## Limitations and open questions

- The hitbox is not officially published; sphere homing is not implemented.
