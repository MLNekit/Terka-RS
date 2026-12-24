# Sand Poacher

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::SandPoacher` (internal id 173), `Ai::Climber`,
`BuffKind::AcidVenom` (id 15).

## Identification

| variant | Terraria NPC id | AI | texture |
|---|---|---|---|
| on the ground | 530 | Fighter AI | `NPC_530`, 64×46, 5 frames |
| on a wall | 531 | Spider AI (id 40) | `NPC_531`, 58×80, 4 frames |

One species with two internal ids (like Wall Creeper/Blood Crawler); stats
are shared.

## Characteristics (Classic)

| property | value | confidence |
|---|---|---|
| Max Life | 320 | high |
| Contact damage | 66 | high |
| Defense | 24 | high |
| KB resist | 50% | high |
| Immunities | Bleeding, Hemorrhage, Poisoned | high |
| Debuff | Acid Venom, 100%, 4 s | high |
| Hitbox | not public (60×40 in the implementation, based on the ground sprite) | unconfirmed |
| Coins | 6S | medium |

Drops: Fried Egg 3.33%, banner.

## AI

- On the ground: Fighter AI — walks toward the player, jumps over pits, passes
  through platforms.
- On a wall: Spider AI (40) — climbs background walls, including the ceiling;
  speed increases sharply when the player is in sight.
- Does not open doors (not in the list of Fighter AI that open doors).
- No projectiles; contact + Acid Venom only.

## Spawn

- Underground Desert, Hardmode only.
- Pure or Hallowed Underground Desert only; does not spawn in Corrupt/Crimson.
  Sandstorm is not required.
- Weights and limits are not documented.

## Implementation in the project

- `Npc::sand_poacher`: 60×40, 320 HP, damage 66, defense 24, KB resist 0.50.
- `Ai::Climber { jump_timer }` (shared with spiders): climbing on walls,
  walking without walls.
- Client: ground texture `NPC_530` (64×46, 5 frames) and wall texture
  `NPC_531` (58×80, 4 frames) via `wall_sprite`.
- Contact applies `BuffKind::AcidVenom` (id 15): damage −4 HP/s
  (an approximation; the exact original rate is unconfirmed).
- Spawn: added to the underground roster.

## Limitations and open questions

- Hitbox, spawn weights, limits, and wall speeds are unconfirmed.
- There is no separate model for "on the ground id 530 / on the wall id 531": one type with
  two textures, like spiders.
- The exact Acid Venom DPS is unconfirmed.
