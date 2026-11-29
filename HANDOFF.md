# Handoff

**Last worked: 2026-11-29.** Everything on the old remainders list is done, and
the plugin now makes bins (with a printable slit and either lip style),
baseplates, and several objects in one design. 0.3.4 added the two dialog
follow-ups — real dropdowns and the units back — and **0.4.0 adds lids**.

> ## ✅ **The dialog draws. Confirmed by a person, 2026-11-29, on 0.3.4.**
>
> Stuart installed `dist/gridfinity-0.3.4.zip` and clicked **Bin**: twelve
> fields across five collapsible sections, **Stacking lip** and **Base holes**
> as real dropdowns reading `stacking` and `screw`, the three mm fields showing
> `1.20 mm` / `6.50 mm` / `2.40 mm`, the magnet fields visible as `screw`
> requires, and **Run enabled**. The blocker that led this file through four
> releases is closed.
>
> Two things that were *not* confirmed by that click, so do not record them as
> working:
>
> 1. **That Run builds.** The dialog drawing and the entry running are
>    different things; nobody has pressed it yet.
> 2. **That the progress bar appears.** `plugin test` surfaces `log` and not
>    progress, so this still needs eyes on a 6×6×6 bin.
> 3. **The Lid entry's dialog**, which is new in 0.4.0 and has never been
>    opened. Its schema goes through the same guards that Bin's does, and Bin's
>    drew, so this is a much weaker worry than it was — but it is still the one
>    thing nothing here can test. Expect six fields: Width, Depth, **Top**
>    (a `flat`/`stacking` dropdown), Top plate, Rim and Plug clearance.

**Running against SolidCraft 0.51.1** (up from 0.49.1 on 2026-11-28). The
upgrade was additive — see `CLAUDE.md` *Environment facts*. `drive_parameter`
is **still** broken on `parameters.change`, re-tested directly, so every design
decision that worked around it stands.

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

Current plugin version is **0.4.0**, against SolidCraft **0.51.1** — see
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
| `gridfinity.lid` | plate on a perimeter plug, flat top **or** a stacking socket. Nine features whatever the grid — no pattern at all |
| several objects | a bin, a second bin, a baseplate **and a lid** in one design, each its own action, each placed clear of the last |
| tests | 69 native, 22 plugin cases, 24 real-engine multi-object checks, clippy clean |
| volumes | `volume.rs` computes what every variant should measure from the spec; all 10 measured cases agree below 1e-9 relative |
| references | `bin-2x1x3.sc` 44/44 on the sweep, `baseplate-3x2.sc` 13/13 |
| spec | every §7 conflict resolved **by measuring real models**, not by reading |
| the dialog | twelve fields, two of them dropdowns, units on the mm fields — **all unconfirmed by a human**, see the warning at the top |

---

## Next, in order

### 1. Confirm the dialog, then the two follow-ups it leaves

**Install `dist/gridfinity-0.3.3.zip` and click Bin.** If twelve fields appear,
tick this off and do the two tidy-ups below. If the orange *"This entry needs
to be run from the agent or CLI"* note is still there, read the post-mortem in
`FINDINGS.md` §0 and bisect: strip `input_schema` to one integer field with
nothing but `type`, `title` and `default`, confirm *that* draws, then add back
one keyword at a time. Baseplate is the control — its fields have always been
plain integers, so it should draw whatever happens to Bin.

### ~~1b. The two follow-ups~~ — **DONE 2026-11-29, in 0.3.4**

Both done, and they did **not** wait on the click, because neither depends on
whether the current schema draws: the dropdowns are a schema change the guards
check statically, and the units were never the fault.

- **Real dropdowns.** `stacking_lip` is `none`/`stacking`/`thin` and
  `base_holes` is `none`/`magnet`/`screw`/`slit`, as string `enum`s.
- **`unit: "mm"` back** on `wall`, `magnet_d` and `magnet_depth`, titles
  cleaned up, and the unit guard restored — 0.3.2 had deleted it along with the
  units. Confirmed on screen: the renderer formats the unit **into the value
  box** (`1.20 mm`), so a title must never carry its own "(mm)" or the field
  reads "Wall thickness (mm)  1.20 mm".

**One finding, and it is a breaking change.** The host validates an entry's
parameters against its input schema **before the plugin runs**, on every path
and not only when it draws a dialog. So a number where the schema says string
is refused with *"must be of type string"*: six of sixteen plugin cases failed
until each was changed to a name. `base_holes: 2` is now `base_holes: "screw"`
for MCP, the CLI and every case. There is no way to accept both — the renderer
matches one `type` string, so `type: ["string","integer"]` is undrawable and
blanks the form exactly as the integer `oneOf` did.

The design survives it because the **design parameter stays numeric**:
`params.rs` holds one name-per-number table, the schema offers the names, and
`multi.py` still edits `bin2_stacking_lip=0` on the real engine. A guard fails
`cargo test` if the enum drifts from the table in content or order — a reorder
builds the wrong variant silently and no test case reads the enum. Written up
in `FINDINGS.md` §0.

A `oneOf` with per-option titles would read better than a bare `enum`. It was
deliberately not used: nothing here can confirm the renderer tolerates extra
keys inside an option, and being wrong blanks the whole dialog. **If the
dropdowns draw, that is the cheap next improvement** — read
`crates/ui-egui/src/plugin_menu.rs`'s `choices()` first, do not infer it.

### ~~1a. The host-call ceiling~~ — **withdrawn, I had it wrong**

A bin build makes **220** host calls and I read `plugin.inspect`'s
`max_host_calls: 256` as a hard ceiling that would block Phase 3. It is the
default for an ordinary entry. `docs/plugins.md` under *Long jobs*: **"Each job
has at least 1,048,576 host calls"**, and both entries declare `"job": true`.

