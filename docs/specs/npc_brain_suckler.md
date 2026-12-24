# Brain Suckler

Status: research (public wiki + install 1.4.6.2).
Implementation: `NpcType::BrainSuckler` (internal id 400), shared `Ai::Flying`
without collision.

## Stats (Terraria NPC 421, Classic)

| property | value | confidence |
|---|---|---|
| Type | Flying Enemy, Lunar Events (Nebula), Hardmode | high |
| AI | Star Cell/Brain Suckler AI (latches onto the head) | high |
| Max Life | 330 | high |
| Contact damage | 70 | high |
| Defense | 34 | high |
| KB resist | 50% | high |
| Hitbox | not published (26×22 in the project) | low |
| Debuff | Obstructed 100% until killed | high |

No coins; banner. Immunities: Confused, Shimmering. No projectiles.

## AI

- Flies, passes through blocks, slowly drifts up and usually
  latches onto the player's head, dealing frequent damage and applying
  Obstructed (darkened screen + blocked regeneration).
- If the player teleports with a mirror, it latches on and travels with them.
- Expert/Master: stat scaling only.

## Spawn

- Nebula Pillar zone: 3/11 chance, no limit.

## Texture

- `NPC_421`: sheet **50×252**, **6 frames of 50×42** (1 column).

## Implementation in the project

- `Npc::brain_suckler`: 26×22 (provisional), 330 HP, damage 70, defense 34,
  KB resist 0.50, no collision, `Ai::Flying`.
- Contact: `BuffKind::Obstructed` 15 s (the screen-darkening effect is not wired up yet).
- Sprite: `NPC_421` (50×42, 6 frames).

## Limitations and open questions

- The latching mechanic and the exact Obstructed duration are not published.
