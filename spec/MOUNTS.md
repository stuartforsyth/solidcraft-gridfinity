# Mount systems — spec of record

Filled in at Phase 6 of [../PLAN.md](../PLAN.md), held to the same
source-and-confidence rule as [DIMENSIONS.md](DIMENSIONS.md).

**Status: the shelf and its Skådis mount are both built.** `gridfinity.shelf`
(plugin 0.6.0) makes the deck, the back plate, the brace, and **seats for
Skådis T-clips** — two of them, one near each end, a whole multiple of the
board's hole pitch apart. Every dimension of the seat is measured off
`reference/t-clip/`; the one number that is *not* measured here is the board's
own 40 mm hole pitch, which is Stuart's figure and still wants calipers.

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

Built 2026-12-01, `gridfinity.shelf`. Four pieces, and the mount is two cuts:

| Piece | What it is |
|---|---|
| deck | the **baseplate** — same slab at `42n`, same pocket, same 4.65 — so a bin seats on a shelf exactly as it seats on a plate |
| back plate | a plain slab, `shelf_back` thick (5.4 by default, which is the seat's depth), `shelf_back_below` + 4.65 + `shelf_back_above` tall |
| brace | one 45° rib per cell boundary under the deck, suppressible from the parameters table |
| **clip seats** | a through-slot and a conical recess, cut into the back plate, one near each end |
| **clip ledge** | a plain strip of deck between the plate and the first cell, so a bin clears a seated clip — `deck_set`, 4.25 by default. Found by printing one |

### Where the seats go, which is the whole of the registration problem

**Two clips that are not a whole number of board holes apart cannot both reach
a hole**, and a shelf whose seats are wrong does not hang. So:

- `shelf_mount_px`, the seat spacing, is **always a whole multiple of
  `shelf_mount_hole`** — the largest that fits: `floor((span_x − 28.284)/40)*40`;
- `shelf_mount_n` is **2** whenever one whole pitch fits, and 1 otherwise;
- the pair is centred on the plate, and `shelf_mount_z` centres them in the
  plate above the deck — which is where the reference puts them.

A 1×5 shelf (210 wide) therefore gets two seats **160 mm apart**, 80 either
side of the centre. That is Stuart's own correction to the reference he built
by hand, which has three seats 68.28 apart: 40 mm of *plate* between the
circles rather than 40 mm centre to centre. 68.28 is not a multiple of 40, so
at most one of those three clips could have engaged.

### Printed, 2026-12-01 — and it found a real interference

**A shelf was printed and a clip put in it.** The seat fits: the clip goes in
and twists. What the print found is something no amount of arithmetic here
would have: **a seated clip stands proud of the plate's front face, and a bin
pushed to the back of the deck fouls it.**

The cause is a wrong inference, not a wrong measurement. `back` defaults to
5.400 because that is the depth of the author's **seat void**. But the author's
own parameter list has `PartMinimumThickness` — the attached part has to be
*thicker* than the void it carries. We took the void's depth for the part's
thickness, and the clip's tail had nowhere to go but forward.

How far forward is arithmetic over two measured numbers and one stated one:

| Quantity | Value | Conf | How |
|---|---|---|---|
| Clip reach past its locking face | **14.15** | measured | the STEP spans Y −8.9 … +10.15 and the head's front face is −4 |
| Board thickness | **5.0** | measured | Stuart's board, 2026-12-01, in answer to a request for calipers. The nominal and the measurement agree, so the geometry shipped in 0.6.1 was already right |
| **Proud of a 5.4 plate** | **3.75** | derived | `14.15 − board − back` |

The plate's rear face lies on the board's **front** face, so a thicker board
swallows more of the clip and a thicker plate buries more of it. The clip comes
flush at `back` = 9.15 and is clear of a bin by the gap at 9.65.

**The 5.0 was confirmed on a real board on 2026-12-01**, so `deck_set` = 4.25
is right for that board rather than merely plausible. It is still a *default*
for anyone else: boards vary, and `shelf_mount_board_t` is the one parameter
that moves every shelf in a design if theirs does.

**The fix is a ledge, not a thicker plate.** The deck slab still begins at the
plate's front face — the knife-edge join is untouched — but its first pocket is
set `deck_set` further out, leaving a plain flat strip for the clip to stand
over:

```
  wall
  |####|  back plate, 5.4, unchanged
  |####|=============================
  |####| ledge |   cell   |   cell   |
  |####|=============================
   ^ clip stands over the ledge
        |<--->| deck_set = max(0, proud + gap) = 4.25
```

`deck_set` is **applied whether or not the mount is on**, because a dimension
here cannot follow a toggle (`drive_parameter` does not fire on
`parameters.change`, CLAUDE.md), so a shelf that is not going on a pegboard
sets it to 0 by hand. Thickening `back` past 9.65 takes it to 0 by itself.

**The hole pitch is the last stated figure.** The board's thickness is now
measured; its 40 mm hole spacing is not, and a shelf whose seats are a wrong
multiple apart does not hang at all.

## The clip's licence — CC BY 4.0, resolved

The **Skådis T-Clip System**,
[Printables #256896](https://www.printables.com/model/256896-skadis-t-clip-system),
is licensed **CC BY 4.0**: attribution required, remix allowed, commercial use
allowed, no share-alike. Read off the model page 2026-12-01, closing what had
been this project's last blocking licence question.

Everything below is **measured off that work**, so the credit travels with the
plugin — the repo README ships inside the zip, and the shelf's `mount` field
says so in the dialog. No file of the author's is redistributed here. CC BY
imposes no share-alike, so the plugin itself stays MIT.

## The clip, measured

`reference/t-clip/T-Clip for Painted Skadis.step`, read with
`solidcraft-cli eval` and sectioned at `--quality finest`, 2026-12-01. One
closed solid, 1180.268 mm³, 68 faces. Its long axis is Y below.

| Part | Y | Section | What it does |
|---|---|---|---|
| head | −8.9 … −4 | up to **28.284** across | goes behind the board and twists to lock |
| shaft | −2 … +5 | **4.8 × 5.0** | passes through the board's slot |
| foot | +6 … +9 | **4.8 × 14.8** | sits in the attached part's seat — *this* is what the shelf must accept |
| tip | +9 … +10.15 | 4.1 × 14.1 tapering to 1.9 × 11.9 | lead-in |

28.284 is **20√2**: the head is a 20 mm bar, and 28.284 is the circle it
sweeps as it twists. That is why the seat's outline is a circle of exactly
that diameter.

## The seat, measured

`reference/t-clip/Clip Seat.step` — the clip author's own void for the
attached part. 2367.15 mm³, 20 faces (1 cone, 5 cylinders, 6 planes, 8 other),
5.400 deep.

**Correction to the 2026-11-29 entry.** That recorded the outline as "20 × 20
at 45°, half-diagonal 14.142", which was inferred from the bounding box. Read
properly, the boundary loop is a **circle of radius 14.142** — every point of
it is at that radius, and a rotated square's edge midpoints would be at 10.
The 20 is real, but it is the clip head's length, not a square's side.

| Quantity | Value | Conf | How |
|---|---|---|---|
| Outline | **Ø28.284** = 20√2 | measured | the boundary loop's radius, constant to 1e-4 |
| Depth | 5.400 | measured | bounding box, exact |
| Slot at the wall face | **5.2 × 15.2**, semicircular ends | measured | the face's inner loop: radius 2.600 … 7.600 |
| Ledge | **2.400** from the wall face | measured | the flat plateau in section |
| Recess cone | r **7.70** at the ledge → **11.15** at the far face | measured | the two loops, 3.0 mm apart |
| Cone half-angle | 48.991° | derived | `atan((11.15 − 7.7)/3)` |
| Volume | 2367.15 mm³ | measured | against 2367.02 from the finest mesh — 0.006% |

The slot is the clip's foot plus **0.4 mm** in both directions (4.8 → 5.2,
14.8 → 15.2). That is the one fit allowance in the mount, and it is a
measurement rather than a guess.

### What the plugin actually cuts, and what it leaves out

The author's seat solid is a hollow twist envelope whose outer wall is the full
Ø28.284 cylinder. **The reference shelf does not have that cylinder cut into
it** — measured: its plate is full thickness at 13 mm from the seat's centre.
What the reference *does* have, and what `shelf.rs` therefore emits, is the
pair of cuts the clip actually needs:

1. a **through-slot**, 5.2 × 15.2 with semicircular ends, for the foot;
2. a **conical recess** from the plate's outer face down to the ledge, 7.70 at
   the bottom and 11.15 at the face, for the foot to twist in.

Checked by arithmetic against the reference mesh: those two come to
**1022.33 mm³** a seat, against the 1020.1 the mesh measures — 0.2%, which is
the tessellation of a cone, and in the direction tessellation always errs.

Two simplifications are deliberate and recorded here rather than buried:

- the author's slot **drafts** from 5.2 at the wall face to 5.8 at the ledge;
  ours is straight at 5.2, the tighter figure, which is the one the foot's
  4.8 has to pass;
- the ledge's inner boundary follows the drafted slot in the author's part;
  ours is the straight slot.

Neither has been tested against a real clip. **Print one and try it** before
trusting either.

## Skådis — the T-clip, as far as it is known## Skådis — the T-clip, as far as it is known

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
| Board thickness | **5.0** | measured | Stuart's board, 2026-12-01. Sets how far a seated clip stands proud, and so the deck's ledge |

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
