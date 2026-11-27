#!/usr/bin/env python3
"""Measure a binary STL: bounding box, volume, and a vertical cross-section.

The dimension conflicts in spec/DIMENSIONS.md were settled by measuring
generated reference models rather than arbitrating between written sources.
This is the tool that did it, kept so the numbers can be re-derived instead of
trusted.

    scripts/measure-stl.py reference/gridfinity-rebuilt/*.stl
    scripts/measure-stl.py --section 0 --from-z 38 reference/.../bin-...-lip-stacking.stl
    scripts/measure-stl.py --section 21 reference/.../baseplate-2x2.stl

`--section Y` cuts the mesh at that Y and prints the profile as (z, x) pairs for
x > 0, which is how a chamfer/vertical/chamfer stack is read off. `--levels`
lists the distinct Z values, which is how an absent feature is proved: a bin
with no stacking lip has nothing between its floor and its rim.
"""
from __future__ import annotations

import argparse
import struct
import sys


def triangles(path: str) -> list[tuple]:
    data = open(path, "rb").read()
    if data[:5].lower() == b"solid" and b"facet" in data[:2000]:
        sys.exit(f"{path}: ASCII STL, not supported — re-export as binary")
    count = struct.unpack("<I", data[80:84])[0]
    out, off = [], 84
    for _ in range(count):
        v = struct.unpack("<12fH", data[off:off + 50])
        off += 50
        out.append((v[3:6], v[6:9], v[9:12]))
    return out


def volume(tris: list[tuple]) -> float:
    total = 0.0
    for a, b, c in tris:
        total += (a[0] * (b[1] * c[2] - c[1] * b[2])
                  - a[1] * (b[0] * c[2] - c[0] * b[2])
                  + a[2] * (b[0] * c[1] - c[0] * b[1])) / 6.0
    return abs(total)


def section(tris: list[tuple], y0: float, places: int = 3) -> set[tuple[float, float]]:
    """Every point where an edge crosses the plane y = y0, as (x, z)."""
    pts = set()
    for tri in tris:
        for i in range(3):
            a, b = tri[i], tri[(i + 1) % 3]
            da, db = a[1] - y0, b[1] - y0
            if (da <= 0 <= db or db <= 0 <= da) and da != db:
                t = da / (da - db)
                pts.add((round(a[0] + t * (b[0] - a[0]), places),
                         round(a[2] + t * (b[2] - a[2]), places)))
    return pts


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("files", nargs="+")
    ap.add_argument("--section", type=float, metavar="Y",
                    help="cut at this Y and print the (z, x) profile for x > 0")
    ap.add_argument("--from-z", type=float, default=None, help="only report z at or above this")
    ap.add_argument("--levels", action="store_true", help="list the distinct Z levels")
    ap.add_argument("--ref-x", type=float, default=None,
                    help="also show each x as an inset from this (e.g. the outer wall)")
    a = ap.parse_args()

    for path in a.files:
        tris = triangles(path)
        vs = [v for t in tris for v in t]
        xs, ys, zs = ([v[i] for v in vs] for i in range(3))
        print(f"=== {path}")
        print(f"    {len(tris)} tris   volume {volume(tris):12.3f} mm3")
        print(f"    X {max(xs) - min(xs):9.4f}   Y {max(ys) - min(ys):9.4f}   "
              f"Z {min(zs):8.4f}..{max(zs):8.4f} ({max(zs) - min(zs):9.4f})")
        if a.levels:
            lv = sorted({round(v[2], 4) for v in vs})
            print(f"    {len(lv)} distinct Z levels: {lv}")
        if a.section is not None:
            rows = sorted({(z, x) for x, z in section(tris, a.section)
                           if x > 0 and (a.from_z is None or z >= a.from_z)})
            print(f"    section at Y={a.section:g}, x > 0"
                  + (f", z >= {a.from_z:g}" if a.from_z is not None else "") + ":")
            for z, x in rows:
                inset = f"   inset {a.ref_x - x:7.3f}" if a.ref_x is not None else ""
                print(f"      z={z:9.3f}   x={x:9.3f}{inset}")
        print()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
