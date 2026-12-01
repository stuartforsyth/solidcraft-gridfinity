# Handoff

**Last worked: 2026-12-01.** Plugin **0.7.0**, against a SolidCraft that is
now **0.53.0**. The plugin makes **bins, baseplates, lids and Skådis wall
shelves**, several of them in one design. Phase 6 is feature-complete, a shelf
has been **printed and hung**, and the two things that print found are fixed.

Five releases in three days: 0.5.0 built the shelf, 0.6.0 added the mount,
0.6.1 fixed the clip interference the print exposed, 0.7.0 made the brace
follow the grid **and got its shape wrong**, and 0.8.0 corrected it to a
flat-bottomed web. All committed and pushed.

**0.6.0, 0.6.1 and 0.8.0 are downloadable; 0.7.0 is marked superseded.** Each `releases/<version>/` holds
the zip, a checksum and release notes, committed to the repo, so a stranger
can install the plugin without an account or a toolchain —
`releases/README.md` is the landing page and the README leads with the
download. `scripts/release.sh` cuts the next one. What is **not** done: no git
tag and no GitHub release, so the manifest's `updates: {github: …}` check has
nothing to find yet. See *Shipping it* in CLAUDE.md.

**The host updated itself to 0.53.0 under us** (2026-12-01) and the
0.51.1-pinned component is fine on it: `plugin check` clean, 31/31 cases,
`multi.py` green. Do not re-bake the WIT — the old pin is the compatibility
floor and it works on the newest host.

History is in [CHANGELOG.md](CHANGELOG.md) — this file is only what to do next.

> **Installed and used, 2026-12-01.** Stuart installed
> `dist/gridfinity-0.6.0.zip` through Preferences › Plugins and built a shelf
> with its mounts, a bin, a baseplate and a lid. That is the first time a
> person has driven this plugin end to end, and it closes the project's
> longest-standing open question — see *Open questions* below. Reinstall from
> `dist/` after any rebuild: the content hash changes every time, and a plugin
> cannot be installed headlessly by design.

---

## ✅ The shelf works, in the real world

**Printed and tested on 2026-12-01, on 0.8.0.** This is the line the whole
project was waiting to cross: until now every number here was verified against
arithmetic and against independently measured reference models, and none of
that proved a single part fitted another. A printed shelf does.

Three prints got there, and each of the first two found a real fault that
nothing in the model could have caught:

1. **The seat is right.** The clip goes in and twists, so the 0.4 mm between
   its foot (4.8 × 14.8) and the slot (5.2 × 15.2) is a real fit, and the slot
   draft `spec/MOUNTS.md` records leaving out is not missed.
2. **A seated clip stood 3.75 proud of a 5.4 plate** and a bin could not reach
   the back of the deck. 0.6.1's clip ledge fixed it.
3. **The brace was the wrong shape** — 0.7.0 made it a right triangle that
   dragged the plate down with it. 0.8.0's flat-bottomed web fixed it.

**0.8.0 carries all three and has been printed and used.**

Still unprinted: a bin, a baseplate or a lid **on their own**. A 1×1 bin, a
2×2 baseplate and a 1×1 lid is about an hour and checks the mating surface
three more ways.

**The clip's licence is resolved: CC BY 4.0** (2026-12-01), which was the
project's last blocking licence question. Attribution required, remix and
commercial use allowed, no share-alike — so the plugin stays MIT and owes a
credit, which is now in the shipped README and the shelf's dialog. The one
field still open is the **author's name**: Printables 403s automated fetching,
so the attribution links the model page rather than naming them. Name them when
you have it.

## ⚠ Two things are waiting on Stuart

Neither blocks the other, and neither blocks me.

### 1. One number off a real Skådis board

**The mount is built and the clips' spacing rests on a single figure nobody
here has measured**: the board's **40 mm hole pitch**, which is Stuart's. Every
seat spacing the plugin emits is a whole multiple of it, so if it is wrong,
every shelf is wrong in the same way — and `shelf_mount_hole` fixes all of them
at once.

**Panel thickness is now done** — 5.0, measured 2026-12-01, which confirmed
the nominal and so confirmed 0.6.1's 4.25 deck ledge without a reissue. What
is left on the same board is the **hole pitch across and down**, and the hole
size with it. Everything else in the mount is measured off `reference/t-clip/`
(`spec/MOUNTS.md`).

### 2. One question about the brace, which is not blocking

**Its size is settled** (0.7.0): a rib reaches the middle of the last row and
the plate drops to meet it. What is still open is whether the brace should
**default to on** past some depth — three cells was the guess — which means
`from_json` picking the default the way a drawer measurement picks a cell
count.

