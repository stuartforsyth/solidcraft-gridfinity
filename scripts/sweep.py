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
from math import pi

# Spec — see spec/DIMENSIONS.md. Values marked "agreed" there.
PITCH, CLEARANCE, UNIT_H = 42.0, 0.5, 7.0
C1, WALL, C2 = 0.8, 1.8, 2.15
R_TOP = 3.75
FOOT_H = C1 + WALL + C2
K = 4 - pi  # a rounded rectangle of side S, radius r, has area S^2 - K r^2


def _taper(side: float, radius: float, h: float) -> float:
    """Volume of a rounded-rect prism tapered 45 degrees outward over height h."""
    return ((side + 2 * h) ** 3 - side**3) / 6 - K * (((radius + h) ** 3 - radius**3) / 3)


def one_foot() -> float:
    top = PITCH - CLEARANCE
    r_mid, mid = R_TOP - C2, top - 2 * C2
    r_bot, bot = r_mid - C1, mid - 2 * C1
    return (
        _taper(bot, r_bot, C1)
        + (mid * mid - K * r_mid * r_mid) * WALL
        + _taper(mid, r_mid, C2)
    )


FOOT = one_foot()


def expected(gx: int, gy: int, gz: int) -> tuple[float, tuple[float, float, float]]:
    bx, by, bh = gx * PITCH - CLEARANCE, gy * PITCH - CLEARANCE, gz * UNIT_H
    prism = (bx * by - K * R_TOP**2) * (bh - FOOT_H)
    return gx * gy * FOOT + prism, (bx, by, bh)


def measure(cli: str, design: str, params: dict[str, int], workdir: str) -> dict:
    out = os.path.join(workdir, "swept.sc")
    args = [cli, "run", design, "--param-check", "strict",
            "--validation", "each_feature", "--save", out, "--quiet"]
    for k, v in params.items():
        args += ["--param", f"{k}={v}"]
    run = subprocess.run(args, capture_output=True, text=True, timeout=600)
    if run.returncode != 0:
        return {"error": (run.stderr or run.stdout).strip().splitlines()[-1:] or ["failed"]}
    js = os.path.join(workdir, "measured.json")
    run = subprocess.run([cli, "eval", "--in", out, "--json-out", js, "--quiet"],
                         capture_output=True, text=True, timeout=600)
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
    a = ap.parse_args()

    cases = [(x, 1, 3) for x in range(1, a.max + 1)]
    cases += [(1, y, 3) for y in range(2, a.max + 1)]
    cases += [(a.max, a.max, 3), (2, 3, 3)]
    cases += [(2, 1, int(z)) for z in a.heights.split(",")]

    failures = 0
    with tempfile.TemporaryDirectory() as workdir:
        for gx, gy, gz in cases:
            want_v, (bx, by, bh) = expected(gx, gy, gz)
            got = measure(a.cli, a.design, {"grid_x": gx, "grid_y": gy, "grid_z": gz}, workdir)
            if "error" in got:
                print(f"FAIL {gx}x{gy}x{gz}  {got['error'][0]}")
                failures += 1
                continue
            bodies = got.get("body_count")
            have_v = got.get("total", {}).get("volume_mm3")
            if have_v is None:
                print(f"FAIL {gx}x{gy}x{gz}  no volume in measurement: {list(got)}")
                failures += 1
                continue
            rel = abs(have_v - want_v) / want_v
            ok = rel <= a.tol and bodies == 1
            print(f"{'pass' if ok else 'FAIL'} {gx}x{gy}x{gz:<3} "
                  f"bodies {bodies}  {have_v:14.4f} mm3  "
                  f"expected {want_v:14.4f}  rel {rel:.2e}  "
                  f"({bx:g} x {by:g} x {bh:g})")
            failures += not ok

    print(f"\n{len(cases) - failures}/{len(cases)} passed")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
