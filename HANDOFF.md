# Handoff

**Last worked: 2026-12-01.** Plugin **0.8.1**, against SolidCraft **0.53.0**.
Bins, baseplates, lids and Skådis wall shelves, several of them in one design.

Three things changed character today, and all three were firsts:

1. **It has been printed and used.** A shelf off this plugin, with a clip in
   it, on a wall. Every number here used to be verified against arithmetic and
   measured reference models; none of that proved one part fitted another.
2. **It is downloadable by strangers** — `releases/` in the repo, plus tagged
   GitHub Releases at `v0.8.0` and `v0.8.1`.
3. **Every licence question is resolved**, including the one that had been
   blocking since 27 November.

History is in [CHANGELOG.md](CHANGELOG.md); this file is only what to do next.

---

## ✅ The shelf works, in the real world

**Printed, hung and used on 2026-12-01.** Three prints got there, and the first
two each found a fault that nothing in the model could have caught:

| Print | What it proved |
|---|---|
| 1 | **The seat is right.** The clip goes in and twists, so the 0.4 mm between its foot (4.8 × 14.8) and the slot (5.2 × 15.2) is a real fit — and the slot draft `spec/MOUNTS.md` records leaving out is not missed. |
| 2 | **A seated clip stood 3.75 proud of a 5.4 plate** and a bin could not reach the back of the deck. 0.6.1's clip ledge. |
| 3 | **The brace was the wrong shape.** 0.7.0 made it a right triangle that dragged the plate down with it; 0.8.0's flat-bottomed web fixed it. |

0.8.1 carries all three and is what people download.

**Still unprinted: a bin, a baseplate or a lid on their own** — only the shelf
that carries them. That is the one piece of physical evidence the project still
lacks.

---

## ⚠ Three things are waiting on Stuart

None blocks another, and none blocks me.

### 1. One number off a real Skådis board

**The last stated figure in the whole mount** is the board's **40 mm hole
pitch**. Every seat spacing is a whole multiple of it, so if it is wrong every
shelf is wrong the same way — and it is the figure that decides whether a shelf
hangs at all, because two clips that are not a whole number of holes apart
cannot both reach one. `shelf_mount_hole` corrects every shelf in a design at
once.

The printed shelf hung, which is decent circumstantial evidence. Calipers
across and down, plus the hole size, close it properly.

Its companion is **done**: board thickness, measured at **5.0** on 2026-12-01,
matching the nominal — so 0.6.1's 4.25 mm clip ledge was right as shipped.

### 2. The clip author's name

The licence is resolved (CC BY 4.0, below) and the credit ships. The one field
still open is **the author's name**: Printables returns 403 to automated
fetching, confirmed again today, so the attribution links the model page rather
than naming them. CC BY 4.0 §3(a)(2) permits that — attribution may be
satisfied by a link to a resource carrying the creator information — but naming
them is better form and is a one-line change.

### 3. Should the brace default to on past some depth?

It is off by default and switchable from the parameters table. Three cells was
the guess, which means `from_json` picking the default the way a drawer
measurement picks a cell count.

**It is cheap again now.** 0.8.0's rib has a flat bottom, so a braced shelf is
exactly as tall as an unbraced one and bracing costs material and nothing else.
The only argument against switching it on by default is that material. Stuart
knows what he will actually hang on one.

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
If `multi.py` fails with *"approval does not match this manifest"*, that is
exactly what has happened: something rebuilt the plugin mid-run.

The guards:

```sh
scripts/sweep.py reference/bin-2x1x3.sc
scripts/sweep.py reference/baseplate-3x2.sc --kind baseplate
scripts/sweep.py reference/shelf-3x1.sc --kind shelf     # 27/27
scripts/multi.py                 # 48 checks, five objects in one design
scripts/measure-stl.py <file>    # how every spec conflict here got settled
```

### Cutting a release

```sh
scripts/release.sh            # build, both gates, write releases/<version>/
scripts/release.sh --push     # ... and commit and push it
```

