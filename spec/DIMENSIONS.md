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
| Grid pitch X, Y | 42 mm | agreed | the written source `X_GRID_SIZE`/`Y_GRID_SIZE`; haashimrehan `PITCH` |
| Height unit | 7 mm | agreed | the written source `HEIGHT_UNIT_VALUE`; haashimrehan `UNIT_H`; kennetek |
| Bin clearance in its cell | 0.25 mm per side = 0.5 mm total | agreed | the written source `CLEARANCE` = 0.25 (per side); haashimrehan `CLEARANCE` = 0.5 (total). Same number, stated differently — **not** a conflict |
| Bin outer size | `42n − 0.5` mm | agreed | derived from the two above |
| Baseplate outer size | `42n` mm exactly (no clearance) | **measured** | A 2×2 plate measured 84.000 × 84.000 |

## 2. Bin base ("foot") profile, bottom → top

| Quantity | Value | Conf | Source |
|---|---|---|---|
| Bottom chamfer | 0.8 mm | agreed | the written source `BIN_BASE_BOTTOM_CHAMFER`; haashimrehan `FOOT_CHAMFER` |
| Vertical section | 1.8 mm | agreed | the written source `BIN_BASE_VERTICAL_SECTION`; haashimrehan `FOOT_WALL` |
| Top chamfer / flare | 2.15 mm | agreed | the written source `BIN_BASE_TOP_CHAMFER`; haashimrehan `FOOT_FLARE` |
| **Total foot height** | **4.75 mm** | agreed | 0.8 + 1.8 + 2.15, both sources |
| Outer corner radius (top of foot) | 3.75 mm | agreed | the written source `BIN_OUTER_RADIUS`; haashimrehan `CORNER_R` |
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
| Bottom chamfer | 0.7 mm | agreed | the written source `STACKING_LIP_BOTTOM_CHAMFER`; haashimrehan `LIP_CHAMFER` |
| Vertical section | 1.8 mm | agreed | the written source `STACKING_LIP_VERTICAL_SECTION`; haashimrehan `LIP_WALL` |
| Top chamfer / flare | 1.9 mm | single | haashimrehan `LIP_FLARE` |
| Top ledge (flat, not a knife edge) | 0.4 mm | conflict | the written source `STACKING_LIP_TOP_LEDGE` = 0.4 vs haashimrehan `LIP_LAND` = 0.25 — see §7.2 |
| Reach inward at its base | 2.6 mm | single | haashimrehan `LIP_REACH` = 0.7 + 1.9 |
| Room left under the lip for a stacked bin's feet | 1.0 mm | single | haashimrehan `STACK_ROOM` |
| Thin-style lip | option | single | the written source `STACKING_LIP_THIN_STYLE` |
| Top edge fillet | present | single | kennetek `STACKING_LIP_FILLET_RADIUS` (value not read) |

## 4. Holes in the base

| Quantity | Value | Conf | Source |
|---|---|---|---|
| Magnet centre offset from cell centre | 13 mm in X **and** Y | agreed | the written source: 21 − `MAGNET_HOLE_DISTANCE_FROM_EDGE` (8) = 13; haashimrehan `MAGNET_OFFSET` = 13 |
| Magnet nominal size | 6 × 2 mm | agreed | the written source docs call this the ecosystem standard; haashimrehan default preset |
| Magnet **pocket** diameter | 6.2 or 6.5 mm | conflict | the written source `MAGNET_HOLE_DIAMETER` = 6.2 vs haashimrehan 6.5 — see §7.3 |
| Magnet pocket depth | 2.4 mm | agreed | the written source `MAGNET_HOLE_DEPTH`; haashimrehan `MAGNET_DEPTH` |
| Screw hole diameter | 3 mm (M3) | agreed | the written source `SCREW_HOLE_DIAMETER`; the written source docs |
| Screw hole depth | 6 mm | single | the written source `SCREW_HOLE_DEPTH` |
| Widened for M3 heat-set insert | 4.2 mm | single | the written source docs prose |
| Sequential-bridging layer | 0.2 mm | single | the written source `SEQUENTIAL_BRIDGING_LAYER_HEIGHT`; = kennetek's "printable slit" |
| Crush-rib lobes / waviness | 12 / 0.5 mm | single | the written source `CRUSH_RIB_N`, `CRUSH_RIB_WAVINESS` |
| Hole shapes offered | Round, Crush ribs, Hex | single | the written source `HOLE_SHAPES` |

Magnet **pocket** presets (haashimrehan: pocket is 0.5 mm wider and 0.4 mm
deeper than the magnet) — all **choice**, not spec:
`5x2 → 5.5 × 2.4`, `6x2 → 6.5 × 2.4`, `6x3 → 6.5 × 3.4`, `8x2 → 8.5 × 2.4`,
`8x3 → 8.5 × 3.4`.

## 5. Baseplate pocket profile, bottom → top

