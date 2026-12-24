# Player sprite: composition and layout

Status: research (public wiki + install 1.4.6.2 read-only).
Implementation: `crates/terraria-client/src/player_sprites.rs` (frame 0 for now).

## Texture names

In 1.4.6.2 the files are named `Player_<variant>_<textureID>.xnb`, not
`Player_Head*`:

- `variant` = character style: 0 MaleStarter, 1 MaleSticker, 2 MaleGangster,
  3 MaleCoat, 4 FemaleStarter, 5..7 female counterparts, 8/9 dresses, 10/11 mannequins.
- `textureID`: 0 Head, 1 EyeWhites, 2 Eyes, 3 TorsoSkin, 4 Undershirt,
  5 Hands, 6 Shirt, 7 ArmSkin, 8 ArmUndershirt, 9 ArmHand, 10 LegSkin,
  11 Pants, 12 Shoes, 13 ArmShirt, 14 Extra, 15 EyeBlink.
- Hair: `Player_Hair_<n>.xnb` (default n = 1), under a hat `Player_HairAlt`.

## Default male character (variant 0)

| part | file | size | frame | frames |
|---|---|---|---|---|
| Head | Player_0_0 | 40×1118 | 40×56 | 20 |
| EyeWhites | Player_0_1 | 40×1118 | 40×56 | 20 |
| Eyes | Player_0_2 | 40×1118 | 40×56 | 20 |
| TorsoSkin | Player_0_3 | 360×224 | 40×56 | atlas 9×4 |
| Undershirt | Player_0_4 | 360×224 | 40×56 | atlas 9×4 |
| Hands | Player_0_5 | 360×224 | 40×56 | atlas 9×4 |
| Shirt | Player_0_6 | 360×224 | 40×56 | atlas 9×4 |
| ArmSkin | Player_0_7 | 360×224 | 40×56 | atlas 9×4 |
| ArmUndershirt | Player_0_8 | 360×224 | 40×56 | atlas 9×4 |
| ArmHand | Player_0_9 | 360×224 | 40×56 | atlas 9×4 |
| LegSkin | Player_0_10 | 40×1120 | 40×56 | 20 |
| Pants | Player_0_11 | 40×1120 | 40×56 | 20 |
| Shoes | Player_0_12 | 40×1120 | 40×56 | 20 |
| ArmShirt | Player_0_13 | 360×224 | 40×56 | atlas 9×4 |
| EyeBlink | Player_0_15 | 40×168 | 40×56 | 3 |
| Hair | Player_Hair_1 | 40×784 | 40×56 | 14 |

The female default is variant 4: the same body/clothing parts; there are no
`4_0/4_1/4_2/4_15` files, so the head and eyes are probably taken from variant 0 (unconfirmed).

## Frames

- Simple sheets: a vertical strip of 40×56. Head/eyes — 20 frames,
  legs/pants/shoes — 20, eyelid — 3, hair — 14.
- Composite sheets (9×4 atlas): frame index = `bodyFrame` (0–19), the cell
  is selected by the composition table. Front arm by frames 0–19:
  X = 2,3,4,5,6,2,3,4,4,4,4,3,3,3,5,6,6,5,3,3; Y = 0 for 0–4 and 1 for 5–19.
  Back arm — the same X, Y+2. Torso (0,0), shoulders (0,1)/(1,1).
- Meaning: 0 — standing; 5 — jump; 6 — flying/swimming; 7–19 — walk cycle;
  1–4 — item-use poses. Hair: `clamp(bodyFrame − 6, 0, 13)`.

## Position and order

- A 40×56 cell is placed at `Position + (−10, −10)` (hitbox 20×42),
  origin of the head (20, 22.4), body (20, 28), legs (20, 42).
- Back → front: back hair; back arm; torso and leg skin; pants;
  shoes; back shirt shoulder; torso (undershirt, shirt); face (head, eye
  whites, eyes, blink); front hair; item; front arm.
- By default `weaponDrawOrder = BehindFrontArm`: the item (layer 27) is drawn
  UNDER the front arm (layer 28). Exceptions: item 4952 — behind the back arm,
  the golf club in a special phase — on top of the front arm.
- Direction: `FlipHorizontally` when direction = −1; the arm/shoulder offsets
  change sign with the direction.

## Item use animation

Source: the 1.4.6.2 reference (behavioral facts) + hand texture measurements.

