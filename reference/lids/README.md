# reference/lids/

Third-party lid meshes, used to settle `spec/DIMENSIONS.md` §8.

**Gitignored, and this repository is public.** The meshes are Anylid output
supplied by the repo owner; their licence has not been established, so nothing
here is redistributed. Only this README is tracked.

What they settled, and what the repo kept:

- The outer size rule (`42n − clearance`, once per lid) and that the stacking
  feature is purely additive — both now recorded as measurements in §8.
- That a lid's two mating faces are the **foot profile** (§2) and the
  **baseplate pocket** (§5), offset by a fit allowance. So this project's lid
  is built from its own constants and derives no geometry from these files.

Re-derive any of it with:

```sh
scripts/measure-stl.py reference/lids/*.stl
scripts/measure-stl.py --section 0 --ref-x 20.75 reference/lids/<one>.stl
```
