# Diabolist and Inferno Bolt

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::DiabolistRed` / `DiabolistWhite` (internal ids 152/153),
`Ai::Diabolist`, `ProjectileType::InfernoBolt` (internal id 33).

## Characteristics (Classic)

| property | Red (NPC 285) | White (NPC 286) | confidence |
|---|---|---|---|
| Max Life | 200 | 250 | high |
| Contact damage | 50 | 60 | high |
| Defense | 12 | 10 | high |
| KB resist | 30% | 35% | high |
| Hitbox | 18×40 | 18×40 | high |
| Coins | 15S | 15S | high |

Drop: Inferno Fork 5%. Both variants: Undead Enemy in the Dungeon, shared banner.

## AI

- Caster AI (aiStyle 8), teleport only.
- Teleport immediately on spawn, then every **6.67 s**.
- **3 Inferno Bolt** per cycle, **1.67 s** wind-up before each.
- On hit: **instant teleport (100%)**, the rest of the volley is canceled.
- No valid point: the pattern resets without teleporting.
- Point search: the same 41×41 square, >5 tiles, a 3×4 platform above an
  unactuated support without lava, unsafe Dungeon Wall above the support.

## Inferno Bolt (hostile, Projectile 291)

| property | value | confidence |
|---|---|---|
| Hitbox | 12×12 | high |
| Damage | 80 | medium |
| Blocks | passes through | high |
| Debuff | On Fire!, 100%, 8–15 s | high |
| Speed / lifetime | not published (300 px/s, 2.5 s in the implementation) | hypothesis |
| Texture | `Projectile_291` = 1×1 transparent → procedural rendering | measured |

On hit creates **Inferno Blast** (Projectile 292): 130×130,
9 s, damage 80, On Fire!, through blocks. Not yet created in the implementation
(see "Limitations").

## Spawn

- Dungeon, Hardmode, after Plantera; the "Hardmode Dungeon enemies" group
  1/20, most often on Tiled walls; no more than one individual of each variant.
- `npcSlots = 2`.

## Textures

- `NPC_285`: sheet 42×168, 3 frames of 42×56 (1 column).
- `NPC_286`: sheet 40×170, 3 frames of 40×56 (2 extra transparent rows).
- Frame semantics are unconfirmed (0 — stance, 1–2 — cast).
- `Projectile_291`/`292`: 1×1, fully transparent.

## Implementation in the project

- `Npc::diabolist(..., white)`: Red 200 HP / damage 50 / def 12 / KB 0.30,
  White 250 HP / damage 60 / def 10 / KB 0.35; 18×40.
- `Ai::Diabolist { attack_timer, shots, teleport_timer }`: teleport on
  spawn and every 6.67 s, 3 bolts with a 1.67 s wind-up; taking a hit resets the
  teleport timer and volley.
- `ProjectileType::InfernoBolt`: hazard 12×12, damage 80, 300 px/s, no
  gravity (through blocks), On Fire! 8 s, lifetime 2.5 s.
- Spawn: both variants in the underground roster (Hardmode/post-Plantera are
  not modeled).
- Sprites: `NPC_285`/`NPC_286` (3 frames), `Projectile_295` as a visual
  stand-in for the bolt (the hostile texture is transparent).

## Limitations and open questions

- Inferno Blast (292) is not created; bolt and sphere damage are not separated.
- Speed, gravity, and lifetime of 291/292 are not published.
- Semantics of the NPC's 3 frames are unconfirmed.
- Hardmode/post-Plantera gating and Red/White selection are not modeled.
