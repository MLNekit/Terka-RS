# Giant Worm and Wraith

Status: research (public wiki + 1.4.6.2 installation, read-only).
Implementation: Wraith — `terraria-entities` (`Npc::wraith`, `Ai::Wraith`);
Giant Worm — server segment system (`GameState::add_giant_worm`,
`NpcType::GiantWormHead/Body/Tail`).

## Texture correction

| NPC id | Creature | Texture | Size |
|---|---|---|---|
| 10 | Giant Worm Head | NPC_10 | 18×30 |
| 11 | Giant Worm Body | NPC_11 | 18×30 |
| 12 | Giant Worm Tail | NPC_12 | 18×30 |
| 82 | Wraith | NPC_82 | 26×200 |

## Giant Worm

| property | value |
|---|---|
| Type | Burrowing Enemy, Worm AI, 6–8 segments |
| Max Life (shared pool) | Classic 30 |
| Damage | head 8, body 4, tail 4 (Classic) |
| Defense | head 0, body 4, tail 6 |
| KB resist | 100% |
| Collision | passes through blocks (`noTileCollide`), no gravity |
| Spawn | Underground/Cavern, any time; not in Ice; in Cavern not in Underground Hallow |
| Drops | coins, Whoopie Cushion 2% |
| Animation | 1 frame per segment, oriented by movement |
| Speed/acceleration | unconfirmed (not publicly available) |
| Hitboxes | unconfirmed (canvas 18×30) |

## Wraith

| property | value |
|---|---|
| Type | Hovering AI + `noTileCollide` |
| Damage / Life / Defense | 65 / 160 / 16 (Classic) |
| KB resist | 30% |
| Hover | up to 2 tiles above solid blocks and liquids |
| Max speed | 10 mph ≈ 7.5 tiles/s (120 px/s) |
| Acceleration | unconfirmed |
| Spawn | surface, night, Hardmode (Hardmode is not modeled in the prototype) |
| Drops | coins, Fast Clock 1% |
| Texture | NPC_82, frame 26×50, 4 frames |
| Animation rate | unconfirmed |
| Hitbox | unconfirmed; 24×40 provisional in the implementation |

## Implementation

- `Npc::with_no_collision()`: movement and gravity without tile checks.
- `Ai::Wraith`: horizontal chase of the target (120 px/s, acceleration
  240 px/s²), hovering 2 tiles above the found surface (up to 20 tiles
  down), position clamped to the world.
- A bug found by a test: `f32::signum(0.0)` returns 1.0, so with no
  target the wraith flew right to the edge of the world; the direction is now computed
  by explicit comparison.
- Wraith was added to the server night table with the caveat that Hardmode is not
  modeled yet.
- Giant Worm: `add_worm_chain` supports separate head, body and
  tail types; `add_giant_worm` creates a head, five bodies and a tail (7 segments) in
  the underground spawn table. The head flies toward the target through blocks
  (`Ai::Flying` + no-collision), segments are pulled by `update_worms`, the pool is shared.
  The 18×30 hitbox is taken from the texture canvas (provisional).

## Open questions

- Exact Worm AI speed/acceleration and Giant Worm segment hitboxes.
- Wraith animation rate.
