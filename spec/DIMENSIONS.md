# Gridfinity dimensions — the spec of record

**Every number below is transcribed from a secondary source. None has yet been
verified against Zack Freedman's original models or against the written source's
engineering drawings.** Confidence is marked per row. Resolving the conflicts in
§7 is Phase 0a of [../PLAN.md](../PLAN.md) and must happen before any of this is
hard-coded into `spec.rs`.

Sources and their licences: [sources/README.md](sources/README.md).

Legend for **Conf**:

| | |
|---|---|
| **agreed** | two or more independent sources give the same value |
| **single** | one source only, not cross-checked |
| **choice** | not a spec value at all — a designer's fit allowance or default, must be a user parameter |
| **conflict** | sources disagree; see §7 |

---

## 1. Grid

| Quantity | Value | Conf | Source |
|---|---|---|---|
| Grid pitch X, Y | 42 mm | **agreed + measured** | the written source `X_GRID_SIZE`/`Y_GRID_SIZE`; a 2×2 plate measured 84.000 |
| Height unit | 7 mm | **agreed + measured** | the written source `HEIGHT_UNIT_VALUE`; kennetek; `height(6) − height(3)` measured 21.000 |
| Bin clearance in its cell | **0.5 total**, measured; gridfinitygenerator uses 0.62 | choice | Perplexing Labs bins measure **41.500** and gridfinitygenerator's **41.380**. Both written sources say 0.5, so 0.5 is agreed + measured and `spec.rs` ships it. A fit allowance, so still a parameter |
| Bin outer size | `42n − clearance`, **clearance applied once per bin, not per cell** | **measured** | 1×1 → 41.380, 2×1 → **83.380** = 2×42 − 0.62. Confirms `body_x = grid_x*pitch − clearance` |
| Baseplate outer size | `42n` mm exactly (no clearance) | **measured** | A 2×2 plate measured 84.000 × 84.000 |

## 2. Bin base ("foot") profile, bottom → top

| Quantity | Value | Conf | Source |
|---|---|---|---|
| Bottom chamfer | 0.8 mm | **agreed + measured** | the written source `BIN_BASE_BOTTOM_CHAMFER`; measured §9 |
| Vertical section | 1.8 mm | **agreed + measured** | the written source `BIN_BASE_VERTICAL_SECTION`; measured §9 |
| Top chamfer / flare | 2.15 mm | **agreed + measured** | the written source `BIN_BASE_TOP_CHAMFER`; measured §9 |
| **Total foot height** | **4.75 mm** | agreed | 0.8 + 1.8 + 2.15, both sources |
| Outer corner radius (top of foot) | 3.75 mm | agreed | the written source `BIN_OUTER_RADIUS`, and it follows from the chamfers (§7.5) |
| Corner radius at vertical section | 1.6 mm | single | the written source `BIN_BASE_VERTICAL_RADIUS` |
| Corner radius at bottom | 0.8 mm | single | the written source `BIN_BASE_BOTTOM_RADIUS` |

All three chamfers are 45°. **Cross-check that passes:** 3.75 − 2.15 = 1.6 and
1.6 − 0.8 = 0.8, so the radii fall out of the chamfers exactly. This is why
`solid.extrude` with `taper: "45 deg"` and `corner: "round"` reproduces the
profile from one rounded rectangle per step — the radius grows by the offset.
Bottom rectangle of one cell: 41.5 − 2 × (0.8 + 2.15) = **35.6 mm sq, r 0.8**.

## 3. Stacking lip, bottom → top

| Quantity | Value | Conf | Source |
|---|---|---|---|
| Bottom chamfer | 0.7 (written) / **0.8 measured** | conflict | Both sources say 0.7; the measured lip's is **0.8**, matching the foot. See §7.4 |
| Vertical section | 1.8 mm | **agreed + measured** | the written source and the measured lip both give 1.8 |
| Approach off the wall | 1.750 then 1.200 vertical | **measured** | §7.4; not in either written source |
| Lip region total | 7.559 mm | **measured** | §7.4 |
| Top chamfer / flare | **2.15 mm** | **measured** | §7.4: the lip's mating cavity is the foot profile exactly — 0.8 / 1.8 / 2.15 |
| Tip finish | **0.1 mm round** | **measured** | §7.4. the written source's 0.4 ledge is a printability choice, as any flat or round there is |
| Reach inward at its base | **2.95 mm** | **measured** | §7.4: `lip_c1 + lip_c2` = 0.8 + 2.15 |
| Room left under the lip for a stacked bin's feet | 1.0 mm | single | One prior implementation's documentation; not cross-checked, and a clearance rather than a spec value |
| Thin-style lip | **built**, 1.95 inset / 1.8 vertical | **measured** | §7.2. Those two settle the whole profile: at 45° the flare's height is the inset it closes and the chamfer's is the inset less the wall, so the measured 1.950 and 0.750 confirm it rather than feed it |
| Top edge fillet | present | single | kennetek `STACKING_LIP_FILLET_RADIUS` (value not read) |

