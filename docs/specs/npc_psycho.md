# Psycho

Status: research (public wiki + 1.4.6.2 installation + 1.4.6.1 data module).
Implementation: `NpcType::Psycho` (internal id 231), shared `Ai::AntlionCharger`
(ground fighter without door opening).

## Stats (Terraria NPC 466, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Solar Eclipse, Hardmode | high |
| AI | Fighter AI | high |
| Max Life | 550 | high |
| Contact damage | 70 | high |
| Knife damage | 122 (+75% over contact) | high |
| Defense | 40 | high |
| KB resist | 50% | high |
| Immunities | Confused | high |
| Hitbox | 18×40 | high |
| Debuff | applies none | medium |
| Coins | 15S | high |

Drops: Psycho Knife 2.5%, banner.

## AI

- Fighter AI: walking/jumping, gravity and collision, obstacle avoidance.
- Max walk speed 19 mph.
- **Does not open doors** and does not interact with them.
- **Stealth**: appears almost invisible; revealed when taking damage or
  if the player is closer than 10.625 tiles.
- The knife is a melee hitbox part of the NPC, not a separate projectile; damage 122.
  There is no Psycho projectile in `Module:Projectileinfo/data`.
- Animation/jump timings are not published.

## Spawn

- Solar Eclipse, surface, Hardmode, post-Plantera.
- Only one Psycho exists at a time.
- Spawn weight is not published.

## Texture

- `NPC_466`: sheet **64×828**, **18 frames of 64×46** (1 column).
- Usable width 0–43 (the right 20 px are unused).
- Semantics by Fighter convention: 0 idle, 1 air, then walking (hypothesis).

## Project implementation

- `Npc::psycho`: 18×40, 550 HP, damage 70, defense 40, KB resist 0.50.
- AI: shared `Ai::AntlionCharger { jump_timer }` via `update_ground_fighter`
  with the `CHARGER_FIGHTER` spec (speed 120 px/s; the original constants are
  not published).
- Stealth and the separate knife hitbox are not implemented (contact damage 70 without +75%).
- Spawn: added to `SOLAR_ECLIPSE`, `requires_hardmode(Psycho)` = true;
  the "single instance" limit is not modeled.
- Sprite: `NPC_466`, frame 64×46, 18 frames.

## Limitations and open questions

- Stealth and the reveal mechanic are not implemented.
- The knife hitbox is not published; the +75% bonus is not implemented.
- Exact spawn weights and timings are not published.
- The mechanic for re-entering stealth is not documented.
- The semantics of the 18 frames is unconfirmed.
