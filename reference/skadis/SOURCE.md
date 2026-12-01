# Skådis T-Clip — source record

## Provenance

| | |
|---|---|
| Model | Skådis T-Clip System, [Printables #256896](https://www.printables.com/model/256896-skadis-t-clip-system/collections) |
| Author | Named on the [model page](https://www.printables.com/model/256896-skadis-t-clip-system). Printables 403s automated fetching, so it is linked rather than transcribed — CC BY 4.0 §3(a)(2) allows attribution by a link to a resource carrying the creator information. |
| **Licence** | **CC BY 4.0** — Creative Commons Attribution 4.0 International. Read off the model page 2026-12-01. Attribution required; remix allowed; commercial use allowed. Resolved — this was the project's last blocking licence question. |
| Supplied | 2026-11-27, by the repo owner, as an **unpacked Fusion 360 archive** |
| Internal design name | `Skadis Twist Lock v31` (folder says v32) |
| Archive date | 2022-09-18 |

## What is actually here

```
Skadis T-Clip v32/                      an unpacked .f3d (Fusion document container)
  Manifest.dat                          FusionDocType: f3d
  FusionAssetName[Active]/
    Breps.BlobParts/*.smb, *.smbh       Autodesk ShapeManager solids — PROPRIETARY
    Design1/BulkStream.dat              the parametric design: features, sketches, parameters
    Design1/MetaStream.dat              GUID/object metadata
    Previews/small.png                  rendered preview (copied to ../preview.png)
preview.png                             the same preview, for convenience
```

## What CC BY 4.0 settles, and what it obliges

**Settles:** deriving from this work is permitted, including commercially, and
the files could be redistributed if there were a reason to. The folder stays
gitignored by choice rather than necessity — there is no need to host somebody
else's archive to keep our measurements honest.

**Obliges:** attribution, wherever the work or an adaptation of it goes. The
shelf's seat is measured off this clip, so the credit travels with the plugin:
it is in the repo README, which ships inside the plugin zip, and in the shelf
entry's own dialog text. CC BY carries **no share-alike**, so this plugin stays
MIT; the attribution is a notice, not a licence on our code.

Anyone publishing a shelf **made by** this plugin is distributing an adaptation
of that interface, and should carry the same credit.

**There is no STEP, STL or any neutral format here, and SolidCraft cannot read
any of it.** `.smb` is Autodesk's native ShapeManager BREP format. The geometry
is therefore *not* usable as reference geometry in its current form — see
"What would unblock this" below.

## What the preview shows

A section of Skådis pegboard (four oblong slots) with the clip through the
centre slot. It is a **twist lock**: a shaft passes through the slot, and an end
peg rotates behind the board to lock, clamping an attached part against the
front face. The Fusion document models the pegboard too, as a "Dummy Skådis
Board" reference body — so it holds *the author's* idea of the board, which is
not the same thing as a measurement of a real one.

## What was recovered, and how reliable it is

### Reliable — the parameter vocabulary

Extracted from a contiguous parameter-name table in `BulkStream.dat`. These are
the ten user parameters the design is driven by:

| Parameter | What it evidently governs |
|---|---|
| `SkadisBoardThickness` | the board the clip passes through |
| `PaintedSkadisThickness` | variant: painted boards are thicker |
| `UnpaintedSkadisThickness` | variant: bare hardboard |
| `ClipLengthTolerance` | clamping slack — the design comments it "determines how *tight* the clip fastens together" |
| `ResultingClipLength` | **derived**: `SkadisBoardThickness + ClipLengthTolerance` |
| `TwistLimitAngle` | how far the lock rotates before it stops |
| `AttachmentSlotAngle` | the slot in the attached part the clip engages |
| `AttachmentSlotTolerance` | fit of that slot |
| `EndPegTolerance` | fit of the peg behind the board |
| `PartMinimumThickness` | **the minimum thickness of the part being attached** |

Named features and joints also recovered: `Skadis Hole Dimensions`,
`Skadis Board Thickness`, `Reference Skadis Shape`, `Dummy Skadis Board`,
`Skadis Smooth Edges`, `Skadis Fillet`, `Twist Clip`, `Twist Shaft Profile`,
`Skadis Shaft Length`, `End Peg Length`, `End Peg Tolerance`,
`End Twist Position`, `Clip Ramp`, and the joints `Clip and Skadis Board`,
`Clip and Attached Part`, `Attached Part and Skadis Board`.

### Not recovered — every numeric value

The values are stored as binary doubles elsewhere in the stream, not beside
their names. A pool of unit-tagged strings does exist in the file
(`5 mm`, `20 mm`, `2.4 mm`, `1.5 mm`, `5.3 mm`, `3.18 mm`, `40 deg`, …) but
**there is no sound way to pair them with parameters**, and guessing a fit
tolerance is worse than not having it. Nothing numeric from this archive has
been written into `spec/MOUNTS.md`, and nothing should be.

## Why this matters more than the numbers

The parameter names alone settle a design question for our side:
`PartMinimumThickness`, `AttachmentSlotAngle` and `AttachmentSlotTolerance`
describe **an interface to a part the clip is not part of**. The clip clamps an
attached part; the attached part only has to present a slot of the right angle
and tolerance and be at least `PartMinimumThickness` thick.

So a Skådis shelf **does not model the clip at all**. It provides the attachment
slot, and the clip stays a separately printed part. That also disposes of the
open question in PLAN.md Phase 6d about whether a flexing clip can print in the
shelf's orientation: it is already a separate part by the original author's
design.

## What would unblock this

**STEP files, downloaded from the model page.** No Fusion needed, and none is
available here. Drop them in this folder:

```
reference/skadis/t-clip.step            the clip itself
reference/skadis/<other parts>.step     whatever else the collection ships
```

SolidCraft reads STEP (and IGES, FreeCAD `.FCStd`, Rhino `.3dm`) through
`file.insert_step`, and the CLI measures one without opening the app at all:

```sh
solidcraft-cli eval --in reference/skadis/t-clip.step --json-out /tmp/clip.json
```

### Why STEP alone is enough

The parameter *names* above say what matters; the STEP lets each one be
**measured** rather than transcribed. That is the better half of the two — a
measurement on the actual geometry beats a number copied off a dialog.

One thing STEP does not carry is the author's split between a nominal and its
tolerance: `ResultingClipLength = SkadisBoardThickness + ClipLengthTolerance` is
a single measurable length in the solid. But **the pegboard measurement recovers
the split**: measure the real board's thickness, subtract it from the clip
length measured in the STEP, and the remainder *is* `ClipLengthTolerance`. The
same trick gives `EndPegTolerance` and `AttachmentSlotTolerance` against the
measured slot. So the two sources together reconstruct every parameter in the
table, and neither alone does.

### Still needed independently: calipers on a real pegboard

The archive carries the author's "Dummy Skådis Board", which is the author's
idea of the board, not a board. Measure a real one. Where it and the STEP
disagree, that difference is the fit allowance — which, per the paragraph above,
is exactly the quantity we are trying to recover. Keep the two apart in the
record: STEP-measured and caliper-measured are different provenances.
