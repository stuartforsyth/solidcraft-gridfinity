# Handoff — what to do, in order

Project state: **planning complete, no code.** Everything below is sequenced so
each step either unblocks the next or kills the plan cheaply. Design rationale is
in [PLAN.md](PLAN.md); project rules are in [CLAUDE.md](CLAUDE.md).

Steps 1–3 are setup. **Step 4 is the one that decides whether the plan survives**
— do not skip ahead to Rust.

---

## 1. Toolchain — ✅ DONE 2026-11-27, verified end to end

**Nothing needed adding to `~/nixos-dotfiles`.** That config already carries
`rustup` and `direnv`/`nix-direnv` in `capability/devtools.nix`, and
`stuart-gaming` already has `cap-devtools`. Its own doctrine
(`docs/direnv-and-devshells.md` §3) puts system-wide toolchains there and
*"any tool only that project needs"* in the project's own devShell — so
`wasm-tools` went in this repo's `flake.nix`, not the fleet config.

What was done:

```sh
rustup default stable                      # 1.100.0 — rustup toolchains run fine on NixOS
rustup target add wasm32-unknown-unknown
# flake.nix + .envrc committed here; wasm-tools 1.249.0 from the devShell
direnv allow
```

The project flake pins `github:NixOS/nixpkgs/nixos-26.05` and locked to rev
`0dc498bfe49b` — byte-identical to the fleet's own lock, so the devShell shares
the fleet's store paths rather than fetching a second nixpkgs.

### ⚠️ wit-bindgen must be 0.63+, not 0.46

Found by smoke-testing the chain before trusting it. `wit-bindgen = "0.46"` — a plausible pin, and what an older plugin built
against the 0.1 WIT uses — **cannot parse SolidCraft's 0.2 WIT at all**:

```
invalid character in identifier '1'
  --> wit/plugin.wit:44:52
   |  enum color-role { accent, ok, warn, danger, dim, series-1, series-2, … }
```

It is not a bug in the WIT — `wasm-tools` 1.249.0 parses it happily. wit-bindgen
0.46 bundles **wit-parser 0.239**, which predates the grammar allowing a digit
after a hyphen; **0.63 bundles wit-parser 0.262**, which accepts it. The 0.1
WIT has no `ui` interface and so no `color-role`, which is why anything built
against that never hit it.

`color-role` lives in `interface types`, which `command-plugin` uses, so it
cannot be trimmed away. **Pin `wit-bindgen = "0.63"` in `gridfinity-src/Cargo.toml`.**

### What the smoke test proved

A throwaway plugin (`solid.box` behind one entry) built against the pinned
0.49.1 WIT and run through the real host:

```
smoke 0.1.0 (command plugin): 0 error(s), 1 warning(s)   # the warning was the folder name
entry   smoke.plate (command; fields: size)
pass  default (plate), 63 ms
smoke 0.1.0: 1 passed, 0 failed, 0 skipped
```

So rustup 1.100.0 → `wasm32-unknown-unknown` → wit-bindgen 0.63 → the pinned WIT
→ `wasm-tools component new` → `plugin check` → `plugin test` all work, and the
plugin really executed a command and produced a 4,800 mm³ body. Phase 1 is
mechanical from here.

## 2. Start SolidCraft so the work is visible — ✅ DONE

```sh
/data/Applications/solidcraft.appimage --control 27878
```

Then confirm, via the `solidcraft-live` MCP server, that `version` returns
`"mode": "app"`. **`"headless"` means you cannot see any of it**, and per
`/data/code/CAD/SOLIDCRAFT.md` §1 a headless session stays headless once it has
features. One instance only.

While you are there, check the WIT pin is still right:

```sh
scripts/bake-wit.sh        # detects the installed build and re-pins; no-op if unchanged
```

If `solidcraft-cli` is not on `PATH` in that shell:
`SOLIDCRAFT_CLI=/home/stuart/.local/bin/solidcraft-cli scripts/bake-wit.sh`.

## 3. Resolve the spec conflicts — Phase 0a (~1–2 h)

