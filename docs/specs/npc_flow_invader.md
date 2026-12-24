# Flow Invader

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::FlowInvader` (internal id 403), shared `Ai::Flying`
without collision.

## Stats (Terraria NPC 407, Classic)

| property | value | confidence |
|---|---|---|
| Type | Flying Enemy, Lunar Events (Stardust), Hardmode | high |
| AI | Flow Invader AI (orbital minions) | high |
| Max Life | 1500 | high |
| Contact damage | 70 | high |
| Projectile damage | 120 | high |
| Defense | 38 | high |
| KB resist | 97% | high |
| Hitbox | not published (30×30 in the project) | low |

No coins; banner. Immunities: Confused, Shimmering.

## AI and projectiles

- Hovers ~15 tiles above the player; every 1.17 s creates an orbital minion
  (Projectile 539) that launches at the player after 3.5 s; maximum 3.
  On death all minions launch immediately; a block-hit explosion
  hits a 3.75×3.75-tile area.
- Expert/Master: stat scaling only.

## Spawn

- Stardust Pillar zone: 1/8 chance, no cap.

## Texture

- `NPC_407`: sheet **70×370**, **5 frames of 70×74** (1 column).
- `Projectile_539`: **24×136** (4 frames of 24×34).

## Project implementation

- `Npc::flow_invader`: 30×30 (provisional), 1500 HP, damage 70, defense 38,
  KB resist 0.97, no collision, `Ai::Flying`.
- Sprite: `NPC_407` (70×74, 5 frames).

## Limitations and open questions

- Minion projectiles and their explosion are not implemented; hitbox is not published.
