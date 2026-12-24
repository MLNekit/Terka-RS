# Nailhead and Nail

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::Nailhead` (internal id 230), `Ai::Nailhead`,
`ProjectileType::Nail` (internal id 48).

## Stats (Terraria NPC 463, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Solar Eclipse, Hardmode | high |
| AI | Fighter AI | high |
| Max Life | 4000 | high |
| Contact damage | 100 | high |
| Nail damage | 30 | high |
| Defense | 34 | high |
| KB resist | 90% | high |
| Hitbox | 18×40 (third-party source; not officially published) | medium |
| Debuff | not documented | medium |
| Coins | 30S | high |

Drops: Nail Gun + Nail 100–200 (4%), banner (25 kills).

## AI

- Fighter AI: slow walking (top speed 0.75 px/tick ≈ 4 mph),
  jumps over obstacles, walks on platforms.
- Can open doors and Tall Gates.
- **Fires when taking damage**: 1/3 chance, a volley of 3–5 nails, cooldown
  30 ticks between volleys; lava damage does not trigger it.
- Aiming: one nail at each visible player, extras fly
  in random directions; spread is "wide".
- Nail speed is not published.

## Nail (hostile, Projectile 498)

| property | value | confidence |
|---|---|---|
| Texture | `Projectile_498` → 6×14, 1 frame | measured |
| Damage | 30 Classic | high |
| Gravity | none for the first 50 ticks (0.83 s), then normal | high |
| Lifetime | 180 ticks (3 s) | high |
| Blocks | not documented (for the Nail Gun nails stick) | hypothesis |
| Hitbox | not published (6×6 in the implementation) | unconfirmed |

## Spawn

- Solar Eclipse, Hardmode, after Plantera, surface.
- Weights and limits are not published.

## NPC texture

- `NPC_463`: sheet **32×800**, **16 frames 32×50** (1 column).
- Each logical pixel is duplicated as a 2×2 block.
- Semantics by Fighter convention: 0 idle, 1 air, 2–15 walk.

## Implementation in the project

- `Npc::nailhead`: 18×40, 4000 HP, damage 100, defense 34, KB resist 0.90.
- `Ai::Nailhead { jump_timer, shots, attack_timer }`: fighter walking through
  `update_fighter`; a hit with a 1/3 chance launches 3–5 nails (deterministic
  `SplitMix64` from id/position/life), a volley once every 0.5 s.
- `ProjectileType::Nail`: hazard 6×6, 420 px/s, damage 30, collides with
  tiles, 3 s lifetime; the server fires 3 nails with a spread of ±0.25 rad.
- Spawn: added to `SOLAR_ECLIPSE`, `requires_hardmode(Nailhead)` = true.
- Sprites: `NPC_463` (16 frames), `Projectile_498` (6×14, rotation +90°).

## Limitations and open questions

- The NPC hitbox is confirmed only by a third-party source; the nail hitbox is
  not published.
- Nail speed and spread angle are unconfirmed.
- Nail gravity is approximated (0 from the start).
- Whether a hostile Nail collides with blocks is not documented.
- NPC immunities are not listed in the wiki data.