- `itemAnimation` decreases from `itemAnimationMax` to 0, one tick = one frame.
  `bodyFrame` for rows 1–4: 1 arm up, 2 up-forward, 3 forward, 4 down-forward.
  `legFrame` is not controlled by the item animation.
- Hand position in the frame (front arm): 0 = (12,39), 1 = (10,20),
  2 = (25,20), 3 = (27,34), 4 = (25,39). Matches the original's offset table.
- Styles (`Item.useStyle`): 0 None, 1 Swing (swords, pickaxes, hammers, axes),
  2 EatFood, 3 Thrust, 4 HoldUp, 5 Shoot (bows, guns, pistols, staves),
  6 DrinkLong, 7 DrinkOld, 8 GolfPlay, 9 DrinkLiquid, 10 Hidden,
  11 MowTheLawn, 12 Guitar, 13 Rapier, 14 RaiseLamp, 15 HoldOrb, 16 PlaySound.
- Swing: frames 1→2→3 by progress (>, >1/3, otherwise), item rotation
  `(anim/max − 0.5)·(−dir)·3.5 − 0.3·dir` rad; the hitbox expands toward the end.
- Shoot: frame 3 by default, 2 when aiming up, 4 when aiming down. The shot fires on the first
  tick of the animation, then `itemTime = useTime`; repeats every `useTime` if
  `useTime < useAnimation` and the button is held. A bow and a gun do not
  differ by animation, only by item data.
- Digging: there is no separate style, the pickaxe uses Swing; tile damage is dealt
  when `toolTime == 0` and the button is held, so 1–2 hits occur per swing.

### Drinking and eating (useStyle 9/2)

Notation: `dir` = direction, `ratio = itemAnimation / itemAnimationMax`,
`t = clamp((1 − ratio) / 0.7, 0, 1)`, `MountedCenter` = hitbox center.

- **DrinkLiquid (potions, 17 ticks)**: body frame 0; the front arm is composite,
  rotation `dir·(−π/5 − (2π/5)·t)` (from −36° to −108° at dir=1), atlas row
  Full (Y=0), X=2; the back arm is normal (2,2). Item rotation
  `t·(−dir)·2 + 0.7·dir`; position
  `MountedCenter + (hand − MountedCenter)·k + (dir·s, 0)`, where
  `k = lerp(1.5, 1.2, t)`, `s = lerp(8, 2, t)`.
- **Composite arm hand**: `φ = θ + π/2`, `u = (cos φ, sin φ)`, `L = 10`
  (Full; 8/6/4 for the other stretches);
  at dir=1 `hand = MountedCenter + u·L + (−4,−2) + R(φ)(0,3)`,
  at dir=−1 `+ (+4,−2) + R(φ)(0,−3)`.
- **Front arm pivot**: `(20 − 5·dir, 28)` in the cell; back arm —
  `(20 + 6·dir, 28 + 2·grav)`; sleeves — `(20, 28)`.
- **EatFood**: body frame 3; both arms `−π/2·dir`; stretch
  Full→3/4→Quarter→None by phases (p ≤ 0.25 / 0.5 / 0.75 / beyond); the item at
  `MountedCenter + ((n + 10 − W/2)·dir, H/2 − 4)`, n = 8/6/4/2, rotation 0.
- Layer order in the hand: item → front arm → front shoulder.
- Implemented: DrinkLiquid (composite front arm, hand, item) and
  EatFood (composite front and back arms, stretch stages). The exact item
  offset for food depends on the item frame size (W×H) and is currently
  approximated; the back arm in the drinking pose stays normal.

### Holding (holdStyle)

When `itemAnimation == 0` and `holdStyle` is non-zero, the original uses separate
poses: 1 HoldFront → frame 3, 2 HoldUp → frame 2, 3 HoldHeavy → frame 3,
4 HoldGolfClub → frame 0, 5 HoldGuitar → frame 3, 7 HoldRadio → frame 11;
6 HoldLamp, 8 HoldOrb and 9 DrinkLiquid are drawn with special composite arms.
`ItemCheck_ApplyHoldStyle` additionally sets composite arms and exact
item offsets. The implementation has `PlayerLook.hold_style` and the table
`hold_style(item)` for prototype items; so far only the torch is confirmed
(`HoldFront`), the other items are held in the base pose until the table
is filled in.

## Open questions

- The atlas cell semantics for item-use poses are not confirmed.
- The head/eye fallback for styles 1–9 has not been checked.
- The exact animation offsets (`headPosition`/`bodyPosition`/`legPosition`)
  have not been measured.
