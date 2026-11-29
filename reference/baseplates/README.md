# reference/baseplates/

Third-party baseplate meshes, for measuring. **Gitignored, and this repository
is public** — only this README is tracked.

Wanted, all magnet baseplates from one generator with screw/counterbore options
**off**, plus one plain plate as the control:

| File | Grid | Magnet Ø | Magnet h |
|---|---|---|---|
| `mag-1x1-d6.0-h2.0.stl` | 1×1 | 6.0 | 2.0 |
| `mag-2x1-d6.0-h2.0.stl` | 2×1 | 6.0 | 2.0 |
| `mag-1x1-d6.0-h1.0.stl` | 1×1 | 6.0 | **1.0** |
| `mag-1x1-d6.0-h3.0.stl` | 1×1 | 6.0 | **3.0** |
| `mag-1x1-d4.0-h2.0.stl` | 1×1 | **4.0** | 2.0 |
| `mag-1x1-d8.0-h2.0.stl` | 1×1 | **8.0** | 2.0 |
| `plain-1x1.stl` | 1×1 | — | — |

If only three are convenient: the first, and the two height variants.

**What they settle.** `spec/DIMENSIONS.md` §5 marks the 0.6 mm skin under a
magnet plate's pockets **unsourced** — the only such row in the file — and it
blocks the Phase 3 magnet variant. Varying the magnet height separates the skin
from the pocket depth by subtraction: if total height tracks the magnet, the
skin is `H − 4.65 − h` and falls out exactly. Varying the diameter separates
pocket clearance, the 1.2 mm edge thickness and the 3 mm base hole, which the
table currently holds as three independent single-sourced numbers.

Record the generator and its version here when you drop the files in —
provenance is half the value.

```sh
scripts/measure-stl.py reference/baseplates/*.stl
scripts/measure-stl.py --section 0 --ref-x 21 reference/baseplates/<one>.stl
```
