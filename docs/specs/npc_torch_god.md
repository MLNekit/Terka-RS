# The Torch God

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::TorchGod` (internal id 440), `Ai::Pillar` (dummy).

## Characteristics (Terraria NPC 664, Classic)

| property | value | confidence |
|---|---|---|
| Type | dummy NPC, flagged as boss, does not spawn | high |
| AI | none | high |
| Max Life | 20 | high |
| Damage | 0 | high |
| Defense | 0 | high |
| KB resist | 0% | high |

The NPC exists only for the Bestiary entry; the event is implemented by player
logic. The texture is a torch portrait (`NPC_664` 14×180, the frame split is
not published).

## Torch God event (not an NPC)

- Trigger: ≥ 101 torches in a 41×41 tile area around the player underground, if
  the player has not consumed Torch God's Favor and does not hold it in the inventory.
- Torches fire flaming projectiles one by one (3 per second, damage 40/80/120),
  the player gets Blackout; maximum 200 attacks.
- At ≥ 95 torches fired, **Torch God's Favor** is awarded (Item 5043):
  a toggle that turns regular torches and campfires into biome variants,
  which raises torch luck.

## Texture

- `NPC_664`: **14×180**, 10 frames of 14×18 in the project (unverified grid).

## Implementation in the project

- `Npc::torch_god`: 14×18 (provisional), 20 HP, damage 0, defense 0,
  KB resist 0, stationary (`Ai::Pillar`).
- Sprite: `NPC_664` (14×18, 10 frames).

## Limitations and open questions

- The event itself, the projectiles and the reward are not implemented; the NPC does not spawn in the game.
