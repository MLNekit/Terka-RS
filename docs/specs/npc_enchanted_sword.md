# Enchanted Sword

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::EnchantedSword` (internal id 374), shared `Ai::Flying`
without collision.

## Stats (Terraria NPC 84, Classic)

| property | value | confidence |
|---|---|---|
| Type | Flying Enemy, Underground Hallow, Hardmode | high |
| AI | Flying Weapon AI (no gravity or collision) | high |
| Max Life | 200 | high |
| Contact damage | 80 | high |
| Defense | 18 | high |
| KB resist | 60% | high |
| Hitbox | not published (40×40 in the project) | low |
| Debuff | Cursed 33%, 4 s | high |
| Coins | 10S | high |

Drop: Crystallize (chance unconfirmed). Immunities: Poisoned, Bleeding,
On Fire!, Hellfire, Confused. No projectiles.

## AI

- Spins in place for ~2 s, then dashes at the player (~46 mph) through blocks,
  slowing to a stop over ~1.67 s; a hit cancels the attack and starts
  a new 2 s spin.
- Expert/Master: only stat and debuff duration scaling.

## Spawn

- Blocks Pearlstone/Pearlsand/Pink Ice/Hallowed grass and the special «player recently
  acted» conditions. Weights are not published.

## Texture

- `NPC_84`: sheet **82×492**, **6 frames 82×82** (1 column).

## Implementation in the project

- `Npc::enchanted_sword`: 40×40 (provisionally), 200 HP, damage 80, defense 18,
  KB resist 0.60, no collision, `Ai::Flying`.
- Contact: Cursed 4 s with a 1/3 chance.
- Sprite: `NPC_84` (82×82, 6 frames).

## Limitations and open questions

- Hitbox and spawn weights are not published; spin/dash phases are simplified.