It refuses to write until `plugin check` and all 31 `plugin test` cases pass on
a real host, refuses a dirty tree, and refuses to rebuild a published version
in place. **CI cannot be that gate** — SolidCraft is not available on a runner
— so a release is cut from a machine with the app. Then tag it and publish,
which is what the in-app update check reads:

```sh
git tag -a vX.Y.Z -m 'gridfinity X.Y.Z' && git push origin vX.Y.Z
gh release create vX.Y.Z releases/X.Y.Z/gridfinity-X.Y.Z.zip \
   releases/X.Y.Z/SHA256SUMS --title "gridfinity X.Y.Z" \
   --notes-file releases/X.Y.Z/RELEASE.md
```

---

## Where it stands

| | |
|---|---|
| `gridfinity.bin` | body, feet, compartments, magnet and screw holes, printable slit, scoop, label shelf, stacking **or** thin lip |
| `gridfinity.baseplate` | slab at `42n` exactly, one pocket patterned across the grid, **or sized to fit a drawer** |
| `gridfinity.lid` | plate on a perimeter plug, flat top **or** a stacking socket. Nine features whatever the grid — no pattern at all |
| `gridfinity.shelf` | a deck that **is** the baseplate, a clip ledge, a back plate, a flat-bottomed brace reaching the middle of the last row, and **Skådis T-clip seats** |
| several objects | two bins, a baseplate, a lid and a shelf in one design, each its own action, each placed clear of the last |
| tests | **97 native, 31 plugin cases, 48 real-engine multi-object checks**, fmt and clippy clean |
| volumes | `volume.rs`, `sweep.py` and the kernel are three independent implementations of the same arithmetic; every case agrees below 1e-9 |
| the dialogs | **all four confirmed by a person, 2026-12-01** |
| spec | §7.1–§7.6 all resolved, every one **by measuring real models** |
| shipping | `releases/` committed; `v0.8.0` and `v0.8.1` tagged and published |

**Everything is pushed.** `origin/main` is current and both tags are on the
remote. CI runs `cargo fmt --check` then clippy with `-D warnings`; the tree is
clean on both.

### Licences — all resolved

