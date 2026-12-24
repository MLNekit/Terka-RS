# Giant Cursed Skull and Shadowflames

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::GiantCursedSkull` (internal id 183), shared
`Ai::CursedSkull` (extended with an attack timer), `ProjectileType::Shadowflame`
(internal id 42).

## Stats (Terraria NPC 289, Classic)

| property | value | confidence |
|---|---|---|
| Type | Undead Enemy, Flying Enemy | high |
| AI | Cursed Skull AI (aiStyle 10) | high |
| Max Life | 400 | high |
| Contact damage | 60 | high |
| Defense | 20 | high |
| KB resist | 80% | high |
| Hitbox | 44×44 | high |
| Immunities | Bleeding, Confused, Poisoned, Hemorrhage | high |
| Coins | 1S 50C | high |

Drops: Shadow Jousting Lance 4%, Cream Soda 2.86%, Nazar 1%.

## AI

- Flies without gravity, passes through tiles; drifts toward the player,
  circles, then charges (like Eye of Cthulhu); after contact it stays just
  out of reach.
- Periodically fires Shadowflames (2 s cooldown); opens its mouth before
  firing; usually does not fire through walls.
- Accelerations/speeds/phase timings are not published; shared
  Cursed Skull hypotheses are used (see `npc_cursed_skull.md`).

## Shadowflames (hostile, Projectile 299)

| property | value | confidence |
|---|---|---|
| Texture | `Projectile_299` → 1×1, fully transparent | measured |
| Hitbox | 6×6 | high |
| Damage | 50 | high |
| extraUpdates | 2 (high effective speed) | high |
| Blocks | passes through (`tileCollide = false`) | high |
| Debuff | **Cursed** 100%, 4 s | high |
| Shadowflame debuff | **not applied** (despite the name) | high |
| Speed/gravity/lifetime | not published | unknown |

## Spawn

- Dungeon, Hardmode, after Plantera; more often at slab/tiled walls.
- Weight 0.75 NPC slot; exact weights and caps are not published.

## NPC Texture

- `NPC_289`: sheet **52×384**, **6 frames of 52×64** (1 column).
- Frames 0–2 — "mouth closed", 3–5 — "mouth open" (hypothesis).
- Within each group of 3 there are palette variants (bone, blue-gray,
  red-pink); semantics are unconfirmed.
- `Glow_289` (36×576) and `Extra_289` (86×86) are nearby; their role is unconfirmed.

## Project implementation

- `Npc::giant_cursed_skull`: 44×44, 400 HP, damage 60, defense 20,
  KB resist 0.80, `no_collision = true`.
- `Ai::CursedSkull` extended with an `attack_timer` field; `take_ranged_attack`
  returns a shot only for Giant Cursed Skull once every 2 s (type check
  before borrowing `self.ai`).
- `ProjectileType::Shadowflame`: hazard 6×6, damage 50, 900 px/s, through
  blocks, applies Cursed for 4 s; invisible visual (the original texture
  is transparent).
- Spawn: underground roster (post-Plantera is not modeled).
- NPC sprite: `NPC_289`, 52×64 frame, 6 frames.

## Limitations and open questions

- AI speeds/timings and Shadowflame parameters are unconfirmed.
- Semantics of palette frames, `Glow_289` and `Extra_289` are unconfirmed.
- The projectile visual is invisible (in the original it is drawn with dust).
- Pierce (`penetrate = -1`) is not reproduced: the hazard disappears on hit.
