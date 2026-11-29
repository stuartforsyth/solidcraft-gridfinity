# Changelog

Versions are the plugin's, as `plugin.json` reports them. Installing a new one
replaces the old: the content hash changes on every rebuild, so SolidCraft
treats it as a different package.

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
