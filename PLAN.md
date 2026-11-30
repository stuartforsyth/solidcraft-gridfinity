# Gridfinity for SolidCraft — build plan

Written 2026-11-27 against SolidCraft **0.49.1** (commit `7b2bd2be…`), as a
plan with nothing built. **Phases 0 and 1 are now done** and the project runs
against **0.51.1** — [HANDOFF.md](HANDOFF.md) is the current state, and this
file is kept for the reasoning behind the design rather than as a status.

---

## 1. What exists already, and what it tells us

### Prior SolidCraft plugins
At least one existed before this. The useful lesson from looking at it: every
tapered gridfinity surface can be a **45° tapered extrude of a rounded
rectangle**, which is the right primitive and the one this project uses
throughout, together with the discipline of testing volume against hand
arithmetic rather than a golden file.

The two traps worth avoiding are joining **one foot per cell**, which caps the
grid at whatever fits the 30-second plugin budget, and emitting **plain
numbers**, which means re-running the plugin to change anything. §3 is about
avoiding both.

### The FreeCAD workbench
The richest free feature matrix, and the best *starting point* for the spec.
4,500 lines of Python. Part types: Bin Blank, Simple Storage Bin, Eco Bin, Parts Bin, Bin Base;
bottoms Plain / Magnet / Screw / Screw+Magnet; label shelf Centre / Full / Left /
Right; custom divider heights; scoop. Baseplates: plain / Magnet / Screw-together.
Plus **Custom\*** variants driven by a click-a-grid dialog, which is how it does
non-rectangular (L-shaped) layouts.

Its `const.py` is a clean 107-line table of every gridfinity dimension, and a
companion repository holds SVG engineering drawings. Those two seeded
`spec/DIMENSIONS.md` — but **they are not the spec of record.** Every value that
mattered was re-measured here, and §7 records three places the measurement
disagreed with what was written. Both are listed with their licences in
[spec/sources/README.md](spec/sources/README.md).

### `gridfinity.perplexinglabs.com`
A web front end over the OpenSCAD generators — primarily `kennetek/
gridfinity-rebuilt-openscad`, plus Extended, GRIPS, Rugged Box, Anylid. So the
option vocabulary the user is used to is kennetek's:

| kennetek option | What it adds beyond the SolidCraft plugin |
|---|---|
| `gridz_define` 0/1/2 | height given as 7 mm units, **internal mm**, or **external mm** |
| `enable_zsnap` | snap height up to the next 7 mm |
| `style_lip` 0/1/2 | regular / subtract to save space / **disable but keep height** |
| `style_hole` 0..3 | none / magnet / magnet+screw / **+ printable slit** |
| `style_tab` 0..5 | full / auto / left / centre / right / none |
| `scoop` real | 0 = off, 1 = full, anything in between **scales** |
| `div_base_x/y` | sub-divide the base grid per unit (incl. 0 = auto) |
| `height_internal` | shorter internal block to save filament |
| `style_plate` 0/1/2 | thin / **weighted** / **skeletonised** |
| `distancex/y` + `fitx/y` | **size a baseplate to a drawer** and align the slack |

That `distancex/distancey/fitx/fity` group is exactly the "multi-size
baseplates" ask, and neither existing SolidCraft plugin has it.

---

## 2. What the platform now gives us (all verified against 0.49.1)

The existing plugin was written for 0.41 and `craft:plugin@0.1.0`. 0.49.1 is a
much bigger surface. Verified by probing the installed binary and the pinned
WIT:

- Package `craft:plugin@0.2.0`. Capabilities the installed build advertises:
  `commands@0.1/0.2`, `forms@0.1/0.2`, `ui@0.1/0.2`, `storage@0.1/0.2`,
  `dialog@0.1`, `formats@0.1/0.2`, `evaluate@0.1/0.2`.
- `world command-plugin` imports `forms`, `commands`, `design-state`, `log`,
  `control`, `files`, `clock`, `storage`; exports `entry`.
- `solidcraft-cli plugin check` and `plugin test` both present — a real test
  harness, cases as `tests/*.json`, run on the real host at real limits.
