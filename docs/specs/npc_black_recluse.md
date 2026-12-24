# Black Recluse

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::BlackRecluse` (internal id 198), `Ai::Climber`.

## Characteristics (Terraria NPC 163/238, Classic)

| property | value | confidence |
|---|---|---|
| Max Life | 350 | high |
| Contact damage | 90 (ground) / 100 (wall) | high |
| Defense | 40 | high |
| KB resist | 75% | high |
| Immunities | Bleeding, Hemorrhage, Poisoned | high |
| Hitbox | 50×20 (ground) / 36×36 (wall) | medium-high |
| Debuff | Acid Venom, 10%, 4 s | high |
| Projectile | Web Spit (472), Expert only: 36 damage, Webbed 0.5–2.5 s | high |
| Coins | 5S | high |

Drops: Fried Egg 3.33%, Poison Staff 2.5%, Spider Fang 1–3 (50%), banner.

## AI

- Ground variant (163): Fighter AI — walks, jumps, follows the player.
- Wall variant (238): Spider AI (40), no gravity, climbs walls,
  including the ceiling.
- In the original these are two different ids with different stats; in the
  project there is one type with ground stats and two texture sheets.
- Web Spit (Expert) with a cooldown of ≥181 ticks (~3 s) is not implemented:
  the project models Classic.
- Spider AI speeds and accelerations are not documented.

## Spawn

- Hardmode, Spider Nest (Cavern mini-biome) and surroundings.
- Weights and limits are not documented; `npcSlots = 0.5`.

## Textures

- `NPC_163` (ground): sheet **88×240**, **8 frames of 88×30** (1 column).
- `NPC_238` (wall): sheet **60×248**, **4 frames of 60×62** (1 column).
- Frame semantics are unconfirmed (walk and climb cycles).

## Implementation in the project

- `Npc::black_recluse`: 50×20, 350 HP, damage 90, defense 40, KB resist 0.75.
- AI: `Ai::Climber` (shared with spiders): climbing on background walls, walking
  without them.
- Client: ground texture `NPC_163` and wall texture `NPC_238` via `wall_sprite`.
- Contact: 10% chance to apply `BuffKind::AcidVenom` (4 s).
- Spawn: underground roster (Spider Nest and Hardmode are not modeled).

## Limitations and open questions

- Wall stats (damage 100, hitbox 36×36) are not modeled: one type with
  ground stats.
- Web Spit (Expert) is not implemented.
- Spider AI speeds are unconfirmed (prototype 90 px/s in the project).
- Spawn weights and limits are not documented.
