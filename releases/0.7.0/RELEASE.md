> # ⚠️ Superseded by [0.8.0](../0.8.0/RELEASE.md) — do not use this brace
>
> The brace below is a right triangle standing on the plate, which forces the
> rib to reach out only as far as it reaches down. The plate therefore had to
> grow with it, and a 6×6 braced shelf came out **269.9 mm tall**. 0.8.0 gives
> the rib a flat bottom and a 45° ramp, which reaches just as far at the
> plate's own depth — every braced shelf is the same height as an unbraced one.

# gridfinity 0.7.0

**[⬇ gridfinity-0.7.0.zip](https://github.com/stuartforsyth/solidcraft-gridfinity/raw/main/releases/0.7.0/gridfinity-0.7.0.zip)**

Released 2026-12-01 by Stuart Forsyth, MIT. Needs SolidCraft 0.51.1 or newer.

**The shelf's brace now follows the grid.** If you brace your shelves, this
changes their shape — read the table below before printing.

## The brace reaches the middle of the last row

It used to reach a flat 20 mm whatever the shelf's depth: a real brace on a
1-cell shelf, a decoration on a 4-cell one. Now it reaches the middle of the
last row, which is the honest compromise — a rib stopping short of the last
row leaves the part of the deck that bends most unheld, and one running the
full depth props the far edge, where there is least load.

**The plate grows down to meet it, and that is not optional.** The rib is a
45° triangle, which is what lets it print without support, so it reaches out
exactly as far as it reaches down. A rib hanging past the bottom of the plate
has nothing to land on.

| Shelf depth | Rib reach | Plate below the deck | Shelf height |
|---|---|---|---|
| 1 cell | 25.25 | 25.25 | 59.9 |
| 2 cells | 67.25 | 67.25 | 101.9 |
| 3 cells | 109.25 | 109.25 | 143.9 |
| 4 cells | 151.25 | 151.25 | 185.9 |

So a braced 4-cell-deep shelf is a **186 mm tall** object with 151 mm of plate
hanging below the deck. That is what a 45° brace on a 172 mm cantilever costs.
If you would rather it did not, put a number in **Rib reach** and the plate is
left exactly as you asked — the old behaviour, on request.

Unbraced shelves are unchanged.

## In the dialog

**Rib reach now defaults to 0, meaning "work it out"** — the same convention
the baseplate's drawer-fit fields use. 0 was never a legal reach, so nothing
that worked before stops working: an explicit length still behaves exactly as
it did, and is still refused if it overhangs the plate or the deck.

## Tick the brace on afterwards and the plate still follows

The parameters table drives this as well as the dialog does. `shelf_gusset` is
a plain 0 or 1, and the plate's drop is an expression over it, so switching
the brace on in an existing design grows the plate to carry it — no need to
rebuild the shelf from its dialog. Changing `shelf_grid_y` moves the rib and
the plate together, the same way.

## How it was checked

The volume model in the plugin, an independent Python model, and the kernel's
own measurement all agree to **1e-9** on every case. 31 plugin test cases, a
27-case parametric sweep (1×1 through 6×6, braced and bare, mount on and off,
and the brace toggled on in a design that was seeded without one), the
several-objects guard, and 97 unit tests — three of them new and specific to
this change.

## What is still not checked

**None of this has been printed.** The 0.6.1 clip-ledge fix has not been
printed either. And the board's 40 mm hole pitch is still a stated figure
rather than a measured one — its thickness is now measured at 5.0.

Please [report what did not fit](https://github.com/stuartforsyth/solidcraft-gridfinity/issues),
with your SolidCraft version, your platform, and what you printed it on.
