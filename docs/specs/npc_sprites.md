# NPC sprites: id mapping and frame grids

Status: research (public sources + read-only game installation).
Implementation: `crates/terraria-client/src/npc_sprites.rs`.

Internal `NpcType` ids (e.g. `Slime = 2`, `Zombie = 41`, `CaveBat = 7`)
do not match Terraria ids (`Blue Slime = 1`, `Zombie = 3`, `Cave Bat = 49`),
so the mapping goes by type name.

## Mapping NpcType → Terraria NPC

Texture dimensions were obtained by decoding `Content/Images/NPC_<id>.xnb` from the
installation; ids were checked against the NPC IDs list on terraria.wiki.gg.

| NpcType | Terraria id | Texture | Size | Confidence |
|---|---|---|---|---|
| Slime | 1 (Blue Slime) | NPC_1 | 32×52 | id verified, representative |
| DemonEye | 2 | NPC_2 | 38×48 | verified |
| EyeOfCthulhu | 4 | NPC_4 | 110×996 | verified |
| KingSlime | 50 | NPC_50 | 174×720 | verified |
| QueenBee | 222 | NPC_222 | 172×1824 | verified |
| CaveBat | 49 | NPC_49 | 44×160 | verified |
| Skeletron | 35 (head) | NPC_35 | 114×264 | verified (arms 36) |
| EaterOfWorlds | 13 (head) | NPC_13 | 46×90 | verified (body 14, tail 15) |
| EaterOfWorldsSegment | 14 (body) | NPC_14 | 46×90 | verified |
| BrainOfCthulhu | 266 | NPC_266 | 200×1456 | verified |
| Creeper | 267 | NPC_267 | 34×34 | verified |
| Harpy | 48 | NPC_48 | 100×516 | verified |
| Zombie | 3 | NPC_3 | 38×144 | verified |
| Vulture | 61 | NPC_61 | 78×360 | verified |
| Hornet | 42 | NPC_42 | 48×120 | verified |
| WallOfFlesh | 113 (mouth) | NPC_113 | 142×212 | verified (eye 114) |
| DukeFishron | 370 | NPC_370 | 202×1298 | verified |
| QueenSlime | 657 | NPC_657 | 360×1952 | verified |
| TheDestroyer | 134 (head) | NPC_134 | 50×102 | verified (body 135, tail 136) |
| Plantera | 262 | NPC_262 | 116×1232 | verified |
| Golem | 245 (body) | NPC_245 | 186×1218 | verified (head 246, fists 247/248) |
| MoonLord | 398 (core) | NPC_398 | 60×410 | verified, representative (head 396, hand 397) |
| EmpressOfLight | 636 | NPC_636 | 166×352 | verified |
| SkeletronPrime | 127 | NPC_127 | 140×940 | verified |
| Retinazer | 125 | NPC_125 | 110×1200 | verified |
| Spazmatism | 126 | NPC_126 | 110×1200 | verified |
| LunaticCultist | 439 | NPC_439 | 46×1024 | verified (clone 440) |
| Deerclops | 668 | NPC_668 | 1090×1200 | verified |
| MartianSaucer | 392 | NPC_392 | 210×384 | verified (turret 393, cannon 394, core 395) |
| PrimeArm | 128 (cannon) | NPC_128 | 38×76 | guess (arms 128–131) |
| Goblin | 26 (Peon) | NPC_26 | 40×896 | guess (goblins 26–29, 471) |
| BloodZombie | 489 | NPC_489 | 40×414 | verified |
| Drippler | 490 | NPC_490 | 34×352 | verified |
| Mothron | 477 | NPC_477 | 156×720 | verified |
| Vampire | 159 | NPC_159 | 40×840 | verified (bat form 158) |
| Pumpking | 327 | NPC_327 | 102×1368 | verified (blade 328) |
| Scarecrow | 305 | NPC_305 | 44×420 | verified, representative (305–314) |
| Hellhound | 329 | NPC_329 | 68×440 | verified |
| Poltergeist | 330 | NPC_330 | 72×656 | verified |
| ZombieElf | 338 | NPC_338 | 46×720 | verified (339/340 variants) |
| IceQueen | 345 | NPC_345 | 250×1260 | verified |
| GingerbreadMan | 342 | NPC_342 | 36×144 | verified |
| PirateDeckhand | 212 | NPC_212 | 40×896 | verified |
| PirateCorsair | 213 | NPC_213 | 60×896 | verified |
| FlyingDutchman | 491 | NPC_491 | 590×534 | verified (cannon 492) |
| MartianDrone | 388 | NPC_388 | 66×72 | verified |
| Everscream | 344 | NPC_344 | 240×1900 | verified |
| IceSlime | 147 | NPC_147 | 32×52 | verified |
| Frankenstein | 162 | NPC_162 | 40×840 | verified |
| SwampThing | 166 | NPC_166 | 40×650 | verified |
| Skeleton | 21 | NPC_21 | 40×840 | verified |
| SkeletonArcher | 110 | NPC_110 | 60×1200 | verified |
| DarkCaster | 32 | NPC_32 | 40×336 | verified |