[`spec/DIMENSIONS.md`](spec/DIMENSIONS.md) is seeded with every number found,
each marked with its source and confidence. **§7 lists five unresolved items.**
Settle them from the SVG drawings in
the published engineering drawings,
and record the answer *and the drawing it came from* in the table.

Do these two first — the rest can wait:

| # | Question | Resolve from | Blocks |
|---|---|---|---|
| §7.4 | Does a bin's height in units include the stacking lip? Sources disagree **outright**, and getting it wrong makes every bin 4.4 mm off. | `drawing_svg/bin_total_height.svg` | Phase 2 |
| §7.1 | How is the top 2.15 mm of the baseplate pocket divided — 1.75 chamfer + 0.4 vertical ledge, or 2.15 flare + 0.1 flat? The bin's foot seats on it. | `drawing_svg/baseplate_profile.svg` | Phase 3 |

Then §7.5 (the arithmetic already suggests the corner radii are *derived* from
the chamfers for both families — confirm and write it down once), §7.2 (lip tip;
probably a style choice, not a conflict) and §7.3 (magnet pocket fit; a
parameter, not a constant).

## 4. The spike that decides the project — ✅ PASSED 2026-11-27

`PLAN.md` §3 rested on one unproven claim: that a pattern count given as an
expression survives the boolean join. **It does.** `reference/bin-2x1x3.sc` is
the proof — a parametric gridfinity base of 9 features, built by hand through
MCP, every field an expression, **no edge or face picks anywhere**.

`scripts/sweep.py` drives it across the grid and checks each result against a
volume computed from the spec (not a golden file — a wrong model and a wrong
expectation cannot agree by accident). **34/34 as of 2026-11-27**, covering
grids 1×1 to 6×6, heights 2 to 12 units, compartments to 4×1 and 2×3, all three
base-hole styles, and the scoop and label shelf in every combination:

```
$ scripts/sweep.py reference/bin-2x1x3.sc
pass 1x1x3   bodies 1      34654.9766 mm3  expected     34654.9766  rel 4.20e-16
pass 6x1x3   bodies 1     210596.5946 mm3  expected    210596.5946  rel 2.76e-16
pass 1x6x3   bodies 1     210596.5946 mm3  expected    210596.5946  rel 4.15e-16
pass 6x6x3   bodies 1    1274777.5527 mm3  expected   1274777.5527  rel 6.39e-15
pass 6x6x3 div 1x1 h2              78.9s  bodies 1   390974.9198  rel 2.59e-14
pass 2x1x12 div 1x1 h2              4.3s  bodies 1    42611.3130  rel 3.93e-15
pass 3x2x6 div 2x3 h2              19.0s  bodies 1    93411.1844  rel 2.18e-15
pass 2x1x3 div 2x1 h0               1.0s  bodies 1    26188.3014  rel 2.22e-15
pass 3x2x6 div 2x1 h2 scoop shelf  15.7s  bodies 1   104740.6870  rel 5.09e-12
…
34/34 passed
```

The pure-arithmetic cases land at ~1e-15; the scoop and shelf at ~1e-11,
limited by the step count of the corner-overlap integral rather than by the
model.

Every case lands within floating-point noise, as one closed body. **6×6 is 36
cells** — the prior art caps at 25 because it joins a foot per cell, and this
stays at **9 features whatever the grid**, so the cap simply does not exist.

### Three things the spike taught that the plan did not know

1. **Build the body prism first, then the feet.** Patterning feet onto nothing
   leaves each copy a loose body: the first attempt measured the right volume
   in **2 bodies**. With the prism already there, every patterned foot's flare
   lands on its underside and the result is one body. This is an ordering
   constraint on the plugin, not a detail.
2. **`targets: ["*"]` does not rescue it.** Once the pattern has made a separate
   body, a later join with `["*"]` does not absorb it (`timeline.redefine`
   reported `restored: 1, recomputed: 0` and changed nothing). Order correctly
   instead of combining afterwards.