## 4. Holes in the base

| Quantity | Value | Conf | Source |
|---|---|---|---|
| Magnet centre offset from cell centre | **13 mm** in X **and** Y | **agreed + measured** | **§7.6 resolved.** the written source written; Perplexing Labs measured at **13.000** on a bin *and* its baseplate. gridfinitygenerator's 13.5 is the outlier |
| Magnet nominal size | 6 × 2 mm | single | the written source's documentation calls this the ecosystem standard |
| Magnet **pocket** diameter | 6.2 mm | choice | the written source `MAGNET_HOLE_DIAMETER`. A press fit, so printer- and filament-dependent — a parameter, not a constant. See §7.3 |
| Magnet pocket depth | 2.4 mm | **agreed** | the written source `MAGNET_HOLE_DEPTH`; kennetek ships the same default. §7.3 |
| Screw hole diameter | 3 mm (M3) | agreed | the written source `SCREW_HOLE_DIAMETER`; the written source docs |
| Screw hole depth | 6 mm | single | the written source `SCREW_HOLE_DEPTH` |
| Widened for M3 heat-set insert | 4.2 mm | single | the written source docs prose |
| Sequential-bridging layer | 0.2 mm | single | the written source `SEQUENTIAL_BRIDGING_LAYER_HEIGHT`; = kennetek's "printable slit" |
| Crush-rib lobes / waviness | 12 / 0.5 mm | single | the written source `CRUSH_RIB_N`, `CRUSH_RIB_WAVINESS` |
| Hole shapes offered | Round, Crush ribs, Hex | single | the written source `HOLE_SHAPES` |

A pocket is cut a little wider and deeper than its magnet so the magnet presses
in. How much is **choice**, not spec: it depends on the printer and the
filament, which is why the plugin exposes the pocket's diameter and depth as
parameters rather than offering a table of presets.

### 4a. The printable slit, measured rather than transcribed

The written sources give the bridging layer's **height** (0.2 mm) and nothing
about the two layers' **shape**. SolidCraft implements the same construction
itself — `solid.hole` takes `bridge: <length>`, documented as "two 3D-printing
bridge layers this thick below its floor, a slot along X then a square" — so
the shape was recovered by **measuring that**, on 2026-11-28 against 0.51.1.

Method: a 20×20×10 block with a counterbored hole, `bridge` set, sliced with a
0.04 mm `intersect` probe centred on each layer, and the void area read off as
`(slab − material) / thickness`. Repeated over counterbore 6.5 and 8.0 mm and
hole 3.0 and 4.0 mm, and over bridge 0.2 and 0.3 mm.

| Quantity | Value | Conf | Source |
|---|---|---|---|
| Slit width, and the square's side | hole diameter **+ 0.02 mm** | **measured** | Recovered to 1 part in 1e7 at four (counterbore, hole) combinations. A 0.01 mm clearance each side |
| Slot layer profile | the **counterbore circle clipped to that width** — its ends follow the pocket wall, not a straight chord | **measured** | Fitting a circle-clipped strip recovered the width as exactly `hole + 0.02` at every combination; a plain rectangle of the counterbore's diameter is 0.6 mm² too big |
| Square layer profile | a square of that side | **measured** | `√area` came to `hole + 0.02` exactly, at both hole diameters |
| Layer order, bottom → top | pocket, **slot**, **square**, screw hole | **measured** | Each layer one bridging height thick |
| Dependence on the bridging height | **none** | **measured** | Both areas identical at 0.2 and 0.3 mm |

Rebuilt independently from these numbers as two lines and two arcs patterned
across the grid, the slot's area comes to 18.898911 mm² — the same value
`solid.hole`'s own `bridge` produces, to every digit measured.

**Open:** whether kennetek's printable slit is the same shape. It is the other
implementation that names the feature, and its source is not vendored here, so
this is one implementation's construction rather than an agreed spec. Treat the
0.02 mm clearance as `choice` if a second source disagrees.

## 5. Baseplate pocket profile, bottom → top

