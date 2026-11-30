# What we learned about SolidCraft

Platform behaviour this project found the hard way, grouped by subsystem rather
than by when it happened. Most of it is not in the documentation, and several
items contradict a reasonable reading of it.

Written against **SolidCraft 0.49.1**, commit `7b2bd2be`, `craft:plugin@0.2.0`,
and **re-verified against 0.51.1**, commit `6ee89ced`, on 2026-11-28: every
finding below still holds.

---

## 0. Nothing but a person clicking tests the dialog

The costliest finding of the project, and the cheapest to have avoided.

**The dialog never drew, in any version**, until 2026-11-28. Clicking **Bin**
gave an empty dialog, Run greyed out, and an orange *"This entry needs to be
run from the agent or CLI."*

**Closed 2026-12-01**, by the only method that can close it: a person
installed 0.6.0 and built a shelf with its mounts, a bin, a baseplate and a
lid from the menu. All four dialogs draw and Run builds from them. Three
releases were spent fixing this blind, and one install settled it — which is
the finding, not the fix.

### The cause: dropdowns are string-only

`stacking_lip` and `base_holes` were **integers with `oneOf`**. The renderer
(`crates/ui-egui/src/plugin_menu.rs`, `field()`) matches on `(type, has
enum/oneOf)` and has no arm for an integer choice — only `("string", true)`.
An unmatched field returns `None`, and `form()` collects with
`collect::<Option<Vec<_>>>()`, so **one undrawable field nulls the whole
form**. Its doc comment says it outright: *"`None` when the schema has parts
this dialog does not draw (the entry is then run from the agent or the CLI)."*
Confirmed at the installed commit and at `6ee89ced`; the arm is identical in
both, which is why it was broken from the start.

Also: `choices()` rejects a non-string `const`, so there is no integer
dropdown anywhere in the app.

### Why no test saw it

Every automated path passes parameters directly and opens no dialog:

- `solidcraft-cli plugin check` said "no problems" throughout;
- all 15 `plugin test` cases passed — a case calls the entry with explicit
  parameters;
- so did MCP and the CLI, for the same reason.

The host is strict about the schema **only when it draws it**. `plugin.run`,
the tool call and `engine.describe` all accept the manifest happily and pass
it straight through.

### Two things that are *not* the cause, each of which cost a release

- **`unit` is fine.** The renderer's annotation list accepts `unit`, `x-unit`
  and `units`, and SolidCraft's own `plate-maker` example ships
  `"unit": "mm"`. 0.3.1 removed `"unit": "u"` and 0.3.2 removed the rest; both
  shipped, both still broken.
- **`job: true` is fine.** Jobs have dialogs — the guide only says a job's
  dialog has no Preview box.

`"u"` genuinely is not a unit (`parameters.add` answers ``unknown unit `u` ``
and lists them), so removing it was right for its own reasons. It just was not
this.

### What to do instead

**Read the renderer, or an example that works.** Two releases went on
reasoning from the guide's prose. What settled it in minutes was reading
`plugin_menu.rs` and diffing against a shipped example plugin. The guide
documents what is supported; only the source says what happens when something
is not.

The `manifest` module in `gridfinity-src/src/lib.rs` now ports that match arm,
so an undrawable schema fails `cargo test` instead of shipping. Widen its
lists only against the renderer.

### A field's *type* is a contract with every caller, not just the dialog

Found on 2026-11-29, making the two option fields into real dropdowns.
Dropdowns are string-only, so `base_holes` became a string — and six of
sixteen `plugin test` cases immediately failed with

```
failed: Gridfinity: must be of type string
```

**The host validates an entry's parameters against its input schema before the
plugin runs.** Not only when it draws a dialog: on every path. So a field's
type propagates to MCP, the CLI and every test case, and `base_holes: 2`
stopped being a thing anyone could send.