3. **The first foot feature warns, benignly:** *"the joined piece doesn't touch
   `Bin`, so `Bin` is now in 2 separate pieces"*. The chamfer sits at z 0–0.8
   with the prism at 4.75; the wall and flare then close the gap. Expect this
   warning and do not treat it as a failure.

Also confirmed: the corner radii are **derived, not independent** — a 45° taper
with `corner: "round"` grows 0.8 → 1.6 → 3.75 on its own, exactly matching spec
(`spec/DIMENSIONS.md` §7.5 answered: yes, for the bin).

## 5. The other spikes — 0c and 0d ✅ PASSED, 0e part done

### 0c — a parameter driving feature suppression ✅

Works, with **two findings that change how the plugin must emit rules**.

**Rules need a configuration row first.** `config.rule` on a virgin design is
refused outright:

```
invalid parameters for `config.rule`: rules require at least one configuration row
```

So the order is `config.column` (one per parameter and per suppressible
feature) → `config.row` → `config.rule`.

**`drive_suppression` is one-directional — every toggle needs a RULE PAIR.**
A single rule "`base_holes == 0` → suppress" suppresses correctly, and then
never un-suppresses: setting the parameter back left the feature suppressed,
with no `switched` in the reply and the volume stuck at the no-holes value. The
effect applies while its condition holds; it is not reverted when the condition
stops holding. The fix is a second, complementary rule:

| id | condition | effect |
|---|---|---|
| `holes-off` | `base_holes` **eq** `0` | suppress `Base holes` = **true** |
| `holes-on`  | `base_holes` **ne** `0` | suppress `Base holes` = **false** |

With the pair, both directions work: 69843.3002 mm³ / 60 faces with holes off,
68980.3986 mm³ / 156 faces with them on. `parameters.change` reports
`switched: [{feature, name, suppressed}]` when a rule fires — that is the
signal to assert on in tests.

### 0d — holes ✅, after the sweep caught a silent bug

**`solid.hole` does not follow a parametric sketch pattern.** This is the most
important finding of Phase 0 after the premise itself, and it was invisible
until the sweep ran.

A sketch of 4 circles patterned by `grid_x`/`grid_y` **does** follow — at
`grid_x = 4` `sketch.inspect` shows all 16 circles, correctly placed, dof 0.
But a `solid.hole` taking that sketch **captures its points when the feature is
created** and never picks up the ones added later. The model stays `closed`,
one body, plausible volume — it is simply **missing the magnet holes on most
cells**. Exactly the failure mode `SOLIDCRAFT.md` §3 warns about: everything
reports success.

The sweep found it because every failing case was off by a whole number of
holes:

```
FAIL 3x1x3  measured 36824.9128  expected 36393.4620   -> 4 holes missing
FAIL 6x1x3  measured 73417.4836  expected 71691.6803   -> 16 holes missing
FAIL 6x6x3  measured 405244.4417 expected 390575.1140  -> 136 holes missing
```

In every case exactly 8 holes were drilled — the 2×1 the feature was born with.
A golden-file test would have been written from the broken model and passed
forever.

#### What to use instead

| Route | Parametric? | Cost |
|---|---|---|
| Patterned sketch + one `solid.hole` | ❌ **silently stale** | 915 ms / 8 holes |
| One `solid.hole` + `solid.pattern.rectangular` on the *feature* | ✅ correct | **9,360 ms** for 4 cells — far too slow |
| Patterned sketch + `solid.extrude` `operation: cut` | ✅ **correct** | one fast feature |

The third is the answer. Proven in isolation: a slab with one circle patterned
by `grid_x`, cut by an extrude, measured 67418.4073 at `grid_x = 4` and
101127.6110 at `grid_x = 6` — the "follows" values exactly, against 68989.2037
and 104269.2037 if it had gone stale.

**Rule for the plugin: anything whose count varies with a parameter is cut with
`solid.extrude`, never drilled with `solid.hole`.**

#### The slow route is not merely slow — it is unusable

