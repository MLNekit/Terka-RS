# Paladin and Paladin's Hammer

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Paladin` (internal id 148), `Ai::Paladin`,
`ProjectileType::PaladinsHammer` (internal id 32).

## Stats (Terraria NPC 290, Classic)

| property | value | confidence |
|---|---|---|
| AI | Fighter AI (aiStyle 3) | high |
| Max Life | 5000 | high |
| Contact damage | 100 | high |
| Defense | 50 | high |
| KB resist | 100% | high |
| Hitbox | 34×62 | high (1.4.6.1 data module) |
| Immunities | Broken Armor, Confused, Bleeding, Hemorrhage, Ichor, Poisoned | high |
| Coins | 5G | high |

Drops: Paladin's Hammer 6.67%, Paladin's Shield 10%, BBQ Ribs 14.29%,
Paladin Banner (25 kills).

## AI

- Fighter AI: walks toward the player, jumps over obstacles, aligns
  vertically; normal gravity and collision.
- Throws the hammer only while standing still and not taking damage; a hit
  interrupts the throw.
- Attacks less often without direct line of sight; behind a wall/door it
  usually stops throwing.
- Throw timings and range are not publicly published. In the implementation:
  600 px, 2 s interval (hypotheses).

## Paladin's Hammer (hostile, Projectile 300)

| property | value | confidence |
|---|---|---|
| Texture | `Projectile_300` → 38×38, 1 frame | measured |
| AI | aiStyle 2 ("thrown") | high |
| Damage | 120 (Classic) | high |
| Blocks | passes through (`tileCollide = false`) | high |
| Water | ignores | high |
| penetrate | −1 | high |
| Gravity | probably present | hypothesis |
| Rotation | along the velocity vector | hypothesis |
| Returns to owner | probably not (not a boomerang) | hypothesis |
| Speed / lifetime | not published (default 3600 ticks) | unconfirmed |

## Spawn

- Dungeon, Hardmode, only after Plantera.
- More common where the background is Dungeon brick walls; weights and limits are not published.

## Textures

- `NPC_290`: sheet **66×816**, **12 frames of 66×68** (1 column).
- Frame semantics are not published; by area, frames 10–11 are narrower (the hammer
  is released), which agrees with the throw animation (hypothesis).
- `Projectile_300`: 38×38, one frame, only alpha 0/255.

## Project implementation

- `Npc::paladin`: 34×62, 5000 HP, damage 100, defense 50, KB resist 1.0.
- `Ai::Paladin { jump_timer, attack_timer, aiming }`: fighter walking with
  jumps; when the target is within 600 px and in line of sight, it stops and
  throws the hammer once every 2 s.
- `ProjectileType::PaladinsHammer`: hazard 38×38, damage 120, 300 px/s,
  no gravity (passes through blocks), 4 s lifetime.
- Spawn: added to the underground roster (post-Plantera gating is not
  modeled).
- Sprites: `NPC_290` (12 frames), `Projectile_300` (38×38, rotation along
  velocity).

## Limitations and open questions

- Throw timings, hammer speed, gravity and lifetime are not
  confirmed.
- The 34×62 hitbox from 1.4.6.1 data conflicts with fitting through
  3-tile corridors; requires capture verification.
- The semantics of the 12 frames of NPC_290 is unconfirmed.
- Post-Plantera gating and Dungeon-brick weight conditions are not modeled.
