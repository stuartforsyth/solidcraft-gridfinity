# solidcraft-gridfinity

A Gridfinity generator for SolidCraft, as a sandboxed WebAssembly plugin.
Read [PLAN.md](PLAN.md) for the design and [HANDOFF.md](HANDOFF.md) for the
ordered next steps.

**Read `/data/code/CAD/SOLIDCRAFT.md` before any SolidCraft work.** This file
only adds what is specific to this project.

## Status

Plugin **0.8.0**: bins, baseplates, lids and **Skådis wall shelves**, several
of them in one design, downloadable from `releases/`. Phase 6 is
feature-complete and **a shelf has been printed and hung** — which found a
clip interference (fixed in 0.6.1) and prompted the brace to follow the grid
(0.7.0, corrected in 0.8.0). [HANDOFF.md](HANDOFF.md) is the state.

## The one idea the project rests on

> The dialog seeds the model; the parameters table edits it.

The plugin emits `parameters.add` for every dimension and writes every feature
field as an expression over them, so the *generated* model stays parametric:
change `grid_x` and the bin grows. This is possible because:

- `solid.pattern.rectangular.count1` accepts an **expression**, not just a
  number (`NumberExpr` in its schema), so `count1: "grid_x"` works
- `config.rule` can `drive_suppression` of a feature **by feature id** from a
  `parameter` condition, so boolean options live in the parameters table
- `solid.hole` takes a `sketch` alone (every circle centre) and has
  `type: counterbore` + `bridge: <length>`, so the whole grid's magnet/screw/
  printable-slit holes are **one** feature

Together: ~20 features whatever the grid size. No cell cap, Preview still works.

**PROVEN 2026-11-27.** `reference/bin-2x1x3.sc` is a 9-feature parametric
gridfinity base, and `scripts/sweep.py` drives it 1×1 → 6×6 and 2–12 units tall:
17/17 cases match arithmetic to floating-point noise, each one closed body.
6×6 is 36 cells, against the prior art's 25-cell cap. The feature count does not
move with the grid, so the cap does not exist here.

## What the user wants from it

**Each Gridfinity object is its own action, and one design may hold all of
them.** A bin, a baseplate, a lid and a shelf are separate entries with
separate dialogs; no action ever emits two objects. Holding all four in one
editable parametric design is the point — "none of the existing tools work like that".
Where a design decision trades off, favour the several-objects-in-one-file case.

## Hard rules for this project

- **Build the body prism before the feet.** Patterning feet onto nothing leaves
  each copy a loose body (measured: right volume, 2 bodies). With the prism
  present, every patterned foot's flare lands on its underside and it stays one
  body. `targets: ["*"]` does **not** absorb an already-separate body afterwards
  — order it correctly instead. Expect a benign warning on the first foot
  feature: *"the joined piece doesn't touch `Bin`"* — the wall and flare close
  the gap.
- **Two styles of one thing are two sets of geometry, not one with stages
  switched off.** The thin lip reaches in 1.95 and the default 2.95, so a shared
  `lip_inset` would have to follow the style — a dimension driven by a toggle,
  which is the rule below. Each style gets its own slab and its own cuts,
  suppressed opposite the other. Sharing the slab does not work either: the two
  leave the wall at different heights, so its offset and height would have to
  change with the style.
- **A toggle IS a number, and arithmetic over it is not a configuration rule.**
  The rule below bans a dimension *driven by* a toggle, because
  `drive_parameter` never fires on `parameters.change`. It does **not** ban an
  ordinary expression over the toggle's own parameter: `gusset` is emitted as
  0 or 1, so `max({back_below}, {gusset}*{gusset_reach})` recomputes the
  moment the brace is ticked, exactly as any other expression does. That is
  how the shelf's plate grows to carry a brace switched on *after* the dialog
  closed. Proven by `scripts/sweep.py`: the braced cases toggle `gusset` on a
  design seeded unbraced and the plate follows, 27/27. Use it when a dimension
  genuinely must follow an option; use suppression when geometry must appear
  or vanish.
- **`drive_parameter` is unusable here. Only `drive_suppression` works.** A
  `drive_parameter` rule does **not** fire on `parameters.change` — it fires only
  on `config.activate`. Since this project's whole premise is "the parameters
  table edits the model", no feature's *dimensions* may depend on a toggle.
  Every optional feature must therefore be **geometry that can be suppressed as
  a unit**, added after everything it would otherwise have changed. Tested
  directly: `stacking_lip` 1→0 left the driven `lip_h` at 7.7; `config.activate`
  then set it to 0.
