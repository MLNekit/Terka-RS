# Rune Wizard and Rune Blast

Status: research (public wiki + install 1.4.6.2).
Implementation: `NpcType::RuneWizard` (internal id 206), `Ai::RuneWizard`,
`ProjectileType::RuneBlast` (internal id 43).

## Stats (Terraria NPC 172, Classic)

| property | value | confidence |
|---|---|---|
| Type | Undead Enemy, Cavern | high |
| AI | Caster AI (aiStyle 8) | high |
| Max Life | 600 | high |
| Contact damage | 200 | high |
| Rune Blast damage | 80 | high |
| Defense | 30 | high |
| KB resist | 70% | high |
| Immunities | Bleeding, Confused, Poisoned, Hemorrhage | high |
| Hitbox | not published (34×56 in the implementation, from visible content) | unconfirmed |

Drops: Rune Hat 100%, Rune Robe 100%, banner (after 10 kills), coins 50S.
The Bestiary unusually requires 10 kills instead of 50.

## AI

- Teleport only (like other casters), plus knockback.
- The first teleport after **2.5 s**, then every **10.83 s**.
- **6 Rune Blasts** after a teleport, a **1.25 s** wind-up for each.
- On being hit: teleport cooldown **3.33 s**, shooting stops.
- Teleport destination: a 41×41 square, >5 tiles, a 3×4 platform above an inactive
  support with no lava. Unlike Dungeon casters, a Dungeon wall is not
  required (the implementation has the wall check disabled).
- If there is no room, the attack cycle resets without teleporting.

## Rune Blast (hostile, Projectile 129)

| property | value | confidence |
|---|---|---|
| Texture | `Projectile_129` → 16×16 | measured |
| Frames | 1 frame 16×16 | medium-high |
| Hitbox | 14×14 | high |
| AI | 28, hostile, penetrate −1, alpha 255 | high |
| Blocks | passes through (`tileCollide = false`) | high |
| Destroyability | cannot be destroyed by anything | high |
| Debuff | not specified | unknown |
| Speed/gravity/lifetime | not published (300 px/s, 4 s in the implementation) | unknown |

Appearance: a cross-shaped glow; the measured texture is blue, although
the wiki calls the projectile "bright green" (the discrepancy is unresolved).

## Spawn

- Hardmode, lower half of the Cavern (`spawnTileY > (rockLayer + maxTilesY)/2`).
- Rare: nominally 1/400 (outer roll 1/2 × 1/200); the actual one is lower.
- Separate weights/caps are not published; detected by the Lifeform Analyzer.

## NPC Texture

- `NPC_172`: sheet **40×210**, **3 frames of 40×70** (1 column).
- Content area 34×56; frames 1 and 2 are pixel-identical, frame 0 is slightly
  different.
- Frame semantics are not documented.

## Implementation in the project

- `Npc::rune_wizard`: 34×56, 600 HP, damage 200, defense 30, KB resist 0.70.
- `Ai::RuneWizard { attack_timer, shots, teleport_timer }`: the first teleport
  after 2.5 s, then 10.83 s; 6 projectiles with a 1.25 s wind-up; a hit interrupts.
- `ProjectileType::RuneBlast`: hazard 14×14, damage 80, 300 px/s, through blocks,
  no debuff.
- Spawn: underground roster (Cavern depth and rarity are not modeled).
- Sprites: `NPC_172` (3 frames), `Projectile_129` (16×16).

## Limitations and open questions

- The NPC hitbox is not published.
- The speed, gravity, lifetime and debuff of Rune Blast are not confirmed.
- The semantics of the NPC's 3 frames are not confirmed.
- The discrepancy "blue texture vs bright green" is unresolved.