So nothing needs trimming, and the derived position ladders that make the
parameters table readable stay. `the_run_fits_in_the_host_call_budget` still
pins the count, as a tripwire against a feature emitting per-cell work it
should be patterning — not as a limit.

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

| | |
|---|---|
| confirm the dialog | one click |
| ~~string dropdowns for the two option fields~~ | **done**, and it cost about what the 1–2 h said |
| ~~put `unit: "mm"` back~~ | **done** |
| ~~multi-object, progress, printable slit, thin lip, scoop/shelf clamp~~ | **all done 2026-11-28** |

Every estimate on the old list held, which is worth recording because they
were written pessimistically and the pessimism turned out to be about the
right size. The two things the multi-object plan had wrong — which constants
are really shared, and placement, which it omitted entirely — cost less than
the expression rewrite did.

**The surprises are not in the modelling any more.** Phase 0 and Phase 1 each
hit about one platform surprise per task and the estimates absorbed them. The
two that bit hardest yesterday were both *outside* the geometry: a volume the
entry reported that no test compared against the model, and a dialog that had
never drawn. Budget for that kind, not for the kernel.

~~The iteration loop is slow enough to be worth fixing first.~~ **0.51.1 fixed
it for us:** `plugin test` is 58 s, with `big-grid` 27.6 s of that. Leave the
6×6 case alone.

### 5. **REORDERED 2026-11-29 — usable first, complete later**

Stuart's call, and there is no technical argument against it: *"I'd like to aim
for the basic functionality so I can actually start using it. I don't often use
the screw mounts and the magnetic features, so those would be added in for
completeness sake."*

The phases were written in order of *difficulty*. The new order is **what makes
the thing usable**, and nothing in Phase 6 depends on Phase 3, 4 or 5.

| | | |
|---|---|---|
| **1** | **Print a bin, a baseplate and a lid** | Stuart. The only untested thing left is whether they physically mate — see *Open questions* |
| **2** | **Phase 6: the Skådis shelf** | The one gap in "generate a plate, bins, a lid, and a wall mount" |
| 3 | Phase 4, the UX layer | Makes it pleasant rather than possible |
| 4 | Phase 3 variants, Phase 5 layouts | Completeness: magnets, screws, weighted, skeletonised, non-rectangular |

**Why Phase 3 was not kept first, written down so nobody re-reorders by
reflex:** its headline — the magnet baseplate — is **blocked** on `§7b`, where
two generators give two different constructions. It cannot be finished today
whatever the priority, so moving it costs nothing. Its one ready item,
drawer-fit sizing, is already done in 0.4.1.

**Phase 6 is unblocked, verified 2026-11-29.** `solidcraft-cli eval --in` reads
the STEP: `reference/skadis/Clip Seat.step` is a closed solid, 28.284 × 5.400 ×
28.284, where 14.142 is 10√2 — a **20 mm square rotated 45°**, 5.4 thick, with
1 cone and 5 cylinders in 20 faces. That is the attachment slot, and it is the
only geometry a shelf needs from the clip: per `reference/skadis/SOURCE.md` the
clip is a **separately printed part by its author's design**, so the shelf
provides the seat and never models the clip.

---

## Open questions

**Nothing in this repo tests what a person sees.** Still true, even though the
dialog is now confirmed. It was dead in every version while every automated
check passed — `plugin check` said "no problems", 15 plugin cases passed, MCP
and the CLI built correct geometry — because all of them pass parameters
directly and never open a dialog. The `manifest` test module in `lib.rs` ports
the renderer's own rules, which closes that specific hole and has since caught
three more, but the general one stands: **the only test of the app is a person
clicking.** The screenshot of 2026-11-29 is the whole of this project's
evidence about its own user interface.

Still unseen by anyone: **Run actually building from the dialog**, and **the
progress bar**. The progress calls provably reach the host and do not trap, but
`plugin test` surfaces `log` and not progress, so nobody has watched one.


**~~§5's 0.6 mm skin is `unsourced`~~ — CLOSED 2026-11-29 by measuring seven
plates.** There is no skin dimension: a magnet plate is the ordinary 4.65 plate
on a flat **3.000 mm** block, and the skin is the remainder, `3.0 − depth`.
Pockets are 4 per cell, exactly nominal diameter, cut down from the cell floor
to exactly the magnet height. §5a has it all. Phase 3's magnet variant is
unblocked.

**§7.6, the magnet centre — opened and closed the same day. It is 13.000.**
gridfinitygenerator's plates said 13.5 against this project's shipped 13, which
would have mis-aligned every bin from its baseplate by half a millimetre.
Perplexing Labs — kennetek's lineage, independent of both — measures
**(±13.000, ±13.000) on a bin *and* on its baseplate**. Two sources against one;
`spec.rs` was right and nothing changed.

Worth keeping as a method note: the rule "do not swap a shipped single-sourced
number for a different single-sourced number" is what stopped this becoming a
regression. One more file settled it instead.

**gridfinitygenerator.com is therefore the outlier**, so read §5a's other
findings as that generator's choices rather than the ecosystem's.

**The Skådis T-clip's licence is still unread** (`reference/skadis/SOURCE.md`).
This repo is public and `reference/skadis/` is gitignored for that reason.
Settle it before Phase 6 derives anything from those files. Its ten parameter
*names* are recovered; every *value* still needs measuring, which wants a STEP
export plus calipers on a real pegboard.

**Nothing has been printed.** Every dimension is verified against arithmetic and
against measured reference models, but no physical part has been made. A 1×1 bin
and a 2×2 baseplate would be the first real test that these mate with gridfinity
you already own.
