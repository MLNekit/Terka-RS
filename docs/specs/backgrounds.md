# Background layers

Status: partial (styles confirmed, positioning unconfirmed)
Source: `RustTest.wld`, 1.4.6.2 installation, 1.4.x behavior reference,
reference captures at 1920×1080.

## Styles

- The world header stores 13 style selectors: treeBG1, corrupt, jungle, snow,
  hallow, crimson, desert, ocean, mushroom, underworld, treeBG2..4.
- RustTest: `[51,1,5,0,2,3,2,5,2,0,9,2,6]`.
- For `treeBG1 = 51`, the surface forest resolves to mountains `[93, 94]` and
  the forest set `[-1, -1, 11]`.
- The cloud background is a separate state: `cloudBGActive`, `numClouds`, `wind`.
  In RustTest: `cloudBGActive` is negative (inactive at save time),
  `numClouds = 157`, `wind = 0.1789`.

## Positioning (hypothesis from the reference)

General expressions (screenPosition is the top-left point of the visible area
in world pixels):

- `bgStartX = int(-IEEERemainder(screenX·parallax, bgWidthScaled) - bgWidthScaled/2)`,
  tiling with a step of `bgWidthScaled`.
- `num3 = -(screenY - 300) / (worldSurface·16)`.
- `scAdj`: `num = worldSurface·16 / (screenY + screenHeight)`;
  `num2 = max(0, maxTilesY·0.15·16 - screenY) · 0.00025`;
  `num *= 0.45 - num2²`; then `num *= -500` when `maxTilesY <= 1200`, `-300` when
  `<= 1800`, otherwise `-150`.
- `screenPosition = (playerBottomX - 960, playerBottomY - 21 - 540)` for 1920×1080:
  spawn `(2095, 232)` gives `(32568, 3151)`.

Y per layer:

- Background_93: `top = num3·1300 + 1090 + scAdj + 30 - 50`
- Background_94: `top = num3·1400 + 1260 + scAdj + 30`
- Background_11: `top = num3·2100 + 2000 + scAdj - 150`

| layer | texture | parallax | scale | bgStartX | bgTopY |
|---|---|---|---|---|---|
| 0 | Background_93 | 0.15 | 2.00 | -1813 | 88.53 |
| 1 | Background_94 | 0.20 | 2.30 | -625 | 254.70 |
| 2 | Background_11 | 0.49 | 2.68 | -866 | 437.87 |

Intermediate values for this frame: `num3 = -0.5383`, `scAdj = -281.64`.

## Measurements against the reference

- `bg_11` at ×2.68: the best 48×48 patch is `(520,226)`, score **0.939**.
- Texture position from this patch: `(-160,-102)`; predicted `(-866,438)`,
  discrepancy `(706,−540)` (540 = half the screen height).
- Full correlation at the found position: **0.224**.
- `bg_11` at ×1.34: patch 0.944, position `(-264,93)`, full 0.133.
- `bg_93`, `bg_94`, `bg_112`, `bg_113` were not confirmed by full correlation.

## Checking the formula positions

Full-texture correlation exactly at the position from the table (command
`score --left x,y --scale s`):

| layer | left,top | scale | full score |
|---|---|---|---|
| Background_93 | -1813,89 | 2.00 | **-0.388** |
| Background_94 | -625,255 | 2.30 | **-0.162** |
| Background_11 | -866,438 | 2.68 | **-0.092** |
| Background_93 | -1813,-224 | 2.00 | **-0.505** |
| Background_94 | -625,-87 | 2.30 | **-0.246** |
| Background_11 | -866,-113 | 2.68 | **0.227** |

### Refining the Y model

The first table used `screenY` from the spawn tile (232), but at capture time
the player was already standing on the surface (layer ≈ 331), so
`screenY ≈ 331·16 − 21 − 540 ≈ 4735`. Recomputing with this value gives
`bgTopY(bg_11) ≈ -113`, which is close to the measured patch placement
`-102` in Y (within ~10 px). The Y model is plausible.

The X model still does not match: the measured left edge is `-160` versus the
formula value `-866`, and the full correlation is low or negative at every
tested position.

## Conclusion

Neither the formulas from the reference nor the patch search confirm the layer
positions in the capture. Patch matches are strong (up to 0.95), but the full
texture does not correlate at any tested scale or position. The layer set is
not yet confirmed; likely causes are the camera/zoom state at capture time,
layer overlap, and unknown rendering corrections.

## Open questions

- In which coordinate system does `bgTopY` live, and how is it converted to a screen position?
- What are `scAdj` and `pushBGTopHack` at the time of the reference capture?
- Why is the full correlation low even with a strong patch: layer overlap,
  alpha blending, or wrong scale?
