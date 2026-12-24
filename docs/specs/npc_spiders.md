# Arachnid NPCs: Wall Creeper and Blood Crawler

Status: research (public wiki + 1.4.6.2 installation, read-only).
Implementation: `Npc::wall_creeper`, `Npc::blood_crawler`, `Ai::Climber`.

## General AI rule

- On the ground — Fighter AI, on a wall — Spider AI. Switching is based on whether there is
  a background wall behind the NPC.
- They climb background walls, including the ceiling, and pass through platforms.
- Exact speed/acceleration/state timings are not publicly documented.

## Wall Creeper

| property | value |
|---|---|
| Terraria NPC id | 164 (ground), 165 (on wall) |
| Max Life | 80 (Classic) |
| Contact damage | 30 |
| Defense | 10 |
| KB resist | 75% |
| Spawn | Spider Nest, Cavern |
| Drops | Fried Egg 3.33%, banner |
| Texture (ground) | NPC_164, 70×150, 5 frames of 70×30 |
| Texture (wall) | NPC_165, 62×248, 4 frames of 62×62 |
| Hitbox | not officially public (community 50×20, low confidence) |

## Blood Crawler

| property | value |
|---|---|
| Terraria NPC id | 239 (ground), 240 (on wall) |
| Max Life | 60 (Classic) |
| Contact damage | 30 |
| Defense | 8 |
| KB resist | 50% |
| Spawn | Crimson, 6 times more often on tiles in front of a wall |
| Drops | Vertebra 33.33%, Tentacle Spike 0.19%, Monster Meat 0.07% |
| Texture (ground) | NPC_239, 72×170, 5 frames of 72×34 |
| Texture (wall) | NPC_240, 68×272, 4 frames of 68×68 |
| Hitbox | not officially public |

## Implementation

- `NpcType::WallCreeper = 103`, `BloodCrawler = 104` (prototype internal space),
  Classic stats, KB resist 0.75/0.50, hitboxes 50×20 and 50×24
  (provisional).
- `Ai::Climber { jump_timer }`: if the tile at the center of the NPC has a background wall,
  the spider moves toward the target vertically and horizontally without gravity
  (speed 90 px/s); otherwise it behaves as a fighter (shared `update_fighter`).
- Spawn: underground table (Spider Nest and Crimson are not modeled as biomes).

## The "wall" variant

- `Npc.climbing` is set in `Ai::Climber` when a background wall is present.
- The client selects the wall texture by state: `npc_sprites::wall_sprite`
  returns NPC_165 (Wall Creeper, 62×62) or NPC_240 (Blood Crawler, 68×68).
- In the original this is a separate NPC id; here we have one type, so the hitbox and stats
  are shared with the ground variant (the discrepancy is documented).

## Limitations

- Exact speeds, hitboxes and timings are unconfirmed.
- The wall variant's hitbox in the original may differ (there is a known note
  about an "off center hitbox" for Blood Crawler on a wall).