It is cheap again now. A braced shelf is exactly as tall as an unbraced one —
0.8.0's rib has a flat bottom, so it costs material and nothing else. The
argument against switching it on by default is now only the material. Say the
word and it is a few lines.

---

## Picking it up

```sh
rustup default stable                      # already done on this machine
direnv allow                               # or: nix develop
/data/Applications/solidcraft.appimage --control 27878     # mode must be "app"

./build.sh                                 # test, wasm, componentise, zip
solidcraft-cli plugin test gridfinity --require-cases
```

`solidcraft-cli` lives in `~/.local/bin`, which is **not** on `PATH` inside
`nix develop` — prefix it: `PATH="$HOME/.local/bin:$PATH" nix develop …`.

After any rebuild the content hash changes, so reinstall from `dist/` through
**Preferences › Plugins** — a plugin cannot be installed headlessly, by design.

The guards:

```sh
scripts/sweep.py reference/bin-2x1x3.sc
scripts/sweep.py reference/baseplate-3x2.sc --kind baseplate
scripts/sweep.py reference/shelf-3x1.sc --kind shelf
scripts/multi.py                 # five objects in one design, on the real engine
scripts/measure-stl.py <file>    # how every spec conflict here got settled
```

---

## Where it stands

| | |
|---|---|
| `gridfinity.bin` | body, feet, compartments, magnet and screw holes, printable slit, scoop, label shelf, stacking **or** thin lip |
| `gridfinity.baseplate` | slab at `42n` exactly, one pocket patterned across the grid, **or sized to fit a drawer** |
| `gridfinity.lid` | plate on a perimeter plug, flat top **or** a stacking socket. Nine features whatever the grid — no pattern at all |
| `gridfinity.shelf` | a deck that **is** the baseplate, a back plate behind it, a brace of 45° ribs, and **Skådis T-clip seats** — one near each end, a whole multiple of the board's hole pitch apart |
| several objects | two bins, a baseplate, a lid and a shelf in one design, each its own action, each placed clear of the last |
| tests | **91 native, 31 plugin cases, 42 real-engine multi-object checks**, clippy clean |
| volumes | `volume.rs` computes what every variant should measure from the spec; every measured case agrees below 1e-9 |
| the dialogs | **all four confirmed by a person, 2026-12-01**: bin, baseplate, lid and shelf drew, and Run built from them |
| spec | §7.1–§7.6 all resolved, every one **by measuring real models** |

**Main is 2 commits ahead of `origin` (fetched 2026-12-01): 0.5.0 and
0.6.0.** `origin/main` is at `4f58e2b`, so CI has never seen the shelf or its
mount. Pushing is a decision nobody has taken yet. CI runs `cargo fmt --check`
first and then clippy with `-D warnings`; the tree is clean on both, and the
kernel-level gates (`plugin check`, `plugin test`) cannot run on a runner and
were run here instead — 31/31.

---

## Next, in order

The phases in [PLAN.md](PLAN.md) are numbered by **difficulty**. This is the
working order, changed 2026-11-29 at Stuart's direction — *usable first,
complete later*. Nothing in Phase 6 depends on Phase 3, 4 or 5.

**Where the evidence now stops:** the plugin has been installed and driven by
a person, all four families build from their dialogs, and **a 0.8.0 shelf has
been printed, hung and used**. What has not been printed is a bin, a baseplate
or a lid on its own.

### 1. Offer it up to a board ← **the only thing left in Phase 6**

The 2026-12-01 print settled the two things only a printer could:

- **the 0.4 mm fit** between the clip's foot (4.8 × 14.8) and the seat's slot
  (5.2 × 15.2) — it works, the clip twists in;
- **the two simplifications** `spec/MOUNTS.md` records, the straight 5.2 slot
  against the author's 5.2→5.8 draft — not missed.

And it found one thing arithmetic could not: the clip stands **3.75 proud** of
a 5.4 plate and fouls a bin. Fixed in 0.6.1 with the deck's clip ledge; that
fix is itself unprinted.

What is still untested is **the board's hole pitch**. Its thickness is now
measured — 5.0 on 2026-12-01, matching the nominal, so 0.6.1's 4.25 ledge was
right as shipped and needs no reissue. The 40 mm pitch is still Stuart's
figure, and it is the one that decides whether a shelf hangs at all: two clips
that are not a whole number of holes apart cannot both reach one.