- **A toggle costs a `config.column` as well as its rule pair.** Rules need a
  row *and* a column for each feature they drive — dropping the columns is
  refused with `rule target is not configured`, tested directly.
- **Every boolean toggle needs a RULE PAIR, not one rule.** `config.rule`'s
  `drive_suppression` applies while its condition holds and is *not* reverted
  when it stops holding. Emit `X eq <off>` → suppress true **and**
  `X ne <off>` → suppress false. A single rule leaves the feature stuck
  suppressed forever. Rules also need a `config.column` + `config.row` to exist
  first, or they are refused ("rules require at least one configuration row").
- **Optional geometry is built whether or not it is wanted, so it has to be
  worth its build time.** A rule cannot drive a feature that was never created,
  so leaving one out would make its option silently do nothing. The printable
  slit is the first case where that bites: it costs a 6×6×6 bin 11.8 s even
  switched off. **Suppress an expensive optional feature the moment it is
  built**, not with everything else at the end — the features after it take
  booleans against the body, and that recovered a third of the slit's cost.
- **Order cuts so each one opens into something already open.** The kernel
  validates after **every** boolean, so no *intermediate* state may contain a
  sealed void — even one the next feature would open. The lid's socket cuts run
  **top-down** (flare, wall, chamfer) for this reason; bottom-up left a cavity
  roofed by solid slab after two of the three, and SMLib refused it: *"Bad Inner
  shells: Inner shell is not geometrically inside its containing outerShell"*.
  `baseplate.rs` cuts bottom-up and is fine only because its pocket opens onto
  the plate's underside from the first cut. Related, same error: a cut whose end
  face is **coplanar** with the body's own face reads as sealed — overshoot it.
  The lid's hollow starts 1 mm below the lid and its flare cut runs past the
  slab's top. `FINDINGS.md` §3a.
- **`sketch.arc.center_point` always sweeps counter-clockwise from its start.**
  A cap given in the other order bulges the wrong way and the profile closes
  into a lens — and the model still builds, one closed body, no warning. The
  shelf's clip slot cut a 5.2 mm round hole instead of a 15.2 mm slot, and the
  **only** thing that noticed was `volume.rs`: every case was 101.9 mm³ heavy,
  all by the same amount. Traverse a closed profile one way round, as
  `bin.rs`'s slit does.
- **A boolean may meet a face exactly; what it may not do is seal a void.** The
  shelf's deck is a baseplate, so its pocket opens to the full 42 and its rear
  edge is a knife edge standing exactly on the plane the back plate's front
  face occupies. `shelf.rs` cuts the pockets while the deck is still a free
  slab and joins the plate afterwards — the sequence `baseplate.rs` proved.
  **The reverse order was then built to see it fail, and it builds fine**
  (29/29, same volumes, one body), so do not generalise the rule above into
  "never touch a face": it is about sealed intermediate states, not tangency.
  `FINDINGS.md` §3b.
- **Anything whose count varies with a parameter is cut with `solid.extrude`,
  never drilled with `solid.hole`.** `solid.hole` taking a `sketch` captures
  that sketch's points **when the feature is created** and never picks up ones a
  parametric sketch pattern adds later. It fails silently: closed body, one
  body, plausible volume, missing holes. The sketch pattern itself is fine, and
  an extrude-cut over the same sketch follows correctly. Patterning the *hole
  feature* also works but cost 9.4 s for four cells against 0.9 s for one cut.
- **Set `expect`'s `tol` explicitly, and give the value at full precision.** The
  default is 0.002 — 0.2% relative — which waved through a real 16 mm³ geometry
  error. Use `1e-9`.
- **Every test case asserts the reply's volume *and* the measured one, at the
  same number.** `volume.rs` computes what the model should measure from the
  spec and reads no model; the kernel measures what was actually built. They
  agree only if both are right. A new optional feature therefore needs a term
  in `volume.rs` or its case will fail — which is the point: until 2026-11-28
  `Bin::volume()` had no term for the lip, scoop or shelf and nothing noticed,
  because `expect.reply` checked only `cells`.
- **A toggle over a patterned feature needs TWO rule pairs** — one for the
  source feature, one for its pattern. Suppressing only the source leaves the
  pattern with nothing to copy.
