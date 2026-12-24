# Old One's Army (Eternia Crystal, Dark Mage, Ogre, Betsy)

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::EterniaCrystal` (id 429), `DarkMageT1/T3` (431/432),
`OgreT2/T3` (433/434), `Betsy` (430).

## Eternia Crystal (original NPC 548)

- Friendly background object, Eternia Crystal AI, damage 0, KB resist 100%.
- Life by tier: T1 1000, T2 3000, T3 5000 (Expert/Master ×2/×3);
  defense 14/18/20.
- Event objective: enemies prioritize attacking the crystal; at 0 HP the event
  is lost. Immune to explosive damage, vulnerable to Rotten Eggs.
- Placed on an Eternia Crystal Stand (requires a flat platform ≥61 tiles on
  each side); after a 5-second countdown the invasion begins.
- Implementation: `Npc::eternia_crystal` (T1: 1000 HP, defense 14, 40×30
  provisional, `Ai::Pillar` — stationary).

## Dark Mage (original NPC 564 T1 / 565 T3)

| tier | Life | Contact damage | Defense | KB |
|---|---|---|---|---|
| T1 | 800 | 40 | 18 | 100% |
| T3 | 4000 | 90 | 38 | 100% |

- "Dark Mage AI" (custom), hovers slightly above the ground, passes through
  blocks.
- Attacks: Dark Energy (bolt, 80 damage), healing rune (radius 62.5 tiles,
  heals enemies up to 500 HP), summoning Old One's Skeletons (200 NPC limit).
- Textures `NPC_564`/`NPC_565` are identical: **600×972** (the 5×9 grid is not
  published).
- Implementation: 60×80 (provisional), `Ai::Flying`; attacks and runes are not
  modeled.

## Ogre (original NPC 576 T2 / 577 T3)

| tier | Life | Contact damage | Defense | KB |
|---|---|---|---|---|
| T2 | 5000 | 70 | 34 | 100% |
| T3 | 13000 | 90 | 40 | 100% |

- Attacker AI: slowly walks toward the crystal, swings its club (×1.75 contact
  damage), jumps with a shockwave (~10 blocks) and spits Ogre Spit (applies
  Oozed for 15 s to those standing nearby).
- Textures `NPC_576`/`NPC_577` are identical: **1162×1740**, 5 columns ×
  10 rows (frame 232×174).
- Implementation: 80×90 (provisional), `Ai::Skeleton`; club, stomp and spit
  are not modeled.

## Betsy (original NPC 551)

- Old One's Army boss (wave 7 T3): 50000 HP, contact damage 80,
  defense 38, KB resist 100%.
- Attacks: two charges, a flyby with fire breath (On Fire! 100%, 7–10 s),
  a charge, six Fireballs, a loop, breath again, a roar that summons an
  Etherian Wyvern.
- Texture `NPC_551`: **302×1870**, 11 frames 302×170.
- Implementation: 150×100 (provisional), `Ai::Flying`; attacks are not modeled.

## Event conditions

- Start: Eternia Crystal on a stand (Tavernkeep). Tier 1 is available after
  Eater of Worlds/Brain of Cthulhu (5 waves), Tier 2 after a mechanical boss
  (7 waves, Ogre), Tier 3 after Golem (7 waves, Dark Mage/Ogre, Betsy).
- Winning T3 awards Defender Medals. Anti-cheat — Creative Shock.

## Implementation and limitations

- All five NpcTypes are added with Classic stats; AI is simplified (stationary
  crystal, flight/fighter for bosses).
- The event, waves, portals, attacks and drops are not implemented.
- Hitboxes are not published, except for module data that is missing in some
  places.
