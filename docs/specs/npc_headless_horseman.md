# Headless Horseman

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::HeadlessHorseman` (internal id 297),
`Ai::HeadlessHorseman`.

## Stats (Terraria NPC 315, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Pumpkin Moon, Hardmode, post-Plantera | high |
| AI | Unicorn AI | high |
| Max Life | 5000 | high |
| Contact damage | 130 | high |
| Pumpkin Head damage | 80 | high |
| Defense | 40 | high |
| KB resist | 100% | high |
| Hitbox | not published (60×50 in implementation) | unconfirmed |
| Debuff | none | medium |
| Coins | 1G | medium |

Drops: Heart (100%), Jack O' Lantern Mask (0.71–5%), banner.
Immunities: Poisoned, Hemorrhage, On Fire!, Hellfire, Bleeding, Confused.
50 Pumpkin Moon points.

## Projectile

- Pumpkin Head (Terraria Projectile 1001): damage 80/120/180.
- Flies in a wavy trajectory and homes in on the player.
- Speed, homing radius and lifetime are not published.

## AI

- Unicorn AI: accelerates forward toward the player and makes a low, fast jump;
  immune to knockback.
- Periodically throws Pumpkin Head (since 1.4.4).
- No separate phases are described; timings are not published.
- Expert/Master: stat scaling only.

## Spawn

- Pumpkin Moon starting from wave 5; per-wave caps (1–5 at once).

## Textures

- `NPC_315`: sheet **116×990**, **11 frames of 116×90** (1 column) — measured.
- `Projectile_1001`: 26×28.

## Project implementation

- `Npc::headless_horseman`: 60×50 (provisional), 5000 HP, damage 130,
  defense 40, KB resist 1.0.
- `Ai::HeadlessHorseman { jump_timer, attack_timer }`: `update_ground_fighter`
  with `HORSEMAN_FIGHTER` (300 px/s); attacks once every 3 s.
- Projectile: `ProjectileType::PumpkinHead` (internal id 63), damage 80,
  240 px/s; homing is not implemented.
- Spawn: added to `PUMPKIN_MOON_ENEMIES` (5 entries); Hardmode flag
  in the registry entry.
- Sprite: `NPC_315` (11 frames).

## Limitations and open questions

- Hitbox is not published.
- Homing and wavy trajectory are not implemented.
- Projectile speed is not published (240 px/s is a project value).
- AI timings are not published.
- Wave caps are not implemented.
- Frame slicing of `NPC_315` is unconfirmed.
