# Mourning Wood

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::MourningWood` (internal id 296), `Ai::MourningWood`.

## Stats (Terraria NPC 325, Classic)

| property | value | confidence |
|---|---|---|
| Type | Boss (mini-boss), Pumpkin Moon, Hardmode, post-Plantera | high |
| AI | Mourning Wood AI | high |
| Max Life | 14000 | high |
| Contact damage | 120 | high |
| Defense | 34 | high |
| KB resist | 100% | high |
| Hitbox | not published (60×80 in the implementation) | unconfirmed |
| Debuff | not specified | medium |
| Coins | 1G | medium |

Drops: Spooky Wood 15–30 (100%), one of 5 items (Spooky Hook,
Spooky Twig, Stake Launcher, Cursed Sapling, Necromantic Scroll), a trophy
from wave 15, Witch's Broom (Expert+), Relic and Hexxed Branch (Master).
Immunities: Poisoned, Hemorrhage, Confused, Bleeding, Shimmering.
75 Pumpkin Moon points.

## Projectiles (Terraria Projectile 325–328)

| projectile | id | damage |
|---|---|---|
| Flaming Wood | 325 | 100 (150 at <25% HP) |
| Greek Fire | 326–328 | 80 (100 at <25% HP) |

- Flaming Wood: flies in a straight line, passes through blocks and water.
- Greek Fire: affected by gravity, lies on the ground and burns on contact,
  does not pass through water.
- Debuffs are not specified; speeds and volley patterns are not published.

## AI

- Alternates a volley of Flaming Wood and a stream of Greek Fire.
- Walks on the surface, does not jump; when spawning inside blocks it phases
  toward the player (like Wraith), then moves to open ground.
- The lower the HP, the faster it moves.
- Before attacking it freezes in place (wiki tip).
- Does not despawn after all players die.
- Expert/Master: only stat scaling and drops.
- AI timings, angles and speeds are not published.

## Spawn

- Pumpkin Moon starting from wave 6; a limit of 2 at once.

## Texture

- `NPC_325`: sheet **248×1880**; the project adopted the hypothesis of 8 frames
  of `248×235`.
- Projectiles: Flaming Wood `14×38`, Greek Fire `14×16` / `12×14` / `6×12`.

## Implementation in the project

- `Npc::mourning_wood`: 60×80 (provisionally), 14000 HP, damage 120, defense 34,
  KB resist 1.0.
- `Ai::MourningWood { attack_timer }`: walks at 60 px/s with gravity
  (no jumps), attacks once per 1.5 s.
- Server: 50/50 Flaming Wood (damage 100) or Greek Fire (damage 80,
  gravity 720), 300 px/s.
- New `ProjectileType`: Flaming Wood (61), Greek Fire (62).
- Spawn: added to `PUMPKIN_MOON_ENEMIES` (4 entries); a Hardmode flag
  in the registry entry.
- Sprite: `NPC_325` (hypothesis of 8 frames).

## Limitations and open questions

- Hitbox is not published.
- Exact timings, speeds and volley patterns are not published.
- Attack alternation is simplified to a random 50/50.
- Phasing on spawn and speed growth from HP loss are not implemented precisely.
- Projectile debuffs are unconfirmed.
- The frame slicing of `NPC_325` is unconfirmed.
