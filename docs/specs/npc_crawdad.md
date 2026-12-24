# Crawdad

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Crawdad` / `CrawdadBlue` (internal ids 171/172),
`Ai::Crawdad { jump_timer, claw_timer }`.

## Variants

| variant | Terraria NPC id | palette |
|---|---|---|
| Crawdad | 494 | reddish |
| Crawdad | 495 | bluish |

Stats and behavior are identical; only the palette differs.

## Stats (Classic)

| property | value | confidence |
|---|---|---|
| Max Life | 50 | high |
| Contact damage | 28 | high |
| Claw attack damage | 52 (×1.875) | high |
| Defense | 6 | high |
| KB resist | 0% | high |
| Immunities | Confused | high |
| Hitbox | 28×22 | high (data module) |
| Hitbox during attack | enlarged (size not published) | medium |
| Debuff | none | high |
| Coins | 1S 20C | high |

Drops: Rally 6.5%, Potato Chips 1.33%, Depth Meter 1.25%, Compass 1.23%.

## AI

- Fighter AI: walks on the ground toward the player, jumps over pits, no
  slowdown in water.
- Claw attack: when the player is at point-blank range, the NPC does not
  move vertically and is below the surface (or at night). Duration
  **20 ticks**:
  - ticks 0–5: damage ×1.5, normal hitbox;
  - ticks 5–20: enlarged hitbox, damage ×1.875 (52).
- Cooldown and trigger radius are not published.

## Spawn

- Cavern, regular spawn; a pre-Hardmode enemy with Hardmode stats.
- Trio exclusivity: the world picks 2 of 3 (Crawdad / Giant Shelly /
  Salamander).

## Textures

- `NPC_494`: 62×256; `NPC_495`: 54×256. Grid: 1 column × **8 frames**,
  stride 32 rows (frame 62×32 / 54×32).
- Frames 0–4 — walking, 5–7 — claw attack (hypothesis based on silhouettes).

## Project implementation

- `Npc::crawdad`: 28×22, 50 HP, damage 28, defense 6, KB resist 0.
- `Ai::Crawdad`: fighter walking (90 px/s, acceleration 252) + a 20-tick claw
  attack when the target is at point-blank range and on the ground; stands
  still during the attack.
- Claw damage: ×1.5 for the first 5 ticks, then 52.
- Spawn: both variants in the underground roster (trio exclusivity is not
  modeled).
- Sprites: `NPC_494`/`NPC_495`, 32-row frame; walking animation 0–4.

## Limitations and open questions

- The hitbox enlargement during the claw attack is not implemented (the exact
  size is not published), only the damage bonus.
- The "below the surface or at night" condition is not checked.
- The semantics of frames 5–7 and their mapping to attack ticks are unconfirmed.
- Spawn weight and depth are not published.
