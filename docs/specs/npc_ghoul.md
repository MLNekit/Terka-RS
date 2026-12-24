# Ghoul

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Ghoul` / `VileGhoul` / `TaintedGhoul` / `DreamerGhoul`
(internal ids 161–164), `Ai::Skeleton` (shared fighter).

## Variants (Terraria NPC 524–527)

| variant | id | biome | HP | damage | def | KB | debuff |
|---|---|---|---|---|---|---|---|
| Ghoul | 524 | Underground Desert | 180 | 50 | 26 | 40% | — |
| Vile Ghoul | 525 | + Corruption | 250 | 60 | 30 | 50% | Cursed Inferno, 7 s |
| Tainted Ghoul | 526 | + Crimson | 220 | 64 | 32 | 50% | Ichor, 7 s |
| Dreamer Ghoul | 527 | + Hallow | 300 | 54 | 32 | 60% | Confused, 14 s |

The differences are not just palette: the variants have different stats, debuffs and drops
(Ancient Cloth 10% for all; Cursed Flame / Ichor / Dark Shard / Light Shard
by biome). All four: Fighter AI, Shimmering immunity, one banner.

## AI

- Fighter AI (like Zombie): walks along the ground, jumps over obstacles and
  to the player's height, passes through platforms.
- No dashes, flight or teleport.
- Opens doors? Probably not (Ghoul is not in the list of Fighter AI that
  open doors), but unconfirmed.
- Exact speeds and jump timings are not published.

## Spawn

- Hardmode; Underground Desert with variation by the player's biome
  (normal / Corruption / Crimson / Hallow).
- Requires unsafe sand/sandstone walls; no event.
- Weights and limits are not published.

## Textures

- `NPC_524..527`: sheets **36×416**, **8 frames 36×52** (1 column).
- Usable area up to 36×48; variants 525–527 have the same alpha,
  524 differs by 12 opaque pixels in frames 6–7.
- Frame semantics: walk cycle (hypothesis).

## Implementation in the project

- `Npc::ghoul`/`vile_ghoul`/`tainted_ghoul`/`dreamer_ghoul`: 30×48
  (hitbox not published), stats from the table.
- Contact debuffs in `damage_player`: Cursed Inferno (7 s),
  Ichor (7 s), Confused (14 s).
- `BuffKind::CursedInferno` (id 8): damage −3 HP/s, like On Fire.
- `BuffKind::Ichor` (id 9): type and timer exist, effect (defense reduction)
  not implemented yet.
- `BuffKind::Confused` (id 10): inverts the player's horizontal movement
  controls in `Player::update`.
- Spawn: all four variants in the underground roster (biomes are not modeled).
- Sprites: `NPC_524..527`, frame 36×52; idle animation 0, walk 2–7,
  air 1.

## Limitations and open questions

- Hitbox is not published (30×48 by visible content).
- Jump acceleration/speed are shared with the skeleton fighter.
- Door opening is unverified; the shared fighter code is used.
- The Ichor effect is not implemented.
- Semantics of the 8 frames and exact spawn weights are unconfirmed.