- Limits: default 10 M fuel / 64 MiB / **256 host calls** / 5,000 ms guest
  deadline. Ceilings 100 G fuel / 128 MiB / 256 host calls / 30,000 ms.
  `"job": true` raises a single entry to 10 minutes and ≥1,048,576 host calls
  (but loses live Preview).
- Dialogs are host-drawn from the entry's JSON schema, with
  `x-solidcraft-field-order: declared`, `x-solidcraft-section` +
  `"x-solidcraft-sections": "collapsible"`, `x-solidcraft-visible-when`,
  `x-solidcraft-enabled-when`, `x-solidcraft-defaults`, `x-solidcraft-when` on
  `oneOf` options, `x-solidcraft-icon` for **a picture per option**, `$defs` for
  fields shared between entries, and `x-solidcraft-help` links.
- **Live preview** of an edit entry on a scratch design; `plugin.preview` tells
  the plugin it is a preview so it can skip detail.
- `storage@0.1` + `data_format` stores the plugin's own JSON **in the design**;
  `forms@0.1` (`forms.open(entry, params)`) **reopens the plugin's own dialog
  populated** with stored values.
- Every entry is automatically an **MCP / agent tool** `gridfinity.<entry>`, so
  Claude Code can drive it directly.

### The three findings that decide the architecture

