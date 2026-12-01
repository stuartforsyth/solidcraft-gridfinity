# Sources

Third-party sources are **not vendored** — recorded here by URL and commit so a
transcription can always be traced back and re-checked. Licences differ; check
one before copying any code, drawing or text.

## Dimensions

| Source | What it gives | Licence | Pinned at |
|---|---|---|---|
| the published engineering drawings | **The authoritative engineering drawings.** `drawing_svg/baseplate_profile.svg`, `bin_bottom_profile.svg`, `bin_total_height.svg`, `bin_radius.svg`, `bin_round_stacking_lip_profile.svg`, `bin_sharp_stacking_lip_profile.svg`, `baseplate_radius.svg`, `baseplate_total_width.svg`, `bin_profile_width.svg`, `bin_total_width.svg` | see repo | branch `main` |
| a FreeCAD gridfinity workbench | `freecad/gridfinity_workbench/const.py` — 107 lines, every dimension as a named constant. Richest feature matrix. | LGPL-2.1 — **do not copy code** | branch `master` |
| [kennetek/gridfinity-rebuilt-openscad](https://github.com/kennetek/gridfinity-rebuilt-openscad) | `docs/constants.md`, `docs/bins.md`, `docs/baseplates.md` — the option vocabulary the Perplexing Labs web generator exposes | MIT | branch `main` |
| [gridfinity.perplexinglabs.com](https://gridfinity.perplexinglabs.com/) | Web front end over the above OpenSCAD generators (plus Extended, GRIPS, Rugged Box, Anylid) | — | — |
| [gridfinity.xyz](https://gridfinity.xyz/) | Unofficial wiki | — | — |

Gridfinity itself is by [Zack Freedman](https://www.youtube.com/watch?v=ra_9zU-mnl8), MIT.

## Mount systems

| Source | What it gives | Notes |
|---|---|---|
| [Skådis T-Clip System, Printables #256896](https://www.printables.com/model/256896-skadis-t-clip-system) | The T-mount clip, and the seat its author supplies for the part it attaches to. The shelf's seat is **measured off these**. | **CC BY 4.0**, read off the model page 2026-12-01. Attribution required, remix and commercial use allowed, no share-alike. Credited in the repo README, which ships in the plugin zip, and in the shelf's dialog. Nothing of it is redistributed. |
| The pegboard itself | Peg pitch, hole size, panel thickness | **Measure the real Skådis.** Per repo convention, record measurements with their confidence and source, and keep photo-derived estimates labelled as estimates |

## SolidCraft

**SolidCraft is dual-licensed MIT OR Apache-2.0.** One file of it is
**vendored**, the only vendored third-party file in this repo:
`gridfinity-src/wit/plugin.wit`, verbatim, because a component must be built
against the exact WIT its host serves. The notice MIT requires is in
`gridfinity-src/wit/PINNED`. Everything else below is read, not copied.

| Source | What it gives |
|---|---|
| [tangency-labs/solidcraft](https://github.com/tangency-labs/solidcraft) `docs/book/src/dev/plugins.md` | The plugin authoring guide: manifest, WIT, build, check, test, install |
| …`docs/plugins.md` | The reference: dialog annotations, selection fields, icons, preview, long jobs, docked panels, storage, importers/exporters |
| …`docs/plugin-runtime.md` | Execution and file scope, host ceiling configuration |
| …`crates/craft-plugin/README.md` | The host contract, capabilities, limits |
| …`crates/craft-plugin/wit/plugin.wit` | **The WIT. Must match the installed build** — see `scripts/bake-wit.sh`. The copy on `main` already differs from 0.49.1's. |
| …`docs/book/plugin-examples/` | `plate-maker` (command), `box-importer` (importer), `job-list` (docked panel) — built against the current WIT on every change to it |
| `/data/code/CAD/SOLIDCRAFT.md` | This setup's hard-won notes: connecting, `expect` discipline, why picks break, design-for-FDM |
