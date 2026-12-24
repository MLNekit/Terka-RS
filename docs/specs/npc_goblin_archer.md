# Goblin Archer

Status: research (public wiki + install 1.4.6.2).
Implementation: `NpcType::GoblinArcher` (internal id 304), shared `Ai::SkeletonArcher`.

## Stats (Terraria NPC 111, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Goblin Army, pre-Hardmode | high |
| AI | Fighter AI + bow shooting | high |
| Max Life | 80 | high |
| Contact damage | 20 | high |
| Defense | 6 | high |
| KB resist | 30% (module: 0.7 received knockback) | high |
| Hitbox | 17×36 at scale 0.95 (secondary data) | medium |
| Debuff | none; immune to Bleeding, Confused, Poisoned, Hemorrhage | high |
| Coins | 2S | high |

Drops: Spiky Ball 1–5 (49.75%), Harpoon (0.5%), banner after 200 kills
(item mapping — secondary source, percentages from the official page).

## Projectiles

- Wooden Arrow (hostile), Projectile 81: flies straight, does not pass through
  blocks, is not shot down, damage 22 (Expert 44, Master 66).
- Speed and lifetime are not published.

## AI

- Normal walking toward the player; when the target is in line of sight
  it stops and shoots on a timer.
- Knockback interrupts the attack. Exact timings and range are not published.
- Expert/Master: stat scaling only.

## Spawn

- Goblin Army only: 464/2025 (Group A) and 32/135 (Group B) according to secondary
  data; one kill counts toward the event.

## Texture

- `NPC_111`: sheet **56×1176**, arithmetically **21 frames of 56×56** (1 column);
  the frame count is inferred from the dimensions.

## Implementation in the project

- `Npc::goblin_archer`: 17×36 (secondary data), 80 HP, damage 20, defense 6,
  KB resist 0.30.
- AI: reuses `Ai::SkeletonArcher` (stops and shoots when the target is
  in line of sight).
- Server: arrow projectile `ProjectileType::Arrow`, damage 22, 360 px/s
  (speed is not published, taken from the skeleton archer).
- Spawn: `GOBLIN_ENEMIES` (4 entries), Hardmode flag false.
- Sprite: `NPC_111` (56×56, 21 frames).

## Limitations and open questions

- Exact shooting timings, arrow speed and detection range
  are not published.
- Drops are not modeled (as with most enemies).