- **Nothing may emit a bare name.** Parameters, feature and sketch names, body
  names and configuration rule ids are all **design-wide and flat** in
  SolidCraft, so every one of them collides with the other objects in the
  design. `scope.rs` is the only place that knows how to mint a name, and
  `Design` resolves every string on its way to the host. Expressions are
  **templates** with their parameter names in braces (`"{grid_z}*{unit_h}"`):
  braces delimit the names, so `min(`, bare numbers, `"0 deg - 45 deg"` and
  sketch curve ids like `l1.end` cannot be caught by accident. Do **not**
  substitute textually.
- **`SHARED` is only `pitch` and `unit_h`**, and they are added only when
  absent, so a bin and its baseplate cannot disagree about the grid. It is
  shorter than it looks like it should be because measurement disagrees with
  the guess: the outer radius is 3.75 on a bin and **4.0** on a plate, and the
  foot (0.8/1.8/2.15) and pocket (0.7/1.8/2.15) profiles differ in their first
  chamfer. Nothing else is shared.
- **Every object declares `x0`/`y0` and `span_x`/`span_y`.** Three actions all
  starting at the origin would interpenetrate. A new object is placed clear of
  what is there, read from the values `parameters.list` reports, and seeded as a
  **plain number** — a cross-object expression would break the moment someone
  deleted the object it pointed at, which is the edge-pick argument again.
- **No edge or face picks. Anywhere.** `SOLIDCRAFT.md` §5 — picks break when
  topology changes, and here topology changes with every parameter. Every radius
  that would be a fillet is a rounded-rectangle corner or a sketch arc instead.
  That is also how gridfinity is actually specified.
- **A plain number never follows a parameter.** Repo convention, and here it is
  the whole point.
- **Only the overhanging part of a rib needs to be 45°.** 0.7.0 scaled the
  brace up as a right triangle standing on the plate, which forces reach and
  drop to be equal, so the back plate had to grow with it — a 6×6 braced shelf
  stood **269.9 mm tall and took 881 cm³**. The shape was wrong, not the cost:
  a rib with a **flat bottom** and a 45° ramp only at its outer end reaches
  just as far at the plate's own depth, and the flat run is not an overhang at
  all. Every braced shelf is now the same height as an unbraced one. When a
  constraint looks like it is forcing an absurd size, **check whether it
  applies to the whole feature or only part of it.**
- **A void's depth is not the part's thickness.** `back` defaulted to the
  measured 5.400 of the author's clip-seat void, and a printed shelf showed the
  clip standing **3.75 proud** of the plate with a bin unable to reach the back
  of the deck. The author's own `PartMinimumThickness` says the attached part
  must be *thicker* than the void. The clip reaches **14.15** past its locking
  face (STEP spans Y −8.9…+10.15, head front face −4), the plate's rear face
  lies on the board's **front** face, so `proud = 14.15 − board − back`. The
  deck's cells are set `deck_set = max(0, proud + gap)` forward of the plate —
  a plain ledge, the knife-edge join untouched. `spec/MOUNTS.md`.
  **Nothing in the model caught this; a print did.**
- **A parameter's expression may only name parameters already added.** The
  mount's clip numbers had to move up beside the deck because `deck_set` and
  `span_y` read them, and the host refuses the whole build otherwise:
  *unknown parameter `shelf_mount_proud`*. Declaration order in
  `parameters()` is a dependency order, not a presentation order.
- **Every dimension traces to `spec/DIMENSIONS.md`**, with its source and
  confidence. Values marked `choice` are fit allowances, not spec — they must be
  user parameters, never constants.
- **Keep measured apart from derived**, and apart from transcribed. A number off
  a third-party model is not a measurement.
- `spec.rs` holds constants and nothing else.

## Where things are

| Path | What |
|---|---|
| `PLAN.md` | the design, phases, risks |
| `HANDOFF.md` | what to do next, in order |
| `spec/DIMENSIONS.md` | the dimensions of record; §7's conflicts are all resolved, each by measuring a real model |
| `spec/MOUNTS.md` | mount backends (Skådis T-clip first). Holds the **measured clip seat**, which is where the shelf's 5.4 mm back plate comes from |
| `spec/sources/README.md` | every source, by URL and commit, with its licence |
| `reference/` | `.sc` proofs — hand-built for the bin and baseplate, plugin-generated for the shelf; `reference/skadis/` is the STEP drop zone |
| `gridfinity/` | the package that ships |
| `releases/` | the built plugin per version, **committed** so it can be downloaded; `releases/README.md` is the landing page |
| `gridfinity-src/` | the Rust crate; `wit/plugin.wit` is **pinned** to the installed build |
| `scripts/bake-wit.sh` | re-pin the WIT after a SolidCraft update |
| `scripts/release.sh` | cut a release into `releases/`; gates on the real host first |
| `scripts/multi.py` | the several-objects-in-one-design guard; `plugin test` cannot do it |
| `scripts/sweep.py` | the parametric guard. `--kind bin\|baseplate\|shelf`, and `--prefix` for a design the plugin generated rather than a hand-built one |

