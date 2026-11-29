# reference/bins/

Third-party bin meshes, for measuring. **Gitignored, and this repository is
public** — only this README is tracked.

All with the stacking lip **on**, one setting different per file:

| File | Grid | Settings | Recovers |
|---|---|---|---|
| `bin-1x1x2-plain.stl` | 1×1×2 | nothing on | the datum |
| `bin-2x1x2-plain.stl` | 2×1×2 | nothing on | per-cell vs perimeter; `42n − 0.5` once per bin |
| `bin-1x1x2-mag6.0x2.0.stl` | 1×1×2 | magnet only | **the 13 mm magnet offset** |
| `bin-1x1x2-magscrew6.0x2.0.stl` | 1×1×2 | magnet + screw | screw depth 6.0, Ø3.0 |
| `bin-1x1x2-magscrew6.0x3.0.stl` | 1×1×2 | magnet + screw, h **3.0** | whether pocket depth tracks the magnet |
| `bin-1x1x3-div2.stl` | 1×1×3 | 2 compartments across | divider 1.2, inside fillet 1.85 |
| `bin-1x1x6-scoop.stl` | 1×1×**6** | scoop only | scoop radius 21 |
| `bin-1x1x6-shelf.stl` | 1×1×**6** | label shelf only | shelf 12 / 1.2 / 42 / 45° |

If only four: plain, magnet + screw, scoop, shelf.

## The scoop and shelf files must be 6 units tall

Both get clamped to whatever interior height allows — this plugin does it with
`min()` in the parameter expressions, and any serious generator will too. At 4
units there is about 17.3 mm available against a nominal scoop radius of 21, so
a short bin measures **the clamp** and records it as the spec. At 6 units there
is 31.3 mm and the nominal comes through untouched.

They are separate files for the same reason: run together in a shallow bin the
two meet, which this plugin refuses outright.

## Why these first

Every number above is compiled into the shipping plugin as a `spec.rs` default
and traces to a **single source**. The magnet offset is a bare `13.0` in
`params.rs`. A wrong one is already in people's models, which is not true of the
not-yet-built scope (crush ribs, hex holes, eco), so these come first.

Record the generator and its version here when you drop the files in.
