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

## Measured 2026-11-29 — results in `spec/DIMENSIONS.md` §5a

| File | Outer | Height | Volume mm³ | Pocket |
|---|---|---|---|---|
| `plain-1x1` | 42.000 | 4.650 | 1226.909 | — |
| `mag-1x1-d4.0-h2.0` | 42.000 | 7.650 | 3374.742 | Ø4.000, floor z=1.0, depth 2.0 |
| `mag-1x1-d6.0-h1.0` | 42.000 | 7.650 | 3362.298 | Ø6.000, floor z=2.0, depth 1.0 |
| `mag-1x1-d6.0-h2.0` | 42.000 | 7.650 | 3138.298 | **through** — see below |
| `mag-1x1-d6.0-h3.0` | 42.000 | 7.650 | 3138.298 | Ø6.000, through, depth 3.0 |
| `mag-1x1-d8.0-h2.0` | 42.000 | 7.650 | 3076.076 | Ø8.000, floor z=1.0, depth 2.0 |
| `mag-2x1-d6.0-h2.0` | 84.000 × 42.000 | 7.650 | 6360.456 | 8 pockets, 4 per cell |

**`mag-1x1-d6.0-h2.0.stl` is mislabelled** — identical geometry to `d6.0-h3.0`
(same volume, same 960 triangles, same cross-sections), both a through pocket.
An export slip rather than a clamp, since Ø4 and Ø8 at h=2 both give a proper
blind 2.0 pocket. The Ø6 × 2 mm case was never captured; the rule in §5a
determines it anyway.

**⚠ GENERATOR AND VERSION NOT RECORDED.** Everything above is cited in §5a as
"one implementation" and can be no stronger until someone writes down what made
it. That also blocks §7.6 from being resolved rather than merely opened.

```sh
scripts/measure-stl.py reference/baseplates/*.stl
scripts/measure-stl.py --section 0 --ref-x 21 reference/baseplates/<one>.stl
```
