# Spore Zombie

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::SporeZombie` (internal id 265) and
`NpcType::HatSporeZombie` (266), shared `Ai::SporeZombie`.

## Stats (Terraria NPC 254/255, Classic)

| variant | Life | Damage | Defense | KB resist | Sprite |
|---|---|---|---|---|---|
| Mushroom Zombie (254) | 180 | 40 | 10 | 60% | `NPC_254`, 42×46, 3 frames |
| Hat Mushroom Zombie (255) | 220 | 38 | 16 | 70% | `NPC_255`, 38×52, 3 frames |

- Type: Undead Enemy, Glowing Mushroom biome, Fighter AI.
- Hitbox is not published (implementation 18×40).
- Coins: 10S and 12S.
- Drops: banner only. No contact debuff.
- Expert/Master: stats only; in Expert the Spore Zombie has no "armed" variant,
  unlike regular zombies.

## AI

- Walks toward the player, goes around obstacles; unlike regular zombies it
  spawns at any time of day and always opens doors.
- Timings and speed are not published. No projectiles.

## Spawn

- Only on Mushroom Grass above the Surface, at any time, any point in the game.
- Spawn weights and limits are not published.

## Textures

- `NPC_254`: sheet **42×138**, **3 frames 42×46** (1 column) — measured.
- `NPC_255`: sheet **38×156**, **3 frames 38×52** (1 column) — measured.

## Implementation in the project

- `Npc::spore_zombie`: 18×40 (provisional), 180 HP, damage 40, defense 10,
  KB resist 0.60.
- `Npc::hat_spore_zombie`: 18×40 (provisional), 220 HP, damage 38, defense 16,
  KB resist 0.70.
- `Ai::SporeZombie { jump_timer }`: `update_fighter` with the `SPORE_FIGHTER`
  spec (`WALK_SPEED`, acceleration 252) — opens doors.
- Spawn: both added to `UNDERGROUND` (the Glowing Mushroom biome is not
  modeled), no Hardmode gate.
- Sprites: `NPC_254` (42×46, 3 frames), `NPC_255` (38×52, 3 frames).

## Limitations and open questions

- Hitbox is not published.
- In the original they spawn only on the surface on Mushroom Grass; in the
  project it is the shared underground roster.
- Spawn weights and limits are not published.
- Frame animation semantics not confirmed.