**(a) Pattern counts take expressions.** `solid.pattern.rectangular.count1` is a
`NumberExpr`: *"a whole number or an expression that gives one."* `spacing1`,
`extent1` are `LengthExpr`. `sketch.pattern.rectangular` likewise ("number or
unitless expression, retained through edits"). So `count1 = "grid_x"` makes the
foot array **follow a user parameter**.

**(b) Configuration rules drive feature suppression from parameters.**
`config.rule` takes `condition {type: "parameter", parameter, operator, expression}`
and `effect {type: "drive_suppression", feature: <id>, value: bool}`. So
`stacking_lip = 0` in the parameters table can suppress the lip features. Also
`parameter_range` and `allow_parameter_values` to keep edits legal.

**(c) One feature can make every hole.** `solid.hole` accepts `sketch` alone —
"every sketch point: standalone points and circle centres" — and takes
`type: counterbore`, `cb_diameter`, `cb_depth`, `diameter`, `depth`, and
`bridge: <length>` ("two 3D-printing bridge layers this thick below its floor, a
slot along X then a square"). That is kennetek's `style_hole` 0/1/2/3 — including
the **printable slit** — expressed natively, in a single feature, for the whole
grid.

Together these mean **the feature count is constant (~20) regardless of grid
size**. No 25-cell cap, no `job: true`, Preview stays available, and the result
is a live parametric model.

---

## 3. The design decision that makes this worth building

> **The dialog seeds the model; the parameters table edits it.**

The plugin emits `parameters.add` for every gridfinity quantity, writes every
feature field as an *expression* over them, patterns the base with
`count1 = "grid_x"`, and installs `config.rule`s so the booleans live in the
parameters table too. Then:

- Change `grid_x` from 2 to 5 and the bin grows — feet, magnet holes, dividers.
- Untick `stacking_lip` and the lip features suppress.
- The timeline stays editable, named, and fillet-free of fragile picks.
- The *same* model answers "I need a 3×2 too" without re-running anything.

This is the one thing neither a plain-numbers generator (re-run to resize) nor
the web ones (export an STL and start over) can do. It is also what `/data/code/CAD/CLAUDE.md` and `SOLIDCRAFT.md`
already demand of everything in this repo: *"A plain number never follows a
parameter."*

Secondary decision: **no edge or face picks anywhere.** `SOLIDCRAFT.md` §5 is
blunt about picks breaking when topology changes, and a generator whose topology
changes with every parameter cannot afford them. Every radius that would be a
fillet becomes a rounded-rectangle corner or an arc in a sketch profile instead
— which is also how gridfinity's geometry is actually specified.

---

## 4. Geometry, worked out

Units mm, Z up, bin printed as it sits. Parameters carry `comment`s; measured
values stay separate from derived ones (repo convention).

### Parameters emitted (names provisional)
```
pitch=42  clearance=0.5  unit_h=7                 # grid, from spec
grid_x grid_y grid_z                              # user, unitless
corner_r=3.75
foot_c1=0.8  foot_wall=1.8  foot_c2=2.15          # foot profile bottom→top
foot_h = foot_c1+foot_wall+foot_c2                # 4.75, derived
lip_c1=0.7  lip_wall=1.8  lip_c2=1.9  lip_ledge=0.4
body_x = grid_x*pitch - clearance                 # derived
body_y = grid_y*pitch - clearance
body_h = grid_z*unit_h
wall  floor_h  div_x  div_y  inside_r=1.85
mag_d  mag_depth  mag_offset=13  screw_d=3  screw_depth=6  slit=0.2
scoop_r=21  shelf_w=12  shelf_angle=45
x0 y0                                             # placement: 0, or -body_x/2
```

### Bin build order (one `batch` per stage, `expect` on each)
0. **The body prism first.** Not an aesthetic choice: patterning feet onto
   nothing leaves every copy a loose body. Built first, it gives each patterned
   foot something to fuse to, and the result stays one body throughout.
1. **Foot, one cell.** Three sketches on XY at `offset` 0, `foot_c1`,
   `foot_c1+foot_wall`; each a `sketch.rectangle.rounded` whose corners and
   `radius` are expressions (its docs: *"a coordinate may be an expression over
   the design's parameters"*). Extrude each with `taper: "45 deg"` and
   `corner: "round"` — the taper grows the corner radius by exactly the offset,
   so 0.8 → 1.6 → 3.75 falls out of the spec rather than being drawn.
   Bottom rect for one cell: `pitch-clearance-2*(foot_c1+foot_c2)` = 35.6 sq,
   r = 0.8. Top: 41.5 sq, r = 3.75. ✔ spec
2. **Pattern the foot.** `solid.pattern.rectangular` over the three extrude
   features, `dir1 X`, `count1: "grid_x"`, `spacing1: "pitch"`, `dir2 Y`,
   `count2: "grid_y"`, `spacing2: "pitch"`. The gaps between adjacent cells'
   rounded corners are correct gridfinity.
3. **Body.** Rounded rect `body_x × body_y`, r `corner_r`, on XY at
   `offset: "foot_h"`, extruded `body_h - foot_h`, joined.
4. **Interior.** Rounded rect inset `wall`, r `corner_r - wall`, extrude-cut down
   from the rim to `floor_h`.
5. **Lip.** Measured in Phase 0a, and simpler than the plan assumed: the lip's
   mating cavity **is the foot profile** — 0.8 / 1.8 / 2.15 — because it is the
   socket the next bin's foot drops into. So it derives from `foot_c1`,
   `foot_wall` and `foot_c2` with no constants of its own, approached by a
   1.75 45° transition off the wall and a 1.2 vertical. Crucially **it does not
   change the bin's external height**, so the lip toggle is a pure suppression
   with no height arithmetic attached.
6. **Holes.** One sketch on the bottom face: four circles at `(±mag_offset,
   ±mag_offset)` from the first cell's centre, then `sketch.pattern.rectangular`
   with `count: "grid_x"` / `count2: "grid_y"`, spacing `pitch`. Then
   **extrude-cut** it — *not* `solid.hole`.

   Phase 0d found that `solid.hole` captures a sketch's points when the feature
   is created and never sees the ones a parametric pattern adds later: the model
   stays closed and plausible with most cells' holes simply missing. An
   extrude-cut over the same sketch follows correctly. So the magnet pocket,
   the screw hole and the bridging slot and square become separate sketch and
   extrude-cut pairs — more features, but each one cheap, covering the whole
   grid, and parametric.

   (`solid.hole` remains right wherever the count is fixed. Two things worth
   knowing there: `depth` on a counterbore is **total from the face**, and
   `bridge` **removes** material — the slot and square the printer bridges
   from — rather than adding it.)
7. **Compartments.** Rounded rect (r `inside_r` — the inside fillet comes free
   from the corner radius, no fillet feature) patterned `div_x × div_y` at pitch
   `(inner_x + div_t)/div_x`, extrude-cut from rim to floor. Proven in Phase 0e.
8. **Scoop and label shelf.** One XZ sketch each — a quarter-arc r `scoop_r`,
   and a `shelf_w` shelf with a 45° underside — extruded across the compartment
   and patterned along X. Both stop `1 mm` under the lip, clear of a stacked
   bin's feet.

~20 features, ~50 host calls, independent of grid size. Measured on the Phase 0
base: **9 features** for the parametric foot grid plus body, unchanged from 1×1
to 6×6.

### Baseplate
Same foot profile, inverted as a **cut tool**: slab of `grid_x*pitch` (no
clearance subtraction, r 4.0), one cell pocket (0.7/1.8/2.15, 0.2 mm flat on the
ridge), patterned. Then per style: magnet pockets with a `plate_skin` floor,
`solid.hole` with `clearance: "M3"` + `head: "ISO 10642"` for screw-together
countersinks, a weighted cavity, a skeletonised centre cut. Outer size either
from `grid_x/grid_y` **or** fitted to a drawer via `distance_x/distance_y` with
`fit_x/fit_y` alignment — `distance1: "spacing_extent"` on the pattern makes
"as many cells as fit" a native behaviour.

---

## 5. Repository layout

```
solidcraft-gridfinity/
  README.md  PLAN.md  CLAUDE.md          # CLAUDE.md per repo convention
  spec/
    DIMENSIONS.md                        # every number, with source + confidence
    MOUNTS.md                            # mount backends; Skadis T-clip first
    sources/                             # every source by URL + commit, with licence
  reference/                             # hand-built .sc proofs from Phase 0
  gridfinity/                            # the package (ships as .zip)
    plugin.json
    gridfinity.wasm
    icons/*.svg                          # entry + per-option pictures
    tests/*.json                         # plugin test cases (not in the .zip)
  gridfinity-src/                        # the Rust crate
    Cargo.toml
    wit/plugin.wit                       # PINNED to the running app's commit
    src/{lib,spec,params,emit,profile,bin,baseplate,mount,rules}.rs
  scripts/bake-wit.sh                    # refetch the WIT at the app's commit
  build.sh
  .github/workflows/ci.yml               # plugin check + plugin test
```

Module split that matters: **`spec.rs` holds every gridfinity constant and
nothing else**, `profile.rs` holds the shared foot/lip/pocket builders every part
family uses, and `emit.rs` owns the `Runner` trait so the builders are testable
off-host against a recording fake.

`mount.rs` exists from the start, before Phase 6 needs it, because **mounts are a
second axis crossing the first**: shelves are gridfinity grid × mount backend
(Skadis T-clip, then cleats, pegboard, screw-to-wall). A backend answers a fixed
set of questions — attachment footprint, its own pitch and how the 42 mm grid
registers against it, the geometry to emit, its print-orientation constraint, its
engagement tolerances as parameters — and the shelf builder knows nothing else
about it. Retrofitting that boundary after two shelf types exist is the expensive
version.

---

## 6. Phases

### Phase 0 — Spec of record, then de-risk by hand (no Rust yet)
The whole plan rests on §2(a)–(c). Prove them by hand through MCP before writing
a line of Rust.

- **0a** Write `spec/DIMENSIONS.md` from the published engineering drawings,
  the prior implementations' constants tables and kennetek's `constants.md`. Record each number with **source and confidence**,
  and flag every disagreement rather than silently picking one. Known ones:
  **All resolved 2026-11-27 by measuring generated STLs rather than arbitrating
  between sources** — see `spec/DIMENSIONS.md` §7 and §9. The baseplate top is
  one 2.15 chamfer with no ledge; the lip does not change the bin's height and
  its cavity is the foot profile; the corner radii are derived from the
  chamfers. Transcription could not have settled any of the three.
- **0b** Spike: parametric foot + pattern. Build steps 1–3 by hand, then
  `parameters.change grid_x` 1→6 and `measure` each time against hand
  arithmetic. **This is the bet.** If `count1` as an expression does not survive
  the boolean join, the whole §3 premise falls and we fall back to per-cell
  features with a cell cap.
- **0c** Spike: `config.rule` suppressing the lip from a `stacking_lip`
  parameter; confirm `parameters.change` flips it and rebuilds clean.
- **0d** Spike: patterned hole sketch + one `solid.hole` with counterbore and
  `bridge`. Confirm the sketch pattern's **500-instance cap** counts as
  `grid_x*grid_y` and not `4*grid_x*grid_y` (worst case still 11×11 cells).
- **0e** Spike: compartment cut with `inside_r` corners, plus the scoop and
  shelf XZ profiles. Confirm **zero** edge/face picks are needed end to end.

**Exit:** `reference/bin-2x1x3.sc` and `reference/baseplate-3x2.sc`, hand-built,
fully parametric, `closed: true`, volume within 0.1% of hand arithmetic, and
surviving `grid_x` 1→6, `grid_z` 2→12 and every toggle without a feature error.
Needs the app running with `--control 27878` so this is watchable.

### Phase 1 — Plugin skeleton
Pin the WIT at the running commit (`scripts/bake-wit.sh`; the WIT on `main`
already differs from 0.49.1's and a mismatch is refused at load). One entry,
`bin`, replaying Phase 0's command sequence for a blank 1×1×3 bin, emitting
parameters. `plugin check` and `plugin test` green with one case. CI running
both.
**Exit:** installs in the app; `gridfinity.bin` appears as an MCP tool.

### Phase 2 — The bin, full matrix
In value order: grid x/y/z + the three height modes + z-snap → base holes
(none/magnet/+screw/+slit) → stacking lip (regular / subtract / keep-height /
thin) → wall, floor, `height_internal` → compartments `div_x/div_y` and
`div_base_x/y` → scoop as a 0..1 scale → label shelf (full/auto/left/centre/
right/none) → custom divider heights → eco bin.
Crush-rib and hex hole shapes deferred (lobed profile, low payoff).

> **Order changed 2026-11-29.** These phases are numbered by difficulty, not by
> priority. The working order is in [HANDOFF.md](HANDOFF.md): print test →
> **Phase 6 (Skådis shelf)** → Phase 4 → Phase 3 and 5. Nothing in Phase 6
> depends on 3, 4 or 5, and Phase 3's magnet variant is blocked on §7b anyway.

### Phase 3 — Baseplates
plain / magnet / screw-together / weighted / skeletonised; grid-count **or**
drawer-fit sizing with `fit_x/fit_y`; countersink and counterbore under-holes;
connection holes.

**Ready now:** drawer-fit sizing. It needs no dimension this project does not
already have — it is arithmetic over the 42 mm pitch.

**Blocked, and the blockers are measurement rather than modelling:**

- **The magnet variant.** `spec/DIMENSIONS.md` §7b: gridfinitygenerator and
  kennetek give two different constructions, 7.65 against 5.60, and kennetek's
  cell pocket is not the profile §7.1 settled. One properly-labelled magnet
  plate closes it.
- **The magnet easy-release / push-out feature.** Measured but not decoded:
  `reference/bins/gf-extended-bin-1x1x3-s1x1-069c8.stl` carries it and
  `…-ae59c.stl` does not, so the pair subtracts to exactly that geometry — the
  same trick that settled the lid. §5 lists a 3 mm "base hole" from a single
  source and §5a found none at all, so nothing here has ever measured one.
  Decode the pair when building this variant, not before.

### Phase 4 — The UX layer (this is what makes it "easy")
- One dialog per family, `field-order: declared`, collapsible sections, nested
  `visible-when` so irrelevant fields vanish, `x-solidcraft-defaults` for
  magnet-size presets.
- **SVG pictures per option** for bin type, lip style, hole style, label
  position — the FreeCAD workbench's image tables, inside the dropdown. Must
  pass SolidCraft's icon SVG subset (`viewBox="0 0 64 64"`, palette role
  colours, lint via `lint_icons.py`).
- `plugin.preview` fast path: skip holes, scoop and shelf while previewing.
- `storage@0.1` + `data_format: 1` to record each generated object's inputs in
  the design, and an **"Edit this bin…"** entry using `forms@0.1` to reopen the
  populated dialog. Note the host only honours `forms.open` after a *successful
  interactive* run, and refuses it programmatically with `interactive_required`.
- A trailing `view.fit`.

### Phase 5 — Past the references
- **Non-rectangular layouts** as a mask string (`"XXX/XX./X.."`) → the FreeCAD
  workbench's click-a-grid feature without needing a custom dialog, and
  agent-friendly. Drop to per-cell features for masked layouts; the parametric
  path stays for rectangles.
- A docked panel (`ui@0.1`) listing the design's gridfinity objects with Edit.
- Half-pitch grids; a `plate` entry that arranges a set of bins for one print.
- GRIPS / Extended / vase-mode variants if wanted.

### Phase 6 — Shelves, with pluggable mounts
A third part family: a gridfinity shelf that carries bins and attaches to
something. The grid side is already solved by `profile.rs`; the new work is the
**mount backend** boundary in `mount.rs` (see §5) and a spec for each backend.

- **6a — `spec/MOUNTS.md` for Skadis.** The reference CAD is in
  `reference/skadis/`: an unpacked Fusion archive of the
  [T-clip system](https://www.printables.com/model/256896-skadis-t-clip-system/collections),
  ShapeManager solids SolidCraft cannot read, no STEP. Its ten parameter **names**
  have been recovered; every **value** is still unknown. Two sources close it,
  kept apart: **STEP downloaded from the model page** (SolidCraft reads it, so
  every quantity is *measured* rather than transcribed), and **calipers on a real
  pegboard**, because the archive carries the author's idea of the board, not a
  board. Neither alone reconstructs the parameter table — STEP gives a clip
  length but not how the author split it into a nominal and a tolerance, and the
  measured board thickness is exactly what recovers that split. Their difference
  *is* the fit allowance, and it becomes a parameter.
  **Settle the model's licence first** — it governs what this repo may ship, and
  the repo is public.
- **6b — the shelf itself. DONE 2026-11-30, plugin 0.5.0.** Back plate + a
  gridfinity deck that *is* the baseplate (same slab, same pocket, pinned by a
  test against `Baseplate::volume`), depth in grid units, and a suppressible
  brace of 45° ribs — one per cell boundary, because a full-width wedge is
  thirteen times the plastic for the same depth of brace. No front rail and no
  side walls: nothing asked for them, and the deck holds the bins. `profile.rs`
  was not written — the pocket is twenty lines, and `lid.rs` had already chosen
  to repeat it rather than abstract over two call sites.
- **6c — the Skadis backend. DONE 2026-12-01, plugin 0.6.0.** The shelf cuts
  a through-slot and a conical recess per seat, one near each end, from
  dimensions measured off the clip and the seat its author supplies
  (`spec/MOUNTS.md`). It still does **not model the clip**, as 6d said it
  would not. `mount.rs` was not written: the backend turned out to be two cuts
  and eleven numbers, which is smaller than the abstraction that would hold
  it, and a second backend is what should pull it out. The registration
  problem: the
  pegboard pitch and the 42 mm grid are **not commensurate**, so the shelf has to
  choose a phase and expose the slack, exactly as the baseplate's `fit_x/fit_y`
  does for a drawer. Reuse that mechanism rather than inventing a second one.
- **6d — ~~print orientation~~ — resolved by the reference CAD.** The clip's
  parameters (`PartMinimumThickness`, `AttachmentSlotAngle`,
  `AttachmentSlotTolerance`) describe an interface to a part the clip is *not*
  part of: it clamps an attached part against the board. So the backend **does
  not model the clip** — it emits an attachment slot and guarantees a minimum
  thickness around it, and the clip stays a separately printed part, as its
  author designed it. The flexing-clip print-orientation problem does not arise.
- **6e — further backends** once the boundary has survived one real user:
  french cleat, generic pegboard, keyhole/screw-to-wall, magnetic.

---

## 7. Verification

Four independent layers, because `SOLIDCRAFT.md` §3 is right that *"a cut that
misses, a join that didn't join, a fillet that snapped to the wrong edge — all
report success."*

1. **Arithmetic in the plugin.** Every stage carries an `expect` with volume and
   bbox computed in Rust from `spec.rs`, not from the kernel.
2. **`tests/*.json`.** One case per variant, plus deliberate refusals (bad
   magnet size, a compartment narrower than 5 mm, a grid past the bed). CI runs
   `plugin check` + `plugin test --require-cases` so an untested entry fails.
3. **A parametric sweep harness.** `plugin test` runs an entry then measures
   once; it cannot drive parameters afterwards, so nothing in the stock plugin
   harness protects the §3 premise. The CLI already has what is needed:

   ```sh
   solidcraft-cli run reference/bin-2x1x3.sc --param grid_x=5 --param grid_z=9        --param-check strict --validation each_feature --save /tmp/swept.sc
   solidcraft-cli eval --in /tmp/swept.sc --json-out /tmp/swept.json
   ```

   `--param NAME=EXPR` is repeatable and sets existing parameters before the
   script's own commands run, and `eval` prints `body_count`, volumes and boxes
   as data. So a sweep is a loop in a shell or Python script over the grid,
   asserting volume against arithmetic and `inspect_design` reporting no feature
   error. `--validation each_feature` and `--param-check strict` turn kernel and
   contract problems into failures rather than warnings. **This is the test that
   protects the §3 premise.**
4. **Against the ecosystem, and reality.** Compare volumes to STLs exported from
   kennetek's OpenSCAD for the same options. Then print a 1×1 bin and a 2×2
   baseplate and check they mate with existing gridfinity parts — the only test
   that catches a spec misreading.

---

## 8. Risks

| Risk | Mitigation |
|---|---|
| ~~**Expression pattern counts don't survive the boolean join.**~~ **Resolved 2026-11-27: they do.** | `reference/bin-2x1x3.sc` + `scripts/sweep.py`: 44/44 cases 1×1→6×6 and 2–12 units match arithmetic to ~1e-15, one closed body each. The fallback (per-cell features, cell cap) is not needed. |
| Boolean fragility joining a large patterned foot array | `expect` volume at every stage; watch `FeatureResult.warning` for kernel retries; `touching: "separate"` surprises |
| **Features that silently stop following their parameters.** `solid.hole` does exactly this (Phase 0d), and nothing in the model reports it. | `scripts/sweep.py` — expectations computed from the spec, never captured from the model, run across the whole parameter range. This is the only check that catches it. |
| **Rebuild cost at large grids.** Patterning a hole *feature* cost 9.4 s for four cells. | Prefer one cut over a patterned sketch to one patterned cut feature; measure `ms` in every `FeatureResult` and keep a timing case in the sweep. |
| Picks breaking on every parameter change | Designed out: zero edge/face picks. Any radius becomes sketch geometry. |
| WIT drift — the app updates, the plugin stops loading | WIT pinned to a commit, `bake-wit.sh` to refetch, CI check against the installed CLI |
| Spec ambiguity shipping as a part that doesn't fit | `spec/DIMENSIONS.md` with sources and flagged conflicts; printed test coupon in Phase 0/2 |
| Host-call / fuel budget as features grow | Constant ~20 features by design; `job: true` as the escape hatch, at the cost of Preview |
| Scope: five part families × ~20 options | Phased; Phase 1 ships a useful blank bin, every later phase ships standalone |

---

## 9. Immediate next steps

See [HANDOFF.md](HANDOFF.md) for the sequenced version with commands. In short:
toolchain → SolidCraft with `--control 27878` → Phase 0a (settle
`spec/DIMENSIONS.md` §7.4 and §7.1 from the drawings) → **Phase 0b, the
parametric foot spike, which everything else waits on**.

## 10. Attribution

Gridfinity is Zack Freedman's, MIT. The dimension sources are a set of
published engineering drawings, a FreeCAD workbench (LGPL-2.1) and kennetek's
`gridfinity-rebuilt-openscad` (MIT), plus models generated from
gridfinitygenerator.com and measured here. This is an independent
implementation of the published dimensions — check each licence before copying
any code or drawing. Every source is recorded by URL and commit in
[spec/sources/README.md](spec/sources/README.md), which is the provenance
record the README points at.

**This repository is public.** Third-party CAD under `reference/skadis/` is
gitignored by default so nothing is republished before its licence has been
checked — see that folder's README.
