#!/usr/bin/env python3
"""Parametric sweep harness.

`solidcraft-cli plugin test` runs an entry once and measures once; it cannot
drive parameters afterwards. So nothing in the stock plugin harness protects the
premise this project rests on — that a model generated with expression-driven
feature fields really does follow its parameters. This does.

For each (grid_x, grid_y, grid_z) it sets the parameters on a saved design,
measures the result, and compares against a volume computed here from the
Gridfinity spec. The expected value is arithmetic, not a golden file: a wrong
model and a wrong expectation cannot agree by accident.

    scripts/sweep.py reference/bin-2x1x3.sc
    scripts/sweep.py reference/bin-2x1x3.sc --max 6
"""
from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
from math import pi

# Spec — see spec/DIMENSIONS.md. Values marked "agreed" there.
PITCH, CLEARANCE, UNIT_H = 42.0, 0.5, 7.0
C1, FWALL, C2 = 0.8, 1.8, 2.15
R_TOP = 3.75
FOOT_H = C1 + FWALL + C2
K = 4 - pi  # a rounded rectangle of side S, radius r, has area S^2 - K r^2

# Interior — all "choice" values, matching the reference design's parameters.
WALL, DIV_T, INSIDE_R = 1.2, 1.2, 1.85
FLOOR_H = UNIT_H

# The void one base hole leaves at base_holes = 3 (counterbore + screw +
# printable slit). MEASURED, not derived: the slot-and-square bridging geometry
# is SolidCraft's `solid.hole bridge` implementation, not a Gridfinity spec
# dimension, so there is nothing to derive it from. Taken once from the 2x1
# reference ((69843.30021306129 - 68980.39858895383) / 8) and then asserted to
# scale exactly with the hole count — which is the property under test.
HOLE_VOID = 107.86270301343250


def _taper(side: float, radius: float, h: float) -> float:
    """Volume of a rounded-rect prism tapered 45 degrees outward over height h."""
    return ((side + 2 * h) ** 3 - side**3) / 6 - K * (((radius + h) ** 3 - radius**3) / 3)


def one_foot() -> float:
    top = PITCH - CLEARANCE
    r_mid, mid = R_TOP - C2, top - 2 * C2
    r_bot, bot = r_mid - C1, mid - 2 * C1
    return (
        _taper(bot, r_bot, C1)
        + (mid * mid - K * r_mid * r_mid) * FWALL
        + _taper(mid, r_mid, C2)
    )


FOOT = one_foot()


def expected(gx: int, gy: int, gz: int, dx: int, dy: int,
             holes: int) -> tuple[float, tuple[float, float, float]]:
    """Volume of the bin, from the spec. Nothing here reads the model."""
    bx, by, bh = gx * PITCH - CLEARANCE, gy * PITCH - CLEARANCE, gz * UNIT_H
    v = gx * gy * FOOT + (bx * by - K * R_TOP**2) * (bh - FOOT_H)

    inner_x, inner_y = bx - 2 * WALL, by - 2 * WALL
    comp_w = (inner_x - (dx - 1) * DIV_T) / dx
    comp_d = (inner_y - (dy - 1) * DIV_T) / dy
    v -= dx * dy * (comp_w * comp_d - K * INSIDE_R**2) * (bh - FLOOR_H)

    if holes:
        v -= 4 * gx * gy * HOLE_VOID
    return v, (bx, by, bh)