| Quantity | Value | Conf | Source |
|---|---|---|---|
| Bottom chamfer | 0.7 mm | agreed | the written source `BASEPLATE_BOTTOM_CHAMFER`; haashimrehan `PLATE_CHAMFER` |
| Vertical section | 1.8 mm | agreed | the written source `BASEPLATE_VERTICAL_SECTION`; haashimrehan `PLATE_WALL` |
| Top chamfer | **2.15 mm** | **measured** | §7.1 resolved: one 45° chamfer, 2.50 → 4.65, pocket 37.70 → 42.00 |
| Top ledge (vertical) | **none** | **measured** | §7.1 resolved: no breakpoint at 4.25. Knife-edge ridges; a small flat is a printability choice |
| **Total plate height** | **4.65 mm** | agreed | 0.7 + 1.8 + 1.75 + 0.4 = 0.7 + 1.8 + 2.15 = 4.65. **Both sources agree on the total** and disagree only on how the top 2.15 mm is divided |
| Outer corner radius | 4.0 mm | agreed | the written source `BASEPLATE_OUTER_RADIUS`; haashimrehan `PLATE_R` |
| Corner radius at vertical section | 1.85 mm | single | the written source `BASEPLATE_VERTICAL_RADIUS` |
| Corner radius at bottom | 1.15 mm | single | the written source `BASEPLATE_BOTTOM_RADIUS` |
| Skin under a magnet plate's pockets | 0.6 mm | single | haashimrehan `PLATE_SKIN` |
| Magnet plate: edge thickness / base / base hole | 1.2 / 0.4 / 3 mm | single | the written source `MAGNET_EDGE_THICKNESS`, `MAGNET_BASE`, `MAGNET_BASE_HOLE` |
| Screw-together: connection hole / bottom chamfer / base thickness | 3.2 / 2 / 6.4 mm | single | the written source `CONNECTION_HOLE_DIAMETER`, `MAGNET_BOTTOM_CHAMFER`, `BASE_THICKNESS` |
| Small fillet | 1 mm | single | the written source `BASEPLATE_SMALL_FILLET` |

## 6. Bin interior — all **choice**, expose as parameters

| Quantity | Default | Source |
|---|---|---|
| Wall thickness | 1.0 (the written source) / 1.2 (haashimrehan) | `WALL_THICKNESS` / `wall` |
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
  come to a knife edge.** haashimrehan's 0.1 mm flat is a deliberate
  printability deviation, not the spec. Do the same, and say so.
- Outer size **84.000 × 84.000 exactly** and total height **4.650**, confirming
  baseplates are `42n` with no clearance, and §5's total.

### 7.2 What does the top of the stacking lip do?
0.4 mm ledge (the written source) vs 0.25 mm flat (haashimrehan). the written source's own
documentation says there are **two accepted lip styles**, round and sharp, and
that "what you do at the tip of the stacking lip doesn't really matter as long
as everything else is the same" — so this is probably **choice**, not conflict.
Confirm, then expose as an option.
→ `drawing_svg/bin_round_stacking_lip_profile.svg`,
`bin_sharp_stacking_lip_profile.svg`.

### 7.3 Magnet pocket diameter: 6.2 or 6.5 mm?
For a nominally 6 mm magnet. This is a **press-fit allowance, not a spec value** —
it depends on the printer and filament. Ship it as a parameter with presets;
pick one default and say why.

### 7.4 Does a bin's height in units include the stacking lip? — ⬜ still open
**The most consequential open question.** The measured bins (§9) **have no
stacking lip at all** — 9 distinct Z levels, nothing between the floor at 5.96
and the rim — so they cannot answer it. They do show `height(n) = 7n + 4.85`,
with the difference between 3 and 6 units exactly 21.000; but with no lip
present that 4.85 is about the base, not the lip.

Needs the same two bins **with the stacking lip switched on**.

 haashimrehan: "Height units of 7 mm,
**without** the stacking lip". kennetek: `height()` takes `style_lip` as an
argument, so the lip is **inside** the height, and `style_lip: 2` exists
precisely to "disable lip while retaining height".

Get this wrong and bins are 4.4 mm too tall or too short, and a drawer of them
does not fit.
→ `drawing_svg/bin_total_height.svg`. **Blocks Phase 2.**

Mitigation regardless of the answer: adopt kennetek's `gridz_define` — let the
user state the height as **7 mm units**, **internal mm**, or **external mm** —
plus `enable_zsnap`. That makes the convention explicit in the dialog instead of
assumed.

### 7.5 Which corner radii are independent, and which are derived?
§2's cross-check (3.75 → 1.6 → 0.8 falls out of the 2.15 and 0.8 chamfers)
suggests the radii are *consequences* of the chamfers, not independent numbers.
If that holds for the baseplate too (4.0 → 1.85 → 1.15 against 2.15 and 0.7:
4.0 − 2.15 = 1.85 ✔, 1.85 − 0.7 = 1.15 ✔ — **it does**), then `spec.rs` should
carry the chamfers and derive the radii, and any source that lists both is
redundant. Confirm, then write it down once.

---

## 8. Mount systems (future, see PLAN.md Phase 6)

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
