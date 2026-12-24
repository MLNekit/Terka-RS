# Fire Imp and Burning Sphere

Status: research (public wiki + read-only 1.4.6.2 install).
Implementation: `Npc::fire_imp`, `Ai::FireImp`, `ProjectileType::BurningSphere`.

## Fire Imp (Terraria NPC 24)

| property | value |
|---|---|
| AI | Caster AI (style 8) |
| Max HP | 70 (Classic) |
| Contact damage | 30 |
| Defense | 16 |
| KB resist | 50% |
| Immunities | On Fire!, Confused, Hellfire |
| Hitbox | 18×40 |
| Gravity / collision | yes / yes |
| Spawn | The Underworld, any time, all difficulties |

### Behavior

- Stays on the ground, does not chase on foot (horizontal speed decays ×0.93/tick).
- Teleports: first time 150 ticks after spawn, then every 650;
  a hit resets the timer to 250 ticks.
- After a teleport it fires a volley of three spheres: windup 120, then 100, 100 ticks.
- Teleport point: on solid support, no lava above it, 3×4 tiles free,
  in a 41×41 tile square around the player, no closer than 5 tiles; checked against
  the player's position predicted 20 ticks ahead.
- No line of sight is required to fire.

## Burning Sphere (NPC 25, not a projectile)

| property | value |
|---|---|
| Texture | NPC_25, 16×16, 1 frame |
| Hitbox | 16×16 |
| Speed | 5 px/tick (300 px/s) |
| Damage | 30 (Classic) |
| Debuff | On Fire! 1/3, 7 s |
| Properties | no gravity, passes through blocks, 1 HP |
| Light | orange RGB (1.0, 0.3, 0.1), alpha 100 |

## Fire Imp texture

- NPC_24, 54×560, 10 frames of 54×56.
- Frame content ~38×44, the hitbox is narrower than the visual.

## Implementation

- `NpcType::FireImp = 128`, `Npc::fire_imp` (18×40, 70 HP, damage 30, defense 16,
  KB resist 0.50), `Ai::FireImp { teleport, shots, windup }`.
- Teleport looks for a free point 10 tiles sideways from the player with support under
  its feet; if none is found, it stays in place.
- `ProjectileType::BurningSphere = 26`; the server sends a hazard at 300 px/s with damage 30
  and On Fire! with a 1/3 chance; the sprite is taken from NPC sheet 25.
- NPC_24 sheet (10 frames), underground spawn table (Underworld is not modeled).
- Verified: `the_fire_imp_teleports_and_casts` (teleport moves the NPC, three
  spheres are fired); workspace tests and clippy are green.

## Limitations

- Sphere light is not emitted (NPCs/projectiles give no light in our model).
- The teleport point check is simplified (no player prediction, no lava checks,
  no exact 41×41 square).
- Fire Imp animation timings are unconfirmed.
