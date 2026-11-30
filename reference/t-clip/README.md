# reference/t-clip/

The Skådis T-clip, the seat its author supplies for the part it attaches to,
and a shelf Stuart built by hand with three of those seats cut into it. **The
files themselves are gitignored** — this repo is public, the clip's licence is
still unread (`../skadis/SOURCE.md`), and the shelf STL is our geometry wrapped
around somebody else's. What is committed is the *measurements*, in
[`../../spec/MOUNTS.md`](../../spec/MOUNTS.md).

| File | What it is | Measured |
|---|---|---|
| `T-Clip for Painted Skadis.step` | the clip: head, shaft, foot, tip | 2026-12-01 |
| `Clip Seat.step` | the author's void for the attached part | 2026-11-29, corrected 2026-12-01 |
| `1x5 shelf with skadis mount.stl` | a braced 1×5 shelf from this plugin with three seats cut in by hand — the example the mount was built from | 2026-12-01 |

## How they were read

SolidCraft reads STEP directly, so every quantity is measured on the geometry
rather than transcribed:

```sh
solidcraft-cli eval --in "Clip Seat.step" --json-out /tmp/seat.json
solidcraft-cli run  --in "Clip Seat.step" --out /tmp/seat.stl --quality finest
scripts/measure-stl.py /tmp/seat.stl
```

The STL was read the same way, and the *difference* between it and what this
plugin builds for the same shelf without seats is what gave the seat's volume:
71246.576 plain, 68186.253 with three seats, so 1020.1 mm³ each.

## The one number that is not measured

The board's **40 mm hole pitch** is Stuart's figure, not calipers on a Skådis.
Every seat spacing the plugin emits is a whole multiple of it, so if it is
wrong, every shelf is wrong in the same way and one parameter fixes it:
`shelf_mount_hole`.
