# gridfinity-src/ — the Rust crate

Builds `gridfinity/gridfinity.wasm`. Kept apart from the package so the package
holds only what ships.

```
wit/plugin.wit     PINNED to the installed SolidCraft build — see wit/PINNED
                   and ../scripts/bake-wit.sh. Never take it from main.
src/lib.rs         WIT guest, entry dispatch, error mapping
src/spec.rs        every gridfinity constant, and NOTHING else
src/params.rs      schema parsing, defaults, validation (field-named refusals)
src/emit.rs        the Runner trait + parameter/expression emission
src/profile.rs     shared foot / lip / pocket builders
src/bin.rs         bin family
src/baseplate.rs   baseplate family
src/mount.rs       mount backends (Skadis T-clip first) — Phase 6
src/rules.rs       config.rule emission for the boolean toggles
```

Nothing here yet — Phase 1 of [../PLAN.md](../PLAN.md).

## Dependency versions that are not negotiable

```toml
wit-bindgen = "0.63"    # NOT 0.46
```

`0.46` is what the prior art uses and it **cannot parse SolidCraft's 0.2 WIT**:
it bundles wit-parser 0.239, which rejects `series-1` in `color-role`
(`invalid character in identifier '1'`). 0.63 bundles wit-parser 0.262, which
accepts it. `color-role` is declared in `interface types`, which the
`command-plugin` world uses, so it cannot be trimmed out of the vendored WIT.
Verified 2026-11-27 by building a throwaway component both ways.

Build the core module for `wasm32-unknown-unknown` — **never** a WASI target —
then `wasm-tools component new`. `wasm-tools` comes from this repo's devShell
(`nix develop`, or automatically via direnv).

## Why the split is this way

- **`spec.rs` holds constants and nothing else** so the spec of record
  (`../spec/DIMENSIONS.md`) has exactly one place it maps to, and the open
  conflicts there are one-line changes here.
- **`emit.rs` owns the `Runner` trait**, so every builder is testable off-host
  against a recording fake — assert the emitted command sequence without a CAD
  kernel. `lib.rs` supplies the real `Runner` over `commands::run` only under
  `cfg(target_arch = "wasm32")`, exactly as the prior art does.
- **`profile.rs` is shared** because the bin foot, the baseplate pocket and a
  shelf's grid surface are the same tapered-rounded-rect profile in different
  operations. Three copies of it is how this becomes unmaintainable.
- **`mount.rs` exists from the start** because mounts are a second axis crossing
  the first (grid × backend). See `../spec/MOUNTS.md`.
