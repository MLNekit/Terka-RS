# Tesla Turret

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::TeslaTurret` (internal id 313), `Ai::TeslaTurret`.

## Stats (Terraria NPC 387, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Martian Madness, Hardmode | high |
| AI | Tesla Turret AI (stationary) | high |
| Max Life | 200 | high |
| Contact damage | 10 | high |
| Defense | 40 | high |
| KB resist | 100% (raw field 0) | high |
| Hitbox | 20×50 (secondary data) | medium |
| Debuff | none (Electrified from the bolt only) | high |
| Coins | none | high |

Drops: only the banner. Immunities: Poisoned, Hemorrhage, Confused,
Bleeding, Shimmering.

## Projectiles

- Electric Bolt, Projectile 435 (measured: **34×64**): damage 70, 2/3 chance
  to apply Electrified for 5 s.
- Speed, lifetime, and gravity are not published.

## AI

- Completely stationary; fires every 3 s.
- Taking damage sets the next attack to 1.5 s later.
- For the first 2 s after appearing it deploys: invulnerable, but it deals
  contact damage.
- Aiming is imprecise (spread grows as you get closer) — the exact formula
  is not published.
- Built by a Martian Engineer (up to 4 turrets per living engineer), does not spawn
  directly from the event. Does not count toward event progress.
- Expert/Master: health and damage scaling only.

## Texture

- `NPC_387`: sheet **32×104**, **2 frames 32×52** (1 column) — inferred from sizes.
- `Projectile_435`: **34×64**, Color.

## Implementation in the project

- `Npc::tesla_turret`: 20×50 (secondary data), 200 HP, damage 10,
  defense 40, KB resist 1.0.
- `Ai::TeslaTurret { attack_timer, deploy_timer, aiming }`: stationary,
  2 s deployment (invulnerability), shot every 3 s, a hit sets the timer to 1.5 s.
- Server: `ProjectileType::ElectricBolt` (69) as `Projectile_435`, damage 70,
  360 px/s (speed not published), Electrified 5 s with a 2/3 chance.
- Sprites: `NPC_387` (32×52, 2 frames), `Projectile_435` (34×64).
- Spawn: not in the event table (in vanilla it is built by an engineer); Hardmode flag
  in the registry.

## Limitations and open questions

- The spread formula is not published; in the project firing is exact.
- Martian Engineer and the turret-building mechanic are not implemented yet.