| Quantity | Value | Conf | Source |
|---|---|---|---|
| Bottom chamfer | 0.7 mm | **agreed + measured** | the written source `BASEPLATE_BOTTOM_CHAMFER`; measured §7.1 |
| Vertical section | 1.8 mm | **agreed + measured** | the written source `BASEPLATE_VERTICAL_SECTION`; measured §7.1 |
| Top chamfer | **2.15 mm** | **measured** | §7.1 resolved: one 45° chamfer, 2.50 → 4.65, pocket 37.70 → 42.00 |
| Top ledge (vertical) | **none** | **measured** | §7.1 resolved: no breakpoint at 4.25. Knife-edge ridges; a small flat is a printability choice |
| **Total plate height** | **4.65 mm** | agreed | 0.7 + 1.8 + 1.75 + 0.4 = 0.7 + 1.8 + 2.15 = 4.65. **Both sources agree on the total** and disagree only on how the top 2.15 mm is divided |
| Outer corner radius | 4.0 mm | **agreed + measured** | the written source `BASEPLATE_OUTER_RADIUS`; measured §7.1 |
| Corner radius at vertical section | 1.85 mm | single | the written source `BASEPLATE_VERTICAL_RADIUS` |
| Corner radius at bottom | 1.15 mm | single | the written source `BASEPLATE_BOTTOM_RADIUS` |
| **Magnet block under the plate** | **3.000 mm**, flat | **measured** | §5a. Total plate 7.650 against the plain 4.650, and the 3.0 does **not** move with magnet size or depth |
| ~~Skin under a magnet plate's pockets~~ | **there is no such dimension** | **measured** | §5a. The skin is the *remainder*: `3.0 − magnet_depth`, so 1.0 at the standard 2 mm magnet and 0 at 3 mm. The old **unsourced** 0.6 matches nothing measured here |
| Magnet pocket diameter, on a plate | **exactly nominal**, no clearance | **measured** | §5a: 4.000 / 6.000 / 8.000 for 4 / 6 / 8 mm magnets |
| Magnet pocket depth, on a plate | **exactly the magnet height**, cut down from the cell floor | **measured** | §5a |
| Magnet plate: edge thickness / base / base hole | 1.2 / 0.4 / 3 mm | single | the written source `MAGNET_EDGE_THICKNESS`, `MAGNET_BASE`, `MAGNET_BASE_HOLE`. **No base hole appears in the measured plates at all** |
| Screw-together: connection hole / bottom chamfer / base thickness | 3.2 / 2 / 6.4 mm | single | the written source `CONNECTION_HOLE_DIAMETER`, `MAGNET_BOTTOM_CHAMFER`, `BASE_THICKNESS` |
| Small fillet | 1 mm | single | the written source `BASEPLATE_SMALL_FILLET` |

## 5a. Magnet baseplates — **measured 2026-11-29**