## Environment facts worth not rediscovering

- **The host is now 0.53.0; the component is still built against 0.51.1's WIT
  and works on it.** `plugin check` clean, 31/31 `plugin test`, `multi.py`
  green — measured 2026-12-01, after the AppImage updated itself mid-session.
  `craft:plugin@0.2.0` is served across at least three minor versions, so the
  0.51.1 pin is **an asset, not debt**: the oldest WIT known to work, running
  on the newest host. Re-baking to 0.53.0 would raise `min_host_version` and
  lock out tested versions for nothing. Do not re-pin without a reason.
- Built against SolidCraft **0.51.1**, commit `6ee89ced…`, `craft:plugin@0.2.0`.
  The installed build advertises `commands@0.1/0.2`, `forms@0.1/0.2`,
  `ui@0.1/0.2`, `storage@0.1/0.2`, `dialog@0.1`, `formats@0.1/0.2`,
  `evaluate@0.1/0.2`.
- **The 0.49.1 → 0.51.1 upgrade (2026-11-28) was additive and cost nothing.**
  Re-pinned, rebuilt, and everything still green: 11 plugin cases, bin sweep
  44/44, baseplate sweep 13/13, `plugin check` clean. The WIT gained
  `user-storage@0.1` (per-user JSON settings outside designs — `command-plugin`
  now imports it), a read-only `folders@0.1`, and `importer-dialog-plugin`;
  `dialog-provider.update-fields` is now documented as a **`dialog_hook`**
  returning per-field `visible`/`enabled`/`choices`/`default`/`value`/`hint`
  patches, which is the Phase 4 UX surface. Nothing was removed or renamed.
- **The engine got roughly 2.5× faster.** The `plugin test` suite went 3 min →
  58 s and `big-grid` (6×6×6) 75 s → 27.6 s on the same machine. So the
  handoff's advice to trim `big-grid` for routine runs is no longer needed.
- The WIT on the solidcraft repo's `main` **already differs** from the
  release's. A
  component built against the wrong one is refused at load. Always
  `scripts/bake-wit.sh` — it self-detects the installed build (pass
  `SOLIDCRAFT_CLI=` if the CLI is not on `PATH`).
- The build commit comes **only** from the MCP `version` tool: there is no
  `solidcraft-cli exec version` (`version` is an MCP tool, not an engine
  command) and `--version` omits the commit. The CLI wrapper also prints a
  64-char AppImage cache hash — do not mistake it for a commit sha.
- `solidcraft-cli run <design.sc> --param NAME=EXPR` (repeatable) and
  `solidcraft-cli eval` are the parametric sweep harness — `plugin test` runs an
  entry and measures once, and cannot drive parameters afterwards.
- **Toolchain is in and verified end to end (2026-11-27):** rustup stable
  1.100.0 with `wasm32-unknown-unknown`, `wasm-tools` 1.249.0 from this repo's
  devShell. A throwaway plugin built against the pinned WIT passed
  `plugin check` with 0 errors and `plugin test` with a measured 4,800 mm³ body.
- **`wit-bindgen` must be 0.63+.** The prior art's `0.46` bundles wit-parser
  0.239, which **cannot parse SolidCraft's 0.2 WIT**: `color-role` in
  `interface types` has `series-1`, and a digit after a hyphen only became legal
  later. 0.63 bundles wit-parser 0.262 and accepts it. Not a WIT bug —
  `wasm-tools` 1.249.0 parses the same file fine. `color-role` is in `types`,
  which `command-plugin` uses, so it cannot be trimmed out.
- **NixOS:** nothing was added to `~/nixos-dotfiles`. It already has `rustup`
  and `direnv`/`nix-direnv` in `capability/devtools.nix`, and its doctrine
  (`docs/direnv-and-devshells.md` §3) puts project-only tools in the project's
  devShell. Hence `flake.nix` + `.envrc` here; `nix develop` or direnv for
  `wasm-tools`. The flake locks to the fleet's exact nixpkgs rev.
