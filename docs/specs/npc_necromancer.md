# Necromancer and Shadow Beam

Status: research (public wiki + 1.4.6.2 installation, read-only).
Implementation: `NpcType::Necromancer` (internal id 140), `Ai::Necromancer`,
`ProjectileType::ShadowBeam` (internal id 29), `BuffKind::Slow`.

## Characteristics (Terraria NPC 283, Classic)

| property | value | confidence |
|---|---|---|
| Environment | Dungeon, Undead Enemy | high |
| AI | Caster AI (aiStyle 8) | high |
| Max Life | 300 | high |
| Contact damage | 50 | high |
| Defense | 18 | high |
| KB resist | 45% | high |
| Immunities | Bleeding, Confused, Poisoned, Hemorrhage | high |
| Hitbox | 18×40 | high (reference) |
| Debuff | Slow, 100%, 5–15 s | high |
| Coins / drops | 15S; Shadowbeam Staff 5% | high |

Armored Necromancer (NPC 284): 450 HP, damage 35, defense 24, same AI.

## AI

- Teleport only, no walking.
- First teleport immediately after spawn; then every **7.5 s**.
- After teleporting, **5 Shadow Beam**: the first after **1.67 s**, the rest after
  **0.83 s**.
- On hit: 50% chance to cancel the remaining shots and shorten the teleport cooldown
  to 1 s.
- No valid point — the attack pattern resets without teleporting.
- Point: a 41×41-tile square around the player's position (0.33 s prediction),
  **>5 tiles** from the player, solid unactuated support, a free 3×4 area
  above it, no lava, unsafe Dungeon Wall directly above the support.

## Shadow Beam (Projectile 290)

| property | value | confidence |
|---|---|---|
| AI | aiStyle 48 (Ray), extraUpdates 100 | high |
| Size | 4×4 px | high |
| Damage | 60 (Classic) | high |
| Gravity | none | high |
| Blocks | does not pass: reflects off solid tiles | high |
| Maximum distance | 112.5 tiles | high |
| Bounces | exact count not published (~10–16 per the community) | low |
| Reflection | mirrored along the collision axis | medium |
| Texture | `Projectile_290` → 1×1 px (the beam is drawn procedurally) | medium |

## Spawn

- Dungeon, Hardmode, only after Plantera; chance 1/7 on a "foreign" wall,
  more often on Dungeon Brick Wall; `npcSlots = 2`.

## NPC Texture

- `NPC_283`: sheet 40×168, 3 frames of 40×56 (1 column); useful width
  x=2..33. Semantics: 0 — idle, 1 — cast, 2 — air/teleport
  (medium confidence).

## Implementation in the project

- `Npc::necromancer`: 18×40, 300 HP, damage 50, defense 18, KB resist 0.45.
- `Ai::Necromancer { attack_timer, shots, teleport_timer }`: teleport on
  spawn and every 7.5 s, 5 beams (1.67 s, then 0.83 s); a hit with 50% chance
  resets the shots and schedules a teleport in 1 s (deterministic
  `SplitMix64` from the NPC state).
- Teleport uses the shared 41×41 search (see `npc_dark_caster.md`) with a
  minimum of 5 tiles; the wall is accepted from the set 7–9/17–19.
- `ProjectileType::ShadowBeam`: hazard 4×4, damage 60, speed 600 px/s
  (lifetime 3 s ≈ 112.5 tiles), ricochets along axes off solid tiles,
  applies `BuffKind::Slow` for 5 s.
- `BuffKind::Slow` (id 5) halves the player's movement speed.
- Spawn: Necromancer added to the underground/dungeon roster (Hardmode/Plantera
  gating is not yet modeled).
- Sprites: `NPC_283` (3 frames), `Projectile_290` (a 4×4 quad stretches
  the single pixel).

## Limitations and open questions

- Player position prediction (0.33 s) and the actuator check are not implemented.
- The distinction between unsafe/safe walls is not checked.
- The exact number of beam bounces is unconfirmed; the limit is the lifetime.
- The hostile beam's speed is not published separately (600 px/s is assumed).
- Spawn gating by progress is not modeled.
