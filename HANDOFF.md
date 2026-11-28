# Handoff

**Last worked: 2026-11-28. Phase 1 complete.** The plugin builds, installs, and
makes both bins and baseplates as editable parametric models.

**Re-verified against SolidCraft 0.51.1 on 2026-11-28** (up from 0.49.1): WIT
re-pinned, rebuilt, all green. The upgrade was additive — see `CLAUDE.md`
*Environment facts*. `drive_parameter` is **still** broken on
`parameters.change`, re-tested directly, so every design decision that worked
around it stands.

- [CHANGELOG.md](CHANGELOG.md) — what each version added, and what it is known
  not to do
- [PLAN.md](PLAN.md) — the design and the phases
- [FINDINGS.md](FINDINGS.md) — **read before writing plugin code.** Platform
  behaviour that is not in the docs, and some that contradicts them
- [CLAUDE.md](CLAUDE.md) — the project's rules, short
- [spec/DIMENSIONS.md](spec/DIMENSIONS.md) — every number, with source and
  confidence

---

## Picking it up

```sh
rustup default stable                      # already done on this machine
direnv allow                               # or: nix develop
/data/Applications/solidcraft.appimage --control 27878     # mode must be "app"

./build.sh                                 # test, wasm, componentise, zip
solidcraft-cli plugin test gridfinity --require-cases
```

Current plugin version is **0.3.0**, against SolidCraft **0.51.1** — see
[CHANGELOG.md](CHANGELOG.md). After any rebuild the content hash changes, so
reinstall from `dist/` through **Preferences › Plugins** — a plugin cannot be
installed headlessly, by design.

The sweep that guards the reference designs:

```sh
scripts/sweep.py reference/bin-2x1x3.sc
scripts/sweep.py reference/baseplate-3x2.sc --kind baseplate
scripts/multi.py                 # several objects in one design, on the real engine
```

---

## Where it stands

| | |
|---|---|
| `gridfinity.bin` | body, feet, compartments, magnet and screw holes, printable slit, scoop, label shelf, stacking lip **or thin lip** |
| `gridfinity.baseplate` | slab at `42n` exactly, one pocket patterned across the grid |
| several objects | a bin, a second bin and a baseplate in one design, each its own action, each placed clear of the last |
| tests | 54 native, 15 plugin cases, 18 real-engine multi-object checks, clippy clean |
| volumes | `volume.rs` computes what every variant should measure from the spec; all 10 measured cases agree below 1e-9 relative |
| references | `bin-2x1x3.sc` 44/44 on the sweep, `baseplate-3x2.sc` 13/13 |
| spec | every §7 conflict resolved **by measuring real models**, not by reading |

---

## Next, in order

### 1. The host-call ceiling, before any new feature

**Every bin build makes 220 host calls, and the hard limit is 256.** Not a
preference: the manifest already asks for the maximum, `plugin.inspect` reports
`max_host_calls: 256` as the host's own limit, and only fuel and memory can be
approved above their limits at install. The count does not vary with the grid —
that is the whole design — so 220 is the figure for every bin.

Where it goes:

| | |
|---|---|
| `parameters.add` | 78, one call each |
| sketches | 21, at `create` + `finish` = 42 |
| `solid.extrude` | 21 |
| `config.column` | 18, one per driven feature |
| patterns, lines, arcs, circles, rules, the rest | the balance |

**The 18 columns are not optional.** Dropping them was tried: the host refuses
with `rule target is not configured`. `FINDINGS.md` only knew that rules need a
*row*; they need a column per feature they drive as well.

So there is room for about one more feature the size of the lip, and Phase 3's
baseplate variants will not fit. The parameters are where the calls are. The
derived position ladders — `lip_z0..4`, `thin_z0..2` — are expressions over
other parameters, so inlining them into the feature fields they feed loses no
parametricity at all and gives back about nine calls. The cost is a parameters
table that explains itself less well, which this project has deliberately paid
for up to now. `the_run_fits_in_the_host_call_budget` holds the line at 220 and
carries this reasoning.

### ~~2. More than one object per design~~ — **DONE 2026-11-28**

A design now holds a bin, a second bin and a baseplate at once, each from its
own action. `scope.rs` mints every name that would collide — parameter,
feature, body and rule id — and `scripts/multi.py` guards it on the real engine
with 18 checks in 35 s, including that an object built second is geometrically
identical to the same object built alone.

Two things the plan got wrong, worth knowing:

- **`corner_r` and the profiles are not shared.** Measurement says the outer
  radius is 3.75 on a bin and 4.0 on a plate, and the foot and pocket chamfers
  differ. `SHARED` is only `pitch` and `unit_h`.
- **Placement was missing from the plan entirely.** Three actions all starting
  at the origin interpenetrate. Every object now declares `x0`/`y0` and
  `span_x`/`span_y`.

Prefixing really did want braces rather than a threaded helper — see the hard
rule in `CLAUDE.md`.

### ~~3. Progress reporting~~ — **DONE 2026-11-28**

`Runner` gained `progress` and `cancelled`, both with default implementations
so an older `Runner` still compiles, and `Design::stage` reports a stage and
gives the user a chance to have cancelled. Ten stages for a bin, five for a
baseplate, named in words rather than identifiers because they go on screen.

Cancellation came free from the same interface and is worth more than it looks:
a 6×6×6 bin is still 28 seconds, and there was previously no way out of it.

