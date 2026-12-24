# Bone Lee

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::BoneLee` (internal id 149), `Ai::BoneLee { jump_timer }`
via the shared `update_fighter` with the `BONE_LEE_FIGHTER` spec.

## Stats (Terraria NPC 287, Classic)

| property | value | confidence |
|---|---|---|
| Type | Undead Enemy, Dungeon | high |
| AI | Fighter AI (aiStyle 3) | high |
| Max Life | 1000 | high |
| Contact damage | 90 | high |
| Defense | 42 | high |
| KB resist | 70% | high |
| Immunities | Bleeding, Hemorrhage, Poisoned | high |
| Hitbox | not published (40×48 in implementation based on visible content) | unconfirmed |
| Coins | 20S | high |

Drops: Tabi 8.33%, Black Belt 8.33%, Coffee 10%, Banner.

## AI

- Fighter AI: runs fast toward the player, jumps over obstacles and above
  the player, passes through platforms, opens doors and Tall Gates.
- There is no separate dash in the public description: it is a regular melee
  Fighter with "extraordinary speed".
- Maximum speed, acceleration and jump timings are **not published**.
  In the implementation, speed is 120 px/s (twice the regular fighter's),
  acceleration 252 px/s², and the skeleton jump constants.
- No projectiles, contact damage only.

## Spawn

- Dungeon, Hardmode **and** after defeating Plantera.
- Any Dungeon wall type, at any time of day; chance ~1/30 per roll.
- No separate weight/limit is published.

## Texture

- `NPC_287`: sheet **44×896**, **16 frames of 44×56** (1 column).
- Side margins 2 px, bottom margin 2 px; usable area ≈38×46.
- Semantics: frame 0 — idle, 1 — jump, 2–15 — run cycle (hypothesis);
  frames 13 and 14 are pixel-identical.

## Project implementation

- `Npc::bone_lee`: 40×48, 1000 HP, damage 90, defense 42, KB resist 0.70.
- `Ai::BoneLee { jump_timer }`: shared fighter AI (doors are opened via
  `door_request`) with increased speed.
- Spawn: added to the underground roster (post-Plantera gating is not
  modeled).
- Sprite: `NPC_287`, frame 44×56, 16 frames; idle animation 0, air 1,
  walk from the 2nd.

## Limitations and open questions

- Exact speed/acceleration/jump are unconfirmed (the wiki does not publish them).
- Hitbox is not published; 40×48 is a preliminary estimate from content.
- Using all frames 2–15 as the walk cycle and the meaning of the 13/14
  duplicate are unconfirmed.
- Post-Plantera gating is not modeled.
