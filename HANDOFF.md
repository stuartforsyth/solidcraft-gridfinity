# Handoff — what to do, in order

Project state: **planning complete, no code.** Everything below is sequenced so
each step either unblocks the next or kills the plan cheaply. Design rationale is
in [PLAN.md](PLAN.md); project rules are in [CLAUDE.md](CLAUDE.md).

Steps 1–3 are setup. **Step 4 is the one that decides whether the plan survives**
— do not skip ahead to Rust.

---

## 1. Toolchain — nothing builds without this (~10 min)

Checked on this machine 2026-11-27: `rustup` is installed but has **no default
toolchain**, there is **no `wasm32-unknown-unknown` target**, and **`wasm-tools`
is missing**. `zip` is also absent, which is why `build.sh` will use Python's
`shutil.make_archive` instead.

```sh
rustup default stable
rustup target add wasm32-unknown-unknown
cargo install wasm-tools
```

Verify:

```sh
cargo --version && wasm-tools --version
rustup target list --installed | grep wasm32-unknown-unknown
solidcraft-cli plugin check --help     # already present, part of SolidCraft
```

## 2. Start SolidCraft so the work is visible (~1 min)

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

## 4. The spike that decides the project — Phase 0b (~2–4 h)

**The whole plan in PLAN.md §3 rests on one unproven claim: that a pattern count
given as an expression survives the boolean join.** Prove it by hand through MCP
before writing a line of Rust.

Build, by hand, in `batch` calls with `expect` on each (PLAN.md §4 steps 1–3):

1. one cell's foot — three sketches on XY at `offset` 0 / 0.8 / 2.6, each a
   `sketch.rectangle.rounded` with expression corners and radius, each extruded
   with `taper: "45 deg"` and `corner: "round"`
2. `solid.pattern.rectangular` over those three features with
   `count1: "grid_x"`, `spacing1: "pitch"`, `count2: "grid_y"`
3. the body prism joined on top

Then sweep it and measure:

```sh
solidcraft-cli run reference/bin-2x1x3.sc --param grid_x=5 --param grid_y=3 \
    --param-check strict --validation each_feature --save /tmp/swept.sc
solidcraft-cli eval --in /tmp/swept.sc --json-out /tmp/swept.json
```

**Pass:** `grid_x` 1→6 and `grid_y` 1→6 each rebuild clean, `closed: true`, no
feature error, volume within 0.1 % of arithmetic you did yourself.
**Fail:** stop and re-plan. The fallback is per-cell features with a cell cap and
the dialog as the only editor — i.e. the prior art's position. Say so explicitly
rather than quietly shipping a worse thing.

## 5. The other three spikes — Phase 0c–0e (~3–5 h)

Each is independently useful and each kills a later surprise.

- **0c** `config.rule` with a `parameter` condition and a `drive_suppression`
  effect, suppressing the lip from a `stacking_lip` parameter. Confirm
  `parameters.change` flips it and rebuilds clean. (Features are addressed **by
  id**, which comes back in each command's `FeatureResult.feature`.)
- **0d** One hole sketch (4 circles) + `sketch.pattern.rectangular` with
  expression counts + **one** `solid.hole` taking the sketch alone, with
  `type: counterbore`, `cb_diameter`, `cb_depth` and `bridge: 0.2`. Confirm the
  sketch pattern's **500-instance cap** counts as `grid_x*grid_y` and not
  `4*grid_x*grid_y` (worst case is still 11×11 cells, so either is survivable —
  but know which).
- **0e** The compartment cut with `inside_r` rounded corners, plus the scoop and
  label-shelf XZ profiles. Confirm **zero** edge or face picks are needed
  anywhere, end to end.

**Phase 0 exit:** `reference/bin-2x1x3.sc` and `reference/baseplate-3x2.sc`
committed — hand-built, fully parametric, `closed: true`, volume checked, and
surviving `grid_x` 1→6, `grid_z` 2→12 and every toggle. Save the `.sc` **and**
re-export; exports go stale silently.

## 6. Phase 1 — the plugin skeleton (~1 day)

Only now write Rust. `gridfinity-src/README.md` has the module layout and why.

1. `cargo new --lib gridfinity-src` into the existing folder; `crate-type =
   ["cdylib", "rlib"]`; `opt-level = "s"`, `lto`, `strip`, `panic = "abort"`.
2. `wit_bindgen::generate!({ path: "wit", world: "command-plugin" })` — the WIT
   is already pinned at `gridfinity-src/wit/plugin.wit`.
3. One entry, `bin`, replaying Phase 0's command sequence for a blank 1×1×3 bin
   and emitting its parameters. The upstream `plate-maker` example in
   `docs/book/plugin-examples/` is the shape to copy.
4. `build.sh` → `cargo build --release --target wasm32-unknown-unknown` →
   `wasm-tools component new` → `gridfinity/gridfinity.wasm` → zip via Python.
5. `solidcraft-cli plugin check gridfinity` then
   `solidcraft-cli plugin test gridfinity --require-cases`, both green.
6. `.github/workflows/ci.yml` running both.

**Exit:** installs via Preferences › Plugins, and `gridfinity.bin` shows up as an
MCP tool so Claude Code can drive it.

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