**Only partly verified.** The component really does import
`craft:plugin/control@0.2.0` (checked with `wasm-tools component wit`, and it
did not before), and all 12 cases pass while calling `progress` ten times each,
so the calls reach the host and do not trap. But `plugin test` surfaces `log`
output and **not** progress, so *nothing has confirmed the app draws it.* Watch
a 6×6×6 bin in the GUI to close that off.

### ~~4a. The printable slit~~ — **DONE 2026-11-28**

`base_holes` 3. Two extrude-cuts over patterned sketches between the magnet
pocket's floor and the screw hole — the slot, then the square — which is
Gridfinity's sequential bridging.

**Its shape was measured, not transcribed.** The written sources give the
0.2 mm layer height and nothing about the profiles. SolidCraft builds the same
construction in `solid.hole`'s `bridge`, so that was sliced with a 0.04 mm
`intersect` probe and read off: the slit is the screw hole **+ 0.02 mm**, and
the slot is the **pocket circle clipped to that width**, so its ends follow the
pocket wall rather than cutting straight across. Recovered to 1 part in 1e7 at
four (pocket, hole) combinations and independent of the layer height; written up
in `spec/DIMENSIONS.md` §4a. Rebuilt from those numbers as two lines and two
arcs, the slot's area comes to the same 18.898911 mm² `bridge` produces, and the
bin's measured volume matches `volume.rs` to 5e-11.

**It costs time, and it costs it even when switched off.** A 6×6×6 bin went
27.5 s → 39.3 s; the default 2×1×3 went 2.9 s → 3.5 s. The features have to be
*created* whatever `base_holes` says — a rule cannot drive a feature that was
never built, and leaving it out would make `base_holes` 3 silently do nothing
later — and creating 1,152 patterned profiles is most of that. Switching it off
as soon as it is built, rather than with everything else at the end, recovers
about a third (43.7 s → 39.3 s) by keeping the scoop, shelf and lip booleans off
a body full of slit voids. Rebuilds are then free: a 4×4×6 rebuilds in 11.0 s
with the slit off against 17.3 s with it on.

If that one-off cost ever matters more than switchability, the only real lever
is to stop creating the features when they are not wanted — and that trades a
silent wrong answer for speed, so it should not be taken quietly.

### 4. The remainders — **all done**

| | |
|---|---|
| ~~printable slit (`base_holes` 3)~~ | **done.** See below |
| ~~thin lip~~ | **done.** `stacking_lip` 2. Its own slab *and* three cuts — not a shared slab, since the two styles leave the wall at different heights and one slab would have to change size with the style. Arithmetic matches the kernel to 1.5e-14 |
| ~~scoop and shelf meeting each other~~ | **done.** The plugin now refuses it too, naming `div_y` and the two reaches, and `refuse-scoop-meets-shelf` covers it. A real clamp — shrinking both to fit — is still the nicer answer, but refusing is honest and `volume()` could not describe the overlap anyway |

### How long

Hands-on, assuming no new platform surprise:

| | |
|---|---|
| ~~multi-object designs~~ | ~~3–5 h~~ **done** |
| ~~progress reporting~~ | ~~1 h~~ **done** |
| ~~printable slit~~ | ~~1–2 h~~ **done** |
| ~~thin lip~~ | ~~2–3 h~~ **done** |
| ~~scoop/shelf clamp~~ | ~~30 min~~ **done** |
| | **0 h — the list is clear** |

**Treat that as the floor.** This project has averaged roughly one platform
surprise per task — Phase 0 ran well over its plan estimate, and even the
"transcription" of the scoop, shelf and lip needed two iterations.

The multi-object estimate held: it came in around its 3–5 h, and the two things
the plan had wrong (shared constants, placement) cost less than the expression
rewrite did. The rule-id collision the plan flagged was real and is handled.
Progress reporting and the scoop/shelf clamp also came in on estimate. What is
left is the **printable slit and the thin lip, 3–5 h**, still a floor — and
both now need a `volume.rs` term as well as geometry, which the estimates
above did not allow for.

~~The iteration loop is slow enough to be worth fixing first.~~ **0.51.1 fixed
it for us:** `plugin test` is 58 s, with `big-grid` 27.6 s of that. Leave the
6×6 case alone.

### 5. Then PLAN.md §6

Phase 3 baseplate variants (magnet, screw-together, weighted, skeletonised, and
drawer-fit sizing), Phase 4 the UX layer, Phase 5 non-rectangular layouts,
Phase 6 shelves and Skådis mounts.

---

## Open questions

**`spec/DIMENSIONS.md` §5 marks the 0.6 mm skin under a magnet baseplate's
pockets as `unsourced`.** It came from one prior implementation and is no longer
citable. **Measure a real magnet baseplate before building that variant.**

**The Skådis T-clip's licence is still unread** (`reference/skadis/SOURCE.md`).
This repo is public and `reference/skadis/` is gitignored for that reason.
Settle it before Phase 6 derives anything from those files. Its ten parameter
*names* are recovered; every *value* still needs measuring, which wants a STEP
export plus calipers on a real pegboard.

**Nothing has been printed.** Every dimension is verified against arithmetic and
against measured reference models, but no physical part has been made. A 1×1 bin
and a 2×2 baseplate would be the first real test that these mate with gridfinity
you already own.