- `gh` is authenticated as `stuartforsyth`.
- **`control.progress` and `control.cancelled` need no manifest capability** —
  `command-plugin` imports `control` unconditionally. But `plugin test` shows
  `log` output and **not** progress, so the CLI cannot tell you whether a
  progress call is reaching the screen; `wasm-tools component wit` at least
  confirms the import is in the component.
- `config.activate` returns a `trace` listing every rule and whether it
  `matched` — the best debugging surface the configuration system has.
- `min()` and friends work in parameter expressions — used to clamp the scoop
  and label shelf to what the interior height allows.
- `timeline.redefine` cannot redefine a sketch (`sketch.create does not make a
  feature`); use `sketch.edit` + `sketch.delete` + redraw.
- `solidcraft-cli run --param` **does** fire configuration rules, same as
  `parameters.change`. Verified directly.
- A prism extruded across a compartment overlaps the rounded corners of the
  void, where it adds nothing. `scripts/sweep.py` integrates that shortfall
  rather than ignoring it.
- `solid.hole`: `depth` on a counterbore is **total from the face**, not extra
  beyond the counterbore. `bridge` **removes** material — it cuts a slot then a
  square below the counterbore floor, which is Gridfinity's sequential
  bridging. Do not expect it to add support.
- One `solid.hole` taking a `sketch` alone drills every circle centre **present
  when it is created** — fine for a fixed count, wrong for a parametric one.
  See the hard rule above.
- **The MCP servers are registered with `--allow-path /data/code/CAD/designs`
  only**, so `save`/`export` into this repo is refused. Build into
  `/data/code/CAD/designs/gridfinity/` and `cp` into `reference/`. The CLI
  invoked from a shell has no such limit, so `scripts/sweep.py` reads the repo
  copy directly. Worth re-registering with `--allow-path /data/code/CAD` one
  day; it needs an MCP reconnect, so not mid-session.

## Before trusting a dialog change

**All four dialogs were confirmed by a person on 2026-12-01** — bin,
baseplate, lid and shelf drew, and Run built from each. That is evidence about
*those* schemas on that build, not a guarantee about the next field added, so
every rule below still stands.

**`plugin check` does not check the dialog, and neither does `plugin test`.**
An input schema the host cannot draw leaves Run greyed out under "This entry
needs to be run from the agent or CLI", while every CLI and MCP path keeps
working, because they pass parameters directly and open no dialog. That hid a
dialog that had never drawn, through every version up to 0.3.2.

- **Dropdowns are string-only.** An integer with `enum`/`oneOf` is undrawable,
  and **one undrawable field blanks the whole form**.
- **A field's type binds every caller, not just the dialog.** The host
  validates an entry's parameters against its input schema *before the plugin
  runs*, on every path. Making `base_holes` a string to get a dropdown refused
  `base_holes: 2` from MCP, the CLI and six of sixteen test cases — *"must be
  of type string"*. So a dropdown is a **breaking API change**, and there is no
  accept-both schema: the renderer matches one `type`, so
  `type: ["string","integer"]` is undrawable and blanks the form just as an
  integer `oneOf` did. The *design* parameter stays numeric for the
  configuration rules; `params.rs` holds the one name-per-number table and a
  guard fails `cargo test` if the schema's `enum` drifts from it in content or
  order.
- The `manifest` test module in `lib.rs` ports the renderer's own match arm.
  Add to it rather than relying on `plugin check`.
- When the dialog misbehaves, **read `crates/ui-egui/src/plugin_menu.rs` or a
  shipped example plugin.** Reasoning from the guide's prose cost two wrong
  releases; the source gave the answer at once. `FINDINGS.md` §0 has the
  post-mortem.

## Shipping it

**Most people will download the built plugin, not build it.** `releases/` is
therefore committed — zips and all — against the repo's own habit of ignoring
build output. `dist/` and `gridfinity/*.wasm` stay ignored: they are one
laptop's output and nobody else can download them. `releases/README.md` is the
landing page, `releases/<version>/` holds the zip, `SHA256SUMS` and notes, and
the download link is a `raw/main/...` URL that needs no account.

- **`scripts/release.sh` is the only way to cut one.** It refuses to write
  until `plugin check` and all 31 `plugin test` cases pass on the real host,
  refuses a dirty tree, and refuses to rebuild a published version in place.
  **CI cannot be this gate** — SolidCraft is not on a runner — so a release is
  cut from a machine with the app.
