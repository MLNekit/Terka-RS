# Angler

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Angler` (internal id 319), shared `Ai::TownNpc`.

## Characteristics (Terraria NPC 369, Classic)

| property | value | confidence |
|---|---|---|
| Type | Town NPC (when rescued while bound), does not sell goods | high |
| AI | Passive AI | high |
| Environment | Ocean when rescued, then any valid house | high |
| Max Life | 250 | high |
| Defense | 15 | high |
| KB resist | 50% | high |
| Damage | 10 (Frost Daggerfish; contact damage is not published separately) | medium |
| Drops | none | high |

Sleeping Angler is a separate NPC 376 (`No AI`), woken by interaction;
after waking he moves into a free house. A rescued Angler can move in again
after death. Prefers Ocean, dislikes Desert.

## Texture

- `NPC_369`: sheet **40×1334**. Arithmetically 23 frames of 40×58, but the split
  is not published (inferred from the dimensions).

## Implementation in the project

- `Npc::angler`: 24×40 (provisional), 250 HP, damage 10, defense 15,
  KB resist 0.50, `Ai::TownNpc`.
- Move-in: `update_town_npcs` now checks `[Truffle, Angler]`; an occupied
  house is immediately added to `occupied` so that two NPCs do not take one house.
- Sprite: `NPC_369` (40×58, 23 frames).
- Quests: table of 41 quest fish, daily selection and `QuestState` in
  `terraria-entities::fishing`; the reward mechanics are described in
  docs/specs/fishing.md.

## Limitations and open questions

- Sleeping Angler, rescue from Ocean and throwing Frost Daggerfish
  are not implemented.
- Quest dialogue, giving and rewards are not connected to the NPC yet.
- Hitbox and exact frame grid are not published.
