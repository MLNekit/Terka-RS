# Clown

Status: research (public wiki + 1.4.6.2 installation, read-only).
Implementation: `Npc::clown`, `Ai::Clown`, `ProjectileType::HappyBomb`.

## Stats (Terraria NPC 109, Classic)

| property | value |
|---|---|
| AI | Fighter AI (style 3) |
| Max Life | 800 |
| Contact damage | 60 |
| Defense | 25 |
| KB resist | 80% |
| Immunities | Confused |
| Hitbox | not published (58×98 in the implementation by visible content) |
| Debuff | Confused 7.14% on contact, 5 s |

## AI

- Walks along the ground, jumps; max speed 10 mph (≈120 px/s).
- Starts throwing 1 s after spawning, then once per second.
- 1/5 chance to spawn Chattering Teeth Bomb instead of a bomb (if there is none).
- A hit resets the cooldown (stunlock).

## Happy Bomb (projectile 75)

| property | value |
|---|---|
| Texture | Projectile_75, 22×30, 1 frame |
| Explosion | on contact with the player, after a 5-second fuse, or within 40 px |
| Radius | 128×128 px square (8×8 tiles) |
| Damage | 120 (Classic) |
| Tiles | does not destroy |
| Flight | along an arc, bounces off surfaces |

## Spawn and drops

- Hardmode, Blood Moon only, at most one clown at a time, chance 1/50.
- Drops: KO Cannon 20%, Bananarang 10%, Bloody Tear 10%, Trifold Map 1%, coins.
  Clown Hat does not drop (sold by Clothier after the first kill).

## Texture

- NPC_109, 84×1512, 12 frames of 84×126 (1 column).

## Implementation

- `NpcType::Clown = 139`, 58×98, 800 HP, damage 60, defense 25, KB resist 0.80,
  `Ai::Clown { jump_timer, attack_timer }` (shared fighter AI + throw timer).
- `ProjectileType::HappyBomb = 28` with gravity; the server throws the bomb on an arc
  toward the player. On colliding with a tile, fuse expiry, or touching the
  player it explodes: 120 damage to all players within the 128×128 square.
- Clown added to the Blood Moon table.
- Verified: `the_clown_throws_bombs_on_a_timer` (does not throw during the first
  second, then at least two bombs); workspace tests and clippy.

## Limitations

- Bomb bouncing off tiles is not implemented (it explodes on contact).
- Chattering Teeth Bomb, exact bomb speed/gravity and the NPC hitbox
  are unconfirmed.
- Explosion damage is not dealt to other NPCs.