After the fix, the sweep passes **11/11** up to 6×1 and 1×6, each to ~1e-15.
Then **6×6 (36 cells) did not finish in 600 seconds.** Four cells took 9.4 s
in-app, so patterning the hole feature is badly superlinear. That is not a
tuning problem to revisit later; it rules the approach out, and it is why the
extrude-cut conversion has to happen before Phase 1 rather than after.

`scripts/sweep.py` now takes `--timeout` (default 120 s), counts an overrun as
a failure, carries on, and prints each case's elapsed time — a rebuild slower
than a person will wait is a defect, and the harness should say so rather than
crash. It previously died with an unhandled `TimeoutExpired`.

The cost is that `solid.hole`'s conveniences — `type: counterbore`,
`cb_diameter`/`cb_depth`, `bridge` — have to be rebuilt as separate sketch and
extrude-cut pairs (magnet pocket, screw hole, bridging slot and square). More
features, but each one is a single cheap cut over the whole grid, and all of
them parametric. **Not yet done — this is the next job.**

The reference design currently uses the *second* route (correct but slow) so
that the rest of Phase 0 could be verified. Converting it to extrude-cuts is
outstanding.

### What `solid.hole` taught us anyway ✅

A sketch of 4 circles at `(±mag_offset, ±mag_offset)` from the cell centre,
`sketch.pattern.rectangular` with `count: "grid_x"` / `count2: "grid_y"`
(8 profiles for 2×1, dof 0), then **one** `solid.hole` taking the sketch alone.
Exact volume, and the hole count follows the grid.

Worth keeping for the single-cell case, and two things the docs did not make
obvious:

- **`depth` on a counterbore is total from the face**, not additional beyond the
  counterbore. `cb_depth: 2.4, depth: 6` gives a 2.4 mm pocket and a screw hole
  bottoming at 6 mm — confirmed against arithmetic for both readings; the total
  interpretation matched to 1e-12.
- **`bridge` REMOVES material, it does not add it.** It cuts a slot then a
  square below the counterbore floor, so the narrowing has endpoints on solid
  material to bridge from. That is exactly Gridfinity's sequential bridging, and
  it is visible in the render as a bar across each pocket. Measured −22.21 mm³
  over 8 holes. If you expect `bridge` to *add* support material you will chase
  a phantom bug.

Both of those still apply when the hole count is fixed. For the gridfinity base
it is not, so the extrude-cut route wins.

### 0e — the interior ✅ compartments, scoop and label shelf

**Compartments.** A rounded rectangle patterned `div_x` × `div_y` at pitch
`(inner_x + div_t)/div_x`. The inside fillet comes free from the corner radius —
no fillet feature, so no edge pick.

**Scoop.** A YZ profile: a line up the front wall, a 45°-tangent arc, a line
back along the floor, extruded across the compartment and patterned. `min()`
works in expressions, so the radius is clamped:
`scoop_eff = min(scoop_r, body_h - floor_h)` — a 21 mm scoop cannot fit a 14 mm
interior, and a short bin gets the biggest scoop that does fit.

**Label shelf.** A four-point closed profile hung off the back wall with a 45°
underside, extruded and patterned. It needs the same clamp for a different
reason: the underside drops by the shelf's own *width*, so on a 2-unit bin a
12 mm shelf would run below the floor.
`shelf_eff = min(shelf_w, body_h - shelf_t - floor_h)`.

Both are driven by rule pairs, and both need **two** pairs — one for the
feature, one for its pattern — because suppressing only the source leaves the
pattern with nothing to copy. Four rules per toggle, eight for the two.

#### A full-width prism overlaps the compartment's rounded corners

The scoop measured 16.1 mm³ less than the obvious `area × comp_w`. The cause is
real geometry: the prism spans the full compartment width, but the void is a
*rounded* rectangle, so near its two corners the prism lies in material that is
already solid and adds nothing.

Predicted by integrating the shortfall over the corner radius:

```
predicted corner overlap  16.1038 mm3
observed discrepancy      16.1038 mm3
```

`scripts/sweep.py` now carries that integral (`_corner_overlap`) for both the
scoop and the shelf, so its expectations stay derived rather than captured.

