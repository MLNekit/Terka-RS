# Hardmode gating

Status: implemented. The source for the Hardmode enemy list is the per-NPC
specs in `docs/specs/` (each marks Hardmode where the wiki indicates it).

## Why

Before this iteration, all enemies spawned at all times, including
Hardmode-only ones (Wraith, Pigron, Paladin, Necromancer, Ice Golem, etc.),
which made spawn tables inaccurate. The original switches the world into
Hardmode after defeating the Wall of Flesh.

## Implementation

- `GameState::hardmode: bool` (defaults to false), accessed via
  `hardmode()` / `set_hardmode(bool)`.
- `requires_hardmode(kind) -> bool` — first pass over the specs: Wraith,
  Ice Elemental, Ice Golem, Pigron (3), Necromancer, Paladin, Bone Lee,
  Diabolist (2), Ragged Caster (2), Giant Cursed Skull, Skeleton
  Commando/Sniper, Tactical Skeleton, Basilisk, Dune Splicer, Desert Spirit,
  Lamia (2), Ghoul (4), Sand Poacher, Clown, Medusa, World Feeder, Mimic,
  Corruptor, Giant/Ice Tortoise, Wyvern, Giant Bat/Flying Fox, Derpling.
- `GameState::allowed_spawns(table)` filters the spawn table down to Hardmode;
  a table consisting only of Hardmode enemies is kept as-is.
- `enemy_type()` picks from the filtered pool (shared by biome and event
  tables).

## Verification

- `hardmode_gates_hardmode_enemies`: Wraith is filtered out before Hardmode and
  returns after `set_hardmode(true)`; Dark Caster is not filtered.
- `underground_spawns_use_the_underground_table` additionally requires that
  before Hardmode no Hardmode-only enemy has spawned.
- Full `cargo test --workspace` and clippy are green.

## Limitations

- In-game switching: the death of **Wall of Flesh** (NPC 50) in a server tick
  enables Hardmode; `set_hardmode` is also available for tests and tools.
- The Hardmode enemy list is incomplete: it covers the described specs; the
  remaining enemies are still treated as always available.
- Biome membership (Corruption/Crimson/Hallow/Underground Desert, etc.) is
  still not modeled; filtering is by Hardmode only.
