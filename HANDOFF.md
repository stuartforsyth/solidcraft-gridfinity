# Handoff

**Last worked: 2026-11-28. Phase 1 complete.** The plugin builds, installs, and
makes both bins and baseplates as editable parametric models.

**Re-verified against SolidCraft 0.51.1 on 2026-11-28** (up from 0.49.1): WIT
re-pinned, rebuilt, all green. The upgrade was additive — see `CLAUDE.md`
*Environment facts*. `drive_parameter` is **still** broken on
`parameters.change`, re-tested directly, so every design decision that worked
around it stands.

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

Installed plugin version is **0.2.1**, against SolidCraft **0.51.1**. After any
rebuild the content hash changes, so reinstall from `dist/` through
**Preferences › Plugins** — a plugin cannot be installed headlessly, by design.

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
| `gridfinity.bin` | body, feet, compartments, magnet and screw holes, scoop, label shelf, stacking lip |
| `gridfinity.baseplate` | slab at `42n` exactly, one pocket patterned across the grid |
| several objects | a bin, a second bin and a baseplate in one design, each its own action, each placed clear of the last |
| tests | 37 native, 11 plugin cases, 18 real-engine multi-object checks, clippy clean |
| references | `bin-2x1x3.sc` 44/44 on the sweep, `baseplate-3x2.sc` 13/13 |
| spec | every §7 conflict resolved **by measuring real models**, not by reading |

---

## Next, in order

### ~~1. More than one object per design~~ — **DONE 2026-11-28**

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

### 2. Progress reporting

`control.progress(fraction, message)` is already imported by the
`command-plugin` world and needs no new capability. A 6×6×6 bin takes 74 seconds
with no feedback, which is the worst thing about the plugin right now. The
`Runner` trait needs a progress hook so the builders can call it; `Recorder`
can ignore it.

### 3. The small remainders

| | |
|---|---|
| printable slit (`base_holes` 3) | a slot and a square as two more extrude-cuts, below the magnet pocket |
| thin lip | **not** the stacking construction with stages suppressed, as first thought: its max inset is 1.95 against the stacking lip's 2.95, so `lip_inset` would have to change with the style — a dimension driven by a toggle, which `drive_parameter` cannot do. It needs its **own three cuts**, sharing the slab and suppressed opposite the stacking five |
| scoop and shelf meeting each other | only in a shallow compartment. `sweep.py` refuses such a case rather than guessing; the plugin needs a real clamp |

### How long

Hands-on, assuming no new platform surprise:

| | |
|---|---|
| ~~multi-object designs~~ | ~~3–5 h~~ **done** |
| progress reporting | ~1 h |
| printable slit | 1–2 h |
| thin lip | 2–3 h |
| scoop/shelf clamp | ~30 min |
| | **4–6 h** |

**Treat that as the floor.** This project has averaged roughly one platform
surprise per task — Phase 0 ran well over its plan estimate, and even the
"transcription" of the scoop, shelf and lip needed two iterations.

The multi-object estimate held: it came in around its 3–5 h, and the two things
the plan had wrong (shared constants, placement) cost less than the expression
rewrite did. The rule-id collision the plan flagged was real and is handled.
Remaining work is **4–6 h**, still a floor.

~~The iteration loop is slow enough to be worth fixing first.~~ **0.51.1 fixed
it for us:** `plugin test` is 58 s, with `big-grid` 27.6 s of that. Leave the
6×6 case alone.

### 4. Then PLAN.md §6

Phase 3 baseplate variants (magnet, screw-together, weighted, skeletonised, and
drawer-fit sizing), Phase 4 the UX layer, Phase 5 non-rectangular layouts,
Phase 6 shelves and Skådis mounts.

---

## Open questions

**The volume the entry replies with is wrong whenever the lip, scoop or shelf
is on.** `Bin::volume()` has no term for any of them, so the default bin
reports 26032.37 against a measured 27502.46. Pre-existing, and nothing catches
it: `expect.model` checks the measured volume against a separately derived
constant, and `expect.reply` only checks `cells`. `scripts/sweep.py` already
has the arithmetic — porting `lip_volume` and the scoop and shelf terms into
`params.rs` fixes the reply *and* lets every test case assert
`reply.volume_mm3 == model.total.volume_mm3`. Worth doing before the printable
slit and the thin lip, since both add volume terms too. **1–2 h.**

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