### 2. Phase 4 — the UX layer ← **the next thing that can be done at a keyboard**

Makes it pleasant rather than possible. Pictures per dropdown option,
`plugin.preview` fast path, `storage@0.1` to reopen a populated dialog.

One cheap win first: **the two dropdowns use a bare `enum`, so the options show
as their raw values** (`flat`, `stacking`). A `oneOf` with per-option titles
would read better and was deliberately not used — nothing here can confirm the
renderer tolerates extra keys inside an option, and being wrong **blanks the
whole dialog**. Read `crates/ui-egui/src/plugin_menu.rs`'s `choices()` first.
Do not infer it; that mistake cost three releases.

### 3. Phase 3 variants, Phase 5 layouts

Completeness: magnets, screws, weighted, skeletonised, non-rectangular.
Stuart: *"I don't often use the screw mounts and the magnetic features, so
those would be added in for completeness sake."*

**Phase 3's magnet baseplate is blocked** on `spec/DIMENSIONS.md` §7b — see
below. Its one ready item, drawer-fit sizing, shipped in 0.4.1.

---

## Open questions

**Nothing in this repo tests what a person sees** — and on 2026-12-01 a person
finally did. Stuart installed 0.6.0 and built a shelf with mounts, a bin, a
baseplate and a lid: **all four dialogs draw, and Run builds from them.** That
retires the question that had stood since the beginning, because the dialog was
dead in every version up to 0.3.2 while every automated check passed, all of
them passing parameters directly and never opening one.

The guard stays: the `manifest` module in `lib.rs` ports the renderer's own
rules and has caught four distinct faults. It is still the only thing standing
between a schema change and a blank form, and it still cannot see a dialog.

Two things remain unseen, neither blocking:

- **the progress bar.** The calls provably reach the host and do not trap, but
  `plugin test` surfaces `log` and not progress, so nobody has watched one
  move. A 6×6×6 bin is half a minute of kernel work and the best place to look.
- **editing in the parameters table afterwards**, which is the premise the
  whole design rests on. `scripts/sweep.py` drives exactly that through
  `--param` on the real engine, hundreds of cases deep, so it is well
  evidenced — but not by a person with the table open.

**§7b — magnet baseplates: two generators, two constructions.**
gridfinitygenerator gives 4.65 on a flat 3.000 block; kennetek gives 5.600 with
a cell pocket that is **not** the profile §7.1 settled, which probably means it
is not a plain magnet plate at all. Blocks Phase 3's magnet variant. One
properly-labelled magnet plate closes it.

**The magnet easy-release feature is measured but not decoded.**
`gf-extended-bin-1x1x3-s1x1-069c8.stl` has it and `…-ae59c.stl` does not, so
the pair subtracts to exactly that geometry — the trick that settled the lid.
Deferred to Phase 3 at Stuart's direction.

**gridfinitygenerator.com is the established outlier** (§7.6). Read §5a's
findings as that generator's choices rather than the ecosystem's.

**The Skådis T-clip's licence is still unread** (`reference/skadis/SOURCE.md`),
and Stuart has said to leave it as it stands. **This changed character in
0.6.0 and is worth a fresh look.** At 0.5.0 the shelf derived nothing from the
clip but one thickness. At 0.6.0 it emits a seat whose slot, cone, ledge and
circle are all *measured from the author's seat file* — eleven numbers in
`spec/MOUNTS.md`, not copied geometry and not the author's full twist
envelope, but considerably more than a thickness.

No third-party file is redistributed: `reference/t-clip/` and
`reference/skadis/` are gitignored but for their READMEs, and the ignore rule
for the first was added the moment the folder appeared (`reference/*.stl` does
**not** reach into a subfolder — the second time that has caught this project
out). What is published is a table of measurements and the Rust that cuts to
them.

**A shelf has been printed and works.** See the top of this file.

---

## Conventions worth not rediscovering

- **Design sketches go in `docs/`, as self-contained HTML you can open off
  disk.** Never publish one to the web. Real `<!doctype>` and
  `<meta charset="utf-8">`, everything inlined.
- **Reference meshes are gitignored and this repo is public.** Each folder
  carries its own rule — `reference/*.stl` does **not** reach into a subfolder,
  which caught the project out once. Create the rule with the folder.
- **Record the generator and version** with any mesh. A measurement whose
  provenance is unknown can only ever be cited as "one implementation".
- **Never swap a shipped single-sourced number for a different single-sourced
  one.** That rule is what stopped §7.6 becoming a half-millimetre
  misalignment in every bin-to-baseplate pairing.
