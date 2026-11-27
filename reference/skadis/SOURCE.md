# Skådis T-Clip — source record

## Provenance

| | |
|---|---|
| Model | Skådis T-Clip System, [Printables #256896](https://www.printables.com/model/256896-skadis-t-clip-system/collections) |
| Author | **TODO** — read off the model page |
| **Licence** | **TODO — UNRESOLVED. Nothing here may be derived from, redistributed, or shipped until this is read off the model page and recorded.** This repository is public; everything in this folder is gitignored by default for that reason. |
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

Two things, in this order:

1. **The parameters table, as text.** Open the archive in Fusion →
   **Modify › Change Parameters** → copy the table out. That gives every name,
   value, expression, unit and comment at once — strictly better than anything
   recoverable from the file, and it is what `spec/MOUNTS.md` needs.
2. **STEP exports.** Fusion → **File › Export** → type **STEP (\*.step, \*.stp)**,
   one file per part (the clip; and the dummy board separately if useful).
   SolidCraft opens STEP, so the clip can then be `measure`d directly.

Independently of both: **measure the real pegboard with calipers.** The archive
gives the author's board, not the board. Where they differ, that difference is
the fit allowance, and it belongs in a parameter. Keep the two apart.
