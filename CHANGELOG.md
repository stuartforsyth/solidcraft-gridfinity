# Changelog

Versions are the plugin's, as `plugin.json` reports them. Installing a new one
replaces the old: the content hash changes on every rebuild, so SolidCraft
treats it as a different package.

## 0.3.1 — 2026-11-28

**The dialog never worked, in any version.** Clicking **Bin** or **Baseplate**
opened an empty dialog with Run greyed out and the note *"This entry needs to
be run from the agent or CLI."*

`grid_x`, `grid_y` and `grid_z` declared `"unit": "u"`, meaning cells — and `u`
is not a unit SolidCraft knows. An input schema the host cannot draw leaves Run
off under exactly that note, so both commands were unusable from the app. The
fields now say "Width (cells)" and so on instead.

`solidcraft-cli plugin check` reported "no problems" throughout, and so did
every test: 15 plugin cases drive the entries directly and never open a dialog.
Two tests now read the shipped manifest and check it the way the dialog does.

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
