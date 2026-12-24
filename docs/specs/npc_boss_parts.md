# Boss Parts (Servant of Cthulhu, Golem Fist, Skeletron Hand, Phantasmal attacks)

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::ServantOfCthulhu` (id 443), `GolemFistLeft/Right`
(444/445), `SkeletronHand` (446).

## Servant of Cthulhu (original NPC 5)

- Flying Enemy, servant of Eye of Cthulhu, pre-Hardmode.
- 8 HP, contact damage 12, defense 0, KB resist 0%; hitbox 20×20
  (secondary data).
- Flying AI: flies toward the player, passes through blocks.
- Spawns only in Eye of Cthulhu's first phase (3–4 per cycle; more in
  Expert), stops in the second phase.
- Immunities: Confused, Shimmering. No coins; on death grants Hearts/Stars
  (chance not published).
- Texture `NPC_5`: **20×64**, two frames of 20×32 (by alpha profile).
- Implementation: `Npc::servant_of_cthulhu` (20×20, 8 HP, damage 12, defense 0,
  KB 0, no collision, `Ai::Flying`).

## Golem Fist (original NPC 247/248)

- Boss Part, Jungle Temple, Golem Fist AI.
- 10000 HP each, contact damage 59, defense 28, KB resist 100%.
- Fists on chains fly at the player, pass through blocks, are limited by
  range; glow before firing; the lower the HP, the more frequent the launch.
  Not required to kill (the fight ends with Golem's body). No coins or drops.
- Textures `NPC_247`/`NPC_248`: **50×40** each, one frame, mirrored.
- Implementation: `Npc::golem_fist_left/right` (50×40, 10000 HP, damage 59,
  defense 28, KB 1.0, no collision, `Ai::Flying`).

## Skeletron Hand (original NPC 36)

- Boss Part, Dungeon entrance at night.
- 600 HP, contact damage 20, defense 14, KB resist 100%.
- Skeletron Hand AI (style 12): follows the head, swings and tries to deal
  contact damage; passes through blocks. In Expert the hands apply Slow
  (50%, 1–2 s), attack more often and faster; the head gets +25 defense per
  living hand. Killing the head is enough to win.
- Texture `NPC_36`: **58×156**, two frames of 58×78 with different palettes.
- Implementation: `Npc::skeletron_hand` (40×40 provisional, 600 HP, damage 20,
  defense 14, KB 1.0, no collision, `Ai::Flying`).

## Phantasmal attacks (not NPCs)

Research confirmed that Phantasmal Eye (452), Sphere (454), Deathray
(455) and Bolt (462) are Moon Lord **projectiles**, not NPCs: Eye damage 60,
Sphere 80, Deathray 150 (×2 Expert, ×3 Master), all pierce infinitely;
Deathray up to 150 tiles, Eye homes for 1.5 s, Sphere flies at 123 mph after
a 1.37 s delay. Textures: `Projectile_452` 18×32, `Projectile_454` 62×124,
`Projectile_455` 36×14, `Projectile_462` 18×210. Moon Lord and its parts
(396/397/398) already exist in the project; a separate implementation of these
projectiles was not introduced.

## Limitations and open questions

- Exact timings, speeds and hitboxes of the parts are not published; fists
  and hands are modeled as simple flying NPCs without chains or phases.
- Spawning Servants from Eye of Cthulhu is not implemented.