Seven meshes in `reference/baseplates/` (gitignored): a plain 1×1 control, a
1×1 magnet plate at Ø4/Ø6/Ø8 and at 1/2/3 mm deep, and a 2×1. Generated on
[gridfinitygenerator.com](https://gridfinitygenerator.com/) — **the same
generator as §9's bins**, which matters for §7.6.

### The control re-confirms §5 and §7.1

42.000 × 42.000 × **4.650**, Z breakpoints 0 / 0.7 / 2.5 / 4.65 — a 0.7 chamfer,
1.8 vertical and a single **2.15** chamfer with **no ledge**. Independent
confirmation of what §7.1 settled by measurement in 2026-11-27.

### A magnet plate is the same plate on a flat 3 mm block

Total **7.650** = 4.650 + **3.000**, and the pocket profile above is unchanged,
just raised. The 3.000 is **constant** at every diameter and depth tested, so
the block is not sized to the magnet.

| Quantity | Measured |
|---|---|
| Pockets per cell | **4**, at **(±13.5, ±13.5)** from the cell centre |
| Pocket diameter | **exactly nominal** — 4.000, 6.000, 8.000. No clearance at all |
| Pocket depth | **exactly the magnet height**, cut **downward from the cell floor** (z = 3.0) |
| Skin left beneath | `3.0 − depth`: **2.0** at h=1, **1.0** at h=2, **0** at h=3 (a through hole) |
| 2×1 | 84.000 × 42.000, **8 pockets**, rims at ±4.5/±10.5 and ±31.5/±37.5 — 4 per cell |

**So the skin is not a dimension, it is a remainder.** That resolves the only
`unsourced` row in this file, and resolves it by deleting it: there is no
independent skin thickness to get wrong, only a fixed 3.0 mm block. Nothing
measured here is near 0.6.

No **base hole** (the 3 mm push-out hole §5 lists from one source) appears in
any of these plates.

### ⚠ Two caveats on this data

- **`mag-1x1-d6.0-h2.0.stl` is not an h=2 plate.** It is byte-for-byte the same
  geometry as `d6.0-h3.0` — identical volume (3138.298), triangle count (960)
  and cross-sections — and both show a **through** pocket, depth 3.0. Yet
  `d4.0-h2.0` and `d8.0-h2.0` both show a proper blind 2.0 pocket. So this is an
  export slip, not a clamp, and the Ø6 × 2 mm case was never actually captured.
  The rule above determines it anyway.
- The depth rule rests on Ø4 and Ø8 at h=2, plus Ø6 at h=1. Three points, one
  generator.

## 6. Bin interior — all **choice**, expose as parameters

| Quantity | Default | Source |
|---|---|---|
| Wall thickness | 1.0 (prior art), 1.2 here | the written source `WALL_THICKNESS`; this project defaults to 1.2 |
| Divider thickness | 1.2 | the written source `DIVIDER_THICKNESS` |
| Inside fillet radius (compartment corner) | 1.85 | the written source `INSIDE_FILLET_RADIUS` |
| Scoop radius | 21 | the written source `SCOOP_RADIUS` |
| Label shelf width / thickness / length / angle | 12 / 1.2 / 42 / 45° | the written source `LABEL_SHELF_*` |
| Label shelf stacking offset | 0.4 | the written source `LABEL_SHELF_STACKING_OFFSET` |
| Eco: wall / divider / base wall / inside fillet | 0.8 / 0.8 / 0.8 / 1.0 | the written source `ECO_*`, `BASE_WALL_THICKNESS` |
| Recessed top depth | 0 | the written source `RECESSED_TOP_DEPTH` |

---

## 7. Open conflicts — resolve these first

Each one names the drawing in
the published engineering drawings
that settles it.

### 7.1 How is the top 2.15 mm of the baseplate pocket divided? — ✅ **RESOLVED 2026-11-27**

**One 45° chamfer. There is no vertical ledge.** Measured off a baseplate from
[gridfinitygenerator.com](https://gridfinitygenerator.com/) (2×2, thin, no
magnets), sectioned through a cell centre:

| z | pocket width | |
|---|---|---|
| 0 → 0.70 | 36.30 → 37.70 | 45° chamfer, rise = run = 0.70 |
| 0.70 → 2.50 | 37.70 | vertical, 1.80 |
| 2.50 → 4.65 | 37.70 → **42.00** | 45° chamfer, rise = run = **2.15** |

A 1.75 + 0.4 split would put a breakpoint at z = 4.25. There is none: the only
intermediate vertex level in that band is 3.575, exactly the midpoint of the
2.15 chamfer, i.e. tessellation. So the profile is **0.7 / 1.8 / 2.15**, and
the written source's `BASEPLATE_TOP_CHAMFER` 1.75 + `BASEPLATE_TOP_LEDGE_WIDTH` 0.4 do not
describe a vertical rise.

Two things fell out of the same measurement:

- **The pocket opens to 42.00 — the full pitch — so the ridges between cells
  come to a knife edge.** A small flat there is a deliberate printability
  deviation, not the spec. Do the same, and say so.
- Outer size **84.000 × 84.000 exactly** and total height **4.650**, confirming
  baseplates are `42n` with no clearance, and §5's total.

### 7.2 What does the top of the stacking lip do? — ✅ **RESOLVED 2026-11-27**

A **0.1 mm round**, on both lip styles. the written source's 0.4 ledge is that author's
printability choice, as their own documentation implies ("what you do at the tip … doesn't really matter as long
as everything else is the same"). Expose it as a parameter.

#### Both lip styles, measured

Three bins identical but for the lip, all **the same height** (46.8536 at 6
units, against 46.8500 with no lip). Insets from the outer wall, going up:

| | **stacking** (default) | **thin** |
|---|---|---|
| leaves the wall at | z 39.295 | z 42.495 |
| approach | 1.750 at 45°, then 1.200 vertical | 0.750 at 45° |
| max inset | **2.950** | **1.950** |
| chamfer | **0.800** | **0.750** |
| vertical | **1.800** | **1.800** |
| flare | **2.150** | **1.950** |
| profile sum | **4.750** = the foot exactly | 4.500 |
| lip region height | 7.559 | 4.359 |
| material added over no lip (6u) | 905.44 mm³ | 187.17 mm³ |
| tip | 0.1 round | 0.1 round |

Both reach the same theoretical apex (46.995, cut to 46.854 by the round), so
neither changes the bin's height.

**Both styles are now built.** The thin one is **not** the default with stages
suppressed: its max inset is 1.95 against 2.95, so one shared `lip_inset` would
have to change with the style, and `drive_parameter` cannot do that. It gets its
own slab and three cuts, suppressed opposite the default's six. Our tip is a
0.1 flat where the reference rounds it, so our regions run 0.041 taller and the
material added differs: 941.6 mm³ against the measured 905.44 for the default,
204.9 against 187.17 for the thin, both at 1×1×6. Self-consistent either way —
the plugin's own cases agree with this arithmetic to 1.5e-14.

**The written sources describe the *thin* style, not the default.** the written source
gives 0.7 / 1.8 / 1.9; the measured thin lip is
0.75 / 1.8 / 1.95 — the same shape 0.05 larger on each chamfer — while the
default stacking lip is 0.8 / 1.8 / 2.15, the foot profile. Worth knowing before
taking either source's lip numbers as "the" lip.

### 7.3 Magnet pocket diameter — ✅ **RESOLVED 2026-11-29: three implementations, three answers**

For a nominally 6 × 2 mm magnet:

| Implementation | Diameter | Depth |
|---|---|---|
| the written source `MAGNET_HOLE_DIAMETER` | 6.2 | 2.4 |
| kennetek / Perplexing Labs, **as shipped defaults** | **6.5** | **2.4** |
| gridfinitygenerator.com, measured (§5a) | **6.0** | **2.0** |

**That is the resolution.** Three serious implementations disagree by 0.5 mm,
which settles that this is a press-fit allowance and not a specification value —
exactly what `choice` means in this document. There is no right answer to find,
so the question is closed by establishing that it has no answer.

This project ships **6.5 / 2.4**, which is kennetek's default, and both are user
parameters. Recorded because `spec.rs` has shipped 6.5 since the start while §4
quoted the written source's 6.2, with nothing saying why they differed.

**Depth 2.4 is now agreed** by the written source and kennetek independently, so §4's
`single` on that row understates it.

**⚠ Caveat on the measured row, which §5a inherits.** gridfinitygenerator.com
cut *exactly* the numbers typed into it, in both axes. Whether that means "no
clearance" depends on whether its field asks for the **magnet** or the
**pocket** — if the latter, it cut what it was told and says nothing about
clearance at all. Unresolved; do not cite the 6.0 as a design choice until the
field's label is known.

### 7.4 Does a bin's height in units include the stacking lip? — ✅ **RESOLVED 2026-11-27**

**The lip does not change the bin's external height.** Two bins from the same
generator, identical but for the lip:

| | 3 units | 6 units |
|---|---|---|
| lip **off** | 25.8500 | 46.8500 |
| lip **on** (stacking) | 25.8536 | 46.8536 |

A 0.0036 mm difference — the 0.1 mm round on the top outer edge, nothing else.
And `height(6) − height(3)` = **21.000 exactly** in both cases.

So **total external height = `7n + 4.85`, lip or no lip**, and the lip is formed
*at the top of that envelope* rather than added above it. kennetek's model is the
right one (his `height()` takes `style_lip`, and `style_lip 2` exists precisely
to "disable the lip while retaining height"). The alternative reading — walls
to `7n` with the lip stacked on top — is contradicted: removing the lip here
changes nothing.

### The lip profile, measured

Sectioned at y = 0, insets from the outer wall, going up (6-unit bin, rim at
46.854):

| from → to | rise | inset | |
|---|---|---|---|
| 39.295 → 41.045 | 1.750 | 1.200 → 2.950 | 45°, off the wall |
| 41.045 → 42.245 | 1.200 | 2.950 | vertical |
| **42.245 → 43.045** | **0.800** | 2.950 → 2.150 | **45°** |
| **43.045 → 44.845** | **1.800** | 2.150 | **vertical** |
| **44.845 → 46.995** | **2.150** | 2.150 → 0 | **45°**, apex cut to 46.854 by a 0.1 round |

**The top three rows are 0.800 / 1.800 / 2.150 = 4.750 — the bin's own foot
profile, exactly.** The lip is the socket the next bin's foot drops into, which
is why it is the same shape and why it needs no independent dimensions. Only the
*approach* to it is new: a 1.200 vertical and a 1.750 45° transition off the
wall, 7.559 mm of lip region in total.

This also answers §7.2 in passing: this implementation finishes the tip with a
**0.1 mm round**, not a flat and not a knife edge.

**For the model:** derive the lip from `foot_c1 / foot_wall / foot_c2` rather
than giving it its own constants, and keep the total height at
`grid_z*unit_h + base_offset` independent of whether the lip is on. That makes
the lip toggle a pure suppression with no height arithmetic attached — which is
exactly what the configuration-rule approach wants.

⚠️ The constant **4.85** is from one implementation whose bin already deviates
from the written sources on clearance (0.62 vs 0.50) and floor height (5.96 vs
7.0), so treat it as that generator's, not as spec, until cross-checked. The
*qualitative* finding — the lip lives inside the height envelope — is solid,
because it is a difference measured between two otherwise identical files.

### 7.5 Which corner radii are independent, and which are derived?
§2's cross-check (3.75 → 1.6 → 0.8 falls out of the 2.15 and 0.8 chamfers)
suggests the radii are *consequences* of the chamfers, not independent numbers.
If that holds for the baseplate too (4.0 → 1.85 → 1.15 against 2.15 and 0.7:
4.0 − 2.15 = 1.85 ✔, 1.85 − 0.7 = 1.15 ✔ — **it does**), then `spec.rs` should
carry the chamfers and derive the radii, and any source that lists both is
redundant. Confirm, then write it down once.

---

### 7.6 Where is a magnet's centre — 13 or 13.5? — ✅ **RESOLVED 2026-11-29: 13.000**

Perplexing Labs (kennetek's lineage, independent of both prior sources) puts
magnet centres at **exactly (±13.000, ±13.000)** — measured on a 1×1×3 bin
**and** on a 1×1 magnet baseplate, which is the mating condition that actually
matters. Pocket circles land on the same four centres in both.

| Source | Offset | Kind |
|---|---|---|
| the written source | 13 | written |
| **Perplexing Labs / kennetek** | **13.000** | **measured, bin + plate** |
| gridfinitygenerator.com (§5a) | 13.500 | measured, plate only |

Two independent sources against one. **`spec.rs` keeps its 13.0 and nothing
changes** — which is the whole reason it was left alone when one measured plate
disagreed with it. gridfinitygenerator.com is the outlier, so §5a's other
findings should be read as that generator's choices rather than as the
ecosystem's.

<details><summary>The original question</summary>

| Source | Offset from cell centre | From the cell edge |
|---|---|---|
| the written source `MAGNET_HOLE_DISTANCE_FROM_EDGE` = 8 | **13** | 8 |
| Measured baseplates, §5a | **13.500** | 7.5 |

Half a millimetre, and it matters more than most: **a bin's magnets and its
baseplate's magnets have to line up.** Get it wrong and they sit 0.5 mm apart in
both axes on every cell.

**This is a conflict, not a resolution.** One source each, and the measured one
is a *baseplate* while the number this project ships was quoted for *bins*. It
is entirely possible both are right for their own family, which would itself be
worth knowing.

It is also the riskiest open row in this file, because unlike the rest of §7 it
is **already compiled in**: a bare `13.0` in `params.rs`, used to refuse a
magnet pocket that would break out of the foot.

**Two different files close two different halves of it, and both are needed.**

1. **A bin with magnet holes from gridfinitygenerator.com.** Its *plates* say
   13.5; nobody has measured one of its *bins*. If they disagree, that
   generator's own bins and plates do not mate, which would be a finding about
   it rather than about Gridfinity. §9's seven bins are no help — measured
   2026-11-29, every one of them has **no holes at all**, just the bare foot.
2. **A bin and a plate from an independent generator** — the Perplexing Labs
   front end over kennetek's `gridfinity-rebuilt-openscad` is a genuinely
   different lineage. That is the tie-breaker: 13.5 there makes the written source's 13 the
   outlier and `spec.rs` should change; 13 there leaves it two against one the
   other way.

**Do not change `spec.rs` until then.** Swapping a shipped single-sourced number
for a different single-sourced number is not progress.

</details>

## 7a. Perplexing Labs / kennetek, measured 2026-11-29

Five meshes in `reference/bins/`, generated on the
[Perplexing Labs](https://gridfinity.perplexinglabs.com/) *Extended* front end
over kennetek's `gridfinity-rebuilt-openscad`. **An independent lineage from
both prior sources**, which is why they were asked for.

| Quantity | Measured | Against |
|---|---|---|
| **Magnet centre** | **(±13.000, ±13.000)**, bin **and** plate | §7.6 — resolves it |
| Bin outer, 1×1 | **41.500** | clearance **0.5**, not gridfinitygenerator's 0.62 |
| Foot profile | 0 / 0.8 / 2.6 / 4.75 | §2's 0.8 / 1.8 / 2.15 ✅ a fourth time |
| Height per unit | 45.740 − 24.740 = **21.000** | 7 mm/unit ✅ |
| Screw hole | Ø3.001, top at **z = 6.000** | §4's Ø3 and 6 mm depth ✅ |
| Magnet pocket | Ø6.000 | see below |

### ⚠ Two things this set does **not** confirm, flagged rather than smoothed over

- **Total height is `7n + 3.74`, not `7n + 4.85`.** 24.740 at 3 units and
  45.740 at 6. §7.4 settled `7n + 4.85` on gridfinitygenerator models and this
  project ships it. The per-unit 7.000 and the 4.75 foot both agree, so the
  disagreement is in what sits above — very likely kennetek's `gridz_define`
  height convention (units / internal mm / external mm), which §7.4 itself
  noted. **Unresolved. Do not treat §7.4 as re-confirmed.**
- **The magnet pocket measures Ø6.000, not the 6.5 default** reported for this
  generator, with a floor near 2.1 rather than 2.4. Either the settings were not
  the defaults or the field means something other than the pocket. §7.3 is
  unaffected — it concluded there is no single right value — but do not cite
  these two numbers.

## 7b. Magnet baseplates: two generators, two constructions — ⚠ **OPEN, blocks Phase 3's magnet variant**

§5a measured gridfinitygenerator's magnet plate and read a clean rule off it.
Then §7a established that **gridfinitygenerator is the outlier** on the magnet
offset, and its magnet plate turns out not to agree with kennetek's either.

| | gridfinitygenerator (§5a) | Perplexing Labs / kennetek |
|---|---|---|
| Total height | **7.650** = 4.650 + a flat 3.000 block | **5.600** |
| Cell pocket above | the standard 0.7 / 1.8 / **2.15**, opening to the full 42 | **0.8 / 1.8 / 0.81**, opening only to inset **1.34** |
| Magnet pocket | Ø exactly nominal, depth exactly the magnet | Ø6.001, bottom skin **0.200** |
| Magnet centres | (±13.5, ±13.5) — the outlier | **(±13.0, ±13.0)** |

**Do not build from either until this is settled.** The kennetek plate's cell
pocket is not the profile §5/§7.1 established at all, which most likely means it
is not a plain magnet plate — the file is named `(1,320)x(1,320)-magtrue-ccfalse`
and the Extended front end offers styles this project has not catalogued. A
half-read mesh is a worse source than no mesh.

**What closes it:** a magnet baseplate from Perplexing Labs with the style
options recorded, or the same from a third generator. The measurement method is
proven; only the provenance is missing.

## 8. Lids — **measured 2026-11-29, nothing new to the spec**

A lid closes a bin and, optionally, lets another bin stack on top of it. The
useful result of measuring one is that **a lid needs no dimension this document
did not already have.** Both of its mating faces are profiles §2 and §5 already
record; all that is new is one fit allowance.

Source: four Anylid meshes supplied by the repo owner (1×1 and 1×2, flat-top
and stackable), measured with `scripts/measure-stl.py`. They are **reference,
not transcription** — the geometry below is this project's own constants, and
the Anylid numbers are shown only because they are what confirmed the
derivation. The meshes are gitignored; this repository is public.

### What was measured

| | 1×1 flat | 1×1 stackable | 1×2 flat | 1×2 stackable |
|---|---|---|---|---|
| Outer | 41.500 | 41.500 | 83.500 | 83.500 |
| Height | 10.1429 | 14.5429 | 10.1429 | 14.5429 |
| Volume mm³ | 5296.255 | 6342.047 | 9265.640 | 11502.246 |

- **Outer size is `42n − 0.5`, the clearance applied once per lid, not per
  cell** — 41.5 and 83.5. The same rule §1 measured for bins.
- **The stacking feature is purely additive.** A flat lid's twelve distinct Z
  levels are *exactly* the stackable one's lowest twelve; the stackable adds
  4.400 mm above. So the two styles share a base, and only the top is optional
  geometry — unlike the bin's two lip styles, which leave the wall at different
  heights and cannot share (§7.2).
- The stacking delta is 1045.8 mm³ on a 1×1 but 2236.6 on a 1×2 — **not**
  double. Only a perimeter feature scales that way, so the socket runs round
  the outside and is not patterned per cell.

### The two mating profiles are the foot, offset

Read off the Y = 0 cross-sections, as insets from the outer wall:

| | chamfer | vertical | flare | total | max inset |
|---|---|---|---|---|---|
| **This project's foot** (§2, measured) | 0.80 | 1.80 | **2.15** | 4.75 | 2.95 |
| Anylid **plug**, into a bin's lip | 0.80 | 1.80 | **1.90** | 4.50 | 2.70 |
| Anylid **socket**, receiving feet | 0.70 | 1.80 | **1.90** | 4.40 | 2.60 |

The plug is the foot profile with its flare shortened by **0.25**, which drops
both the total and the bottom inset by the same 0.25 and leaves the chamfer and
vertical untouched. That is a clearance, not a different shape.

### What this project builds

| Quantity | Value | Conf | Source |
|---|---|---|---|
| Outer size | `42n − clearance`, once per lid | **measured** | 41.500 and 83.500 above; same rule as §1 |
| Outer corner radius | 3.75 | derived | The bin's (§2), because a lid is a bin-shaped object. **Not** the baseplate's 4.0 |
| **Plug** (underside, seats in the bin's lip) | foot profile with the flare `2.15 − fit` | derived from §2 | Reproduces Anylid's 0.8 / 1.8 / 1.90 exactly at `fit` = 0.25 |
| Plug fit allowance | **0.25** | **choice** | Measured off Anylid, but a fit allowance is printer-dependent — a user parameter, never a constant |
| **Socket** (top, stackable only) | the **baseplate pocket**, §5: 0.7 / 1.8 / 2.15, 4.65 tall | derived from §5 | Deliberately the plate's pocket and not a lid-specific shape: a bin then seats on a lid exactly as it seats on a baseplate, including the measured 0.1 `STACK_GAP` under its 4.75 foot |
| Top plate thickness | 1.2 | **choice** | This project's `default::WALL`. Anylid measures **0.8**; both print, so it is a parameter |
| Rim thickness under the plate | 1.2 | **choice** | Same. The lid is hollow below the plate — Anylid is too, and a solid plug would be about 7,750 mm³ of plastic on a 1×1 |

**Nothing here is a new specification value.** Two derived profiles and three
`choice` parameters, which is why no row above is marked `single` or
`conflict`.

## 8a. Mount systems (future, see PLAN.md Phase 6)

Nothing here yet. The Skådis T-mount clip needs its own measured spec —
peg pitch, slot size, clip engagement — in `spec/MOUNTS.md`, held to the same
source-and-confidence rule. **Measure the real pegboard; do not trust a
third-party model.**

---

## 9. Measured reference implementations

Transcription settles little when two sources disagree; measuring a working
implementation settles a lot. Models generated from
[gridfinitygenerator.com](https://gridfinitygenerator.com/) and measured
straight off the STL (files in `reference/gridfinity-rebuilt/`, gitignored).

### What it confirmed

| Quantity | Measured | Verdict |
|---|---|---|
| Baseplate outer | 84.000 for 2×2 | `42n` exactly ✅ |
| Baseplate height | 4.650 | ✅ |
| Baseplate pocket | 0.70 / 1.80 / 2.15, opening 42.00 | §7.1 resolved ✅ |
| Bin foot profile | 0.80 / 1.80 / 2.15 (35.48 → 37.08 → 41.38) | ✅ exactly as §2 |
| Height per unit | `height(6) − height(3)` = **21.000** | 7 mm/unit ✅ |
| Clearance applies | once per bin: 1×1 → 41.380, 2×1 → 83.380 | ✅ `42n − clearance` |
| Lip and height | none 46.8500, stacking 46.8536, thin 46.8536 | lip is inside the envelope ✅ |

### Where it deviates — and why that matters

This generator is **not** spec-faithful on the bin, though its baseplate is
exact. Three differences, all on quantities §1 and §6 already mark `choice`:

| Quantity | This generator | The two written sources |
|---|---|---|
| Bin outer (1×1) | **41.38** → clearance 0.62 total | 41.5 → clearance 0.50 |
| Floor height | **5.96** | 7.0 (one height unit) |
| Stacking lip | **absent entirely** | present |

The clearance and floor differences are evidence *for* keeping both as
parameters rather than constants: real implementations disagree, so any fixed
number is wrong for somebody. The missing lip is why §7.4 is still open.
