# Clinger

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Clinger` (internal id 262), `Ai::Plant`.

## Stats (Terraria NPC 101, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Underground Corruption, Hardmode | high |
| AI | Plant AI (style 13), anchored to a block | high |
| Max Life | 320 | high |
| Contact damage | 70 | high |
| Cursed Flame damage | 44 | high |
| Defense | 30 | high |
| KB resist | 80% | high |
| Hitbox | not published (implementation 30×30) | unconfirmed |
| Debuff | Cursed Inferno from projectile (68.75%, 2–3 s) | high |
| Coins | 6S | high |

Drops: Cursed Flame 2–5 (100%), Meat Grinder 0.5%, Monster Meat 0.07%,
Eater of Life 0.5%; banner. Immunities: Confused, Cursed Inferno.

## Projectile

- Cursed Flame (Terraria Projectile 96), damage 44/68/102.
- Applies Cursed Inferno with a 68.75% chance, 2–3 s (Expert 4–6,
  Master 5–7.5).
- Since 1.4.0.1 is not destroyed by the player's weapons or projectiles.
- Speed and exact pattern are not published.

## AI

- Anchored plant: extends a stem toward the player through blocks; the stem
  deals no damage.
- Cycle: "normal" up to 10.9 tiles (5 s), "extended" up to 14.2 tiles (2.5 s).
- With line of sight it fires once every 2 s; hitting the Clinger resets the
  cooldown to 2 s, and a cooldown that expires without LoS is reset to 0.33 s.
- Expert/Master: stat scaling only.
- Since 1.3.3 the anchor block cannot be destroyed.

## Spawn

- Underground Corruption, Hardmode.
- Spawn weight and limits are not published.

## Texture

- `NPC_101`: sheet **62×210**, **5 frames 62×42** (1 column) — measured by
  decoding `NPC_101.xnb`.
- Frames 1≡3 and 2≡4: essentially a 3-pose maw animation stored in 5 frames.
- There are no separate stem frames in the texture.

## Implementation in the project

- `Npc::clinger`: 30×30 (provisional), 320 HP, damage 70, defense 30,
  KB resist 0.80, `no_collision`; `Ai::Plant` anchored at the bottom center.
- Firing via extended `Ai::Plant` (`attack_timer`/`aiming`): with radius
  ≤448 px and line of sight, once every 2 s.
- Projectile: hazard `ProjectileType::CursedFlame` (already existed, texture
  `Projectile_96`), damage 44, 300 px/s, Cursed Inferno 2.5 s with an 11/16
  (68.75%) chance.
- Spawn: added to `UNDERGROUND`; `hardmode` set in the registry entry.
- Sprite: `NPC_101` (62×42, 5 frames).

## Limitations and open questions

- Hitbox is not published.
- Cursed Flame speed and exact timings are not published.
- The exact cooldown resets (2 s on hit, 0.33 s without LoS) are not
  implemented: a shared 2 s interval is used.
- Frame animation semantics not confirmed.
