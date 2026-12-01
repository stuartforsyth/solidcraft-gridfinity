# gridfinity 0.8.0

**[⬇ gridfinity-0.8.0.zip](https://github.com/stuartforsyth/solidcraft-gridfinity/raw/main/releases/0.8.0/gridfinity-0.8.0.zip)**

Released 2026-12-01 by Stuart Forsyth, MIT. Needs SolidCraft 0.51.1 or newer.

**Supersedes 0.7.0, which got the brace wrong. Do not print a 0.7.0 brace.**

## What 0.7.0 got wrong

0.7.0 made the brace reach the middle of the last row — right — but kept it a
**right triangle standing on the plate**. That shape forces the rib to reach
out exactly as far as it reaches down, so the plate had to grow to carry it.
A 4-cell-deep braced shelf came out 186 mm tall. A 6×6 came out **269.9 mm
tall and 881 cm³**, which is not a shelf brace, it is a buttress.

## The shape it should have been

The rib drops to the bottom of the plate, runs **flat** out along the deck,
then ramps up at 45° to meet the deck near the far end:

```
   |\______________________
   |                       \      <- 45° ramp: the only overhang
   |________________________\
   ^ plate              ^ reaches the middle of the last row
```

**Only the ramp needs to be 45°, because only the ramp is an overhang.** The
flat run underneath isn't one at all, so it prints no worse — and it holds the
deck just as far out with none of the height.

| | 0.7.0 | 0.8.0 |
|---|---|---|
| 1-deep braced, height | 59.9 mm | **54.65 mm** |
| 4-deep braced, height | 185.9 mm | **54.65 mm** |
| 6×6 braced, height | 269.9 mm | **54.65 mm** |
| 6×6 braced, material | 881 cm³ | **199 cm³** |

A braced shelf is now exactly as tall as an unbraced one. The reach still
follows the grid — 25.25 one row deep, 151.25 four rows deep — and the plate is
back to being exactly the depth you asked for.

## In the dialog

**Rib depth** (was "Rib reach") is how far each rib hangs below the deck, which
is also how long its 45° ramp is. Leave it at **0** and it uses the whole plate
below the deck. How far the rib reaches out is worked out from the grid and is
not a field.

## If you already have a shelf

A shelf that already exists keeps the parameters its dialog gave it — a new
plugin version doesn't reach back into it. To get the new brace, make a new
shelf. A 0.6.x shelf can be improved in place by raising `shelf_gusset_leg`
and `shelf_back_below` by hand, but it won't gain the flat bottom: that is a
different profile, not a different number.

## How it was checked

The plugin's volume model, an independent Python model, and the kernel's own
measurement agree to **1e-9** on every case. 31 plugin test cases, a 27-case
parametric sweep in which every braced shelf is now the same height as its
unbraced twin, the several-objects guard, and 97 unit tests — including the one
that would have caught this had it existed: *the brace must not make the shelf
taller*.

## Update, after this release was cut: it has been printed

**A 0.8.0 shelf has been printed and tested, and it works.** That covers the
0.6.1 clip ledge and this release's brace together, since a 0.8.0 shelf
carries both. It is the first time anything this plugin makes has been
confirmed by a physical part rather than by arithmetic.

What is still unprinted: a bin, a baseplate or a lid on their own. The board's
40 mm hole pitch is still a stated figure; its thickness is measured at 5.0.

Please [report what did not fit](https://github.com/stuartforsyth/solidcraft-gridfinity/issues),
with your SolidCraft version, your platform, and what you printed it on.
