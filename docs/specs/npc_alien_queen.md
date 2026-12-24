# Alien Queen

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::AlienQueen` (internal id 383), `Ai::FlyingShooter`
without collision.

## Characteristics (Terraria NPC 426, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Lunar Events (Vortex), Hardmode | high |
| AI | Fighter AI in the air + Alien Goop | high |
| Max Life | 1000 | high |
| Contact damage | 100 | high |
| Goop damage | 120 | high |
| Defense | 44 | high |
| KB resist | 70% | high |
| Hitbox | not published (60×60 in the project) | low |

No coins; banner. On death spawns 2–3 Alien Larva; chain
Larva → Hornet → Queen. Goop applies Distorted (50%, 6–12 s).

## AI

- Flies and hovers, shooting Alien Goop. Timings are not published.
- Expert/Master: stat scaling, 100% Distorted, shorter duration.

## Spawn

- Vortex Pillar zone: share 1/9, maximum 3.

## Texture

- `NPC_426`: sheet **66×1050**, **15 frames of 66×70** (1 column).

## Implementation in the project

- `Npc::alien_queen`: 60×60 (provisional), 1000 HP, damage 100, defense 44,
  KB resist 0.70, no collision.
- AI: `FlyingShooter` (shared with Nebula Floater), fires once per 1 s.
- Server: `ProjectileType::AlienGoop` (72) using `Projectile_581` (16×16),
  damage 120, 480 px/s. The Distorted debuff is not registered.
- Sprite: `NPC_426` (66×70, 15 frames).

## Limitations and open questions

- Hitbox and timings are not published; spawning of child Alien Larva/Hornet
  and Distorted are not implemented.
