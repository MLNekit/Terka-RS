# Goblin Warlock and Shadowflame Apparition

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::GoblinWarlock` (internal id 263),
`NpcType::ShadowflameApparition` (264), `Ai::GoblinWarlock` and the shared
`Ai::DungeonSpirit`.

## Stats (Terraria NPC 471/472, Classic)

Goblin Warlock (internal name `GoblinSummoner`):

| property | value | confidence |
|---|---|---|
| Type | Goblin, Goblin Army, Hardmode | high |
| AI | Fighter AI + flight/summoning | high |
| Max Life | 2000 | high |
| Contact damage | 80 | high |
| Defense | 26 | high |
| KB resist | 85% | high |
| Hitbox | not published (18×40 in the implementation) | unconfirmed |
| Debuff | none | medium |
| Coins | 50S | medium |

Drops: Shadowflame Bow, Hex Doll, and Knife 16.7% each (33.3% in Expert), banner
(25 kills instead of 50). Immunities: Confused, Shadowflame.

Shadowflame Apparition (NPC 472): 180 HP, damage 50, defense 18, KB resist 100%,
Ancient Vision AI, passes through blocks, rams the player; killing it does not
count toward the event.

## Projectiles and summons

- **Chaos Ball** (NPC projectile, Spell AI): damage 20, 1 HP, 31 mph, passes
  through blocks, destroyed by any weapon. The exact NPC id for the Warlock
  version is not published (presumably 30).
- The Warlock summons a **Shadowflame Apparition**.

## AI

- Starts by behaving like Fighter AI; when approaching the player it summons an
  Apparition above itself, flies above the player, then dashes and slowly
  glides "rectangularly" toward the ground; passes through blocks.
- While hovering it fires Chaos Ball roughly once every 0.5 s.
- Expert/Master: stats scaling only.

## Spawn

- Goblin Army, Hardmode, no more than one Warlock at a time; a 1/30 chance
  in the spawn group.
- The Apparition does not spawn naturally (summon only).

## Textures

- `NPC_471`: sheet **44×1120**, **20 frames 44×56** (1 column).
- `NPC_472`: sheet **52×252**, **6 frames 52×42** (1 column).
- Chaos Ball: `NPC_30`, 16×16.

## Implementation in the project

- Goblin Warlock: 18×40 (provisional), 2000 HP, damage 80, defense 26,
  KB resist 0.85, `no_collision`; `Ai::GoblinWarlock { attack_timer }` —
  hovers 120 px above the player at 120 px/s and fires once every 0.5 s.
- Chaos Ball: hazard `ProjectileType::ChaosBall`, damage 20, 372 px/s.
- Summon: when the Warlock attacks, the server spawns one Apparition if none is
  alive.
- Apparition: 24×40 (provisional), 180 HP, damage 50, defense 18, KB resist 1.0,
  `no_collision`; reuses `Ai::DungeonSpirit` (inertial
  chase through blocks).
- Spawn: the Warlock is added to `GOBLIN_ENEMIES`, Hardmode flag in the registry entry.
  Along the way the invasion spawn path was fixed: it picked an enemy without a
  Hardmode filter, which let the Warlock appear before Hardmode (caught by the test
  `invasion_spawns_goblins`).
- Sprites: `NPC_471` (44×56, 20 frames), `NPC_472` (52×42, 6 frames).

## Limitations and open questions

- Exact timings, speeds, and dash trajectory are not published.
- The exact Chaos Ball id is not published.
- The "one Warlock at a time" limit is not implemented.
- Frame animation semantics are unconfirmed.
