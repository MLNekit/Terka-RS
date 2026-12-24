# Dreadnautilus

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Dreadnautilus` (internal id 270), `Ai::Dreadnautilus`.

## Characteristics (Terraria NPC 618, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Aquatic), Blood Moon, Hardmode | high |
| AI | Dreadnautilus AI (style 117) | high |
| Max Life | 7000 | high |
| Contact damage | 55 | high |
| Blood Nautilus Shot damage | 60 | high |
| Defense | 24 | high |
| KB resist | 100% | high |
| Hitbox | not published (120×100 in the implementation) | unconfirmed |
| Debuff | not specified | medium |
| Coins | 2G | high |

Drops: Chum Bucket 50%, Sanguine Staff 50% (100% in Expert),
Blood Moon Monolith 10%, Bloody Tear 50% (100% in Expert); banner
for 10 kills. Immune to Confused.

## AI

- Attack cycle: spray → dash → spray → summon (2,1,2,3, …).
- Dash: turn, charge 1.5 s (reflects projectiles during this time), dash 3 s,
  circling around the player.
- Spray: charge 1.5 s, then three quick sprays of Blood Nautilus Shot with
  recoil backwards.
- Summon: up to 3 Blood Tears, each spawns a Blood Squid; limit
  `2 + 3 × number of Dreadnautilus`.
- Flies away and disappears at dawn (4:30).
- Expert/Master: stats and guaranteed drops only.

## Projectiles

- **Blood Nautilus Shot** (Projectile 814): damage 60/100/150, 10×10,
  ignores blocks.
- **Blood Tears** (813): summon marker, 32×32, texture matches
  Blood Shot (811).

## Spawn

- Only by fishing during a Blood Moon (Hardmode): 1/6 chance of an enemy instead
  of a fish (1/3 with Chum Caster), then Dreadnautilus 1/10 among Hardmode enemies.
- There is no natural spawn in the tables: fishing is not modeled.

## Textures

- `NPC_618`: sheet **150×528**, **4 frames of 150×132** (1 column) — measured.
- `Projectile_814`: 72×72; `Projectile_811` and `813` are identical (72×72).

## Implementation in the project

- `Npc::dreadnautilus`: 120×100 (provisional), 7000 HP, damage 55, defense 24,
  KB resist 1.0.
- `Ai::Dreadnautilus { phase, timer, fired }`: phase cycle 0 charge (1.5 s,
  120 px/s) → 1 dash (1.0 s, 420 px/s) → 2 spray (1.5 s); in the spray phase
  the attack fires once.
- Projectile: `ProjectileType::BloodNautilusShot` (814) — fan of three, damage 60,
  300 px/s, hitbox 10×10, through blocks; during spray up to 3 Blood
  Squid are maintained.
- Spawn: fishing is not modeled, the NPC is available via `--spawn-npc`;
  Hardmode flag in the registry entry.
- Sprites: `NPC_618` (150×132, 4 frames), `Projectile_814` (72×72).

## Limitations and open questions

- Hitbox is not published.
- The attack sequence is simplified to a three-phase cycle.
- Reflecting projectiles while charging is not implemented.
- Fishing is not modeled.
- Exact projectile speeds are not published.