| Thing | Licence | Where the notice is |
|---|---|---|
| This plugin | MIT, Stuart Forsyth | `LICENSE`, shipped in the zip |
| **Skådis T-Clip System** (Printables #256896) — the shelf's seat is measured off it | **CC BY 4.0**, read off the model page 2026-12-01 | the shipped README, the shelf's `mount` dialog text, `spec/MOUNTS.md`, `spec/sources/README.md` |
| SolidCraft's `plugin.wit`, vendored verbatim — **the only vendored third-party file in the repo** | dual MIT OR Apache-2.0 | `gridfinity-src/wit/PINNED` |
| Gridfinity itself (Zack Freedman); kennetek's option vocabulary | MIT | README, `spec/sources/README.md` |
| A FreeCAD gridfinity workbench | LGPL-2.1 — **do not copy code** | `spec/sources/README.md`; nothing from it is vendored |

CC BY carries **no share-alike**, so the plugin stays MIT and owes only a
credit. **No third-party CAD has ever been committed**, in any revision —
checked across the whole history, not just the working tree.
`reference/skadis/` and `reference/t-clip/` stay gitignored **by choice now,
not necessity**.

A shelf this plugin makes carries that seat, so anyone publishing one is
distributing an adaptation and should pass the credit on. The shipped README
says so.

---

## Next, in order

The phases in [PLAN.md](PLAN.md) are numbered by **difficulty**. This is the
working order, changed 2026-11-29 at Stuart's direction — *usable first,
complete later*.

### 1. Print a bin, a baseplate and a lid ← **the last of Phase 6's evidence**

The shelf is proven; its passengers are not. About an hour of printing, and it
tests three mating surfaces that only exist *between* parts: a bin's feet in a
plate's pocket, a bin in the shelf's deck, and a lid's plug in a bin's lip —
the last being the only other *fit* this project claims (0.25 mm, measured).

### 2. Test whether the update check works ← **cheap, and now possible**

`updates: {github: "stuartforsyth/solidcraft-gridfinity"}` has been in the
manifest since 0.6.0 and **has never been shown to work** — until today there
were no GitHub Releases for it to find. There are two now. The test is the next
release: cut it, and see whether an installed 0.8.1 offers it. If it does not,
the asset naming is the first suspect; nothing in the docs here says what the
host expects.

### 3. Phase 4 — the UX layer ← **the next thing that can be done at a keyboard**

Makes it pleasant rather than possible. Pictures per dropdown option,
`plugin.preview` fast path, `storage@0.1` to reopen a populated dialog, and the
`dialog_hook` `update-fields` surface the 0.51.1 WIT documented.

One cheap win first: **the dropdowns use a bare `enum`, so options show as raw
values** (`flat`, `stacking`). A `oneOf` with per-option titles would read
better and was deliberately not used — nothing here can confirm the renderer
tolerates extra keys inside an option, and being wrong **blanks the whole
dialog**. Read `crates/ui-egui/src/plugin_menu.rs`'s `choices()` first. Do not
infer it; that mistake cost three releases.

### 4. Phase 3 variants, Phase 5 layouts

Completeness: magnets, screws, weighted, skeletonised, non-rectangular.
Stuart: *"I don't often use the screw mounts and the magnetic features, so
those would be added in for completeness sake."*

**Phase 3's magnet baseplate is blocked** on `spec/DIMENSIONS.md` §7b — below.
Its one ready item, drawer-fit sizing, shipped in 0.4.1.

---

## Open questions

### Blocking something

**§7b — magnet baseplates: two generators, two constructions.**
gridfinitygenerator gives 4.65 on a flat 3.000 block; kennetek gives 5.600 with
a cell pocket that is **not** the profile §7.1 settled, which probably means it
is not a plain magnet plate at all. Blocks Phase 3's magnet variant. One
properly-labelled magnet plate closes it.

### Not blocking

**The magnet easy-release feature is measured but not decoded.**
`gf-extended-bin-1x1x3-s1x1-069c8.stl` has it and `…-ae59c.stl` does not, so
the pair subtracts to exactly that geometry — the trick that settled the lid.
Deferred to Phase 3 at Stuart's direction.

**gridfinitygenerator.com is the established outlier** (§7.6). Read §5a's
findings as that generator's choices rather than the ecosystem's.

**The progress bar has never been watched.** The calls provably reach the host
and do not trap, but `plugin test` surfaces `log` and not progress. A 6×6×6 bin
is half a minute of kernel work and the best place to look.

**Editing in the parameters table has never been watched by a person**, though
it is the premise the whole design rests on. `scripts/sweep.py` drives exactly
that through `--param` on the real engine, hundreds of cases deep, so it is
well evidenced — just not by someone with the table open. The shelf's brace is
now a good demonstration: tick `shelf_gusset` on and the ribs appear, sized to
the grid.

### Retired today

- ~~Nothing has ever been printed~~ — a shelf has, and it works.
- ~~The Skådis T-clip's licence is unread~~ — CC BY 4.0, credit shipped.
- ~~Nobody can download this~~ — `releases/`, plus tagged GitHub Releases.
- ~~Is the dialog drawable?~~ — all four confirmed by a person.

---

## Conventions worth not rediscovering

- **Design sketches go in `docs/`, as self-contained HTML you can open off
  disk.** Never publish one to the web. Real `<!doctype>` and
  `<meta charset="utf-8">`, everything inlined.
- **Reference meshes are gitignored and this repo is public.** Each folder
  carries its own rule — `reference/*.stl` does **not** reach into a subfolder,
  which caught the project out twice. Create the rule with the folder.
- **Record the generator and version** with any mesh. A measurement whose
  provenance is unknown can only ever be cited as "one implementation".
- **Never swap a shipped single-sourced number for a different single-sourced
  one.** That rule is what stopped §7.6 becoming a half-millimetre
  misalignment in every bin-to-baseplate pairing.
- **A release's prose is worth a version.** 0.8.1 changed no geometry and
  shipped anyway, because the credit it carries belongs in the zip rather than
  only in the repo.
