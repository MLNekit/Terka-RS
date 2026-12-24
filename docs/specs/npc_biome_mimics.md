# Biome Mimics (Corrupt, Crimson, Hallowed, Jungle)

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::CorruptMimic` (id 418), `CrimsonMimic` (417),
`HallowedMimic` (416), `JungleMimic` (419) — all on the shared `Ai::Mimic`.

## Characteristics (Terraria NPC 473–476, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (not a boss), Hardmode, underground biome | high |
| AI | Biome Mimic AI (jumps, dashes, pound, closing) | high |
| Max Life | 3500 | high |
| Contact damage | 90 | high |
| Defense | 34 | high |
| KB resist | 90% | high |
| Hitbox | not published (28×44 in the project) | low |
| Debuff | none | medium |
| Coins | 3G | high |

Immunities: Poisoned, Hemorrhage, On Fire!, Hellfire, Bleeding, Confused.
Drops: always one of five items (20% each), Greater Healing/Mana Potion
(100%), Eater Of Life 0.5%, banner (except Jungle Mimic).

## AI

- Disguises itself as a chest, activates on damage or within 5 tiles of the player.
- Cycle: three jumps → one of the maneuvers (triple dash / closing with
  invulnerability and projectile reflection in Expert / pound through blocks) →
  repeat; while chasing, speed is slightly above 51 mph.
- Exact timings are not published.
- Jungle Mimic additionally throws 10 blocks ("stuff cannon").

## Spawn

- Hardmode, below the surface: Mimic chance ≈1/75 (1/50 on Celebration Mk10),
  then 50% for a suitable biome with priority Corrupt → Crimson → Hallowed →
  Jungle; no more than one of each type. Jungle Mimic — only
  Celebration Mk10.

## Textures

- `NPC_473/474/475/476`: sheets **60×840**, of **14 frames 60×60**.

## Implementation in the project

- All four: 28×44 (provisional/secondary data), 3500 HP, damage 90,
  defense 34, KB resist 0.90, `Ai::Mimic`.
- Sprites: `NPC_473`, `NPC_474`, `NPC_475`, `NPC_476` (60×60, 14 frames).
- Spawn: biome conditions are not modelled; Hardmode flags in the registry.

## Limitations and open questions

- The dash/pound/closing phases and projectile reflection are not modelled
  (shared Mimic AI).
- Hitbox and timings are not published; the Jungle Mimic "stuff cannon" is not implemented.
