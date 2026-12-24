# Bone Serpent

Status: research (public wiki + 1.4.6.2 installation, read-only).
Implementation: server segment system (`GameState::add_bone_serpent`),
`NpcType::BoneSerpentHead/Body/Tail`.

## Stats (Classic)

| property | value |
|---|---|
| Shared HP pool | 300 |
| Head / body / tail damage | 36 / 20 / 16 |
| Head / body / tail defense | 12 / 18 / 18 |
| KB resist | 100% |
| Immunities | Poisoned, On Fire!, Hellfire, Bleeding, Hemorrhage, Confused (the set needs rechecking) |

## Segments

- Terraria NPC ids: head 39, body 40, tail 41.
- 14–20 in total (head + 12–18 bodies + tail); 17 in the implementation.
- One pool per individual; drops and kill count come from the head.

## Movement

- Worm AI: passes through blocks, no gravity, chases the player; lava does not hurt.
- Can leave the Underworld.
- Exact speed/acceleration are not published (in 1.4.4 the speed was increased).

## Spawn and drops

- The Underworld, any time of day, all difficulties (pre-Hardmode).
- Drops: coins, Hotdog 3.33%, Kite 6.67% in strong wind, banner.

## Textures

| NPC | file | canvas | content | frames |
|---|---|---|---|---|
| 39 head | NPC_39 | 42×90 | 42×76 | 1 |
| 40 body | NPC_40 | 42×90 | 42×24 | 1 |
| 41 tail | NPC_41 | 42×90 | 22×24 | 1 |

## Implementation

- `Npc::bone_serpent_head/body/tail`: hitboxes match the visible content (42×76,
  42×24, 22×24) — provisional; no collision.
- `add_bone_serpent`: head, 15 bodies and tail via `add_worm_chain`
  (shared pool), the head flies toward the target through blocks.
- Server underground spawn table (Underworld as a biome is not modeled).
- Verified: `a_bone_serpent_spawns_as_a_chain_with_a_tail` (17 NPCs, one
  tail); workspace tests and clippy are green.

## Limitations

- Segment hitboxes are not officially published.
- The exact immunity set needs rechecking.