## Frame layout of priority NPCs

Method: a frame was determined by runs of fully transparent rows in the actual
texture. All sheets are a single column of frames: frame `n` = row `n`,
`frameY = n × frameHeight`. Frame purpose (idle/walk/attack) is not confirmed by the source.

| NpcType | Frame w×h | Rows | Animation estimate | Mirroring |
|---|---|---|---|---|
| Slime | 32×26 | 2 | 0 squashed, 1 jump | by direction |
| DemonEye | 38×24 | 2 | blinking | by direction |
| Zombie | 38×48 | 3 | walk cycle | by direction |
| CaveBat | 44×40 | 4 | wing flap | by direction |
| Harpy | 100×86 | 6 | flight + feather throw | by direction |
| Hornet | 48×40 | 3 | flight | by direction |
| Skeleton | 40×56 | 15 | ~12 walk + 3 swing | by direction |
| SkeletonArcher | 60×60 | 20 | walk + bow | by direction |
| DarkCaster | 40×56 | 6 | walk + cast | by direction |
| EyeOfCthulhu | 110×166 | 6 | 2 phases × 3 frames | by direction |
| KingSlime | 174×120 | 6 | jump/land/teleport | by direction |
| QueenBee | 172×152 | 12 | flight + dash | by direction |

## Open questions

- Exact animation frame indices and timings are not confirmed; a
  behavior source or frame-by-frame capture of the original is needed.
- There is no vertical mirroring; sheets are drawn "facing right".
- Lighting is not applied to sprites yet.

## Frame layout of the remaining NPCs

Continuation of table 2 (same method: runs of transparent rows/columns in the actual texture, with silhouette checks of adjacent cells).

