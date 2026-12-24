# Granite Golem

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::GraniteGolem` (internal id 276), `Ai::GraniteGolem`.

## Characteristics (Terraria NPC 482, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Granite Cave | high |
| AI | Fighter AI | high |
| Max Life | 110 | high |
| Contact damage | 30 | high |
| Defense | 18 | high |
| KB resist | 65% | high |
| Hitbox | 28×48 (secondary data from the wiki module) | medium |
| Debuff | none | medium-high |
| Coins | 5S | high |

Drops: Granite Block 5–10 (100%), Night Vision Helmet 3.3%, Geode 5%,
Spaghetti 2%, Snapping Stone 1.25%; banner after 50 kills.

## AI

- Fighter AI: walks toward the player, jumps over obstacles.
- **Shield:** once every 5 s, for 2 s, completely blocks damage, but only while the NPC
  stands on the surface; hitting it shortens the cooldown to the shield to 0.25 s.
  Contact damage still applies.
- Maximum walking speed 8 mph.
- Expert/Master: only stat scaling.
- No projectiles.

## Spawn

- Cavern layer; a Granite Block is needed near the player (or within 30–60 tiles),
  or a statue via wires. Granite Walls do not affect it.
- Spawn weights and limits are not published.

## Texture

- `NPC_482`: sheet **48×1120** — measured by decoding.
- Splitting into 20 frames `48×56` is presumed: the frame count is not published,
  and the sheet contains both walking frames and shield-state frames.

## Implementation in the project

- `Npc::granite_golem`: 28×48 (secondary data), 110 HP, damage 30,
  defense 18, KB resist 0.65.
- `Ai::GraniteGolem { jump_timer, shield_timer, shielded }`: `update_fighter`
  with `GRANITE_FIGHTER` (96 px/s ≈ 8 mph); shield 2 s every 5 s (on the
  ground only). `take_damage` completely ignores damage while the shield is active and, on
  a hit, sets the shield cooldown to 0.25 s. Added accessor
  `Npc::shielded()`.
- Spawn: added to `UNDERGROUND` (Granite Cave is not modelled).
- Sprite: `NPC_482` (48×56, 20 frames — hypothesis).

## Limitations and open questions

- Hitbox is secondary.
- The frame split of the texture is not confirmed.
- Exact shield timings are not published (the cycle 2 s shield + 3 s pause is taken from
  the description of a 5-second cycle).
- The Granite Cave spawn conditions are not modelled.
