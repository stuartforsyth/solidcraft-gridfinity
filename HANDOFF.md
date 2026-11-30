# Handoff

**Last worked: 2026-11-30.** Plugin **0.5.0**, against SolidCraft **0.51.1**.
The plugin makes **bins, baseplates, lids and wall shelves**, several of them
in one design, and a person has seen the dialog draw for the first time in the
project's life.

History is in [CHANGELOG.md](CHANGELOG.md) — this file is only what to do next.

---

## ⚠ Three things are waiting on Stuart

None blocks another. The second is all that is left of Phase 6; the third is a
preference, not a blocker.

### 1. Print a bin, a baseplate and a lid

**Nothing has ever been printed.** Every dimension is verified against
arithmetic and against four independently measured reference models, and none
of that proves a bin drops into a baseplate. It is the cheapest check left and
the only one that can invalidate everything else.

A 1×1 bin, a 2×2 baseplate and a 1×1 lid is about an hour of printing. A 1×1
shelf would add a quarter of an hour and check the same mating surface a third
way.

### 2. Four numbers off a real Skådis board

**This is all that is left of the shelf.** The deck, the back plate and the
brace are built; the **seats** are not, and where they go is set by the board,
not by the shelf.

- hole pitch across · hole pitch down · hole size · panel thickness

### 3. One question about the brace, which is not blocking

The shelf's brace is **off by default** and switched from the parameters
table. The open question is whether it should instead default to *on* past some
depth — three cells was the guess — which means `from_json` picking the default
the way a drawer measurement picks a cell count. Nothing is blocked either way:
say the word and it is a few lines. Stuart knows what he will actually hang on
one.

---

## Picking it up

```sh
rustup default stable                      # already done on this machine
direnv allow                               # or: nix develop
/data/Applications/solidcraft.appimage --control 27878     # mode must be "app"

./build.sh                                 # test, wasm, componentise, zip
solidcraft-cli plugin test gridfinity --require-cases
```

`solidcraft-cli` lives in `~/.local/bin`, which is **not** on `PATH` inside
`nix develop` — prefix it: `PATH="$HOME/.local/bin:$PATH" nix develop …`.

After any rebuild the content hash changes, so reinstall from `dist/` through
**Preferences › Plugins** — a plugin cannot be installed headlessly, by design.

The guards:

```sh
scripts/sweep.py reference/bin-2x1x3.sc
scripts/sweep.py reference/baseplate-3x2.sc --kind baseplate
scripts/sweep.py reference/shelf-3x1.sc --kind shelf
scripts/multi.py                 # five objects in one design, on the real engine
scripts/measure-stl.py <file>    # how every spec conflict here got settled
```

---

## Where it stands

| | |
|---|---|
| `gridfinity.bin` | body, feet, compartments, magnet and screw holes, printable slit, scoop, label shelf, stacking **or** thin lip |
| `gridfinity.baseplate` | slab at `42n` exactly, one pocket patterned across the grid, **or sized to fit a drawer** |
| `gridfinity.lid` | plate on a perimeter plug, flat top **or** a stacking socket. Nine features whatever the grid — no pattern at all |
| `gridfinity.shelf` | a deck that **is** the baseplate, a back plate behind it, and a brace of 45° ribs under it that switches off. **No mount** — see below |
| several objects | two bins, a baseplate, a lid and a shelf in one design, each its own action, each placed clear of the last |
| tests | **84 native, 29 plugin cases, 42 real-engine multi-object checks**, clippy clean |
| volumes | `volume.rs` computes what every variant should measure from the spec; every measured case agrees below 1e-9 |
| the dialog | **confirmed working** for Bin. The Lid's and the Shelf's have never been opened |
| spec | §7.1–§7.6 all resolved, every one **by measuring real models** |

**Main is two dozen commits ahead of `origin`, and CI last ran 2026-11-27.**
Nothing from 2026-11-28 onwards — the lid, the drawer fit, the shelf — has been
through the workflow. Pushing is a decision
nobody has taken yet; `cargo fmt --check` is CI's first step and the tree is
clean on it now.

---

## Next, in order

The phases in [PLAN.md](PLAN.md) are numbered by **difficulty**. This is the
working order, changed 2026-11-29 at Stuart's direction — *usable first,
complete later*. Nothing in Phase 6 depends on Phase 3, 4 or 5.

### 1. Phase 6c — the seats ← **blocked, and it is the only shelf work left**

The shelf is built (0.5.0): deck, back plate, brace. The design it came from:

```sh
xdg-open docs/shelf-design.html
```

