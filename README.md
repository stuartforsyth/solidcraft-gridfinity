# solidcraft-gridfinity

A [Gridfinity](https://gridfinity.xyz) generator for
[SolidCraft](https://github.com/tangency-labs/solidcraft): bins, baseplates and
(later) wall-mounted shelves, as a sandboxed WebAssembly plugin.

**Status: planning. No code yet.** See [PLAN.md](PLAN.md) for the design and
[HANDOFF.md](HANDOFF.md) for what to do next, in order.

## What makes this one different

There is already a working SolidCraft gridfinity plugin
([haashimrehan/solidcraft-gridfinity](https://github.com/haashimrehan/solidcraft-gridfinity)).
It bakes **plain numbers** into the result — its README says "to change the
grid, run the plugin again" — and it joins one foot per cell, which caps it at
25 cells inside the 30-second plugin budget.

This one aims at a different output:

> **The dialog seeds the model; the parameters table edits it.**

Every dimension is emitted as a SolidCraft parameter and every feature field is
an expression over them. The base array is patterned with `count1: "grid_x"`,
which SolidCraft accepts as an expression, so:

- change `grid_x` from 2 to 5 and the bin grows — feet, magnet holes, dividers
- untick `stacking_lip` and `config.rule` suppresses the lip features
- the feature count stays constant (~20) whatever the grid size, so there is no
  cell cap, and live Preview keeps working

See [PLAN.md §3](PLAN.md) for why. **Proven in Phase 0** before any Rust was
written: `reference/bin-2x1x3.sc` is a hand-built parametric bin, and
`scripts/sweep.py` drives it across the whole parameter range, checking every
result against a volume computed from the spec rather than captured from the
model — which is how it caught `solid.hole` silently failing to follow its
parameters.

## Planned scope

| Family | Variants |
|---|---|
| **Bins** | blank, storage, parts, eco; base holes none / magnet / +screw / +printable slit; stacking lip regular / subtracted / height-preserving; compartments, scoop, label shelf |
| **Baseplates** | plain, magnet, screw-together, weighted, skeletonised; sized by grid count **or fitted to a drawer** |
| **Shelves** | gridfinity shelves with pluggable mount backends — **IKEA Skådis T-mount clip first** |

## Layout

```
spec/            the dimensions of record, each with source and confidence
reference/       hand-built .sc proofs (Phase 0), the spec made geometry
gridfinity/      the plugin package that ships (plugin.json, .wasm, icons, tests)
gridfinity-src/  the Rust crate that builds the component
scripts/         bake-wit.sh — pin the WIT to the running app's build
```

## Build (once Phase 1 exists)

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

Install with **Preferences › Plugins › Install plugin…**. Every entry is then
also an MCP tool (`gridfinity.bin`), so Claude Code can drive it directly.

## Attribution

Gridfinity is by [Zack Freedman](https://www.youtube.com/watch?v=ra_9zU-mnl8)
(MIT). This is an independent implementation of the published dimensions and is
affiliated with neither him nor SolidCraft.

Dimension and feature-set sources, with licences, are listed in
[spec/sources/README.md](spec/sources/README.md):
the published engineering drawings
and its [FreeCAD workbench](https://github.com/the written source/FreeCAD-Gridfinity-Workbench),
[kennetek/gridfinity-rebuilt-openscad](https://github.com/kennetek/gridfinity-rebuilt-openscad),
and [haashimrehan/solidcraft-gridfinity](https://github.com/haashimrehan/solidcraft-gridfinity).

MIT, see [LICENSE](LICENSE).
