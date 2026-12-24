# Blood Eel

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::BloodEelHead` (internal id 271),
`NpcType::BloodEelBody` (272), `NpcType::BloodEelTail` (273); movement is driven by
the shared server-side worm mechanism.

## Characteristics (Terraria NPC 621/622/623, Classic)

| segment | Life | Damage | Defense |
|---|---|---|---|
| Head | 6000 | 90 | 0 |
| Body | 6000 | 60 | 30 |
| Tail | 6000 | 50 | 40 |

- Type: Enemy (Flying/Burrowing/Aquatic), Blood Moon, Hardmode.
- AI: Worm AI (style 6): passes through blocks, no gravity.
- KB resist 100%. Immune to Confused.
- Head hitbox 28×28 (secondary data); body and tail hitboxes are not published.
- 17 segments in total; shared health (the head's pool).
- Coins: 75S (from the head only).
- Drops: Chum Bucket 50%, Drippler Crippler 12.5%, Haemorrhaxe 12.5%,
  Bloody Tear 4%.

## AI

- Segment chain: the head leads, the body and tail follow its trajectory.
- Flies freely through blocks and quickly chases the player (noticeably
  faster than Wyvern according to the wiki).
- At dawn it descends and despawns.
- Expert/Master: stat scaling only.
- No projectiles.

## Spawn

- Fishing in water during a Blood Moon in Hardmode only: 1/6 chance for an enemy
  instead of a fish (1/3 with Chum Caster), then among four Hardmode enemies
  at 22.5% each.

## Textures

- `NPC_621`, `NPC_622`, `NPC_623`: each **38×74**, one frame — measured.

## Implementation in the project

- Segments: 28×28, KB resist 1.0, `no_collision`, `Ai::Flying` (movement
  is set by the server worm code); head — 6000 HP and 90 damage, body — defense 30
  and 60 damage, tail — defense 40 and 50 damage.
- `GameState::add_blood_eel`: 15 bodies and a tail (17 segments, shared head pool).
- Spawn: fishing is not modelled; the worm is available via `add_blood_eel`
  (tests and future fishing), registry entries are marked Hardmode.
- Sprites: `NPC_621`/`622`/`623` (38×74).

## Limitations and open questions

- Body and tail hitboxes are not published.
- Speed and Worm AI constants are not published.
- Fishing is not modelled.
- The semantics of the animation frames are not confirmed.
