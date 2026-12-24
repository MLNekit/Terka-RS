# Brain Scrambler

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::BrainScrambler` (internal id 318), reused
`Ai::ScutlixGunner` in on-foot mode (`mounted: false`).

## Characteristics (Terraria NPC 381, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Martian Madness, Hardmode | high |
| AI | Fighter AI + bolt that scrambles controls | high |
| Max Life | 350 | high |
| Contact damage | 50 | high |
| Bolt damage | 48 | high |
| Defense | 25 | high |
| KB resist | 65% | high |
| Hitbox | 18×40 (secondary data) | medium |
| Debuff | Confused only from the bolt (60%, 5 s) | high |
| Coins | 10S | high |

Drops: Martian Conduit Plating 8–20 (12.5%), Laser Drill / Anti-Gravity
Hook / Charged Blaster Cannon 0.13% each, Martian Costume (3 parts at 0.5% each),
banner. Immunity to Confused and Shimmering.

## Projectiles

- Brain Scrambling Bolt, Projectile 436 (measured: **26×56**), damage 48,
  60% chance to inflict Confused for 5 s, no more than once per 0.67 s.
- Speed and lifetime are not published.

## AI

- Fighter AI: walks/jumps toward the player and fires a bolt no more than once per 0.67 s.
- No phases. Expert/Master: only scaling of stats and durations.
- Firing conditions (line of sight, distance) are not published.

## Spawn

- Only Martian Madness: 176/1575 (groups A and C) or 4/35 (B and D).

## Texture

- `NPC_381`: sheet **40×432**, **9 frames 40×48** (1 column; the boundaries
  were checked against empty rows).

## Implementation in the project

- `Npc::brain_scrambler`: 18×40 (secondary data), 350 HP, damage 50,
  defense 25, KB resist 0.65.
- AI: `Ai::ScutlixGunner { mounted: false }` — on-foot fighter with a bolt once
  per 0.67 s.
- Server: `ProjectileType::BrainScramblingBolt` (70) using `Projectile_436`,
  damage 48, 360 px/s (speed is not published), Confused 5 s with 3/5 chance.
- Sprite: `NPC_381` (40×48, 9 frames).
- Spawn: `MARTIAN_MADNESS_ENEMIES` (9 entries), Hardmode flag.

## Limitations and open questions

- Hitbox, bolt speed and firing conditions are not published.
