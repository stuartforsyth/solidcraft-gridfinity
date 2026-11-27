# reference/skadis/ — drop zone

> **This repository is public.** Everything in this folder is ignored by git by
> default (see `.gitignore`) precisely so third-party CAD cannot be published by
> accident. Confirm the source model's licence permits redistribution, then
> `git add -f` the specific files. If it does not, keep them here locally and
> commit only `SOURCE.md` recording what you measured from them.

Reference CAD for the **IKEA Skådis T-clip system**
([Printables #256896](https://www.printables.com/model/256896-skadis-t-clip-system/collections)),
kept as input to the mount spec. Nothing here is generated, and nothing here
ships in the plugin package.

## What to put here

**STEP is what we need.** `.f3d` is a proprietary Fusion container that
SolidCraft cannot open; STEP it can (`file.insert_step`), which means the clip
can be opened and `measure`d directly instead of having its dimensions
transcribed by eye.

In Fusion: open the design → **File › Export** → type **STEP (\*.step, \*.stp)**.
One file per distinct part, named for the part:

```
reference/skadis/t-clip.step
reference/skadis/<whatever-else-the-collection-has>.step
reference/skadis/SOURCE.md          # fill this in, see below
```

The `.f3d` archive stays for provenance — it is where the parameter *names* came
from — but the STEP is what gets measured. Screenshots or dimensioned drawings
are a distant third choice; record anything taken from them as an **estimate**,
per repo convention. An STL would work at a push, but a mesh measures worse than
a B-rep: prefer STEP wherever both are offered.

## What to record in SOURCE.md

Before anything here is used, note:

- the Printables model URL, author, version and **licence** — a
  non-commercial or no-derivatives licence changes what this repo may ship, and
  that has to be settled *before* Phase 6 starts
- which file came from where, and whether it is the author's original or a
  re-export
- what you measured on the **physical** pegboard, kept separate from what the
  STEP says

Then fill in `spec/MOUNTS.md`, marking each number with which of the two it came
from. Where the STEP and the real board disagree, that difference is the fit
allowance — and it belongs in a parameter, not a constant.
