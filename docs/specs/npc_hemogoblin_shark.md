# Hemogoblin Shark

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::HemogoblinShark` (internal id 274),
`Ai::HemogoblinShark`.

## Stats (Terraria NPC 620, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Aquatic), Blood Moon, Hardmode | high |
| AI | Attacker AI | high |
| Max Life | 5000 | high |
| Contact damage | 70 | high |
| Blood Shot damage | 80 | high |
| Defense | 30 | high |
| KB resist | 100% | high |
| Hitbox | not published (80×50 in the implementation) | unconfirmed |
| Debuff | not specified | medium |
| Coins | 75S | medium |

Drops: Chum Bucket 50%, Blood Thorn 12.5%, Haemorrhaxe 12.5%,
Bloody Tear 4%. Immune to Confused; banner for 25 kills.

## Projectile

- Blood Shot (Terraria Projectile 811): damage 80/120/180; debuff not specified.

## AI

- Walks very fast (≈41 mph), swims fast (≈26 mph), jumps high
  and fires volleys.
- Volley: 7 projectiles in 1 s, then a 2.5 s cooldown; hitting the shark
  cuts the cooldown to 0.33 s.
- Firing conditions: within 37.5 tiles, line of sight, not in water,
  not jumping.
- Leaps out of water up to 17.2 tiles; at distance <6.38 tiles and when the
  player's feet are above its head it jumps again (12.26–25.84 tiles).
- In the morning it runs away and despawns.
- Expert/Master: stat scaling only.

## Spawn

- Fishing in water during Blood Moon (Hardmode); weight among Blood Moon
  fishing enemies 9/40 according to the wiki.

## Texture

- `NPC_620`: sheet **102×1764**, **21 frames 102×84** (1 column) — measured.
- `Projectile_811`: 72×72.

## Implementation in the project

- `Npc::hemogoblin_shark`: 80×50 (provisional), 5000 HP, damage 70, defense 30,
  KB resist 1.0.
- `Ai::HemogoblinShark { jump_timer, attack_timer, shots, firing }`:
  fast walker (`HEMO_FIGHTER`, 480 px/s); with a target ≤600 px, line of
  sight and not in water, fires 7 Blood Shot in ≈1 s (`firing`),
  then 2.5 s cooldown.
- Projectile: hazard `ProjectileType::BloodShot`, damage 80, 300 px/s.
- Spawn: fishing is not modeled; the NPC is available through `--spawn-npc`,
  Hardmode flag in the registry.
- Sprite: `NPC_620` (102×84, 21 frames).

## Limitations and open questions

- Hitbox is not published.
- Water speeds and jump parameters are not reproduced exactly.
- Fishing is not modeled.
- Animation frame semantics are unconfirmed.
