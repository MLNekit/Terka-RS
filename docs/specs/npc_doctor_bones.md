# Doctor Bones

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::DoctorBones` (internal id 367), shared `Ai::Skeleton`.

## Characteristics (Terraria NPC 52, Classic)

| property | value | confidence |
|---|---|---|
| Type | Undead Enemy (Zombie), pre-Hardmode, Jungle | high |
| AI | Fighter AI | high |
| Max Life | 500 | high |
| Contact damage | 20 | high |
| Defense | 10 | high |
| KB resist | 50% | high |
| Hitbox | not published (18×40 in the project) | low |
| Debuff | not documented | medium |
| Coins | 10S | medium |

Drops: Archaeologist's Hat (100%). Immunities: Poisoned, Bleeding,
Confused, Shimmering. No projectiles.

## AI

- Regular zombie Fighter; opens doors only during a Blood Moon.
- No phases or special attacks.
- Expert/Master: stat scaling.

## Spawn

- Night, Jungle grass blocks, any depth, rare; banner after
  10 kills. Exact weight is not published.

## Texture

- `NPC_52`: sheet **34×156**, **3 frames of 34×52** (by alpha channel).

## Implementation in the project

- `Npc::doctor_bones`: 18×40 (provisional), 500 HP, damage 20, defense 10,
  KB resist 0.50.
- AI: `Ai::Skeleton` reused.
- Sprite: `NPC_52` (34×52, 3 frames).

## Limitations and open questions

- Hitbox and spawn weight are not published; the hat is not added.
