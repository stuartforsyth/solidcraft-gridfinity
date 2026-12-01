# solidcraft-gridfinity

A [Gridfinity](https://gridfinity.xyz) generator for
[SolidCraft](https://github.com/tangency-labs/solidcraft): bins, baseplates,
lids and wall shelves, as a sandboxed WebAssembly plugin.

### **[⬇ Download the plugin](releases/) — one 100 KB file, every platform**

No account, no build tools: grab
[gridfinity-0.8.1.zip](https://github.com/stuartforsyth/solidcraft-gridfinity/raw/main/releases/0.8.1/gridfinity-0.8.1.zip)
and install it with **Preferences › Plugins › Install plugin…**. Needs
SolidCraft 0.51.1 or newer. [Release notes](releases/0.8.1/RELEASE.md).

**Status: four object families build.** The plugin builds, installs, and makes
bins, baseplates, lids and shelves — parametric, and editable afterwards in the
parameters table. One design can hold several of them: a bin, its baseplate,
another bin and a shelf to hang them on are each their own action, each placed
clear of the last, each editable on its own. See [PLAN.md](PLAN.md) for the
design and [HANDOFF.md](HANDOFF.md) for what is done and what is next.

## Install

Every build is committed in **[`releases/`](releases/)** — download the zip
straight from the repo, no account and no release page, then in SolidCraft:
**Preferences › Plugins › Install plugin…** and pick it. **Bin**,
**Baseplate**, **Lid** and **Shelf** appear in the menus, and are also MCP
tools (`gridfinity.bin`, `gridfinity.baseplate`, `gridfinity.lid`,
`gridfinity.shelf`), so an agent can drive them directly.

**One file covers every platform.** The plugin is a WebAssembly component that
imports nothing from the operating system — no files, no network, no clock — so
the same zip installs on Linux, macOS and Windows, and on Linux it makes no
difference which distribution or which packaging of SolidCraft you have. There
is nothing to compile unless you want to change it.

It needs **SolidCraft 0.51.1 or newer**, which the manifest declares: an older
build refuses the plugin and says so rather than failing obscurely. Verified on
0.51.1 and on 0.53.0.

> **Printed and tested, 2026-12-01.** A shelf off this plugin has been
> printed, fitted with a Skådis T-clip and used: the clip twists into its
> seat, a bin clears the clip, and the brace is the shape it should be. Two
> earlier prints found two real faults that no arithmetic here would have
> caught, and both are fixed in what you are downloading.
>
> No bin, baseplate or lid has been printed on its own — only the shelf that
> carries them.
>
> One figure about the pegboard is still **stated rather than measured** — its
> 40 mm hole pitch, which decides whether a shelf hangs at all. Its thickness
> is measured. Both are single parameters that correct every shelf at once.
> Treat this as a test release and please
> [report what did not fit](https://github.com/stuartforsyth/solidcraft-gridfinity/issues),
> with your SolidCraft version and your platform.

## The idea

Most generators hand you a finished mesh: to change the grid you start again.
This one aims at a different output:

> **The dialog seeds the model; the parameters table edits it.**

Every dimension is emitted as a SolidCraft parameter and every feature field is
an expression over them. The base array is patterned with `count1: "grid_x"`,
which SolidCraft accepts as an expression, so:

- change `bin_grid_x` from 2 to 5 and the bin grows — feet, magnet holes, dividers
- untick `stacking_lip` and `config.rule` suppresses the lip features
- the feature count stays constant (~20) whatever the grid size, so there is no
  cell cap, and live Preview keeps working
- and it is per object: `bin2_grid_x` grows the second bin and leaves the first
  and the baseplate exactly as they were

See [PLAN.md §3](PLAN.md) for why. **Proven in Phase 0** before any Rust was
written: `reference/bin-2x1x3.sc` is a hand-built parametric bin, and
`scripts/sweep.py` drives it across the whole parameter range, checking every
result against a volume computed from the spec rather than captured from the
model — which is how it caught `solid.hole` silently failing to follow its
parameters.

## Planned scope

| Family | Variants |
|---|---|
| **Bins** | compartments, scoop, label shelf; base holes none / magnet / +screw / **+printable slit**; lip **none / stacking / thin** — all built. Still to come: blank, storage, parts and eco variants |
| **Baseplates** | plain, magnet, screw-together, weighted, skeletonised; sized by grid count **or fitted to a drawer** |
| **Lids** | flat top or a stacking socket another bin seats on — both built. The plug is the bin's own foot profile with a fit allowance, so it needs no dimension the spec did not already have |
| **Shelves** | a deck that **is** the baseplate, a back plate, a brace of flat-bottomed ribs **reaching the middle of the last row** without making the shelf taller, and **IKEA Skådis T-clip seats** — one near each end, always a whole multiple of the board's hole pitch apart. Every seat dimension measured off the clip and the seat its author supplies |

## Layout

```
spec/            the dimensions of record, each with source and confidence
reference/       .sc proofs the sweeps drive, and imported reference geometry
gridfinity/      the plugin package that ships (plugin.json, .wasm, icons, tests)
gridfinity-src/  the Rust crate that builds the component
releases/        the built plugin, per version, committed so it can be downloaded
scripts/         bake-wit.sh pins the WIT; release.sh cuts a release;
                 sweep.py and multi.py are the guards
```

## Build

Needs Rust with the `wasm32-unknown-unknown` target, `wasm-tools`, and
SolidCraft's `solidcraft-cli`.

On Nix, `flake.nix` provides `wasm-tools`; `direnv allow` once and it is on your
`PATH` in this folder, or use `nix develop`. The Rust toolchain comes from
`rustup` (`rustup default stable && rustup target add wasm32-unknown-unknown`) —
deliberately not from the flake, since the wasm target has to be added through
rustup regardless.

**`wit-bindgen` must be 0.63 or newer**; 0.46 cannot parse SolidCraft's 0.2 WIT.
See [HANDOFF.md](HANDOFF.md) step 1.

```sh
./build.sh                                  # -> dist/gridfinity/ and the .zip
solidcraft-cli plugin check gridfinity      # what Install would refuse
solidcraft-cli plugin test  gridfinity      # tests/*.json on the real host
```

`build.sh` writes both `dist/gridfinity/` and the installable
`dist/gridfinity-<version>.zip`. Install it as above — the content hash changes
with every build, so reinstall after each one.

Note the zip deliberately ships **without** `tests/`, so `plugin test` against
the zip only runs each entry's defaults. Gate a release on the folder:
`solidcraft-cli plugin test gridfinity --require-cases` runs all 31 cases.

To publish one, `scripts/release.sh` does the whole sequence — build, both
gates, then `releases/<version>/` with a checksum and a notes file:

```sh
scripts/release.sh            # write releases/<version>/
scripts/release.sh --push     # ... and commit and push it
```

It refuses to write anything until `plugin check` and all 31 cases pass on the
real host, which is why a release is cut from a machine with SolidCraft on it
rather than from CI.

## Attribution

Gridfinity is by [Zack Freedman](https://www.youtube.com/watch?v=ra_9zU-mnl8)
(MIT). This is an independent implementation of the published dimensions and is
affiliated with neither him nor SolidCraft.

Dimensions were settled by **measuring generated reference models**, not by
transcription — see [spec/DIMENSIONS.md](spec/DIMENSIONS.md), which records every
number with its source and confidence. Every feature-set and dimension
reference consulted is listed, with its licence, in
[spec/sources/README.md](spec/sources/README.md) — among them
[kennetek/gridfinity-rebuilt-openscad](https://github.com/kennetek/gridfinity-rebuilt-openscad)
(MIT), whose option vocabulary this plugin's dialog follows.

Built on [SolidCraft](https://github.com/tangency-labs/solidcraft) (dual MIT
OR Apache-2.0), whose `plugin.wit` interface file is vendored verbatim — it has
to be, since a component is refused unless it was built against the exact WIT
its host serves. The notice is kept in `gridfinity-src/wit/PINNED`. The
compiled plugin also links `serde_json` and `wit-bindgen`, both MIT OR
Apache-2.0.

### The Skådis clip

The shelf presents the attachment seat an IKEA Skådis T-clip twists into. That
seat is **measured off the
[Skådis T-Clip System](https://www.printables.com/model/256896-skadis-t-clip-system)**
on Printables, by its author, licensed
**[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)** — attribution
required, remix and commercial use allowed, no share-alike. Credit to that
author for the clip and for the seat profile it twists into.

**None of their work is redistributed here** — no geometry, no files. The clip
is printed from their model; this plugin only cuts the seat. What this repo
records is measurements taken off it, in [spec/MOUNTS.md](spec/MOUNTS.md), with
the provenance in [reference/skadis/SOURCE.md](reference/skadis/SOURCE.md).

If you publish a shelf made by this plugin, it carries that seat — please pass
the credit on. CC BY asks for attribution, not for your work to change licence:
this plugin stays MIT.

By **Stuart Forsyth**, open source under the MIT licence — see
[LICENSE](LICENSE). SolidCraft's plugin manifest has no author, homepage or
licence field, so the zip carries this README and `LICENSE` instead.
