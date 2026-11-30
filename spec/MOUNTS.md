# Mount systems — spec of record

Filled in at Phase 6 of [../PLAN.md](../PLAN.md), held to the same
source-and-confidence rule as [DIMENSIONS.md](DIMENSIONS.md).

**Status: the shelf is built; the mount is not.** `gridfinity.shelf` (plugin
0.5.0) makes the deck, the back plate and the brace, and presents a flat back
with **no seat geometry at all** — see §What the shelf presents today. The
Skådis T-clip's parameter *vocabulary* is known and every *value* but one is
not; the one that is measured is the seat, below.

## Why this file exists

The shelf is here, and a **variety of connection systems** is coming — Skådis
T-mount clips first. That is a second axis of variation crossing the first
(gridfinity grid × mount backend), so the architecture has to anticipate it
rather than grow a second copy of the grid code. See PLAN.md §5 and Phase 6.

**`mount.rs` does not exist yet, deliberately.** PLAN.md §5 argues for the
boundary before two backends exist; `shelf.rs` needs no backend to build a
shelf with no seats in it, and an abstraction written against zero
implementations is a guess. It goes in with the first seat, which is also the
first time anything can check its shape.

## Backends, in intended order

| # | Backend | Status |
|---|---|---|
| 1 | **IKEA Skådis T-mount clip** | the **seat is measured** (below) and the shelf is built around it; where the seats GO is still pending the board's hole pitch. Parameter names recovered from the supplied Fusion archive, values pending; licence unresolved |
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

## What the shelf presents today

Built 2026-11-30, `gridfinity.shelf`. Three pieces, none of which is a mount:

| Piece | What it is |
|---|---|
| deck | the **baseplate** — same slab at `42n`, same pocket, same 4.65 — so a bin seats on a shelf exactly as it seats on a plate |
| back plate | a plain slab, `shelf_back` thick, `shelf_back_below` + 4.65 + `shelf_back_above` tall |
| brace | one 45° rib per cell boundary under the deck, suppressible from the parameters table |

**The back plate defaults to 5.400 mm thick, and that number is the seat's.**
It is the only place where the shelf's geometry answers to the mount at all:
a plate at least this thick can take a clip seat later without being thickened
first. Nothing the shelf builds today reads it, so a shelf that is not going on
a pegboard can have a thinner one. `shelf_back_above` defaults to 30 for the
same reason — a seat is 28.3 across its diagonal.

What is **not** there, and waits on the board measurements below: the seats
themselves, and therefore any registration of the 42 mm grid against the
board's pitch.

## The clip seat — measured

Measured 2026-11-29 from `Clip Seat.step`, read with

```sh
solidcraft-cli run --in "Clip Seat.step" --out … --quality finest
```

and sectioned. The exported solid comes back at 2367.02 mm³ against the STEP's
2367.15 — faithful to 0.006% — so these are measurements of the author's own
geometry rather than of a tessellation of it.

| Quantity | Value | Conf | How |
|---|---|---|---|
| Seat outline | 20 × 20, at 45° | measured | half-diagonal 14.142 = 10√2, both axes |
| Seat depth | 5.400 | measured | bounding box, exact |
| Ledge depth | 2.400 | measured | the flat plateau in section |
| Front bore | Ø5.2 | measured | wall at x = 2.600 |
| Seat volume | 2367.02 mm³ | measured | against 2367.15 from the STEP |
| Faces | 20 | measured | 1 cone, 5 cylinders, 6 planes, 8 other |

This is the whole of what the shelf takes from the clip, and it is why
`spec::default::SHELF_BACK` is 5.4 rather than a round number.

## Skådis — the T-clip, as far as it is known

