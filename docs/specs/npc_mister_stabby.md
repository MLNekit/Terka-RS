# Mister Stabby

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::MisterStabby` (internal id 306), shared `Ai::Skeleton`.

## Characteristics (Terraria NPC 144, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Frost Legion, Hardmode | high |
| AI | Snowman AI (38): jumps and runs toward the player like Fighter | high |
| Max Life | 240 | high |
| Contact damage | 65 | high |
| Defense | 26 | high |
| KB resist | 40% | high |
| Hitbox | not published (26×40 provisional in the project) | low |
| Debuff | not published | medium |
| Coins | 4S | medium |

Drops: Snow Block 5–10 (100%), banner. Immunities: Poisoned, Frostburn,
Bleeding, Frostbite, Hemorrhage. No projectiles.

## AI

- Stops in place and performs a long knife-stabbing animation,
  then dashes and bounces off terrain (the dash is not modeled).
- Does not drop down through platforms.
- Timings, speeds, and jump parameters are not published.
- Expert/Master: stat scaling only.

## Spawn

- Frost Legion only: share 4/7 among the event's enemies. The event is
  not yet implemented in the project, so there is no natural spawn.

## Texture

- `NPC_144`: sheet **70×290**, arithmetically **5 frames of 70×58**
  (1 column; frame interpretation is an inference).

## Implementation in the project

- `Npc::mister_stabby`: 26×40 (provisional), 240 HP, damage 65, defense 26,
  KB resist 0.40.
- AI: reused `Ai::Skeleton` (ground fighter with jumps).
- Sprite: `NPC_144` (70×58, 5 frames).

## Limitations and open questions

- Hitbox and all numeric AI parameters are not published.
- Dash/bounce and the stabbing animation are not modeled.
- Frost Legion is not implemented; Block drops are not modeled.