| Piece | State |
|---|---|
| deck (baseplate pockets) | **built** — it *is* the baseplate, pinned by `the_deck_is_a_baseplate` |
| back plate | **built**, 5.4 thick by default, which is the measured seat depth |
| brace (45° ribs, suppressible) | **built**, one per cell boundary, off by default |
| **seat positions** | **BLOCKED** — set by the board's hole pitch, which nobody here has measured |

**The seat itself is measured** (2026-11-29), and now lives in
`spec/MOUNTS.md` rather than only in the design sketch: 20 × 20 at 45°, 5.400
deep, 2.400 ledge, Ø5.2 front bore, 2367.02 mm³ against the STEP's 2367.15.

What the seat work will need beyond the four board numbers:

- **`mount.rs`**, which still does not exist, deliberately: an abstraction
  written against zero implementations is a guess. It goes in with the first
  seat, which is the first thing that can check its shape.
- **Registration.** The board's pitch and 42 mm are not commensurate, so the
  shelf has to choose a phase and expose the slack. Reuse the baseplate's
  `fit_x`/`fit_y` idea rather than inventing a second mechanism.
- A **minimum-thickness guard**: `back` is a parameter, so a seat can be asked
  for on a plate too thin to hold one. That refusal belongs in
  `Shelf::validate`, next to the brace's two.

### 2. Phase 4 — the UX layer ← **the next thing that can actually be done**

Makes it pleasant rather than possible. Pictures per dropdown option,
`plugin.preview` fast path, `storage@0.1` to reopen a populated dialog.

One cheap win first: **the two dropdowns use a bare `enum`, so the options show
as their raw values** (`flat`, `stacking`). A `oneOf` with per-option titles
would read better and was deliberately not used — nothing here can confirm the
renderer tolerates extra keys inside an option, and being wrong **blanks the
whole dialog**. Read `crates/ui-egui/src/plugin_menu.rs`'s `choices()` first.
Do not infer it; that mistake cost three releases.

### 3. Phase 3 variants, Phase 5 layouts

Completeness: magnets, screws, weighted, skeletonised, non-rectangular.
Stuart: *"I don't often use the screw mounts and the magnetic features, so
those would be added in for completeness sake."*

**Phase 3's magnet baseplate is blocked** on `spec/DIMENSIONS.md` §7b — see
below. Its one ready item, drawer-fit sizing, shipped in 0.4.1.

---

## Open questions

**Nothing in this repo tests what a person sees.** The dialog was dead in every
version while every automated check passed, because they all pass parameters
directly and never open one. The `manifest` module in `lib.rs` ports the
renderer's own rules — it has now caught four distinct faults — but the general
problem stands. **One screenshot is the whole of this project's evidence about
its own user interface.**

Still unseen by anyone: **the Lid and Shelf dialogs**, **Run actually building
from a dialog**, and **the progress bar**. The progress calls provably reach the host
and do not trap, but `plugin test` surfaces `log` and not progress.

**§7b — magnet baseplates: two generators, two constructions.**
gridfinitygenerator gives 4.65 on a flat 3.000 block; kennetek gives 5.600 with
a cell pocket that is **not** the profile §7.1 settled, which probably means it
is not a plain magnet plate at all. Blocks Phase 3's magnet variant. One
properly-labelled magnet plate closes it.

**The magnet easy-release feature is measured but not decoded.**
`gf-extended-bin-1x1x3-s1x1-069c8.stl` has it and `…-ae59c.stl` does not, so
the pair subtracts to exactly that geometry — the trick that settled the lid.
Deferred to Phase 3 at Stuart's direction.

**gridfinitygenerator.com is the established outlier** (§7.6). Read §5a's
findings as that generator's choices rather than the ecosystem's.

**The Skådis T-clip's licence is still unread** (`reference/skadis/SOURCE.md`),
and Stuart has said to leave it as it stands. The folder is gitignored and the
repo is public, so nothing from it is redistributed. The shelf as shipped
derives **no geometry** from the clip at all: it presents a flat back plate,
and the only number the clip contributes is the 5.4 mm the plate defaults to,
which is a measurement of a dimension rather than any of its geometry.

**Nothing has been printed.** See the top of this file.

---

## Conventions worth not rediscovering

- **Design sketches go in `docs/`, as self-contained HTML you can open off
  disk.** Never publish one to the web. Real `<!doctype>` and
  `<meta charset="utf-8">`, everything inlined.
- **Reference meshes are gitignored and this repo is public.** Each folder
  carries its own rule — `reference/*.stl` does **not** reach into a subfolder,
  which caught the project out once. Create the rule with the folder.
- **Record the generator and version** with any mesh. A measurement whose
  provenance is unknown can only ever be cited as "one implementation".
- **Never swap a shipped single-sourced number for a different single-sourced
  one.** That rule is what stopped §7.6 becoming a half-millimetre
  misalignment in every bin-to-baseplate pairing.
