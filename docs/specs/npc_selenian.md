# Selenian

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Selenian` (internal id 390), shared `Ai::Skeleton`.

## Characteristics (Terraria NPC 419, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Lunar Events (Solar), Hardmode | high |
| AI | Fighter AI + spinning lunge | high |
| Max Life | 800 | high |
| Contact damage | 90 | high |
| Defense | 30 | high |
| KB resist | 60% | high |
| Hitbox | not published (18×40 in the project) | low |

No coins; banner only. Immune to Shimmering.

## AI

- Runs quickly at the player with two fiery blades, periodically
  curls up and performs a spinning lunge (until landing), cooldown 1.1 s,
  speed ~31 mph.
- In the spin phase the non-reflectable damage taken is ×3. Reflects bullets, arrows,
  darts and many projectiles (not rockets); reflected ones deal 50% damage
  with no piercing and no debuffs.
- Expert/Master: stat scaling.

## Spawn

- Solar Pillar zone: share 9/56, no limit.

## Texture

- `NPC_419`: sheet **76×1224**, **17 frames 76×72** (verified via the alpha channel:
  17 strips with a 72 step; the report assumed 18×68).

## Implementation in the project

- `Npc::selenian`: 18×40 (provisional), 800 HP, damage 90, defense 30,
  KB resist 0.60.
- AI: `Ai::Skeleton` reused; the spin lunge and projectile reflection
  are not modelled.
- Sprite: `NPC_419` (76×72, 17 frames).

## Limitations and open questions

- Hitbox and exact timings are not published.
