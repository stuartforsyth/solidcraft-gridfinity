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
```

---

## Where it stands

| | |
|---|---|
| `gridfinity.bin` | body, feet, compartments, magnet and screw holes, scoop, label shelf, stacking lip |
| `gridfinity.baseplate` | slab at `42n` exactly, one pocket patterned across the grid |
| tests | 16 native, 11 plugin cases, clippy clean |
| references | `bin-2x1x3.sc` 44/44 on the sweep, `baseplate-3x2.sc` 13/13 |
| spec | every §7 conflict resolved **by measuring real models**, not by reading |

---

## Next, in order

### 1. More than one object per design — the biggest user-visible gap

Parameters are design-wide, so a second object collides with the first on
`pitch`, `grid_x` and the rest. The plugin currently **refuses cleanly** with
`unsupported` and a sentence saying to use a new design. That is a refusal, not
a fix, and you hit it the first time you try to make a bin and its baseplate
together.

The shape of the fix:

- **True constants** — `pitch`, `unit_h`, `corner_r`, the foot and plate
  profiles — really are shared by every Gridfinity object in a design. Add them
  only if `parameters.list` says they are absent.
- **Per-object values** — `grid_x`, `grid_z`, `div_*` and every derived size —
  need a prefix (`bin1_grid_x`).

The second half is the work. Expressions are string literals today
(`"grid_z*unit_h + base_offset"`), so prefixing wants a name helper threaded
through all ~60 of them. **Do not** try textual substitution: it would mangle
`min(` and numeric literals.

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
| multi-object designs | 3–5 h |
| progress reporting | ~1 h |
| printable slit | 1–2 h |
| thin lip | 2–3 h |
| scoop/shelf clamp | ~30 min |
| | **8–12 h, about 1½ days** |

**Treat that as the floor.** This project has averaged roughly one platform
surprise per task — Phase 0 ran well over its plan estimate, and even the
"transcription" of the scoop, shelf and lip needed two iterations. **1½ to 2½
days** is the honest range, and the overrun risk sits almost entirely in
multi-object support: beyond prefixing ~75 expressions, **configuration rule
ids must be unique per design too**, so a second bin's `magnet-off` would
collide with the first's.

~~The iteration loop is slow enough to be worth fixing first.~~ **0.51.1 fixed
it for us:** `plugin test` is 58 s, with `big-grid` 27.6 s of that. Leave the
6×6 case alone.

### 4. Then PLAN.md §6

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