This refines, rather than contradicts, the note above that "the host is strict
about the schema only when it draws it". That is true of the **manifest** —
an undrawable schema loads happily and only the dialog refuses. It is **not**
true of the **parameters**, which are checked against that schema everywhere.
Manifest: lax except in the dialog. Parameters: strict always.

The practical consequence is that **a dropdown is a breaking change to the
plugin's API**, and there is no way to accept both forms: the renderer matches
on one `type` string, so `type: ["string", "integer"]` is undrawable and blanks
the form just as an integer `oneOf` did.

What makes it affordable here is that the *design* parameter stays numeric. The
configuration rules compare it with `eq`/`ge`, so `params.rs` keeps one
name-per-number table, the schema offers the names, and `scripts/multi.py`
still edits `bin2_stacking_lip=0` on the real engine. The string is the
dialog's vocabulary; the number is the model's.

A guard fails `cargo test` if the schema's `enum` drifts from that table in
**content or order** — a reordered enum silently builds the wrong variant, and
nothing else would see it, because no test case reads the enum.

## 1. The configuration system describes transitions, never current state

Four separate traps, all the same shape. Configuration rules say *what happens
when something changes*. They never describe how things are now.

**Rules need a row *and* a column for every feature they drive.** `config.rule`
on a virgin design is refused: `rules require at least one configuration row`.
Order is `config.column` → `config.row` → `config.rule`.

