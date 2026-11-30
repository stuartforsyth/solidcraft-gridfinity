# gridfinity 0.6.0

**[⬇ gridfinity-0.6.0.zip](https://github.com/stuartforsyth/solidcraft-gridfinity/raw/main/releases/0.6.0/gridfinity-0.6.0.zip)**
· `sha256 48934ec42b741aba46695ab48bd6fdd81400bff414eec39814709c6e4e510ab4`

First public build. Released 2026-12-01 by Stuart Forsyth, MIT.

## What it makes

Four entries, each its own menu item and its own dialog, and **one design can
hold all four** — a bin, the baseplate it sits in, a lid for it and a shelf to
hang them on, each placed clear of the last and each editable on its own.

| Entry | What |
|---|---|
| **Bin** | 1–16 × 1–16 cells, 2–30 units tall. Compartments, scoop, label shelf; base holes none / magnet / screw / printable slit; stacking lip none / stacking / thin |
| **Baseplate** | Sized by cell count, **or fitted to a drawer** — give it a drawer's width and depth in mm and it takes the largest whole number of cells that fits |
| **Lid** | Flat, or with a stacking socket another bin seats on exactly as it would on a baseplate |
| **Shelf** | A deck that *is* a baseplate, a back plate, an optional brace of 45° ribs, and **IKEA Skådis T-clip seats** — one near each end, a whole multiple of the board's hole pitch apart |

## The point of it

**The dialog seeds the model; the parameters table edits it.** Every dimension
is emitted as a SolidCraft parameter and every feature field is an expression
over them, so after the dialog closes you can change `bin_grid_x` from 2 to 5
in the parameters table and the bin grows — feet, magnet holes, dividers and
all. Options are switchable the same way, after the fact. The feature count
does not grow with the grid (~20 features whatever the size), so there is no
cell cap and live Preview keeps working.

Most generators hand you a finished mesh: to change the grid you start again.

## Requirements

- **SolidCraft 0.51.1 or newer.** Declared as `min_host_version`, so an older
  build refuses the plugin and says which version it needs.
- Nothing else. No per-platform download: the component imports nothing from
  the operating system, so one zip serves Linux, macOS and Windows.

Built against the `craft:plugin@0.2.0` WIT of SolidCraft 0.51.1 (commit
`6ee89ced`). Verified on **0.51.1** and on **0.53.0** — `plugin check` clean and
all 31 test cases passing on both.

## How it was checked

- **31 host test cases**, each asserting the built body's measured volume
  against a volume computed independently from the spec. Both have to be right
  to agree.
- **Parametric sweeps** (`scripts/sweep.py`) drive a generated design across
  1×1 → 6×6 and 2–12 units tall, re-measuring after every parameter change.
- **A several-objects design** (`scripts/multi.py`) builds all four entries
  into one file and checks none of their names, parameters or configuration
  rules collide.
- **93 native unit tests**, including a guard that the dialog only uses schema
  keywords SolidCraft's renderer can actually draw.

## What is *not* checked

**Nothing this plugin makes has ever been printed.** Every number is verified
against arithmetic and against independently measured reference models, and
none of that proves a bin drops into a baseplate, a lid plugs into a bin, or a
Skådis clip twists into a shelf's seat.

Two specific things to be sceptical of:

1. **The shelf's clip spacing rests on a 40 mm Skådis hole pitch that nobody
   has measured with calipers.** Every seat spacing is a whole multiple of it,
   so if it is wrong, every shelf is wrong the same way. One parameter
   (`shelf_mount_hole`) corrects them all.
2. **The clip slot is straight at 5.2 mm** where the reference clip's own slot
   opens from 5.2 at the wall face to 5.8 at the ledge. If a clip will not
   twist in, that simplification is the first suspect.

Fits that *are* claimed from measurement: 0.4 mm between the clip foot
(4.8 × 14.8) and the seat slot (5.2 × 15.2), and 0.25 mm of lid plug clearance.
Both are adjustable parameters.

Please [report what did not fit](https://github.com/stuartforsyth/solidcraft-gridfinity/issues),
with your SolidCraft version, your platform, and what you printed it on.
