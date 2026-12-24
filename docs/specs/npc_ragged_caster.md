# Ragged Caster and Lost Soul

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::RaggedCaster` / `RaggedCasterOpenCoat` (internal ids
175/176), `Ai::RaggedCaster`, `ProjectileType::LostSoul` (internal id 37),
`BuffKind::Blackout` (id 16).

## Characteristics (Classic)

| property | Ragged Caster (281) | Open Coat (282) | confidence |
|---|---|---|---|
| Max Life | 400 | 450 | high |
| Contact damage | 40 | 35 | high |
| Defense | 20 | 28 | high |
| KB resist | 40% | 50% | high |
| Hitbox | 18×40 | 18×40 | high |
| Coins | 15S | 15S | high |
| Lost Soul damage | 80 | 80 | high |

Both: Dungeon, Hardmode, after Plantera, shared banner; Spectre Staff drop 5%.
How the variant is chosen on spawn is not published.

## AI

- Caster AI: teleport only.
- First teleport after **0.67 s**, then every **9 s**.
- **3 volleys of 3 Lost Soul**: first windup 1.67 s, within a volley 0.33 s,
  between volleys 1 s; 9 souls in total per cycle.
- A hit: teleport cooldown 2.33 s, firing stops until the next
  teleport.
- Teleport point: a 41×41 square, >5 tiles, a 3×4 platform above
  an inactive support without lava, unsafe Dungeon Wall.

## Lost Soul (hostile, Projectile 293)

| property | value | confidence |
|---|---|---|
| Hitbox | 12×12 | high |
| Damage | 80 | high |
| Homing | yes, within a radius of 12.5 tiles | high |
| Blocks | passes through | high |
| Lifetime | 2.5 s | high |
| Debuff | Blackout, 100%, 2–6 s | high |
| Texture | `Projectile_293` = 1×1 transparent; visuals — `Glow_293` (54×108 × 7) | measured |
| Speed/gravity | not published | unknown |

## Blackout

Buff id 80. Strong reduction of vision (an enhanced Darkness), 100% from
Lost Soul, 2–6 s Classic. The exact lighting formula is not published.

## Spawn

- Dungeon, Hardmode + Plantera; the "Hardmode Dungeon enemies" group 1/20.
- Wall: Slab according to some sources, Brick according to others (the contradiction is unresolved).
- `npcSlots = 2`.

## Textures

- `NPC_281`/`NPC_282`: sheets 40×168, **3 frames 40×56**; frames 1 and 2
  are pixel-identical (really two unique images).
- `Glow_293`: 54×756, 7 frames 54×108.

## Implementation in the project

- `Npc::ragged_caster` (400 HP / 40 / 20) and `open_coat_ragged_caster`
  (450 / 35 / 28), 18×40.
- `Ai::RaggedCaster { attack_timer, shots, teleport_timer }`: teleport after
  0.67 s and then every 9 s, 9 Lost Soul with intervals 0.33/1.0 s.
- `ProjectileType::LostSoul`: hazard 12×12, damage 80, 200 px/s,
  homing (the same code as Desert Curse), through blocks,
  2.5 s lifetime, Blackout 4 s.
- `BuffKind::Blackout` (id 16): type and timer, the lighting effect is not
  connected.
- Spawn: both variants in the underground roster (post-Plantera is not modelled).
- Sprites: `NPC_281/282` (3 frames), `Projectile_295` as a visual
  stand-in for Lost Soul (the main texture is transparent, and `Glow_293` currently
  renders incorrectly in the sprite pass).

## Limitations and open questions

- Speed and gravity of Lost Soul are not published.
- The Blackout effect (reduced vision) is not implemented.
- The contradiction about the spawn wall type is unresolved.
- The choice of variant 281/282 and frame semantics are not confirmed.
- Lost Soul visuals: `Glow_293` is not reproduced (it renders in patches
  of the wrong size); the stand-in `Projectile_295` is used.
