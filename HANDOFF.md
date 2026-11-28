# Handoff

**Last worked: 2026-11-28.** Everything on the old remainders list is done, and
the plugin now makes bins (with a printable slit and either lip style),
baseplates, and several objects in one design.

> ## ⚠ Start here: **0.3.3 has never been opened by a person**
>
> The dialog was dead in every version until last night, and the fix in
> `dist/gridfinity-0.3.3.zip` is **unverified by a human click**. Install it,
> click **Bin**, and expect twelve fields under collapsible headings.
>
> Nothing else is worth starting until that is confirmed, because until it is,
> nobody can make a bin from the app at all. The rest of the project is in good
> order and will keep.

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

Current plugin version is **0.3.3**, against SolidCraft **0.51.1** — see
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
| the dialog | **fixed but unconfirmed** — see the warning at the top |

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

Once it is confirmed:

- **Make the two option fields real dropdowns.** `stacking_lip` and
  `base_holes` are plain bounded integers now, with their options spelled out
  in the description ("0 = none, 1 = stacking, 2 = thin"), because **the
  renderer draws dropdowns on strings only**. Strings would read far better in
  the dialog. It needs `Bin::from_json` and `check()` in `params.rs` to accept
  `"stacking"`/`"thin"` as well as the numbers — and the *parameter* written
  into the design must stay numeric, because the configuration rules compare
  it with `eq`/`ge`. **1–2 h.**
- **Put `unit: "mm"` back** on `wall`, `magnet_d` and `magnet_depth`, and drop
  the "(mm)" I bodged into their titles. It was never the problem: the
  renderer's annotation list accepts `unit`, and SolidCraft's own
  `plate-maker` example ships `"unit": "mm"`. **10 min.**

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
| string dropdowns for the two option fields | 1–2 h |
| put `unit: "mm"` back | 10 min |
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

### 5. Then PLAN.md §6

Phase 3 baseplate variants (magnet, screw-together, weighted, skeletonised, and
drawer-fit sizing), Phase 4 the UX layer, Phase 5 non-rectangular layouts,
Phase 6 shelves and Skådis mounts.

---

## Open questions

**Nothing in this repo tests what a person sees.** The dialog was dead in every
version and every automated check passed throughout — `plugin check` said "no
problems", 15 plugin cases passed, MCP and the CLI built correct geometry —
because all of them pass parameters directly and never open a dialog. The
`manifest` test module in `lib.rs` now ports the renderer's own rules, which
closes the specific hole, but the general one stands: **the only test of the
app is a person clicking.** Progress reporting is in the same position — the
calls provably reach the host, and nobody has seen the bar.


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