| NpcType | texture | frame w×h | columns × rows | total | confidence |
|---|---|---|---|---|---|
| Skeletron | NPC_35 | 114×132 | 1×2 | 2 | verified |
| EaterOfWorlds | NPC_13 | 46×90 | 1×1 | 1 | verified |
| EaterOfWorldsSegment | NPC_14 | 46×90 | 1×1 | 1 | verified |
| BrainOfCthulhu | NPC_266 | 200×182 | 1×8 | 8 | verified |
| Creeper | NPC_267 | 34×34 | 1×1 | 1 | verified |
| Vulture | NPC_61 | 78×60 | 1×6 | 6 | verified |
| WallOfFlesh | NPC_113 | 142×106 | 1×2 | 2 | verified |
| DukeFishron | NPC_370 | 202×162 | 1×8 | 8 | verified |
| QueenSlime | NPC_657 | 180×122 | 2×16 | 24 of 32 | verified; column order unconfirmed |
| TheDestroyer | NPC_134 | 50×102 | 1×1 | 1 | verified |
| Plantera | NPC_262 | 116×154 | 1×8 | 8 | verified |
| Golem | NPC_245 | 186×174 | 1×7 | 7 | verified |
| MoonLord | NPC_398 | 60×82 | 1×5 | 5 | verified (core) |
| EmpressOfLight | NPC_636 | 166×176 | 1×2 | 2 | verified |
| SkeletronPrime | NPC_127 | 140×156 | 1×6 | 6 | guess (940 = 6×156 + 4) |
| Retinazer | NPC_125 | 110×200 | 1×6 | 6 | verified |
| Spazmatism | NPC_126 | 110×200 | 1×6 | 6 | verified |
| LunaticCultist | NPC_439 | 46×64 | 1×16 | 16 | verified |
| Deerclops | NPC_668 | 218×240 | 5×5 | 25 | verified |
| MartianSaucer | NPC_392 | 210×96 | 1×4 | 4 | verified |
| PrimeArm | NPC_128 | 38×76 | 1×1 | 1 | guess |
| Goblin | NPC_26 | 40×56 | 1×16 | 16 | verified |
| BloodZombie | NPC_489 | 40×46 | 1×9 | 9 | verified |
| Drippler | NPC_490 | 34×44 | 1×8 | 8 | verified |
| Mothron | NPC_477 | 156×120 | 1×6 | 6 | verified |
| Vampire | NPC_159 | 40×56 | 1×15 | 15 | verified |
| Pumpking | NPC_327 | 102×114 | 1×12 | 12 | verified |
| Scarecrow | NPC_305 | 44×70 | 1×6 | 6 | verified |
| Hellhound | NPC_329 | 68×44 | 1×10 | 10 | verified |
| Poltergeist | NPC_330 | 72×82 | 1×8 | 8 | verified |
| ZombieElf | NPC_338 | 46×48 | 1×15 | 15 | verified |
| IceQueen | NPC_345 | 250×210 | 1×6 | 6 | verified |
| GingerbreadMan | NPC_342 | 36×48 | 1×3 | 3 | verified |
| PirateDeckhand | NPC_212 | 40×56 | 1×16 | 16 | verified |
| PirateCorsair | NPC_213 | 60×56 | 1×16 | 16 | verified |
| FlyingDutchman | NPC_491 | 590×534 | 1×1 | 1 | verified (single whole sprite) |
| MartianDrone | NPC_388 | 66×36 | 1×2 | 2 | verified |
| Everscream | NPC_344 | 240×190 | 1×10 | 10 | verified |
| IceSlime | NPC_147 | 32×26 | 1×2 | 2 | verified |
| Frankenstein | NPC_162 | 40×56 | 1×15 | 15 | verified |
| SwampThing | NPC_166 | 40×50 | 1×13 | 13 | verified |

### Disputed sheets

- **SkeletronPrime**: the sheet does not divide evenly (6 heads × 2 color variants, alpha repeats every 470); the 156 slice is the best, but not exact.
- **QueenSlime**: two columns of 180; the right one is filled for only 8 rows.
- **Deerclops**: a full 5×5 grid.
- **FlyingDutchman**: not a grid, one single whole image.
- **DukeFishron**: 8×162 plus 2 spare rows.
- **Scarecrow**: the period is irregular (66–72), 70 was chosen based on the monotonic nod.

The frame order in multi-column sheets (QueenSlime, Deerclops) is currently row-major in the implementation; this is unconfirmed.

## Frame semantics (1.4.6.2)

Source: decompiled 1.4.6.2 reference (behavior facts only, no code) and the
`npcFrameCount` array, cross-checked with decoded textures. The public wiki added no new facts.

### General rules

1. For single-column sheets `frameY = index × frame height`. For multi-column bosses (QueenSlime 2×16, Deerclops 5×5) the index is global and mapped onto the grid.
2. There are no separate death or hurt frames: death removes the NPC, damage is shown as a flash.
3. Direction: ground NPCs flip horizontally; some flying ones rotate along their velocity vector.
4. Most regular enemies have no separate attack animation.
5. Tempo is set by `frameCounter`: a threshold in ticks, sometimes depending on `|vx|`, speed or AI state.

### Rules by family