def measure(cli: str, design: str, params: dict[str, int], workdir: str,
            limit: float) -> dict:
    """Rebuild `design` with `params` and measure it. Never raises."""
    out = os.path.join(workdir, "swept.sc")
    args = [cli, "run", design, "--param-check", "strict",
            "--validation", "each_feature", "--save", out, "--quiet"]
    for k, v in params.items():
        args += ["--param", f"{k}={v}"]
    try:
        run = subprocess.run(args, capture_output=True, text=True, timeout=limit)
    except subprocess.TimeoutExpired:
        # A rebuild that will not finish is a result, not a crash: a model that
        # takes longer than a person will wait has failed, and the sweep has to
        # carry on and report the rest.
        return {"error": [f"rebuild did not finish within {limit:g}s"]}
    if run.returncode != 0:
        return {"error": (run.stderr or run.stdout).strip().splitlines()[-1:] or ["failed"]}
    js = os.path.join(workdir, "measured.json")
    try:
        run = subprocess.run([cli, "eval", "--in", out, "--json-out", js, "--quiet"],
                             capture_output=True, text=True, timeout=limit)
    except subprocess.TimeoutExpired:
        return {"error": [f"measurement did not finish within {limit:g}s"]}
    if run.returncode != 0:
        return {"error": [(run.stderr or run.stdout).strip()]}
    with open(js) as fh:
        return json.load(fh)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("design")
    ap.add_argument("--max", type=int, default=6, help="largest grid count to try (default 6)")
    ap.add_argument("--heights", default="2,3,6,12", help="grid_z values (default 2,3,6,12)")
    ap.add_argument("--cli", default=os.environ.get("SOLIDCRAFT_CLI")
                    or shutil.which("solidcraft-cli") or "solidcraft-cli")
    ap.add_argument("--tol", type=float, default=1e-6, help="relative tolerance (default 1e-6)")
    ap.add_argument("--timeout", type=float, default=120.0,
                    help="seconds one case may take before it counts as failed "
                         "(default 120; a rebuild slower than this is a defect)")
    a = ap.parse_args()

    m = a.max
    # (grid_x, grid_y, grid_z, div_x, div_y, base_holes)
    cases = [(x, 1, 3, 1, 1, 3) for x in range(1, m + 1)]
    cases += [(1, y, 3, 1, 1, 3) for y in range(2, m + 1)]
    cases += [(m, m, 3, 1, 1, 3), (2, 3, 3, 1, 1, 3)]
    cases += [(2, 1, int(z), 1, 1, 3) for z in a.heights.split(",")]
    # compartments, on a grid big enough for them
    cases += [(3, 2, 6, d, 1, 3) for d in range(1, 5)]
    cases += [(3, 2, 6, 2, d, 3) for d in range(1, 4)]
    # the holes themselves, on and off
    cases += [(2, 1, 3, 2, 1, 0), (2, 1, 3, 2, 1, 3), (4, 3, 3, 1, 1, 0)]

    failures = 0
    with tempfile.TemporaryDirectory() as workdir:
        for gx, gy, gz, dx, dy, holes in cases:
            label = f"{gx}x{gy}x{gz} div {dx}x{dy} holes {holes}"
            want_v, (bx, by, bh) = expected(gx, gy, gz, dx, dy, holes)
            t0 = time.monotonic()
            got = measure(a.cli, a.design,
                          {"grid_x": gx, "grid_y": gy, "grid_z": gz,
                           "div_x": dx, "div_y": dy, "base_holes": holes},
                          workdir, a.timeout)
            secs = time.monotonic() - t0
            if "error" in got:
                print(f"FAIL {label:<26} {secs:6.1f}s  {got['error'][0]}")
                failures += 1
                continue
            bodies = got.get("body_count")
            have_v = got.get("total", {}).get("volume_mm3")
            if have_v is None:
                print(f"FAIL {label}  no volume in measurement: {list(got)}")
                failures += 1
                continue
            rel = abs(have_v - want_v) / want_v
            ok = rel <= a.tol and bodies == 1
            print(f"{'pass' if ok else 'FAIL'} {label:<26} {secs:6.1f}s  "
                  f"bodies {bodies}  {have_v:13.4f} mm3  "
                  f"expected {want_v:13.4f}  rel {rel:.2e}")
            failures += not ok

    print(f"\n{len(cases) - failures}/{len(cases)} passed")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
