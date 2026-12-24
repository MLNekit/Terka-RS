# Party Girl

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::PartyGirl` (internal id 347), shared `Ai::TownNpc`.

## Stats (Terraria NPC 208, Classic)

| property | value | confidence |
|---|---|---|
| Type | Town NPC, party goods vendor | high |
| AI | Passive AI (Confetti Grenade) | high |
| Max Life | 250 | high |
| Damage | 30 | high |
| Defense | 15 | high |
| KB resist | 50% | high |

On death, a 25% chance to drop 30–60 Happy Grenades.

## Shop

Confetti Gun 1S, Confetti 2S, Smoke Bomb 20C, Bubble Wand 5G, Beach Ball
20C, Lava/Plasma Lamp 2G, Fireworks Box 5G, Party Wagon 10G, Pogo Stick 25G,
Party Center 20G, Party Hat 1G, and conditional holiday items, Celebration
80G (after Golem). These items do not exist in the project, so the shop is empty.

## Move-in

- A valid house and 20 other town NPCs in the world, plus a 1/40 chance of a «suitable
  moment» every 2 minutes. In the project there are no conditions: she moves in like a regular
  townsfolk.

## Texture

- `NPC_208`: sheet **40×1288**, **23 frames 40×56** (1 column).

## Implementation in the project

- `Npc::party_girl`: 24×40 (provisionally), 250 HP, damage 30, defense 15,
  KB resist 0.50, `Ai::TownNpc`.
- Sprite: `NPC_208` (40×56, 23 frames).

## Limitations and open questions

- Parties, the shop and the special spawn chance are not implemented.