The column part is easy to miss, because the row is what the error names.
Dropping the per-feature columns was tried directly, to save 18 of this
plugin's 220 host calls: every case failed with `rule target is not
configured`. So a toggle costs a `config.column` as well as its pair of
rules.

**`drive_suppression` is one-directional.** A rule applies its effect while its
condition holds and never reverts it when the condition stops. One rule
suppresses a feature *permanently*. Every toggle needs a **pair**:

| id | condition | effect |
|---|---|---|
| `x-off` | `p` **eq** `0` | suppress = **true** |
| `x-on`  | `p` **ne** `0` | suppress = **false** |

**`drive_parameter` does not fire on `parameters.change` at all** — only on
`config.activate`. Tested directly: a rule driving `lip_h` from `stacking_lip`
left `lip_h` at 7.7 when the parameter changed, and set it to 0 only when a row
was activated. **Re-tested on 0.51.1 with a two-parameter box** (`flag` drives
`h`, box height is `h`): `run --param flag=0` moved `flag` to 0 and left `h` at
10, volume unchanged at 1000 mm³. Still broken, so the rule below stands.

> **Consequence, and it shapes everything:** if your premise is "the parameters
> table edits the model", then **no feature's dimensions may depend on a
> toggle**. Optional geometry has to be a *unit that can be suppressed*, added
> after everything it would otherwise have changed. That is why this project's
> stacking lip is a join placed after the interior rather than a change to the
> interior's extent.

**A rule does not apply itself when it is created.** The builder adds rules
after the parameters already hold their values, so nothing fires and a feature
the user switched off is still there. Set the starting state yourself with
`timeline.suppress`. Three plugin test cases failed on this, and the arithmetic
named it exactly: short by `4 × 105.0863` with the holes off.

**A toggle over a patterned feature needs two pairs** — one for the source
feature, one for its pattern. Suppressing only the source leaves the pattern
with nothing to copy.

**`config.activate` returns a `trace`** listing every rule and whether it
`matched`. It is the best debugging surface the configuration system has.

### Every namespace is design-wide and flat

Not per body, and not only parameters. **Parameters, feature and sketch names,
body names and configuration rule ids** are all one flat namespace per design,
so a second generated object collides with the first on every one of them — a
second bin's `magnet-off` rule hits the first's just as surely as its `grid_x`
does.

There is nothing in the platform to scope them with: checked against 0.51.1,
`parameters.add` takes a name, a unit and a comment and nothing that would
group an object's parameters together. So the scoping has to be in the names.
This project puts it all in `scope.rs`.

Two details that make it workable:

- **`parameters.list` reports each parameter's computed `value`**, in mm, not
  just its expression. That is how a new object finds out where the existing
  ones are and places itself clear of them, with no expression engine of its
  own — `command-plugin` does not import `evaluate`.
- **`config.row` is idempotent by name.** "A name the table doesn't have adds a
  row", and otherwise it updates that row. A configuration row belongs to the
  design rather than to one object, so the second object asserting the same row
  name is harmless rather than a duplicate.

---

## 2. Patterns, and what follows a parameter

**`solid.pattern.rectangular`'s `count1` takes an expression**, not just a
number (`NumberExpr` in its schema). `count1: "grid_x"` makes the whole array
follow a user parameter, which is what keeps the feature count constant however
large the grid. `sketch.pattern.rectangular` does the same.

**`solid.hole` does not follow a parametric sketch.** It captures the sketch's
points **when the feature is created** and never sees the ones a pattern adds
later. It fails silently: closed body, one body, plausible volume, and most of
the holes simply missing. An **extrude-cut over the same sketch follows
correctly**.

> **Rule: anything whose count varies with a parameter is cut with
> `solid.extrude`, never drilled with `solid.hole`.**

Patterning the *hole feature* instead is correct but unusable: 9.4 s for four
cells, and 6×6 did not finish in 600 s. One cut over a patterned sketch does
the same work in well under a second.

`solid.hole` is still right where the count is fixed, and two of its details are
worth knowing: `depth` on a counterbore is **total from the face**, and
`bridge` **removes** material — it cuts the slot and square a printer bridges
from, rather than adding support.

### Build order decides whether you get one body

Patterning feet onto nothing leaves every copy a loose body — the first attempt
measured exactly the right volume in **two** bodies. Build the body prism first
so each patterned foot has something to fuse to. `targets: ["*"]` does **not**
absorb a body that is already separate; `timeline.redefine` reported
`restored: 1, recomputed: 0` and changed nothing.

Expect a benign warning on the first feature of a stack: *"the joined piece
doesn't touch `Bin`"*. The next features close the gap.

---

## 3. Geometry: no fillets, therefore no picks

A pick is a world point that snaps to the nearest edge. It breaks when topology
changes — and in a generator, topology changes with every parameter. So this
project has **no edge or face picks anywhere**, and a unit test asserts it.

What makes that possible: **a 45° taper with `corner: "round"` grows a rounded
rectangle's corner radius by exactly the offset.** Gridfinity's radii then fall
out of its chamfers rather than needing fillet features —
`3.75 − 2.15 = 1.60`, `1.60 − 0.80 = 0.80`, and the same for the baseplate.
Every inside fillet is likewise just a rounded-rectangle corner.

Smaller things:

- An **inward** taper wants `"0 deg - 45 deg"`. The `0 - x` form parses
  reliably where a leading minus may not.
- `min()` and friends work in parameter expressions — used to clamp the scoop
  and label shelf to what the interior height allows.
- **`timeline.redefine` cannot redefine a sketch** (`sketch.create does not make
  a feature`). Use `sketch.edit`, `sketch.delete` the curves, redraw, finish.
- A prism extruded across a pocket **overlaps the pocket's rounded corners**,
  where it adds nothing. Predicted 16.1038 mm³ by integrating the shortfall;
  measured 16.1038.

---

## 3a. Every cut is validated on its own, so no *intermediate* state may hold a sealed void

Found 2026-11-29, building the lid's stacking socket. Four of five lid cases
died on one feature:

```
solid.extrude failed: body `Lid`: SMLib boolean: SMLib's check refuses the result:
SmBrep::Test #12 Bad Inner shells: NonInfiniteRegion
  Inner shell is not geometrically inside its containing outerShell