- **The manifest schema is closed, and its error enumerates it:** `id`, `name`,
  `version`, `min_host_version`, `description`, `capabilities`,
  `optional_capabilities`, `extensions`, `runtime`, `shaders`, `themes`,
  `updates`. There is **no `author`, `homepage` or `license` field** — the
  author and the licence live in the `README.md` and `LICENSE` the zip carries.
  Probe an unknown field with `plugin check` and the error names the whole set;
  that is how this list was found.
- **`min_host_version` is enforced.** Set to 99.0.0 the host refuses the plugin
  with *"needs SolidCraft 99.0.0 or newer; this version of SolidCraft is
  0.53.0"*. Set it to the **WIT pin**, not the newest host that works.
- **`updates` takes exactly one field, `github`, a string `owner/repo`.** The
  host checks GitHub releases through it. **Whether it finds our asset is
  unverified** — the naming convention it expects is not documented here, and
  testing it needs one release published and a second offered.
- **The zip ships no `tests/`**, so `plugin test <zip>` runs each entry's
  defaults only — four cases, not 31. Gate the **folder**.
- **`plugin check` accepts a zip or a folder**, and a folder must be named
  after the manifest's `id`.

## Host calls are not a constraint — a job gets a million

A bin build makes 220 host calls. The 256 in `plugin.inspect`'s
`max_host_calls` is the default for an ordinary entry; **an entry with
`"job": true` gets at least 1,048,576** (`docs/plugins.md`, *Long jobs*), and
every entry here is a job. Written down because 256 was briefly believed and
nearly cost the parameters table its readable derived values.

## Design sketches live in `docs/`, as files

**Never publish a visual document to the web.** Stuart does not want to log in
to read his own project's documents. Write self-contained HTML into `docs/` —
everything inlined, no fonts fetched, no network — with a real `<!doctype>`,
`<meta charset="utf-8">` and `<head>`, so a `file://` URL renders exactly as it
would anywhere else and git keeps it.

```sh
xdg-open docs/shelf-design.html
```

## Open questions

**§7 of `spec/DIMENSIONS.md` is closed** — every conflict in it was settled by
measuring a generated model rather than arbitrating between sources, and this
list is what is left over.

Blocking:

1. **The board's hole pitch is the last stated number.** 40 mm, Stuart's
   figure. Every seat spacing the plugin emits is a whole multiple of it, so a
   wrong value makes every shelf wrong the same way — and a shelf whose seats
   are the wrong multiple apart does not hang at all. `shelf_mount_hole` fixes
   them all at once. Nothing is blocked meanwhile.

   Its companion is **closed**: the board's thickness was measured at **5.0**
   on 2026-12-01, matching the nominal, so 0.6.1's `deck_set` of 4.25 was
   right as shipped. Everything else in the mount is measured
   (`spec/MOUNTS.md`).
2. **§7b — magnet baseplates: two generators, two constructions.** 7.65 against
   5.60, and kennetek's cell pocket is not the profile §7.1 settled. Blocks
   Phase 3's magnet variant. One properly-labelled magnet plate closes it.

Not blocking:

3. ~~The Skådis T-clip model's licence~~ — **resolved 2026-12-01: CC BY 4.0.**
   Attribution required, remix and commercial use allowed, **no share-alike**,
   so the plugin stays MIT and only owes a credit. The credit is in the repo
   README (which ships inside the zip), the shelf's `mount` dialog text,
   `spec/MOUNTS.md` and `spec/sources/README.md`. `reference/skadis/` and
   `reference/t-clip/` stay gitignored **by choice now, not necessity** —
   redistribution is permitted, there is just no reason to host someone else's
   files. A shelf this plugin makes carries that seat, so anyone publishing one
   should pass the credit on.
4. **Every numeric value of the T-clip but the seat.** Its ten parameter
   *names* were recovered from the Fusion archive; the values were not, and
   guessing a fit tolerance is worse than having none. Closed by measuring a
   downloaded STEP (`solidcraft-cli eval --in part.step`) plus calipers on a
   real pegboard — the two together recover the nominal/tolerance split that
   neither gives alone. The **seat** is already done that way:
   `spec/MOUNTS.md`.
5. **Should the shelf's brace default to on past some depth?** It is off today
   and switchable from the parameters table. Stuart's call — HANDOFF.md.

Resolved: whether a flexing T-clip can print in the shelf's orientation. It
does not arise — the clip is a separate part by its author's design, and the
shelf only provides the attachment slot.
