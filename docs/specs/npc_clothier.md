# Clothier

Status: research (public wiki + install 1.4.6.2).
Implementation: `NpcType::Clothier` (internal id 350), shared `Ai::TownNpc`.

## Stats (Terraria NPC 54, Classic)

| property | value | confidence |
|---|---|---|
| Type | Town NPC, clothing vendor | high |
| AI | Passive AI (Skull) | high |
| Max Life | 250 | high |
| Damage | 16 (Skull) | high |
| Defense | 15 | high |
| KB resist | 50% | high |

After being rescued from the Dungeon (Skeletron) this is the same character as the Old Man.
On death he always drops the Red Hat; with the Clothier Voodoo Doll at night he summons
Skeletron.

## Shop

Black/Pink Thread 1G, Familiar set 1G, seasonal and lunar outfits,
Graveyard set, Hardmode sets, pylons. These items do not exist in the project,
so the shop is empty.

## Moving in

- A valid house and defeating Skeletron (no boss-defeat tracker is kept;
  the condition is not modeled).

## Texture

- `NPC_54`: sheet **48×1334**, **23 frames of 48×58** (1 column; 1334/58 = 23).

## Implementation in the project

- `Npc::clothier`: 24×40 (provisional), 250 HP, damage 16, defense 15,
  KB resist 0.50, `Ai::TownNpc`.
- Sprite: `NPC_54` (48×58, 23 frames).

## Limitations and open questions

- The shop, Old Man and Skeletron summon are not implemented.
