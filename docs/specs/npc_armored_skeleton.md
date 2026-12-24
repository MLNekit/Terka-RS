# Armored Skeleton

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::ArmoredSkeleton` (internal id 226), shared
`Ai::Skeleton`, `BuffKind::BrokenArmor` (id 18).

## Stats (Terraria NPC 77, Classic)

| property | value | confidence |
|---|---|---|
| Type | Undead Enemy, Cavern, Hardmode | high |
| AI | Fighter AI | high |
| Max Life | 260 | high |
| Contact damage | 40 | high |
| Defense | 28 | high |
| KB resist | 60% | high |
| Immunities | Bleeding, Hemorrhage, Poisoned | high |
| Debuff | Broken Armor, 1/6, 2 min | high |
| Hitbox | not published (implementation 18×40, skeleton convention) | unconfirmed |
| Coins | 4S | high |

Drops: Armor Polish 1%, Beam Sword ~0.67%, banner.
The Heavy Skeleton variant (id −15): 400 HP, damage 50, defense 32, sprite with
a scale; not implemented (negative id).

## AI

- Fighter AI: walks on the ground, jumps over obstacles and up to the player's
  height, gravity and tile collision.
- Does not throw bones/projectiles (unlike the Expert variants of the regular
  Skeleton).
- Opens doors only during a Blood Moon (or rarely in a Graveyard).
- Speed/jump timings not published.

## Broken Armor

- 1/6 chance on contact, duration 2 min (Expert 4, Master 5).
- Effect: player defense is halved (implemented in damage calculation).

## Spawn

- Cavern, Hardmode. Not Dungeon.
- Weights and limits not published.

## Texture

- `NPC_77`: sheet **40×840**, **15 frames 40×56** (1 column).
- Useful area x 4–35; height 48–50 px.
- Semantics per skeleton convention: 0 idle, 1 airborne, 2–14 walking.

## Implementation in the project

- `Npc::armored_skeleton`: 18×40, 260 HP, damage 40, defense 28, KB resist 0.60.
- AI: shared `Ai::Skeleton { jump_timer }` (fighter with doors).
- Contact: 1/6 chance to apply `BrokenArmor` for 120 s.
- `BuffKind::BrokenArmor`: when calculating incoming damage, player defense is
  halved.
- Spawn: underground roster; `requires_hardmode(ArmoredSkeleton)` = true.
- Sprite: `NPC_77`, frame 40×56, 15 frames.

## Limitations and open questions

- Hitbox not published.
- Speed/jump and animation timings not published.
- The number of hits for doors for this NPC is not published.
- Which exact item corresponds to the 0.67% drop is ambiguous.
- Heavy Skeleton (−15) is not implemented.
