# gridfinity 0.8.1

**[⬇ gridfinity-0.8.1.zip](https://github.com/stuartforsyth/solidcraft-gridfinity/raw/main/releases/0.8.1/gridfinity-0.8.1.zip)**

Released 2026-12-01 by Stuart Forsyth, MIT. Needs SolidCraft 0.51.1 or newer.

**No geometry changed from 0.8.0** — the same shelf, bin, baseplate and lid.
What changed is that the credit the Skådis clip's author is owed now ships with
the plugin, and that this is the first release confirmed by a printed part.

## Printed and tested

A shelf off this plugin has been **printed, fitted with an IKEA Skådis T-clip
and used**. The clip twists into its seat, a bin clears the clip, and the brace
holds the deck.

That matters more than it sounds. Every dimension in this project was verified
against arithmetic and against independently measured reference models — and
none of that proves one part fits another. Three prints got here, and the first
two each found a real fault the model could not have caught: a seated clip
standing 3.75 mm proud of the plate so a bin could not reach the back of the
deck, and a brace of the wrong shape. Both are fixed in what you are
downloading.

A bin, baseplate or lid has still never been printed **on its own** — only the
shelf that carries them.

## Credit where it is due

The shelf's clip seat is measured off the
**[Skådis T-Clip System](https://www.printables.com/model/256896-skadis-t-clip-system)**
on Printables, by its author, licensed
**[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)**.

The clip itself is their design and is printed from their model — this plugin
only cuts the seat it twists into, and redistributes nothing of theirs. CC BY
asks for attribution, not for your work to change licence, so this plugin
remains MIT.

**If you publish a shelf made with this plugin, it carries that seat.** Please
pass the credit on.

## What is still not checked

The board's **40 mm hole pitch** is a stated figure rather than a measured one.
Every seat spacing is a whole multiple of it, so if it is wrong every shelf is
wrong the same way — and `shelf_mount_hole` corrects them all at once. The
board's thickness is measured, at 5.0.

Please [report what did not fit](https://github.com/stuartforsyth/solidcraft-gridfinity/issues),
with your SolidCraft version, your platform, and what you printed it on.
