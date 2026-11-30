# solidcraft-gridfinity

A [Gridfinity](https://gridfinity.xyz) generator for
[SolidCraft](https://github.com/tangency-labs/solidcraft): bins, baseplates,
lids and wall shelves, as a sandboxed WebAssembly plugin.

**Status: four object families build.** The plugin builds, installs, and makes
bins, baseplates, lids and shelves — parametric, and editable afterwards in the
parameters table. One design can hold several of them: a bin, its baseplate,
another bin and a shelf to hang them on are each their own action, each placed
clear of the last, each editable on its own. See [PLAN.md](PLAN.md) for the
design and [HANDOFF.md](HANDOFF.md) for what is done and what is next.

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
| **Shelves** | a deck that **is** the baseplate, a back plate, a brace of 45° ribs, and **IKEA Skådis T-clip seats** — one near each end, always a whole multiple of the board's hole pitch apart. Every seat dimension measured off the clip and the seat its author supplies |

## Layout

```
spec/            the dimensions of record, each with source and confidence
reference/       .sc proofs the sweeps drive, and imported reference geometry
gridfinity/      the plugin package that ships (plugin.json, .wasm, icons, tests)
gridfinity-src/  the Rust crate that builds the component
scripts/         bake-wit.sh pins the WIT; sweep.py and multi.py are the guards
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

Install with **Preferences › Plugins › Install plugin…**. Both entries are then
also MCP tools (`gridfinity.bin`, `gridfinity.baseplate`), so Claude Code can
drive them directly.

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

MIT, see [LICENSE](LICENSE).