It also **refuses** a case where the scoop and the shelf would reach far enough
into a shallow compartment to meet, rather than quietly reporting a
double-counted expectation. Handling that collision properly — clamping both
against `comp_d` — is still open, and the plugin will need it.

#### ⚠️ Set `expect`'s tolerance explicitly

The 16 mm³ error above **passed** `expect`. Its default `tol` is `0.002` —
0.2% relative — and 16 mm³ in 27,000 is 0.06%. A default that loose will wave
through real modelling mistakes.

Pass `"tol": 1e-9` (or `1e-7`) on every `expect`, and give the expected value at
full precision rather than rounded to four decimals, or the tolerance itself
becomes the thing that fails.

#### Two smaller traps

- **`timeline.redefine` cannot redefine a sketch** — `sketch.create does not
  make a feature`. Use `sketch.edit`, `sketch.delete` the curves, redraw,
  `sketch.finish`.
- **Save, *then* copy.** A sweep run that looked like a product bug — rules not
  firing under `--param` — was a reference file copied from a save taken before
  the rules were added. `--param` does fire configuration rules, confirmed
  directly against both `--param` and `parameters.change` (26188.3014 either
  way).

## 6. Phase 1 — the plugin — ✅ BUILDS, INSTALLS, PASSES 2026-11-28

```
gridfinity 0.1.0 (command plugin): no problems
entry   gridfinity.bin (command; fields: base_holes, div_x, div_y, grid_x,
                        grid_y, grid_z, magnet_d, magnet_depth, wall)

pass  compartments (bin), 2388 ms
pass  default (bin), 2031 ms
pass  magnets-only (bin), 6364 ms
pass  no-holes (bin), 1431 ms
pass  refuse-narrow-compartments (bin), 32 ms
gridfinity 0.1.0: 5 passed, 0 failed, 0 skipped
```

Plus **12 native unit tests**: the builders run against a `Recorder` fake, so
the whole command sequence is checked with no CAD kernel and no Wasm. They
assert the properties the design depends on, not just that it runs — that the
pattern counts are *expressions*, that the feature count does not grow with the
grid, that no `solid.hole` and no edge or face pick appears anywhere, that every
parameter carries a comment, and that each toggle gets a rule **pair**.

### What the plugin makes

**Both families.**

`gridfinity.bin` — body, feet and foot grid, compartments and compartment grid,
magnet pockets, screw holes, scoop, label shelf and stacking lip. All
parametric, all switchable afterwards in the parameters table.

`gridfinity.baseplate` — slab at `42n` exactly, one pocket patterned across the
grid. Nine features, and far fewer knobs than the bin because almost every
dimension is spec rather than taste.

```
pass  big-grid (bin), 75321 ms          pass  plate-1x1 (baseplate), 505 ms
pass  everything (bin), 10196 ms        pass  plate-5x4 (baseplate), 8411 ms
pass  magnets-only (bin), 11138 ms      pass  plate-default (baseplate), 1632 ms
pass  compartments / default / no-holes / no-lip / refuse-narrow-compartments
11 passed, 0 failed, 0 skipped
```

### ⚠️ One Gridfinity object per design

Parameters are **design-wide**, not per body, so a second object collides with
the first on `pitch`, `grid_x` and the rest. Found by generating a baseplate and
then a bin in the same design: it aborted part-built with
`command parameters.add failed: there is already a parameter 'pitch'`.

The plugin now reads `parameters.list` first and **refuses cleanly** with
`unsupported`: *"this design already holds a Gridfinity object… Make the next
one in a new design."* A clear refusal, not a fix.

Supporting it properly means splitting the parameters in two:

- the **true constants** — `pitch`, `unit_h`, `corner_r`, the foot and plate
  profiles — are genuinely shared by every Gridfinity object in a design, so
  add them only if absent;
- everything **per object** — `grid_x`, `grid_z`, `div_*`, and all the derived
  sizes — needs a prefix (`bin1_grid_x`), which means every expression that
  names them needs it too.

That second half is the work: expressions are built as string literals today,
so prefixing wants a name helper threaded through all ~60 of them rather than a
textual substitution, which would mangle `min(` and numeric literals.

