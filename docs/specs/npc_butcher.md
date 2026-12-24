# Butcher

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Butcher` (internal id 233), `Ai::Butcher`.

## Characteristics (Terraria NPC 460, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Solar Eclipse, Hardmode | high |
| AI | Fighter AI | high |
| Max Life | 700 | high |
| Contact damage | 70 | high |
| Chainsaw damage | 94 (+35% of contact) | high |
| Defense | 30 | high |
| KB resist | 75% | high |
| Hitbox | **18×40** | high |
| Debuff | none applied | medium |
| Coins | 10S | high |

Drops: Butcher's Chainsaw 2.5%, Mask/Apron/Pants 2% each, painting 1.67%,
banner (25 kills).

## AI

- Fighter AI: chases the player, jumps over obstacles, walks along
  platforms.
- Maximum speed increases as HP drops: `3 + 3·(1 − HP/max)` px/tick
  (≈15 mph at full HP, ≈31 mph at death's door).
- Acceleration is "slow", like Antlion Charger.
- Opens doors and Tall Gates **in a single hit**.
- The chainsaw is a melee hitbox on part of the NPC with +35% damage, not a
  projectile; it can strike through a wall 1 tile thick.
- No projectiles.

## Spawn

- Solar Eclipse, surface, Hardmode, only after Plantera.
- Weights and limits are not published; shares the pool with Mothron/Nailhead/Psycho/Reaper
  and others.

## Texture

- `NPC_460`: sheet **48×832**, **16 frames 48×52** (1 column).
- 2×2 pixel duplication (logical frame 24×26).
- Semantics by Fighter convention: 0 idle, 1 air, 2–15 walking (hypothesis).

## Implementation in the project

- `Npc::butcher`: 18×40, 700 HP, damage 70, defense 30, KB resist 0.75.
- `Ai::Butcher { jump_timer }`: `update_fighter` with the dynamic `CHARGER_FIGHTER`
  spec, where `max_speed = 180 + 180·(1 − HP/max)` px/s
  (the speed cap increases as HP drops).
- Doors are opened by the shared fighter code (no "single hit").
- The chainsaw bonus (+35%) and the strike through a 1-tile wall are not implemented.
- Spawn: added to `SOLAR_ECLIPSE`, `requires_hardmode(Butcher)` = true.
- Sprite: `NPC_460`, 48×52 frame, 16 frames.

## Limitations and open questions

- The exact jump/gravity/acceleration constants are not published.
- The semantics of the 16 frames are confirmed visually only.
- The chainsaw hitbox alignment is not published.
- Spawn weight and instance limits are not published.
