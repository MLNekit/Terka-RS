# Lost Girl → Nymph

Status: research (public wiki + 1.4.6.2 installation, read-only).
Implementation: `Npc::lost_girl`, `Npc::nymph`, `Npc::transform`, `Ai::LostGirl`,
`Ai::Nymph`.

## Lost Girl (Terraria NPC 195)

| property | value |
|---|---|
| AI | Lost Girl AI: stands still and does not attack |
| Max Life | 250 (Classic) |
| Contact damage | 10 |
| Defense | 30 |
| KB resist | 50% |
| Immunities | Confused |
| Coins | 2 Gold |

## Nymph (Terraria NPC 196)

| property | value |
|---|---|
| AI | Fighter AI |
| Max Life | 300 (Classic) |
| Contact damage | 35 |
| Defense | 16 |
| KB resist | 60% |
| Speed | 10 mph ≈ 120 px/s |
| Banner | every 25 kills |

## Transformation

Triggers on any of the conditions:
- Lost Girl took damage (`life < lifeMax`);
- the player is within 12.5 tiles (200 px) and there is a line of sight;
- Lost Girl is moving (falling, knocked back).

The id, name, stats and AI change; there is no reverse transformation. Whether the
current HP is preserved when `lifeMax` changes — a hypothesis (implemented as preserved).

## Spawn and drops

- Cavern, any time, any difficulty, chance ~1/160.
- Metal Detector 50% (100% Expert), coins, banner.

## Textures

- Lost Girl: NPC_195, 20×322, 7 frames of 20×46; all frames are identical
  (static sheet).
- Nymph: NPC_196, 38×784, 14 frames of 38×56 (12 unique).

## Implementation

- `NpcType::LostGirl = 121`, `Nymph = 122`; `Npc::transform(kind)` replaces
  the entity while preserving position, velocity, `net_id`, direction and current HP.
- `Ai::LostGirl`: checks damage, movement and a nearby target with a line of sight;
  when triggered it calls `transform(NpcType::Nymph)`.
- `Ai::Nymph`: shared fighter AI with speed 120 px/s.
- Sheets NPC_195 (1 static frame) and NPC_196 (12 frames), underground spawn.
- Verified: `the_lost_girl_reveals_the_nymph` (a distant target does not transform it,
  a nearby one transforms it, HP is preserved as 250 of 300); workspace tests and clippy
  are green.

## Limitations

- Hitboxes 20×42 are provisional (not officially published).
- The visual transformation effect and the loss of Confused immunity are unconfirmed.
- The exact spawn rate pre-Hardmode/Hardmode is unconfirmed.