### ⚠️ The entry is a long job, because 30 s is not enough

A 6×6×6 bin took **33 s** and was stopped. `deadline_ms` tops out at 30,000
without the user raising a preference, and in practice the deadline tracks wall
time rather than only guest compute, so the kernel's work counts against it.

`"job": true` fixes it — ten minutes, a progress row in the operations panel,
and cancellable. The same 6×6×6 then passes in **74 s**. The cost is that a
job's dialog has **no live Preview**, which is the right trade here: previewing
would re-run the whole build on every keystroke of a 4-to-74-second operation.

Measured: 2×1×3 about 4 s, 3×2×6 about 10 s, 6×6×6 about 74 s. Reporting
progress through `control.progress` is the obvious next polish.

### ⚠️ A configuration rule does not apply itself when it is created

Three test cases failed on this and the arithmetic named it exactly: with
`base_holes` 0 the model was short by `4 × 105.0863` and with `base_holes` 1 by
`24 × 25.4469` — the screw-hole volume, to four decimals. Both hole cuts had run
regardless of the setting.

Rules fire on a **parameter change** or on activation. The builder adds them
*after* the parameters already hold their values, so nothing fires and a feature
the user switched off is still there. The rules govern later edits; **the
starting state is the builder's to set**, with `timeline.suppress`.

This is the third distinct way the configuration system has surprised us, after
rules needing a row to exist and `drive_suppression` being one-directional. The
rule of thumb: configuration rules describe *transitions*, never current state.

### Layout

| | |
|---|---|
| `gridfinity-src/src/spec.rs` | every dimension, and nothing else |
| `…/emit.rs` | the `Runner` seam, the rounded-rect and taper helpers, and `Recorder` |
| `…/params.rs` | input parsing, cross-field refusals, and `Bin::volume()` |
| `…/bin.rs` | the bin, a replay of the Phase 0 sequence |
| `…/lib.rs` | the Wasm guest and the tests |
| `gridfinity/plugin.json` | manifest and dialog |
| `build.sh` | test, build, componentise, zip |
| `.github/workflows/ci.yml` | fmt, clippy, test, wasm build, component |

`Bin::volume()` computes what the bin should measure from the spec, and the
test cases assert against it — the same discipline as `scripts/sweep.py`, so a
wrong model and a wrong expectation cannot agree by accident.

CI cannot run `plugin check`/`plugin test`: they need SolidCraft, which is not
on a runner. Run them locally before releasing.

## 6a. Phase 0 — what is left

| | |
|---|---|
| 0a spec conflicts | ✅ **§7.1, §7.4 and §7.5 all resolved by measuring generated models** (see `spec/DIMENSIONS.md` §7 and §9). §7.2 answered in passing. §7.3 is a fit allowance, so a parameter by definition. |
| 0b parametric base | ✅ |
| 0c configuration rules | ✅ (rule pairs; two pairs over a patterned feature) |
| 0d base holes | ✅ as extrude-cuts; **the printable slit (`base_holes` 3) is not built** — 0/1/2 are |
| 0e compartments, scoop, label shelf | ✅ |
| scoop/shelf vs the lip | ✅ clamped to `inner_top = lip_z0 - stack_room` |
| scoop/shelf meeting each other in a shallow compartment | ⬜ the harness refuses such a case; the plugin will need a real clamp |
| stacking lip | ✅ built — see §6b |
| ~~stacking lip (old note)~~ | ✅ built — and cheaper than expected: its mating cavity is the foot profile exactly (0.8 / 1.8 / 2.15), so it derives from `foot_c1`/`foot_wall`/`foot_c2` with no new constants, and it does not change the bin's height |
| `reference/baseplate-3x2.sc` | ✅ built — 9 features, 9/9 on the sweep |

## 6b. The stacking lip — ✅ BUILT 2026-11-27

### The height correction came first

