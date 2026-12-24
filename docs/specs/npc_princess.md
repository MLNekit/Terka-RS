# Princess

Status: research (public wiki + install 1.4.6.2).
Implementation: `NpcType::Princess` (internal id 354), shared `Ai::TownNpc`.

## Stats (Terraria NPC 663, Classic)

| property | value | confidence |
|---|---|---|
| Type | Town NPC, vendor, Hardmode (after Plantera) | high |
| AI | Passive AI (Royal Resonance) | high |
| Max Life | 250 | high |
| Damage | 10 | high |
| Defense | 15 | high |
| KB resist | 50% | high |

On death in Hardmode a 12.5% chance to drop the Resonance Scepter.

## Shop

Royal Tiara/Blouse/Dress 50G, Royal Scepter 1P, Glass Slipper 1P,
Prince set 50G, potted crystals and paintings 10G, Bernie's Button 25G,
Royal Romance 10G (after King/Queen Slime), Music Box 10G (after Moon Lord),
special items Celebration Mk 10/Zenith. These items do not exist in the project,
so the shop is empty.

## Moving in

- A valid house and all other town NPCs (except Santa and pets) — in practice
  after Plantera. Not modeled.

## Texture

- `NPC_663`: sheet **40×1288**, **23 frames of 40×56** (verified by the alpha channel
  via System.Drawing: 23 bands with a step of 56).

## Implementation in the project

- `Npc::princess`: 24×40 (provisional), 250 HP, damage 10, defense 15,
  KB resist 0.50, `Ai::TownNpc`, Hardmode flag.
- Sprite: `NPC_663` (40×56, 23 frames).

## Limitations and open questions

- The shop and the moving-in condition are not implemented.
