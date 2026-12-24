# Tim

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Tim` (internal id 207), `Ai::Tim`, projectile
`ProjectileType::ChaosBall` (already existed).

## Characteristics (Terraria NPC 45, Classic)

| property | value | confidence |
|---|---|---|
| Type | Undead Enemy, Cavern | high |
| AI | Caster AI (aiStyle 8) | high |
| Max Life | 200 | high |
| Contact damage | 20 | high |
| Chaos Ball damage | 20 | medium |
| Defense | 4 | high |
| KB resist | 40% | high |
| Immunities | Bleeding, Confused, Poisoned, Hemorrhage | high |
| Hitbox | not published (34×56 in the implementation, caster family) | unconfirmed |

Drops: Wizard Hat 100%, banner (for 10 kills), coins 50S.
Kill achievement: "There are Some Who Call Him...".

## AI

- Teleport only, like other casters.
- First teleport after **2.5 s**, then every **10.83 s**.
- **3 Chaos Ball** after teleporting, wind-up **1.67 s** for each.
- Hit: teleport cooldown **4.17 s**, firing stops.
- Teleport point: a 41×41 square, >5 tiles, a 3×4 platform over an unactuated
  support without lava; a Dungeon wall is not required.

## Chaos Ball

- In the original this is an NPC (id 30 for Goblin Sorcerer / 665 for Tim) with 1 HP and defense 0:
  it can be destroyed with a weapon.
- Our project already uses `ProjectileType::ChaosBall` as the Goblin
  Sorcerer projectile: 360 px/s, no gravity, passes through blocks.
- Tim fires the same type; in the implementation the projectile is indestructible
  to the player (the hazard is removed on hit) — a simplification.

## Spawn

- Lower half of Cavern (`spawnTileY > (rockLayer + maxTilesY)/2`).
- Rare: ~1/400; boost 1/50 if wearing a Gem Robe without a Wizard Hat (total
  ~2.49%).
- Pre-Hardmode; weights/limits are not published; detected by Lifeform Analyzer.

## NPC texture

- `NPC_45`: sheet **40×210**, **3 frames of 40×70** (1 column).
- Useful area 34×56 at offset (2, 12).
- Frames 1 and 2 are pixel-identical; frame 0 differs.
- The alpha silhouette matches `NPC_172` (Rune Wizard) — a shared base.

## Implementation in the project

- `Npc::tim`: 34×56, 200 HP, damage 20, defense 4, KB resist 0.40.
- `Ai::Tim { attack_timer, shots, teleport_timer }`: 2.5 s / 10.83 s, 3 balls
  with a 1.67 s wind-up, a hit interrupts and sets 4.17 s.
- Server: Tim fires `ProjectileType::ChaosBall` (damage 20).
- Spawn: underground roster (Cavern depth, rarity, and the Gem Robe boost are
  not modeled).
- Sprite: `NPC_45`, frame 40×70, 3 frames.

## Limitations and open questions

- The NPC hitbox is not published.
- Chaos Ball lifetime and off-screen behavior are unconfirmed.
- The semantics of the 3 frames are unconfirmed (2 unique poses).
- The Gem Robe spawn boost and rarity are not modeled.