The model was building `body_h = grid_z*unit_h`, i.e. **4.85 mm short of a real
bin** — not a detail, since bins at that height would not stack. Now
`body_h = grid_z*unit_h + base_offset` with `base_offset = foot_h + stack_gap`
(4.75 + 0.1 = 4.85, the measured constant). A one-line parameter change;
everything downstream followed on its own, which is the point of the design.

### The lip itself

Built as a **join, not a cut**, because `drive_parameter` does not fire on a
parameter change (§6a) and therefore nothing else may depend on the lip toggle.
The compartment cut still runs rim-to-floor and never learns the lip exists.

- `Lip slab` refills the top `lip_region` (7.60 mm) of the interior;
- five cuts carve the socket back out, each a tapered rounded rectangle
  sketched at the bottom of its segment and extruded up, insets from the outer
  wall: 2.05 taper (→ `lip_land` 0.1), 1.8 vertical, 0.8 taper (→ 2.95),
  1.2 vertical, 1.75 taper (back to `wall`).

Every lip dimension **derives from the foot** — `lip_c1 = foot_c1`,
`lip_wall = foot_wall`, `lip_c2 = foot_c2`, `lip_inset = lip_c1 + lip_c2` — with
only `lip_vert` (1.2) and `lip_land` (0.1) of its own. That falls out of §7.4:
the socket *is* the foot, because it is what the next bin's foot drops into.

Twelve features, twelve rules, exact to 1e-15 across grid and height:

```
pass 2x1x3 div 2x1 h2 LIP   28063.3636 mm3   rel 1.04e-15
pass 1x1x6 div 1x1 h2 LIP   18580.3712 mm3   rel 5.68e-15
pass 2x1x3 div 2x1 h0 LIP   28904.0538 mm3   rel 7.55e-16
```

Toggling `stacking_lip` 1→0 suppresses all six solids together and returns the
volume exactly (faces 155 → 110).

Two notes for the plugin:

- The **inward taper** is written `"0 deg - 45 deg"`. A bare `-45 deg` was not
  tried; the `0 - x` form is what `SOLIDCRAFT.md` §3 recommends anyway.
- The **thin style is not the same features with different numbers**, as first
  assumed. Measured, it is 0.75 / 1.8 / 1.95 with max inset 1.95 and **no**
  0.8-chamfer or 1.2-vertical stage — three segments, not five. It can be
  expressed as this shape with those two stages suppressed, so it is the same
  construction plus two more rule pairs.

### The scoop and shelf clamp — ✅ done

Raising `body_h` grew `scoop_eff` to 18.85, so the scoop ran floor-to-rim and
the shelf hung 13.2 mm down — both into the lip region. Fixed with one new
parameter: dividers, the label tab and the scoop stop 1 mm under the lip, clear
of the feet of a bin stacked on top.

```
stack_room = 1
inner_top  = lip_z0 - stack_room          # 17.25 on a 3-unit bin
scoop_eff  = min(scoop_r, inner_top - floor_h)            18.85 -> 10.25
shelf_eff  = min(shelf_w, inner_top - shelf_t - floor_h)  12.00 ->  9.05
```

`inner_top` applies **whether or not the lip is on** — it cannot depend on the
toggle (§6a), so a lipless bin gets the same interior. That is arguably right
anyway: the two stay interchangeable.

All three features now coexist, exactly:

```
pass 2x1x3 div 2x1 h2 scoop LIP        29842.3295 mm3   rel 6.44e-12
pass 2x1x3 div 2x1 h2 shelf LIP        32174.1831 mm3   rel 4.20e-12
pass 2x1x3 div 2x1 h2 scoop shelf LIP  33953.1489 mm3   rel 9.64e-12
```

`sweep.py` still refuses a case where the scoop and shelf would meet across a
shallow compartment — that guard is about the two of them, not the lip.

## 6c. The baseplate — ✅ BUILT 2026-11-28

Nine features, and far simpler than the bin because §7.1 had already settled
every number. A slab (`42n` exactly, r 4.0, 4.65 tall), one pocket cut as three
tapered rounded rectangles — the foot profile inverted, 0.7 / 1.8 / 2.15 — then
`solid.pattern.rectangular` with `count1: "grid_x"`.

