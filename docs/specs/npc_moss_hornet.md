# Moss Hornet

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::MossHornet` (internal id 200), shared `Ai::Hornet`
(same as the regular Hornet), projectile `ProjectileType::Stinger`.

## Characteristics (Terraria NPC 176, Classic)

| property | value | confidence |
|---|---|---|
| Type | Flying Enemy, Hardmode | high |
| AI | Flying AI (aiStyle 5) | high |
| Max Life | 220 | high |
| Contact damage | 70 | high |
| Stinger damage | 60 | high |
| Defense | 22 | high |
| KB resist | 50% | high |
| Hitbox | 34×32 | high |
| Gravity | no; tile collision yes | high |
| npcSlots | 1.5 | high |
| Coins | 6S | high |
| Immunities | Bleeding, Confused, Poisoned, Hemorrhage | high |

Variants: five size keys (Tiny/Little/regular/Big/Giant) on a single
`type = 176` (negative netIDs), not separate NPCs. Drops: Tattered Bee
Wing 1%, Stinger 1/6, banner.

## AI

- Flies toward the player, keeps its distance, aims; no gravity.
- More aggressive than the regular Hornet, flies closer and fires volleys of stingers.
- The trigger, interval, number of stingers per volley and range are not published.
- Does not pass through blocks.
- For the Worthy/Zenith: firing roughly ×2, and a stinger volley on death.

## Stinger projectile (Projectile 55)

| property | value | confidence |
|---|---|---|
| Texture | `Projectile_55` → 10×18, 1 frame | measured |
| Hitbox | 10×10 | high |
| AI | 1 (arrow-like), hostile, penetrate −1 | high |
| Blocks | collides | high |
| Speed | not published (compared to the Dart Trap dart at ~45 tiles/s) | hypothesis |
| Debuff | Poisoned: 33% for 10 s (Classic) | high |
| Destroyed by weapons | no | high |

## Spawn

- Hardmode, Underground Jungle / Bee Hive, Jungle grass blocks are required nearby.
- Weights and limits are not published; `npcSlots = 1.5`.
- The probabilities of the size variants are not published.

## NPC texture

- `NPC_176`: sheet **48×94**, **2 frames 48×47** (1 column).
- All size variants use the same sheet with different scaling (0.8–1.2).
- The semantics of the 2 frames (wing flap) are not confirmed.

## Implementation in the project

- `Npc::moss_hornet`: 34×32, 220 HP, damage 70, defense 22, KB resist 0.50.
- AI: `Ai::Hornet { attack_timer }` reused (shared with the regular Hornet).
- Server: the Hornet/Moss Hornet stinger flies as `ProjectileType::Stinger`; the
  Moss Hornet damage is 60 (12 for the regular Hornet), with a 1/3 chance to apply Poisoned for 10 s.
- Spawn: underground roster (Underground Jungle and Hardmode are not modelled).
- Sprite: `NPC_176`, 48×47 frame, 2 frames.

## Limitations and open questions

- The size variants are not implemented (one type with the regular stats).
- The firing interval and volley, stinger speed and lifetime are not confirmed.
- The Flying AI numbers are not confirmed.
- Whether the contact hit applies Poisoned is not confirmed.
