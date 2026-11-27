# reference/gridfinity-rebuilt/ — drop zone

Models generated from [gridfinity.perplexinglabs.com](https://gridfinity.perplexinglabs.com/)
(the **Gridfinity Rebuilt** generator, i.e. `kennetek/gridfinity-rebuilt-openscad`,
MIT), used to settle the dimension conflicts in
[`../../spec/DIMENSIONS.md`](../../spec/DIMENSIONS.md) §7 by **measuring a
reference implementation** rather than reading two disagreeing sources.

STL is fine — the generator is OpenSCAD, so there is no STEP. SolidCraft reads
meshes (`file.insert_mesh`, mm by default, which is what OpenSCAD emits), and
`sketch.fit_curves_to_section` can pull a profile off one. OpenSCAD keeps planar
faces exactly planar, so a 0.4 mm vertical ledge is still detectable.

The meshes themselves are **gitignored** — they are regenerable, and they would
bloat a repo whose point is text. What gets committed is the *measurements* and
which file they came from, in `spec/DIMENSIONS.md` with the settings used.

## What is here

All from [gridfinitygenerator.com](https://gridfinitygenerator.com/), measured
with [`../../scripts/measure-stl.py`](../../scripts/measure-stl.py) so every
number in `spec/DIMENSIONS.md` §7 and §9 can be re-derived rather than trusted.

| File | X | Z | Notes |
|---|---|---|---|
| `baseplate-2x2.stl` | 84.0000 | 4.6500 | spec-exact; settled §7.1 |
| `bin-1x1x3-lip-none.stl` | 41.3800 | 25.8500 | |
| `bin-1x1x6-lip-none.stl` | 41.3800 | 46.8500 | |
| `bin-1x1x3-lip-stacking.stl` | 41.3800 | 25.8536 | |
| `bin-1x1x6-lip-stacking.stl` | 41.3800 | 46.8536 | settled §7.4 |
| `bin-1x1x3-lip-thin.stl` | 41.3800 | 25.8536 | |
| `bin-1x1x6-lip-thin.stl` | 41.3800 | 46.8536 | settled §7.2 |
| `bin-2x1x6-lip-stacking.stl` | **83.3800** | 46.8536 | clearance is per bin, not per cell |

Useful invocations:

```sh
scripts/measure-stl.py --levels reference/gridfinity-rebuilt/bin-1x1x6-lip-none.stl
scripts/measure-stl.py --section 0 --from-z 38 --ref-x 20.690 \
    reference/gridfinity-rebuilt/bin-1x1x6-lip-stacking.stl
scripts/measure-stl.py --section 21 reference/gridfinity-rebuilt/baseplate-2x2.stl
```

## Received 2026-11-27 — from gridfinitygenerator.com, not Gridfinity Rebuilt

`baseplate-2-2.stl`, `box-1-1-3.stl`, `box-1-1-6.stl`. Measurements and what
they settled are in [`../../spec/DIMENSIONS.md`](../../spec/DIMENSIONS.md) §7.1
and §9. Short version: **§7.1 is answered** (the baseplate's top 2.15 mm is one
45° chamfer, no vertical ledge, and the pocket opens to the full 42.00 so the
ridges are a knife edge), and the baseplate is spec-exact at 84.000 × 4.650.

**§7.4 is not answered**, because these bins have **no stacking lip** — 9
distinct Z levels, nothing at all between the floor at 5.96 and the rim. The
question is specifically about the lip, so it needs a lipped bin.

Also learned: this generator's bin uses 0.62 mm total clearance (41.38 wide,
not 41.5) and a 5.96 mm floor (not 7.0). Its baseplate is exact, so these are
deliberate choices, not sloppiness — good evidence that clearance and floor
height belong in parameters rather than constants.

## Still wanted — the same two bins WITH a stacking lip

Any generator will do; the lip just has to be on, and the two files must differ
only in height.

| File | Settings |
|---|---|
| `bin-lip-1x1x3.stl` | 1×1, 3 height units, **stacking lip ON**, no holes, no dividers, no scoop, no label tab |
| `bin-lip-1x1x6.stl` | the same, 6 height units |

Then `height(6) − height(3)` must be 21.000 (a check on the files), and
`height(6) − 42` is the lip's contribution — which answers §7.4 outright.

## Originally wanted (superseded)

| File | What | Settings |
|---|---|---|
| `bin-1x1x6.stl` | Bin | `gridx 1`, `gridy 1`, `gridz 6`, `gridz_define 0`, `style_lip 0`, `style_hole 0`, `divx 1`, `divy 1`, `scoop 0`, `style_tab 5` |
| `bin-1x1x3.stl` | Bin | the same, `gridz 3` |
| `baseplate-2x2.stl` | Baseplate | `gridx 2`, `gridy 2`, `style_plate 0` (thin), `enable_magnet false`, `style_hole 0` |

Everything else at its default. The two bins differ **only** in `gridz`.

## What each one settles

- **The two bins together** isolate the lip from the unit height.
  `height(6) − height(3)` must be exactly 21 mm whatever the convention, which
  checks the file; then `height(6) − 42` is the lip's contribution, which
  answers §7.4 outright.
- **The baseplate** gives the §7.1 profile: whether the top 2.15 mm of the
  pocket is one 45° chamfer with a small flat, or a 1.75 mm chamfer plus a
  0.4 mm **vertical** ledge. It also confirms the outer size rule (84.0 mm for
  2×2 if baseplates really are `42n` with no clearance).
