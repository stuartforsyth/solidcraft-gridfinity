# gridfinity 0.6.1

**[⬇ gridfinity-0.6.1.zip](https://github.com/stuartforsyth/solidcraft-gridfinity/raw/main/releases/0.6.1/gridfinity-0.6.1.zip)**
· `sha256 769d06c24d5d4c7182795a353b05a6bdbf9b97d4f84fb06070198b3c1af1b353`

Released 2026-12-01 by Stuart Forsyth, MIT. Needs SolidCraft 0.51.1 or newer.

**The first fix that came from printing one.** If you are hanging shelves on a
Skådis board, take this over 0.6.0.

## What was wrong

A shelf was printed and a clip put into its seat. The seat is right — the clip
goes in and twists, so the mount's one measured fit (0.4 mm between the clip's
4.8 × 14.8 foot and the seat's 5.2 × 15.2 slot) is real.

But **a seated clip stands proud of the back plate's front face**, and a bin
pushed to the back of the deck fouls it. On a 5.4 mm plate and a 5 mm board
the clip stands **3.75 mm** out.

The cause was a wrong inference rather than a wrong measurement. `back`
defaulted to 5.400 because that is the depth of the clip author's *seat void* —
but the author's own parameter list has `PartMinimumThickness`, meaning the
attached part is supposed to be **thicker** than the void it carries. The
clip's tail had nowhere to go but forward.

## What changed

The deck's **cells** now start a little further out from the wall, leaving a
plain flat ledge for the clip to stand over:

```
  wall
  |####|  back plate, 5.4, unchanged
  |####|=============================
  |####| ledge |   cell   |   cell   |
  |####|=============================
   ^ clip stands over the ledge
        |<--->| 4.25 by default
```

The deck slab still begins at the plate's front face, so nothing about how it
joins changed, and the cells themselves are untouched — a bin drops into a
shelf exactly as it drops into a baseplate, as before. A 1-cell-deep shelf is
now 51.65 mm from the wall instead of 47.4.

Three new parameters, all editable afterwards:

| Parameter | Default | What |
|---|---|---|
| `shelf_mount_board_t` | 5.0 | **Your pegboard's thickness.** Stated, not measured — measure yours and every shelf in the design follows |
| `shelf_mount_gap` | 0.5 | Clearance between a seated clip and the nearest bin |
| `shelf_deck_set` | 4.25 | The ledge itself, derived: `max(0, proud + gap)` |

Two things worth knowing:

- **The ledge applies whether or not the mount is on.** A dimension here cannot
  follow a tickbox — only whole features can be suppressed — so a shelf that is
  not going on a pegboard wants `shelf_deck_set` set to 0 by hand.
- **A thicker plate is now a real alternative.** The clip comes flush at
  `shelf_back` 9.15 and the ledge reaches 0 at 9.65, so raising the plate makes
  the ledge disappear by itself.

## How it was checked

The volume model in `volume.rs`, an independent Python model in `sweep.py` and
the kernel's own measurement all agree to **1e-9** on every case — three
implementations of the same arithmetic, which is the only way this project
accepts a number.

31 plugin test cases, a 27-case parametric shelf sweep (1×1 through 6×6, braced
and bare, mount on and off), the several-objects guard, and 95 unit tests. Two
of those are new and specific to this fix: the ledge is exactly
`span_x · set · plate_h` with the deck's rounded corners cancelling out, and a
plate thick enough to swallow the clip produces no ledge at all.

## What is still not checked

**The 0.6.1 fix has not itself been printed.** Nor has any bin, baseplate or
lid. And both figures about the pegboard are still **stated rather than
measured** — its 40 mm hole pitch and its 5 mm thickness. The thickness now
matters as much as the pitch, because it sets how wide the ledge has to be;
both are single parameters that correct every shelf at once.

### Update, after this release was cut

**The board's thickness was measured at 5.0** and matches the nominal this
release shipped with, so the 4.25 mm ledge above is right for a standard
Skådis and **0.6.1 needs no reissue**. The 40 mm hole pitch is still a stated
figure, and it is the one that decides whether a shelf hangs at all.

Please [report what did not fit](https://github.com/stuartforsyth/solidcraft-gridfinity/issues),
with your SolidCraft version, your platform, and what you printed it on.