```

The socket is a slab with the baseplate's pocket profile cut into it, and the
cuts were ordered bottom-up — chamfer, wall, flare — which is the order
`baseplate.rs` uses and which works there. **After the first two cuts the
cavity is a hole with solid slab still over it: a sealed void.** The third cut
would have opened it on the very next feature, but the kernel validates after
*every* boolean, so the intermediate body is refused on its own.

Reversing the three — flare, wall, chamfer — fixed it outright: each cut then
opens into a void that already reaches the surface. All 22 cases pass.

**The baseplate escapes it by luck of geometry, not by being right.** Its
pocket opens onto the plate's underside from the first cut, so it is never
closed. A lid's socket has the top plate beneath it and can only be opened from
above. So the rule is not "cut bottom-up" or "cut top-down" — it is **order the
cuts so that each one connects to something already open.**

### Two related coincident-face traps, same family

Both also produce "Inner shell is not geometrically inside its containing
outerShell", and both are avoided by overshooting rather than meeting a face
exactly:

- A through-cut whose end face is **coplanar with the body's own face** reads
  as sealed. The lid's hollow is cut from `-1 mm`, not from `0`, so it clearly
  breaks the underside.
- The same at the top: the socket's flare cut runs past the slab's top face.
  A 45° taper's inset at a given height does not change when the extrusion is
  made longer, so the overshoot removes nothing extra.

### How it was found, which is the transferable part

Bisection on the real host, not reasoning. Two wrong fixes went in first — a
land on the socket rim, and the flare overshoot — each plausible, each
leaving all four cases failing. What settled it in three build cycles was
deleting geometry until the failure moved: socket removed (passed), slab only
(passed), chamfer only (passed), chamfer + wall (**failed**). That named the
feature in a way the error message never did.

The land and the overshoots were kept. They are right for their own reasons —
the bin's lip carries the same land, and a knife-edged rim prints badly — but
**neither was the bug**, and the comments say so.

## 3b. §3a is about sealed voids, not about touching a face

Found 2026-11-30, building the shelf, by testing a prediction that turned out
to be wrong.

The shelf's deck is the baseplate, so its pocket opens to the full 42 and the
deck's **rear edge is a knife edge** — standing exactly on the plane the back
plate's front face occupies. Two orders were available:

1. deck → cut its pockets → **join** the back plate onto that knife edge;
2. deck → join the back plate → **cut** the pockets up against it.

The first was chosen on §3a's reasoning: it keeps the cut sequence
letter-for-letter `baseplate.rs`'s, every cut opening onto the deck's free
underside, and the plate arrives as a union. It worked first time — 29 plugin
cases, 22 sweep cases, every one a single closed body inside 2e-14 of
arithmetic.

**Then the second order was built as well, expecting it to fail. It does not.**
Same 29 cases, same volumes, same single body. So:

- a cut that *touches* an existing face along a tangency is fine;
- what §3a actually forbids is an intermediate body containing a **sealed
  void**, which is a different thing and is what the lid's socket produced.

Worth the one build cycle it cost. The rule that came out of §3a is easy to
over-generalise into "never let a boolean meet a face exactly", and this
project has twice paid for reasoning that was plausible and untested. The
shipped order is the first one — proven sequence, no reason to change it — but
the comment in `shelf.rs` now says the other one builds, so nobody spends an
afternoon working around a problem that is not there.

## 3c. `sketch.arc.center_point` always sweeps counter-clockwise from its start

Found 2026-12-01, cutting the shelf's clip slot, which is a stadium: two
straight sides and two semicircular caps.

The caps were given as `(centre, start, end)` in the order the profile is
traversed. One of them — the bottom cap, traversed right to left — therefore
asked for an arc that goes *under* the shape, but the command sweeps CCW from
`start` whatever you meant, so it went over the top instead, crossed the other
cap, and closed the profile into a lens.

**Everything downstream reported success.** The sketch solved, the extrude cut,
the body came back closed and single, and the feature carried no warning. What
was actually cut was a **5.2 mm round hole where a 15.2 mm slot belonged**.

The only thing that noticed was `volume.rs`: all four shelf cases came out
**101.9 mm³ heavy, every one by the same amount**. A constant error across
cases of different sizes is a shape that is wrong in one place, not arithmetic
that is wrong everywhere — which is what sent the search to the sketch.

Two transferable things:

- **Traverse a closed profile one way round and let the arcs follow.**
  `bin.rs`'s printable slit is the worked example: near side, far arc, far
  side, near arc, all counter-clockwise. If the traversal wants a clockwise
  arc, give that arc its endpoints the other way round — the curve's direction
  does not matter to region-finding, only its geometry does.
- **This is the fourth time an independent expectation caught something no
  status flag did.** The others are in §4.

## 4. Verifying: the model will lie to you politely

A cut that misses, a join that did not join, a pattern that stopped following
its parameter — all report success. Volume and bounding box are the only things
that do not.

**Compute expectations from the spec, never capture them from the model.** A
golden file written from a broken model passes forever. Every defect this
project found was caught by arithmetic disagreeing with geometry.

**Set `expect`'s `tol` explicitly.** The default is `0.002` — 0.2% relative —
which waved through a real 16 mm³ geometry error. Use `1e-9`, and give the
expected value at full precision or the rounding becomes the thing that fails.

**`plugin test` cannot drive parameters.** It runs an entry and measures once,
so nothing in the stock harness checks that a generated model still follows its
parameters. `solidcraft-cli run <design.sc> --param NAME=EXPR` (repeatable)
plus `eval` does, and `--param` **does** fire configuration rules.

**Save, then copy.** A sweep failure that looked like a product bug was a
reference file copied from a save taken before the rules were added.

---

## 5. Limits

| | |
|---|---|
| `host_calls` | 256 by default **and** at the ceiling. Going past it is a defect in the plugin, not a configuration problem. |
| `deadline_ms` | 5,000 default, 30,000 ceiling without the user raising a preference. **In practice it tracks wall time**, so native kernel work counts against it, contrary to the documentation's "pauses during native host work". |
| `"job": true` | Ten minutes, a progress row in the operations panel, cancellable — and **no live Preview**. For an operation measured in tens of seconds that is the right trade. |

Measured on this plugin: a 2×1×3 bin about 4 s, 3×2×6 about 10 s, 6×6×6 about
74 s. A 6×6×6 was killed at 33 s before the entry became a job.

---

## 6. Toolchain and environment

**`wit-bindgen` must be 0.63 or newer.** 0.46 bundles wit-parser 0.239, which
**cannot parse SolidCraft's 0.2 WIT at all**: `color-role` contains `series-1`,
and a digit after a hyphen only became legal later. Not a bug in the WIT —
`wasm-tools` 1.249.0 parses the same file happily. `color-role` lives in
`interface types`, which `command-plugin` uses, so it cannot be trimmed out.

**Pin the WIT to the installed build's commit.** The copy on the repository's
default branch is normally ahead of the release, and a mismatch is refused at
load. `scripts/bake-wit.sh` does it.

**The commit comes only from the MCP `version` tool.** There is no
`solidcraft-cli exec version` — `version` is an MCP tool, not an engine command
— and `--version` omits it. The CLI wrapper also prints a 64-character AppImage
cache hash; do not mistake it for a commit sha.

Build for `wasm32-unknown-unknown`, never a WASI target: SolidCraft links no
WASI and refuses a component that imports any.

### This machine

- The MCP servers are registered with `--allow-path /data/code/CAD/designs`
  only, so `save` and `export` into the repo are refused. Build into
  `/data/code/CAD/designs/gridfinity/` and copy. The CLI run from a shell has no
  such limit.
- **A plugin cannot be installed headlessly** — the agent may not write to the
  plugins folder. That is the right boundary: the install confirmation screen is
  a security gate.
- Calling an entry programmatically needs an `approval` hash alongside `params`.
  Get it from `plugin.install` with `dry_run: true`. It changes on every
  rebuild.
- NixOS: nothing was needed in the fleet config. `rustup` and `direnv` were
  already there, and `wasm-tools` belongs in this repo's `flake.nix` devShell
  per that config's own doctrine.
