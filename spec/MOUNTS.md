# Mount systems — spec of record

**Empty. Nothing measured yet.** Filled in at Phase 6 of
[../PLAN.md](../PLAN.md), held to the same source-and-confidence rule as
[DIMENSIONS.md](DIMENSIONS.md).

## Why this file exists now

Shelves are coming, with a **variety of connection systems** — Skådis T-mount
clips first. That is a second axis of variation crossing the first (gridfinity
grid × mount backend), so the architecture has to anticipate it rather than
grow a second copy of the grid code. See PLAN.md §5 (`mount.rs`) and Phase 6.

## Backends, in intended order

| # | Backend | Status |
|---|---|---|
| 1 | **IKEA Skådis T-mount clip** | not started — reference: [Printables #256896](https://www.printables.com/model/256896-skadis-t-clip-system/collections) |
| 2 | French cleat | idea only |
| 3 | Generic pegboard (1 in / 25 mm) | idea only |
| 4 | Screw-to-wall / keyhole | idea only |
| 5 | Magnetic | idea only |

## What each backend must supply

The point of the abstraction: a mount backend answers a fixed set of questions,
and the shelf builder knows nothing else about it.

- the **attachment footprint** — what area of the shelf's back the mount needs
- the **pitch and phase** the mount repeats at, and how a gridfinity 42 mm grid
  is to be registered against it (they will not be commensurate)
- the **geometry** to add, as a command sequence over parameters, like any other
  part family
- its **print orientation** constraint (SOLIDCRAFT.md §11: a clip that flexes
  must bend along the extrusions, never across layers — this is load-bearing for
  a T-clip and may force the clip to be a separate printed part)
- its **engagement tolerances**, as parameters, because they are printer- and
  filament-dependent

## Skådis — where the numbers will come from

Two independent routes, and we want both, kept apart:

1. **The T-clip system's own CAD.** The Printables model ships Fusion files.
   Export them to **STEP** from Fusion and drop them in `reference/skadis/` —
   SolidCraft reads STEP (`file.insert_step`), so the clip can be opened and
   `measure`d directly rather than transcribed. A `.f3d` on its own is no use to
   us; it has to be STEP (or at worst a dimensioned drawing). This gives the
   **clip** geometry exactly as its author intended.
2. **The pegboard itself.** Measure the real Skådis with calipers. This gives
   the **board**, and it is the only thing that tells us whether the author's
   clearances suit our printer and filament.

Where they disagree, that difference *is* the fit allowance, and it belongs in a
parameter. Keep what came from the STEP separate from what you measured.

| Quantity | Value | Conf | Source |
|---|---|---|---|
| Peg hole pitch, horizontal | — | — | — |
| Peg hole pitch, vertical | — | — | — |
| Hole shape and size | — | — | — |
| Row stagger / phase | — | — | — |
| Panel thickness | — | — | — |
| T-clip engagement depth and width | — | — | — (from STEP) |
| Insertion / retention clearance | — | — | — |

Open the Printables model in a browser and **read its licence before deriving
anything from its files** — a non-commercial or no-derivatives licence changes
what this repo may ship, and that has to be settled before Phase 6 starts, not
after. Record here what the STEP says, what you measured, and which of the two
each number came from.