- **Slime / IceSlime**: one continuous cycle, 8 ticks per frame, speeds up when moving and jumping.
- **Fighter**: idle 0, air 1, walk 2…N−1; threshold 6, counter `2·|vx|+1`. In Skeleton, Vampire, BloodZombie the jump frame is forced to 0. Zombie and GingerbreadMan: 0→1→2→1 with thresholds 8/16/24/32.
- **Flying / flap**: DemonEye, CaveBat, Harpy, Poltergeist, Drippler — continuous cycle; Hornet — ping-pong 0→1→2→1; Vulture: 0 — idle, 1–5 — flight.
- **CaveBat**: `npcFrameCount[49] = 5`, frame 44×32, cycle 0–3, frame 4 unused (fixed in the implementation).
- **Harpy**: 6 frames, 5 ticks; no separate "feather throw" in the frames.
- **Hornet**: 3 frames, ping-pong, 2 ticks per pose.
- **Vulture**: 6 frames, 5 ticks.
- **Worm / segment**: head/body/tail of Eater and Destroyer, Creeper, PrimeArm are static, orientation is by rotation; Destroyer's body switches 0–1 by AI state.
- **Boss series**: the sheet is a set of states (phase/attack/dash), not a cycle.

### State table

| NpcType | idle | movement | attack | tempo |
|---|---|---|---|---|
| Slime, IceSlime | whole sheet | same cycle | none | 8 |
| DemonEye | whole sheet | same cycle | none | 8 |
| CaveBat | none | 0–3 | none | 6 |
| Harpy | none | 0–5 | none | 5 |
| Hornet | none | ping-pong 0–1–2–1 | none | 2 |
| Vulture | 0 | 1–5 | none | 5 |
| Poltergeist | none | 0–7 | none | 8 |
| Drippler | none | 0–7 | none | 7 |
| Mothron | none | 0–5 | none | threshold 6, counter `speed/4+1` |
| WallOfFlesh | 0 when attacking | 0–1 | hold 0 | 12, partial |
| MartianDrone | — | 0–1 | none | 6 |
| MoonLord (core) | 0 when AI[0]≤0 | 0–4 | none | 6 |
| Everscream | none | 0–9 | none | 5 |
| Pumpking | from AI[3] | 0–11 | AI[3] states | 6, partial |
| EmpressOfLight | 0 | 1 (phase 2) | — | state, partial |
| Skeletron | 0 | 1 only in special seed | — | static |
| PrimeArm, FlyingDutchman, EaterOfWorlds, EaterOfWorldsSegment, Creeper | 1 frame | none | none | rotation |
| TheDestroyer | head/tail 1 frame | body 0–1 | — | no timer |
| QueenSlime | ground 0–3 | up 4–7/20–23, down 8–10 | 10–12 | 2×16, partial |
| Deerclops | 0 | 2–11 | 12–24 | partial |
| BrainOfCthulhu | 0–3 | 4–7 | — | 7, partial |
| Plantera | 0–3 not shown | 4–7 | — | 7 |
| Golem | 0–4 by AI[1] | — | frame 1 when AI[0]=1 | state, partial |
| DukeFishron | 0–5 | 0–5 | 6–7 | 5 (phase 2 — 4), partial |
| QueenBee | 0–3 | 4–11 | — | 5, partial |
| KingSlime | 0–3 | 4–5 | — | ground 8, air 4 |
| EyeOfCthulhu, Retinazer, Spazmatism | 0–2 | 0–2 | 3–5 when AI[0]>1 | 7 |
| SkeletronPrime | 0–1 | 3–4 | 2 and 5 | 12 |
| LunaticCultist | by state | — | 0–15 | 5, partial |
| MartianSaucer | — | 0–3 | attack window | 6 |
| Zombie, GingerbreadMan | 0 | 0→1→2→1 | none | thresholds 8/16/24/32 |
| Skeleton, Goblin, Vampire, Frankenstein, PirateDeckhand, PirateCorsair, ZombieElf, BloodZombie | 0 (BloodZombie 1) | 2…N−1 | none | threshold 6, `2·|vx|+1` |
| DarkCaster | 0 | — | 1 | 2 = air, state |
| SkeletonArcher | air 0 | 6–19 | 1–5 by AI[2] | threshold 6, `3·|vx|` |
| Scarecrow | 0 | — | — | by speed |
| Hellhound | 2/3 | 2–9 | none | threshold 4, `0.4·|vx|` |
| SwampThing | 0–5 | 7–12 | none | 7/9 |

The implementation currently uses a single continuous cycle; switching to the state table is recorded as the next task.
