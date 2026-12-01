# Changelog

Versions are the plugin's, as `plugin.json` reports them. Installing a new one
replaces the old: the content hash changes on every rebuild, so SolidCraft
treats it as a different package.

## 0.8.1 — 2026-12-01

**Attribution, and the first release that has been printed.** No geometry
changed; 0.8.0's model is byte-for-byte the same shelf.

### The Skådis clip is CC BY 4.0, and the credit now ships

The project's last blocking licence question, open since 2026-11-27, is
closed. The **Skådis T-Clip System**
([Printables #256896](https://www.printables.com/model/256896-skadis-t-clip-system))
is **CC BY 4.0**: attribution required, remix allowed, commercial use allowed,
**no share-alike**. So the plugin stays MIT and owes a credit — and a credit
that lives only in a repo nobody reads is not one. It now appears:

- in the **README that ships inside the plugin zip**;
- in the **shelf's `mount` dialog text**, where someone cutting a seat sees it;
- in `spec/MOUNTS.md`, `spec/sources/README.md` and
  `reference/skadis/SOURCE.md`.

A shelf this plugin makes carries that seat, so anyone publishing one is
distributing an adaptation and should pass the credit on. The README says so.

**The author's name is still linked rather than transcribed** — Printables 403s
automated fetching, and CC BY 4.0 §3(a)(2) permits attribution by a link to a
resource carrying the creator information. Naming them directly is better and
is a one-line change when the name is to hand.

`reference/skadis/` and `reference/t-clip/` stay gitignored **by choice now,
not necessity**: redistribution is permitted, there is simply no reason to host
somebody else's files to keep our own measurements honest.

### The other vendored thing

`gridfinity-src/wit/plugin.wit` is SolidCraft's, 438 lines, vendored verbatim
because a component is refused unless built against the host's exact WIT. It is
the **only** vendored third-party file in the repo. SolidCraft is dual
**MIT OR Apache-2.0**; the notice both ask for is in `gridfinity-src/wit/PINNED`.
No third-party CAD has ever been committed, in any revision — checked across
the whole history, not just the working tree.

### Printed and tested

A 0.8.0 shelf has been **printed, fitted with a clip and used**. The clip
twists into its seat, a bin clears the clip, the brace holds the deck. Until
now every number here was verified against arithmetic and against measured
reference models, and none of that proved one part fitted another.

## 0.8.0 — 2026-12-01

**The brace is a flat-bottomed web, not a giant triangle. This supersedes
0.7.0, which got it wrong — do not use 0.7.0's brace.**

### What 0.7.0 got wrong

0.7.0 made the rib reach the middle of the last row, which was right, but kept
it a **right triangle with its vertical leg on the plate**. That shape forces
reach and drop to be equal, so the plate had to grow to carry it: a 4-deep
braced shelf became 186 mm tall, and a 6×6 became **269.9 mm tall and 881 cm³**.
That was accepted as "what a 45° brace costs" when the real answer is that the
shape was wrong.

### The shape

Stuart drew the fix over a screenshot. The rib drops to the plate's bottom,
runs **flat** out along the deck, then ramps up at 45° to meet the deck near
the far end — a trapezoid:

```
   |\___________________
   |                     \        <- 45° ramp, the only overhang
   |______________________\
   ^ plate            ^ reach
```

**Only the ramp has to be 45°, because only the ramp is an overhang.** The flat
run underneath is not an overhang at all, so nothing about printing it is
worse — and it holds the deck just as far out with none of the height.

| | 0.7.0 | 0.8.0 |
|---|---|---|
| 1-deep braced, height | 59.9 | **54.65** |
| 4-deep braced, height | 185.9 | **54.65** |
| 6×6 braced, height | 269.9 | **54.65** |
| 6×6 braced, volume | 881,522 mm³ | **199,416 mm³** |

The reach still follows the grid — the middle of the last row, 25.25 one row
deep and 151.25 four — and the plate is back to being exactly what was asked
for. `back_below` no longer grows, so the `{gusset}*{gusset_reach}` arithmetic
0.7.0 introduced is gone with it. **The finding behind it stands** and is still
recorded in CLAUDE.md: a toggle is a number, and arithmetic over it is not a
configuration rule.

### In the dialog

`gusset_leg` is now the rib's **depth**, which is also its ramp length — the
two are equal at 45°. 0 still means auto: take the whole plate below the deck.
The field is retitled **Rib depth**; how far the rib reaches is worked out from
the grid and is not a dialog field.

### Checked

`volume.rs`, `sweep.py` and the kernel agree to 1e-9 on every case. 31 plugin
cases, shelf sweep **27/27** with every braced case now the same height as its
unbraced twin, `multi.py` green, 97 unit tests. The one that would have caught
this had it existed is now there: *the brace must not make the shelf taller*.

## 0.7.0 — 2026-12-01

**The brace now follows the grid.** It used to reach a flat 20 mm whatever the
shelf's depth, which is a brace on a 1-deep shelf and a decoration on a 4-deep
one.

### The rule: reach the middle of the last row

Stuart's, and it is the right compromise. A rib stopping short of the last row
leaves the part of the deck that bends most unheld; a rib running the full
depth props the far edge, where there is least load.

```
gusset_reach = deck_set + (grid_y - 0.5) * pitch
```

| Depth | Rib reach | Plate below the deck | Shelf height |
|---|---|---|---|
| 1 | 25.25 | 25.25 | 59.9 |
| 2 | 67.25 | 67.25 | 101.9 |
| 3 | 109.25 | 109.25 | 143.9 |
| 4 | 151.25 | 151.25 | 185.9 |

**The plate grows with it, and that is not optional.** The rib is a 45°
triangle — the angle that lets it print without support — so it reaches out
exactly as far as it reaches down, and a rib hanging past the bottom of the
plate has nothing to land on. A deep braced shelf is therefore a tall object.
If that is not wanted, give `gusset_leg` an explicit length and the plate is
left exactly as asked for.

### A toggle is a number, and arithmetic over it is not a configuration rule

`back_below` is emitted as `max(<yours>, {gusset}*{gusset_reach})`. `gusset`
is 0 or 1, so this is an ordinary expression and **recomputes on
`parameters.change`** — tick the brace on in the parameters table long after
the dialog closed and the plate grows to carry it. No `config.rule` can do
that (`drive_parameter` fires only on `config.activate`, which is why this
project bans toggle-driven dimensions), and the ban was always about rules
rather than arithmetic. `scripts/sweep.py` proves it: its braced cases toggle
`gusset` on a design seeded **unbraced**, and the plate follows — 27/27.

### What changed, in the dialog

- **Rib reach now defaults to 0, meaning "work it out"** — the baseplate's
  `fit_x` convention. 0 was never a legal reach, so it was free as a sentinel
  and nothing that used to work stops working.
- An explicit reach is still taken at its word, still refused if it overhangs
  the plate or the deck, and still leaves the plate alone.

### Checked

`volume.rs`, `sweep.py` and the kernel agree to 1e-9 on every case. 31 plugin
cases, shelf sweep **27/27** including the toggle-on-afterwards cases,
`multi.py` green, 97 unit tests — three new: the reach at 1, 2, 3 and 4 deep;
an explicit rib not growing its plate; and the brace adding ribs *and* the
plate they land on rather than ribs alone.

## 0.6.1 — 2026-12-01

**The first fix found by printing one.** A shelf was printed, a clip went into
its seat and twisted — and then a bin would not go to the back of the deck.

### The clip stands proud of the plate, and the bin has nowhere to go

`back` defaulted to **5.400** because that is the depth of the author's *seat
void*. But the author's own parameter list has `PartMinimumThickness`: the
attached part is meant to be **thicker** than the void it carries. Taking the
void's depth for the part's thickness left the clip's tail nowhere to go but
forward, into the space a bin's rear wall occupies.

How far forward is arithmetic over the measurements already here:

- the clip reaches **14.15** past its locking face — `reference/t-clip/`'s STEP
  spans Y −8.9 … +10.15 and `spec/MOUNTS.md` puts the head's front face at −4;
- the plate's rear face lies on the board's **front** face, so
  **`proud = 14.15 − board − back`** — **3.75** on a 5.4 plate and a 5 mm board.

### The fix is a ledge, not a thicker plate

The deck slab still begins at the back plate's front face, so the knife-edge
join `shelf.rs` was built around is untouched. What moves is the **first
pocket**: `deck_set` sets the cells `max(0, proud + gap)` — **4.25** by default
— further out, leaving a plain flat strip the clip stands over.

A thicker plate also works and is now a real option: the clip comes flush at
`back` 9.15 and `deck_set` reaches 0 at 9.65, so the ledge disappears by
itself rather than having to be switched off.

- **`mount_board_t` is the one number to correct**, like `mount_hole`: stated
  at a nominal 5.0 and wanting calipers. Change it and every shelf follows.
- **`deck_set` applies whether or not the mount is on.** A dimension here
  cannot follow a toggle — `drive_parameter` does not fire on
  `parameters.change` — so a shelf not going on a pegboard sets it to 0.
- `mount_clip_fwd`, `mount_board_t`, `mount_gap` and `mount_proud` are declared
  **with the deck**, not with the rest of the mount, because `deck_set` and
  `span_y` are expressions over them and a parameter may only name ones already
  added. The host said so plainly: *unknown parameter `shelf_mount_proud`*.

### Checked three independent ways, as the rules here require

The arithmetic in `volume.rs`, the independent Python model in `sweep.py` and
the kernel's own measurement all agree to **1e-9** on every case. Two new unit
tests: `the_ledge_is_a_plain_strip` (the deck's rounded corners cancel out of
the difference, so the ledge is exactly `span_x·set·plate_h`) and
`a_thick_enough_plate_needs_no_ledge` (flush at 9.15 still owes the gap; zero
only at 9.65). `the_deck_is_a_baseplate` now takes the ledge off first and
still matches a baseplate to the bit.

31 plugin cases, shelf sweep **27/27**, `multi.py` green, `plugin check` clean.
`reference/shelf-3x1.sc` regenerated from this build.

## Unreleased — made downloadable

**0.6.0 is now something a stranger can install.** No geometry changed; what
changed is the distribution.

- **`releases/` is committed to the repo**, zip and all, because most people
  come to download the built plugin rather than build it. `gridfinity/*.wasm`
  and `dist/` are still ignored — those are one laptop's build output, which
  nobody else can download. `releases/README.md` is the landing page and
  `releases/0.6.0/` holds the zip, a `SHA256SUMS` and release notes.
- **`min_host_version: "0.51.1"`** in the manifest. It is enforced: set to
  99.0.0, the host refuses the plugin with *"needs SolidCraft 99.0.0 or newer;
  this version of SolidCraft is 0.53.0"*. Without it, a host too old to serve
  `craft:plugin@0.2.0` fails obscurely instead.
- **`updates: {github: "stuartforsyth/solidcraft-gridfinity"}`**, the manifest's
  built-in update feed. **Unverified**: the asset-naming convention it expects
  is not documented here, and the only way to test it is to publish one release
  and see whether an installed copy is offered the next.
- **The manifest schema is closed**, and its error message enumerates it: `id`,
  `name`, `version`, `min_host_version`, `description`, `capabilities`,
  `optional_capabilities`, `extensions`, `runtime`, `shaders`, `themes`,
  `updates`. There is **no** `author`, `homepage` or `license` field, so
  attribution lives in the `README.md` and `LICENSE` the zip carries.
- **`scripts/release.sh`** cuts a release: build, `plugin check`, all 31
  `plugin test` cases, then `releases/<version>/` with a checksum and notes.
  It refuses to write anything until the gates pass, and refuses a dirty tree
  or a version already published. CI cannot be that gate — SolidCraft is not
  available on a runner — so a release is cut from a machine with the app.
- **Two new guards** in the `manifest` test module: `plugin.json`'s version
  must equal `CARGO_PKG_VERSION` (`build.sh` names the zip from one and the
  host reports the other, so drift would ship a mislabelled release), and the
  host floor and update repo must be the expected strings.
- README now leads with the download rather than the build instructions.

### Verified on a SolidCraft two minor versions newer than the pin

The installed host is now **0.53.0**; the component is still built against
**0.51.1**'s WIT (commit `6ee89ced`). `plugin check` is clean and **31/31**
cases pass on it, as does `scripts/multi.py`. So `craft:plugin@0.2.0` is served
across at least three minor versions, and **the 0.51.1 pin is an asset, not
debt**: it is the oldest WIT known to work, and it runs on the newest host.
Re-baking the WIT to 0.53.0 would raise `min_host_version` and lock out tested
versions for no gain.

## 0.6.0 — 2026-12-01

**The Skådis mount.** `gridfinity.shelf` now cuts seats for IKEA Skådis
T-clips into the back plate: one near each end, on by default. The shelf is no
longer a shelf that cannot hang.

### Built from a reference, measured rather than transcribed

Stuart supplied `reference/t-clip/`: the clip, the seat its author supplies,
and a 1×5 shelf from this plugin with three seats cut into it by hand. Every
number in the mount comes off those three files (`spec/MOUNTS.md`), read with
`solidcraft-cli eval` and sectioned at `--quality finest`:

- the clip's **foot is 4.8 × 14.8**, and the seat's slot is **5.2 × 15.2** —
  so the one fit allowance in the whole mount is a measured **0.4 mm**;
- the seat's outline is a **circle of Ø28.284 = 20√2**, which is the circle
  the clip's 20 mm head sweeps as it twists. This **corrects** the 2026-11-29
  entry, which recorded a 20 × 20 square at 45° inferred from a bounding box;
- the recess is a **cone**, 7.70 at the ledge and 11.15 at the face: the
  clearance the foot turns in. 48.99°, and the only angle in this project that
  is not 45;
- the **ledge is 2.400 from the wall face** and stays there when the plate is
  thickened — it is what the clip clamps against, so the recess deepens
  instead.

The plugin cuts what the reference shelf actually has — the slot and the
recess — not the author's full twist envelope, whose outer Ø28.284 cylinder
the reference does not cut either. Two simplifications are recorded in
`spec/MOUNTS.md` rather than buried, both on the author's slot draft.

### Two clips, a whole number of holes apart

The registration problem, and the whole of the answer: **seat spacing is
always a multiple of the board's 40 mm hole pitch** — `floor((span_x −
28.284)/40)*40`, as far apart as fits — with one seat when two will not. A 1×5
shelf gets two, 160 apart. The reference's three seats are 68.28 apart, which
is 40 mm of *plate* between the circles rather than 40 mm centre to centre;
Stuart corrected it, and at most one of those three clips could have engaged.

`shelf_mount_hole` is the one number here that is **stated rather than
measured** — nobody in this project has put calipers on a board. If it is
wrong, every shelf is wrong the same way and that one parameter fixes it.

### An arc that swept the wrong way, caught by arithmetic

The slot is a stadium: two lines and two semicircular caps.
`sketch.arc.center_point` always sweeps **counter-clockwise from its start**,
so the bottom cap given in the other order bulged over the top instead of
under the bottom and the profile closed into a lens. The model built
cleanly — one closed body, no warning — and cut a **5.2 mm round hole instead
of a 15.2 mm slot**. Nothing but the volume check caught it: all four shelf
cases came out 101.9 mm³ heavy, every one by the same amount.

That is exactly the failure `volume.rs` exists for, and the fourth time this
project has been saved by computing the answer from the spec instead of
capturing it from the model.

### The rounded ends are load-bearing for the arithmetic

`volume::shelf_seat` adds the frustum and the slot with no overlap term,
because every point of the slot lies inside the recess's smallest circle: a
stadium 15.2 long reaches 7.6 from its centre, against the recess's 7.7. A
5.2 × 15.2 *rectangle* would reach 8.03 and the sum would be wrong.
`the_slot_hides_inside_the_recess` pins the inequality and `validate` refuses
a slot edited past it.

### Checked

- 91 native tests, **31 plugin cases** (five shelves and two refusals), clippy
  and fmt clean
- the shelf sweep now drives the mount too: the seat count follows the width,
  and `--param shelf_mount=0` switches the seats off exactly as the parameters
  table does
- `spec/MOUNTS.md` carries the clip, the seat and the shelf's placement rule,
  each with its source and confidence; `reference/t-clip/` is gitignored but
  for its README, because the repo is public and the clip's licence is unread

## 0.5.0 — 2026-11-30

**Wall shelves.** A fourth entry, `gridfinity.shelf`: a Gridfinity deck on a
back plate, with an optional brace under it. A shelf is a baseplate turned into
furniture.

### The deck is the baseplate, not something like it

Not a resemblance — the same arithmetic. `the_deck_is_a_baseplate` subtracts
the back plate from a shelf's volume and asserts what is left equals
`Baseplate::volume()` for the same grid, to 1e-9, at three grid sizes. So a bin
seats on a shelf exactly as it seats on a plate, and the shelf introduces **no
new Gridfinity dimension at all**. The three parameters that are new are
`choice` values: the plate's thickness and how far it reaches above and below
the deck.

### The one number the mount gets to set, before the mount exists

`shelf_back` defaults to **5.400** — the measured depth of a Skådis clip seat
(`spec/MOUNTS.md`), so a shelf printed today can still take a seat when the
mount phase arrives, without being thickened first. `shelf_back_above`
defaults to 30 for the same reason: a seat is 28.3 across its diagonal.

**There are no seats.** Where they go is set by the board's hole pitch, and
nobody here has measured one. That is the whole of what Phase 6 still owes.

### The brace is ribs, not a wedge

One 45° rib per cell boundary, counting both ends, so `gusset_n` is
`grid_x + 1` and a wider deck gets more ribs rather than longer spans. A
full-width wedge under a 3×1 deck would have been 25,200 mm³ of plastic
against the ribs' 1,920 for the same depth of brace.

Off by default, and a suppression toggle like the lid's socket, because a
dimension may not follow a toggle. **Two** rule pairs: the rib and its pattern,
since suppressing the rib alone would leave the pattern with nothing to copy.

### A tangency that was expected to matter, and does not

The pocket opens to the full 42, so the deck's rear edge is a **knife edge**,
and it stands exactly on the plane the back plate's front face occupies. The
deck is built first and its pockets cut while it is still a free slab — the
sequence `baseplate.rs` has already proven — and the plate is joined onto that
edge afterwards.

The reverse order was then built on purpose, expecting the kernel to refuse a
*cut* at that tangency the way `FINDINGS.md` §3a lists cuts being refused.
**It builds fine**: 29/29, same volumes, one body. So §3a is narrower than it
reads — it is about intermediate bodies holding a sealed void, not about
touching a face. The shipped order is unchanged, and the comment that used to
predict the failure now records the test instead. `FINDINGS.md` §3b.

### Checked

- 84 native tests, 29 plugin cases (4 shelves and one refusal are new),
  clippy clean
- `scripts/sweep.py reference/shelf-3x1.sc --kind shelf`: **22/22**, 1×1 to
  6×6, braced and not, the brace switched through `--param` exactly as the
  parameters table switches it. Every case one closed body, every volume within
  2e-14 of arithmetic that reads no model
- `scripts/multi.py`: **five** objects in one design now — two bins, a
  baseplate, a lid and a shelf — 42 checks, all passing. The shelf is the one
  whose parameter names most nearly collide with another object's, since the
  bin's label shelf calls its own dimensions `shelf_w` and `shelf_t`
- `sweep.py` grew `--kind shelf` and `--prefix`, so it can drive a design the
  **plugin** generated rather than only a hand-built one with bare names

## 0.4.1 — 2026-11-29

**Baseplates sized to a drawer.** `fit_x` / `fit_y` take the drawer in mm and
the plate fills it with the largest whole number of cells, because a baseplate
is `42n` exactly and there is no part cell. A drawer measurement beats a cell
count when both are given. The drawer does **not** become a design parameter —
it seeds the grid and gets out of the way, so a fitted plate and a counted one
are the same object feature for feature, and a `fit_x` left behind would be a
number that silently stopped meaning anything the moment the grid was edited.

(Written up on 2026-11-30, while adding 0.5.0: the release shipped without an
entry here.)

## 0.4.0 — 2026-11-29

**Lids.** A third entry, `gridfinity.lid`: a plate on a perimeter plug that
drops into a bin's stacking lip, with a **flat** top or a **stacking** one that
another bin seats on.

### It needed no new dimensions

Four reference lids were measured (`spec/DIMENSIONS.md` §8) and the useful
result was that a lid is made of profiles this project had already measured for
other reasons:

- the **plug** underneath is the bin's foot (§2) with its flare shortened by a
  fit allowance. At the measured 0.25 that is 0.8 / 1.8 / 1.90 against the
  foot's 0.8 / 1.8 / 2.15 — reproducing the reference lid exactly;
- the **socket** on top is the baseplate's pocket (§5), so a bin seats on a lid
  the way it seats on a baseplate.

Three `choice` parameters are new — plate thickness, rim and fit — and nothing
else. No row in §8 is marked `single` or `conflict`.

Both profiles run **once round the perimeter**, which the meshes measured
rather than assumed: the stacking feature adds 1045.8 mm³ to a 1×1 but only
2236.6 to a 1×2, and nothing patterned per cell scales like that. So a lid has
no pattern feature at all — nine features whatever the grid.

### Order your cuts so each opens into something already open

The socket cuts were ordered bottom-up, the order `baseplate.rs` uses. After
two of the three the cavity is a hole with solid slab still over it — a sealed
void — and **the kernel validates after every boolean**, so that intermediate
state is refused even though the next feature would have opened it. Four of
five lid cases died on it.

Reversed, it works. The baseplate escapes the same trap only because its pocket
opens onto the plate's underside from the first cut. `FINDINGS.md` §3a, which
also records the two coincident-face variants and the bisection that found it
after two plausible wrong fixes.

### Also

- `multi.py` now puts a bin, a second bin, a baseplate **and a lid** in one
  design: 24 checks, including that `lid_style=0` edits the lid in the
  parameters table and leaves the other three alone.
- An extrude that fails now names the feature it was building.

## 0.3.4 — 2026-11-29

**Real dropdowns, and the units back.** `stacking_lip` and `base_holes` are
strings now, so the dialog draws them as menus: `none` / `stacking` / `thin`,
and `none` / `magnet` / `screw` / `slit`. `unit: "mm"` is back on `wall`,
`magnet_d` and `magnet_depth`, and the "(mm)" bodged into their titles is gone.

### Breaking: both option fields take a name, not a number

**The host validates an entry's parameters against its input schema before the
plugin runs** — on every path, not only when it draws a dialog. So once these
fields are strings, a number is refused outright with *"must be of type
string"*. Six of sixteen plugin cases failed on the switch until each was
changed to a name.

| was | is |
|---|---|
| `base_holes: 2` | `base_holes: "screw"` |
| `stacking_lip: 1` | `stacking_lip: "stacking"` |

**The parameter written into the design is still a number**, because the
configuration rules compare it with `eq`/`ge`. So editing `bin_stacking_lip`
to 0 in the parameters table works exactly as before — `scripts/multi.py`
proves it on the real engine, 18/18. The string is the dialog's vocabulary
only.

`params.rs` holds the single name-per-number table, and a guard fails
`cargo test` if `plugin.json`'s `enum` drifts from it in content **or order**.
Nothing else would catch a reorder: it builds the wrong variant silently, and
no test case reads the enum.

### Also

- **The unit guard is back**, with the host's own list of accepted units. 0.3.2
  deleted every `unit` key while chasing the wrong bug and took the test with
  it.
- A `oneOf` carrying per-option titles would read better than a bare `enum` and
  was deliberately **not** used: nothing available here can confirm the
  renderer tolerates extra keys inside an option, and being wrong about that
  blanks the whole form. The enum values are the labels; `description` carries
  the meanings.
- New case `refuse-unknown-option`: an unrecognised name is refused by name,
  rather than falling back to the default and reporting success.
- All four dialog guards were verified **red** by reintroducing the bug each
  catches — the integer dropdown, a reordered enum, `unit: "u"`, and the magnet
  fields hidden for `slit`.

### The dialog works — confirmed on screen, 2026-11-29

First version any person has successfully opened. Twelve fields across five
collapsible sections, both option fields as dropdowns, `1.20 mm` / `6.50 mm` /
`2.40 mm` on the unit fields, and Run enabled.

The renderer puts the unit **inside the value box**, so a field's title must
not repeat it — the "(mm)" that 0.3.3 bodged into those titles would have
rendered twice.

Not yet seen by anyone: Run building from the dialog, and the progress bar.

Everything automated is green too: 60 native tests, 16 plugin cases, `multi.py`
18/18, `plugin check` clean.

## 0.3.3 — 2026-11-28

**The dialog fix that actually works** — though nobody has clicked it yet.

`stacking_lip` and `base_holes` were integers with `oneOf`. **The dialog draws
dropdowns on strings only**, an integer choice is undrawable, and one
undrawable field blanks the entire form — which is why Bin opened with no
fields and "This entry needs to be run from the agent or CLI".

Both are now plain bounded integers with their options spelled out in the
description ("0 = none, 1 = stacking, 2 = thin"), so they draw as number
boxes. Making them proper dropdowns means making them strings, which needs a
change to how the plugin reads its parameters; that is the next job.

The guard test now ports the renderer's own rule, so an undrawable schema
fails `cargo test`.

## 0.3.2 — 2026-11-28 (did not fix it)

Removed the remaining `unit` keys, on the theory that `unit` was an
unsupported keyword. It is not: the renderer accepts it and SolidCraft's own
`plate-maker` example ships `"unit": "mm"`. Harmless but pointless; the units
belong back on those fields.

## 0.3.1 — 2026-11-28 (did not fix it)

Removed `"unit": "u"` from the grid counts. `u` genuinely is not a unit — the
host answers ``unknown unit `u` `` — but it was **not** what broke the dialog,
and this release did not fix it. See 0.3.3 for the real cause. The fields read
"Width (cells)" from here on.

Also fixed, introduced in 0.3.0: choosing the printable slit hid the magnet
pocket's own fields, because the pocket fields were shown only for base-holes 1
and 2 while the slit is 3.

## 0.3.0 — 2026-11-28

Built against SolidCraft **0.51.1** (commit `6ee89ced`). The 0.49.1 → 0.51.1
upgrade was additive and cost nothing; `drive_parameter` is still broken on a
parameter change, re-tested from scratch.

### Several Gridfinity objects in one design

Each object is its own action, and a design can now hold a bin, a second bin
and a baseplate at once. Previously the second action refused outright.

- Parameters are prefixed per object: `bin_grid_x`, `bin2_grid_x`,
  `plate_grid_x`. `pitch` and `unit_h` stay shared, so a bin and its baseplate
  cannot disagree about the grid.
- Every object declares `x0`/`y0` and is placed 10 mm clear of what is already
  there. Move one by editing its `x0`.
- Editing one object leaves the others alone — checked on the real engine.

### New bin options

- **Printable slit** (`base_holes` 3): two bridging layers so the screw hole
  prints over the magnet pocket without support. Its shape was measured out of
  SolidCraft's own `solid.hole` `bridge`, since no written source gives it.
- **Thin lip** (`stacking_lip` 2): the shallower lip style, about a fifth of
  the material. Its own geometry rather than the default one trimmed.

### Progress, and a way out

- The build reports what it is doing, in ten stages for a bin.
- It can be cancelled. A 6×6×6 bin is around 40 seconds and previously could
  not be abandoned.

### Fixes

- **The volume the entry reported was wrong whenever the lip, scoop or label
  shelf was on** — 26032 against a real 27502 on the default settings, because
  it had no term for any of them. Every test case now checks the reported
  volume against what the kernel measures, at the same number.
- A scoop and a label shelf that would collide in a shallow compartment are
  refused rather than built as a shape the arithmetic cannot describe.
- The dozen parameters worth editing are marked as favourites, so they sort
  above the seventy-odd derived ones.

### Known

- A bin build uses 220 host calls. Not a problem: an entry declaring
  `"job": true` gets at least 1,048,576 of them, and both entries do.
- The printable slit costs build time even when switched off — a 6×6×6 bin goes
  from about 28 to about 40 seconds — because the geometry must exist for the
  option to be switchable afterwards.
- Nothing has been printed. Every dimension checks out against arithmetic and
  against measured reference models, but no physical part exists yet.

## 0.2.1 — 2026-11-28

Baseplates, and the bin's scoop, label shelf and stacking lip. One Gridfinity
object per design; a second was refused.

## 0.2.0

The bin: body, feet, compartments, magnet and screw holes.
