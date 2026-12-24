# Desert Spirit and Desert Spirit's Curse

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::DesertSpirit` (internal id 158), `Ai::DesertSpirit`,
`ProjectileType::DesertCurse` (internal id 34).

## Stats (Terraria NPC 533, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Hardmode | high |
| AI | Caster AI | high |
| Max Life | 220 | high |
| Contact damage | 40 | high |
| Projectile damage | 60 | high |
| Defense | 20 | high |
| KB resist | 100% | high |
| Hitbox | not published (18×40 in implementation) | unconfirmed |
| Coins | 12S | high |

Drops: Desert Spirit Lamp 2.5%, Djinn's Curse 3.25% (mutually exclusive),
Eater Of Life 0.5%.

## AI

- Caster AI: teleport only.
- Teleport immediately on spawn, then every **6 s**.
- **5 Desert Spirit's Curse** after teleporting: wind-up **4 s** before the
  first, then **0.5 s** each.
- Hit: chance **2/3** → teleport cooldown 3 s and no shooting until the
  next teleport.
- Teleport point: a 41×41 square, >5 tiles, a 3×4 pad above an
  inactive support without lava. There is no Dungeon wall requirement
  (unlike Dungeon casters) — in the implementation the wall check is
  disabled for it.

## Desert Spirit's Curse (Projectile 596)

| property | value | confidence |
|---|---|---|
| Texture | `Projectile_596` → **20×120** | measured |
| Frames | probably 6 × 20×20 | medium |
| Damage | 60 (explosion only) | high |
| Homing | homes on the nearest player | high |
| Blocks | passes through | high |
| Direct hit | deals no damage | high |
| Lifetime | 3 s, then explodes | high |
| Debuff | not documented | medium |
| Speed/gravity/explosion radius | not published | unknown |

## Spawn

- Hardmode, Underground Desert + Underground Corruption/Crimson.
- No Sandstorm required (unlike Sand Elemental).
- Spawn weight and limits are not published.

## NPC texture

- `NPC_533`: sheet **44×1024**, **16 frames of 44×64** (1 column).
- Frames 0–7 and 8–15 have the same silhouette profile, the second group is
  shifted by +2 px to the right; semantics are unconfirmed.

## Project implementation

- `Npc::desert_spirit`: 18×40, 220 HP, damage 40, defense 20, KB resist 1.0.
- `Ai::DesertSpirit { attack_timer, shots, teleport_timer }`: teleport on
  spawn and every 6 s, 5 curses (4 s, then 0.5 s), 2/3 chance to interrupt
  on hit (deterministic `SplitMix64`).
- `try_teleport` gained the `require_dungeon_wall` flag (true for Dark Caster,
  Necromancer, Diabolist; false for Desert Spirit).
- `ProjectileType::DesertCurse`: hazard 20×20, 180 px/s, self-homing on the
  nearest player, passes through blocks, no direct damage; after 3 s it
  explodes and deals 60 within a 40 px radius.
- Spawn: added to the underground roster (desert/Corruption/Crimson are not
  modeled).
- Sprites: `NPC_533` (16 frames), `Projectile_596` (6 frames of 20×20).

## Limitations and open questions

- The hitboxes of the NPC and the curse, the explosion radius, speed and
  gravity are unconfirmed.
- A direct hit deals no damage (as in the original), but pierce details and
  whether the projectile is destroyed by a hit have not been checked.
- The frame grid of `Projectile_596` (6×20 or 5×24) and the NPC frame
  semantics are unconfirmed.
- Hardmode and biome spawn are not modeled.
