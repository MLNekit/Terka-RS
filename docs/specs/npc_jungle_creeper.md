# Jungle Creeper

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::JungleCreeper` (internal id 199), `Ai::Climber`.

## Characteristics (Terraria NPC 236/237, Classic)

| property | value | confidence |
|---|---|---|
| Max Life | 400 | high |
| Contact damage | 100 | high |
| Defense | 28 | high |
| KB resist | 75% | high |
| Immunities | Bleeding, Hemorrhage, Poisoned | high |
| Hitbox | not published (50×20 in the implementation, family estimate) | unconfirmed |
| Debuff | Acid Venom, 10%, 4 s | high |
| Projectile | Web Spit (472), Expert only: 36 damage, Webbed 0.5–2.5 s | high |
| Coins | 10S | high |

Drops: coins and the banner only.

## AI

- Fighter AI on the ground, Spider AI on a wall (switches based on the background wall).
- Climbs walls, including the ceiling; passes through platforms; cannot fit
  into a shaft 2 tiles wide.
- In the original, the ground and wall variants are different ids (236/237).
- Web Spit: 3 s cooldown, pause when there is no target/line of fire, +0.33–1 s on damage.
- Exact speeds and accelerations are not published.

## Textures

- `NPC_236` (ground): sheet **84×140**, **5 frames 84×28** (1 column).
- `NPC_237` (wall): sheet **60×248**, **4 frames 60×62** (1 column).
- Frame semantics are not confirmed (walking and climbing cycles).

## Implementation in the project

- `Npc::jungle_creeper`: 50×20, 400 HP, damage 100, defense 28, KB resist 0.75.
- AI: `Ai::Climber` (shared with spiders): climbs background walls, walks
  without them.
- Client: the ground texture `NPC_236` and the wall texture `NPC_237` via `wall_sprite`.
- Contact: 10% chance to apply Acid Venom (4 s).
- Spawn: underground roster (Underground Jungle and Hardmode are not modelled).

## Limitations and open questions

- Hitbox is not published.
- Web Spit (Expert) is not implemented.
- Fighter/Spider AI speeds/accelerations are not confirmed.
- The frame semantics of both sheets are not confirmed.
- Whether the "on the wall" variant's damage differs is not confirmed.