The reference CAD is in `reference/skadis/` (gitignored — this repo is public
and the model's licence is **not yet resolved**). It arrived as an unpacked
Fusion 360 archive: ShapeManager `.smb` solids SolidCraft cannot read, with no
STEP or STL. Full provenance and what was recovered from it:
[`reference/skadis/SOURCE.md`](../reference/skadis/SOURCE.md).

### The mechanism

A **twist lock**, not a simple push-fit. A shaft passes through one of the
pegboard's oblong slots; an end peg rotates behind the board to lock; the
attached part is clamped against the front face.

### The design's own parameters — recovered, names only

| Parameter | Governs | Value |
|---|---|---|
| `SkadisBoardThickness` | the board the shaft passes through | **unknown** |
| `PaintedSkadisThickness` | painted boards are thicker | **unknown** |
| `UnpaintedSkadisThickness` | bare hardboard | **unknown** |
| `ClipLengthTolerance` | clamping slack; "how *tight* the clip fastens together" | **unknown** |
| `ResultingClipLength` | derived: `SkadisBoardThickness + ClipLengthTolerance` | derived |
| `TwistLimitAngle` | rotation before the lock stops | **unknown** |
| `AttachmentSlotAngle` | the slot in the attached part | **unknown** |
| `AttachmentSlotTolerance` | fit of that slot | **unknown** |
| `EndPegTolerance` | fit of the peg behind the board | **unknown** |
| `PartMinimumThickness` | minimum thickness of the part being attached | **unknown** |

**Every value is unknown.** The names came from a contiguous name table in the
Fusion stream; the numbers are binary doubles stored elsewhere and cannot be
paired with them soundly. Guessing a fit tolerance is worse than having none, so
nothing numeric has been written here.

**How the column gets filled: measure, don't transcribe.** STEP files are
downloadable from the model page; SolidCraft reads STEP directly, so each
quantity above is measured on the actual geometry:

```sh
solidcraft-cli eval --in reference/skadis/t-clip.step --json-out /tmp/clip.json
```

The one thing STEP cannot carry is the author's split between a nominal and its
tolerance — `ResultingClipLength = SkadisBoardThickness + ClipLengthTolerance`
is a single measurable length in the solid. The **pegboard measurement recovers
the split**: real board thickness subtracted from the STEP-measured clip length
*is* `ClipLengthTolerance`, and the same subtraction against the measured slot
gives `EndPegTolerance` and `AttachmentSlotTolerance`. Neither source alone
reconstructs the table; together they do.

### What this already settles

The names `PartMinimumThickness`, `AttachmentSlotAngle` and
`AttachmentSlotTolerance` describe **an interface to a part the clip is not part
of**. The attached part only has to present a slot of the right angle and
tolerance and be at least `PartMinimumThickness` thick.

So the **Skådis backend does not model the clip.** It emits an attachment slot
and guarantees a minimum thickness around it; the clip is a separately printed
part, as its author designed it. Two consequences:

- The backend's interface is small — three numbers and a slot profile — which is
  a good sign for the `mount.rs` abstraction generally.
- PLAN.md Phase 6d's question (can a flexing T-clip print in the shelf's
  orientation?) **does not arise**. The clip is already separate.

### Still to measure, independently

The archive carries the author's "Dummy Skådis Board", which is the author's
idea of the board, not a board. Measure a real one with calipers:

| Quantity | Value | Conf | Source |
|---|---|---|---|
| Slot pitch, horizontal | — | — | — |
| Slot pitch, vertical | — | — | — |
| Slot length and width | — | — | — |
| Row stagger / phase | — | — | — |
| Board thickness, painted and unpainted | — | — | — |

Where the measurement and the archive disagree, that difference **is** the fit
allowance, and it belongs in a parameter rather than a constant. Record which of
the two each number came from.

### Registration — the real design problem

The Skådis slot pitch and gridfinity's 42 mm are **not commensurate**. A shelf
has to choose a phase against the board and expose the leftover slack. Do not
invent a second mechanism for this: the baseplate's drawer-fit parameters
(`distance_x`/`distance_y` with `fit_x`/`fit_y`, PLAN.md Phase 3) already solve
exactly this shape of problem, and reusing them keeps one idea in the codebase
instead of two.
