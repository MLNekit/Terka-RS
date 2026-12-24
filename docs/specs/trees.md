# Trees

Status: partial (styles and frames confirmed, biome groups partially)
Source: `RustTest.wld` data, measured asset sheets from the 1.4.6.2 installation,
1.4.x behavior reference.

## World data

- The world header stores `treeX[3]` and 13 tree-top variations (a fixed number of zones).
- `areaId` depends on the soil under the trunk: the forest is split into 4 zones by `treeX`,
  then one zone per biome (corruption, jungle, snow, hallow, crimson, sand,
  mushroom, underworld).
- For a forest tree (`soil = grass`): `variation = variations[area]`;
  canopy style: `0 → 0`, `5 → 10`, otherwise `5 + variation`.
- RustTest: `treeX = [2858, 4200, 4200]`, variations
  `[2,4,0,0,1,5,0,2,3,2,5,2,0]`; for x=2089 → area 0 → variation 2 → style 7.
- The 4 legacy tree style values in the header are not used in a modern save.

## Tree tiles (id 5)

- Trunk: source `(frameX + 176·(group+1), frameY)`, size 20×20, position
  `(x·16 − 2, y·16)`; `group` is determined by the soil under the trunk.
- Canopy: condition `frameX == 22 && frameY >= 198`; variant from `frameY`:
  `220 → 1`, `242 → 2`, otherwise `0`; source `(variant·(topW+2), 0, topW, topH)`;
  anchor — bottom-center of the cell.
- Branch: `frameX == 44` (right) or `66` (left) when `frameY >= 198`;
  source `(0 | 42, variant·42, 40, 40)`;
  position `(x·16 − 24, y·16 − 12)` for right, `(x·16, y·16 − 12)` for left.

## Canopy styles by family

| family | areaId | variation → style |
|---|---|---|
| forest | 0–3 | `0→0`, `5→10`, otherwise `5+v` |
| corruption | 4 | always 1 |
| jungle | 5 | base 2; `v==1 → 11`; below the surface → 13 |
| snow | 6 | base 4; `v==0 → 12` (18 when `x%10==0`); `v ∈ {2,3,32,4,42,5,7}` → 16/17: for even `v`, 16 in the left half of the world (`x < maxTilesX/2`), 17 in the right; for odd, the reverse. For branches `x` is shifted by +1 (right) or −1 (left) |
| hallow | 7 | `v ∈ {2,3} → 20`; `v==4 → 19`; otherwise 3 |
| crimson | 8 | always 5 |
| mushroom | 11 | always 14 |
| palm (323) | — | `palmTreeBiome 0..3` → `Tree_Tops_15`, row = v; `4..7` → `Tree_Tops_21`, row = v−4 |
| gems (583–589) | — | `22 + (type − 583)` |
| vanity (596/616) | — | 29 / 30 |
| ash (633) | 12 | 31 |

## Canopy frame sizes

| style | topW×topH | sheet grid |
|---|---|---|
| 0,1,4–10,12,14–18 | 80×80 | 3×1, stride 82 |
| 2 | 114×96 | 3×1, stride 116 |
| 11, 13 | 116×96 | 3×1, stride 118 |
| 3 | 80×140 | 9×1, stride 82 |
| 19 | 120×140 | 9×1, stride 122 |
| 20 | 80×140 | 18×1, stride 82 |
| 15 | 80×80 | 3×4 |
| 21 | 114×98 | 3×4 |
| 22–28, 31 | 116×96 | 3×1 |
| 29, 30 | 118×96 | 3×1 |

## Rows of `Tiles_5`

- frameY 0..110 (rows 0–5): trunk segment variants.
- frameY 132..176 (rows 6–8): roots/base.
- frameY 198..242 (rows 9–11): top/stump; canopy variant: `220→1`, `242→2`, otherwise 0.
- Segment frames along the trunk are assigned pseudo-randomly: the rows are not monotonic.

## Trunk biome groups (`Tiles_5`)

| group | soil (id) | biome |
|---|---|---|
| 0 | default | forest |
| 1 | 23 | corruption |
| 2 | 60 | jungle (surface) |
| 3 | 109, 492 | hallow |
| 4 | 147, 161 | snow, ice |
| 5 | 199 | crimson |
| 6 | — | jungle below the surface |
| 7 | 70 | mushroom |

## Constants

| name | value | how measured |
|---|---|---|
| biome group width `Tiles_5` | 176 px | 64×12 cells 22×22, 8 groups |
| frame `Tree_Branches_*` | 42×42 | sheets 84×126 |
| sheet `Tree_Tops_0` | 246×82 | 3×1 frames 82×82 |

## Edge cases

- Palms (`type 323`):
  - the biome is determined by the soil under the column: sand 53 → 0, 234 → 1, 116 → 2,
    112 → 3; oasis palms add 4 (the oasis check is not implemented);
  - trunk: source `(frameX, 22·biome, 20, 20)`, position `(x·16 − 2, y·16)`;
    the saved `frameY` of the trunk is ignored;
  - canopy is drawn by the tile with `frameX` 88..132; sheet column:
    88 → 0, 110 → 1, 132 → 2;
  - biome 0..3: `Tree_Tops_15`, source `(column·82, biome·82, 80, 80)`,
    position `(x·16 − 32 + frameY, y·16 − 64)`;
  - biome 4..7: `Tree_Tops_21`, source `(column·116, (biome−4)·98, 114, 98)`,
    position `(x·16 − 48 + frameY, y·16 − 80)`.

## Open questions

- Semantics of rows 0..11 of the `Tiles_5` sheet.
- Canopy rules for non-forest biomes.
- Exact `topW/topH` for all styles (jungle, hallow, gem trees have their own).