The radii fall out of the chamfers again (§7.5): `4.00 − 2.15 = 1.85`,
`1.85 − 0.70 = 1.15`, which is exactly the written source's `BASEPLATE_VERTICAL_RADIUS` and
`BASEPLATE_BOTTOM_RADIUS`. Nothing needed its own number.

The pocket opens to the **full 42**, so the ridges are genuine knife edges, as
measured. That was the one thing I expected to give the kernel trouble and it
did not — no land needed, unlike the lip.

```
pass baseplate 1x1   1227.6027 mm3   rel 3.43e-14
pass baseplate 4x1   5102.0074 mm3   rel 3.39e-14
pass baseplate 3x2   7684.9439 mm3   rel 3.54e-14
pass baseplate 4x4  20599.6262 mm3   rel 2.81e-14
9/9 passed
```

`scripts/sweep.py --kind baseplate` drives it; the bin and the baseplate share
one harness.

## 6d. Phase 0 is complete

Both exit criteria are met. `reference/bin-2x1x3.sc` (35 features) and
`reference/baseplate-3x2.sc` (9 features) are hand-built, fully parametric, with
**no edge or face picks anywhere**, and every expectation computed from the spec
rather than captured from the model.

| | |
|---|---|
| bin sweep | **44/44** — grid 1×1→6×6, heights 2–12, compartments to 4×1 and 2×3, three hole styles, scoop, label shelf, stacking lip, all combinations |
| baseplate sweep | **9/9** — grid 1×1→4×4 |

### What is deliberately still open

| | |
|---|---|
| printable slit (`base_holes` 3) | a slot and a square as two more extrude-cuts |
| thin lip style | two stages suppressed plus two rule pairs (§6b) |
| scoop and shelf meeting each other in a shallow compartment | the harness refuses such a case; needs a real clamp |
| magnet / screw-together / weighted / skeletonised baseplates | Phase 3 proper |
| drawer-fit baseplate sizing (`distance_x`/`fit_x`) | Phase 3 |

None of it is blocked or uncertain. **Phase 1 can start.**

## 7. Then follow PLAN.md §6

Phase 2 bin matrix → Phase 3 baseplates → Phase 4 the dialog/preview/`forms@0.1`
UX layer → Phase 5 non-rectangular layouts → **Phase 6 shelves and mounts**.
Each phase ships something usable on its own.

---

## What I need from you

| | |
|---|---|
| **The T-clip STEP files** | Download them from the model page into `reference/skadis/`. The supplied Fusion archive holds only ShapeManager `.smb` solids SolidCraft cannot read, so there is no usable reference *geometry* yet — only the parameter vocabulary. With a STEP, every value is **measured** rather than transcribed: `solidcraft-cli eval --in reference/skadis/t-clip.step`. Prefer STEP over STL where both are offered; a mesh measures worse than a B-rep. |
| **Calipers on a real Skådis board** | Slot pitch, slot size, stagger, thickness painted and unpainted. The archive carries the author's "Dummy Skådis Board" — their idea of the board, not a board. This is **not optional given the STEP**: the STEP gives one measurable clip length, and only the real board's thickness splits it into the author's nominal and tolerance. The two sources together reconstruct the parameter table; neither does alone. |
| **That model's licence** | Read it on the Printables page and record it in `reference/skadis/SOURCE.md`. **This repo is public**, so everything under `reference/skadis/` is gitignored by default; a licence that forbids redistribution means the files stay local and only your measurements get committed. |
| **A decision on §7.4** | If you already know whether gridfinity height units include the stacking lip, say so and it saves an hour of drawing-reading. |

## Things deliberately not done yet

- No `plugin.json`, no Rust, no `build.sh` — Phase 1, and writing them before
  Phase 0 would bake in unproven assumptions.
- No CI workflow — nothing for it to run.
- No `spec/MOUNTS.md` content — Phase 6, and it needs your files.
- `gridfinity/icons/` is empty; the SVGs must pass SolidCraft's own icon lint
  (`viewBox="0 0 64 64"`, palette role colours), which is a Phase 4 job.
