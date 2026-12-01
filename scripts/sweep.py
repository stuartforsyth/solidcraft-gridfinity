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
    scripts/sweep.py reference/baseplate-3x2.sc --kind baseplate
    scripts/sweep.py reference/shelf-3x1.sc --kind shelf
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
from math import atan, cos, floor, pi, sin, sqrt, tan

# Spec — see spec/DIMENSIONS.md. Values marked "agreed" there.
PITCH, CLEARANCE, UNIT_H = 42.0, 0.5, 7.0
C1, FWALL, C2 = 0.8, 1.8, 2.15
R_TOP = 3.75
FOOT_H = C1 + FWALL + C2
# Total external height is 7n + 4.85, MEASURED (spec/DIMENSIONS.md 7.4): the
# stacking lip sits inside this envelope and does not add to it.
STACK_GAP = 0.1
BASE_OFFSET = FOOT_H + STACK_GAP
K = 4 - pi  # a rounded rectangle of side S, radius r, has area S^2 - K r^2

# Interior — all "choice" values, matching the reference design's parameters.
WALL, DIV_T, INSIDE_R = 1.2, 1.2, 1.85
FLOOR_H = UNIT_H

# Base holes. Since the holes became extrude-cuts rather than `solid.hole`
# counterbores, the voids are plain cylinders and every number here is DERIVED:
# nothing in this file is measured from the model any more.
#   base_holes 0 none / 1 magnet / 2 magnet + screw   (3 = +printable slit, TODO)
MAG_D, MAG_DEPTH = 6.5, 2.4
SCREW_D, SCREW_DEPTH = 3.0, 6.0
POCKET_VOID = pi * (MAG_D / 2) ** 2 * MAG_DEPTH
SCREW_VOID = pi * (SCREW_D / 2) ** 2 * (SCREW_DEPTH - MAG_DEPTH)

LIP_LAND, LIP_VERT = 0.1, 1.2   # tip flat; vertical below the socket (measured)
LIP_INSET = C1 + C2
LIP_REGION = (C2 - LIP_LAND) + FWALL + C1 + LIP_VERT + (LIP_INSET - WALL)
# Dividers, scoop and label shelf stop this far under the lip, clear of the feet
# of a bin stacked on top (haashimrehan's README). Applied whether or not the
# lip is on, because nothing may depend on the lip toggle.
STACK_ROOM = 1.0


def inner_top(bh: float) -> float:
    """The highest anything inside the bin may reach."""
    return bh - LIP_REGION - STACK_ROOM


def lip_volume(bx: float, by: float, dx: int, dy: int,
               comp_w: float, comp_d: float) -> float:
    """Net material the stacking lip adds.

    Built as a slab over the top of the interior with the socket cut back out,
    because `drive_parameter` does not fire on a parameter change, so no other
    feature's dimensions may depend on the lip toggle. The socket's profile is
    the bin's own foot — it is what the next bin's foot drops into.
    """
    inset_max, region = LIP_INSET, LIP_REGION
    taper, top = inset_max - WALL, C2 - LIP_LAND

    def area(i: float) -> float:
        return (bx - 2 * i) * (by - 2 * i) - K * (R_TOP - i) ** 2

    def seg(i0: float, i1: float, h: float) -> float:
        return h * (area(i0) + 4 * area((i0 + i1) / 2) + area(i1)) / 6  # exact: area is quadratic

    socket = (seg(C2, LIP_LAND, top) + seg(C2, C2, FWALL) + seg(inset_max, C2, C1)
              + seg(inset_max, inset_max, LIP_VERT) + seg(WALL, inset_max, taper))
    return region * dx * dy * (comp_w * comp_d - K * INSIDE_R ** 2) - socket


# Baseplate — every number MEASURED (spec/DIMENSIONS.md 7.1). Outer 42n exactly
# with no clearance; the pocket opens to the full 42, so the ridges between
# cells are knife edges and the plate's outer radius IS the pocket's top radius.
PLATE_C1, PLATE_WALL, PLATE_C2 = 0.7, 1.8, 2.15
PLATE_H = PLATE_C1 + PLATE_WALL + PLATE_C2
PLATE_R = 4.0


def expected_baseplate(gx: int, gy: int) -> tuple[float, tuple[float, float, float]]:
    px, py = gx * PITCH, gy * PITCH

    def area(i: float) -> float:
        return (PITCH - 2 * i) ** 2 - K * (PLATE_R - i) ** 2

    def seg(i0: float, i1: float, h: float) -> float:
        return h * (area(i0) + 4 * area((i0 + i1) / 2) + area(i1)) / 6

    i_mid, i_bot = PLATE_C2, PLATE_C2 + PLATE_C1
    pocket = (seg(i_bot, i_mid, PLATE_C1) + seg(i_mid, i_mid, PLATE_WALL)
              + seg(i_mid, 0.0, PLATE_C2))
    slab = (px * py - K * PLATE_R ** 2) * PLATE_H
    return slab - gx * gy * pocket, (px, py, PLATE_H)


# Wall shelf. The deck IS the baseplate above — same slab, same pocket — so the
# only new arithmetic is the back plate and the brace ribs, and neither has a
# rounded corner to account for. These five are the DEFAULTS the design was
# generated with (gridfinity-src/src/spec.rs, `default::SHELF_*`); the sweep
# sets grid and brace and leaves the rest alone, so they have to match.
SHELF_BACK = 5.4
SHELF_BELOW, SHELF_ABOVE = 20.0, 30.0
# 0 is the auto reach: the middle of the last row. See `gusset_reach` below.
SHELF_LEG, SHELF_RIB_T = 0.0, 2.4

# The Skadis clip seat, MEASURED off reference/t-clip/ (spec/MOUNTS.md). Two
# cuts: a through-slot the clip's foot passes, and a conical recess it twists
# in, leaving SEAT_LEDGE of plate for it to clamp against. The board's hole
# pitch is the one number here that was stated rather than measured.
HOLE_PITCH = 40.0
SEAT_HEAD = 20.0
SEAT_D = sqrt(2) * SEAT_HEAD
SEAT_SLOT_W, SEAT_SLOT_L = 5.2, 15.2
SEAT_LEDGE = 2.4
SEAT_R_IN, SEAT_R_OUT, SEAT_BACK_REF = 7.7, 11.15, 5.4

# How far the clip reaches forward of its locking face — the face that bears on
# the back of the board. MEASURED: the clip spans Y -8.9 to +10.15 and its
# head's front face is at -4. The board's own thickness is STATED, like the
# hole pitch. CLIP_GAP is a choice: clearance between a seated clip and a bin.
CLIP_FWD = 14.15
BOARD_T = 5.0
CLIP_GAP = 0.5


def deck_set(back: float) -> float:
    """The flat ledge between the back plate and the first cell.

    A seated clip stands `CLIP_FWD - BOARD_T - back` proud of the plate's front
    face, and a bin pushed to the back of the deck would foul it — found by
    printing one, 2026-12-01. Never negative: a plate thick enough to swallow
    the clip needs no ledge.
    """
    return max(0.0, CLIP_FWD - BOARD_T - back + CLIP_GAP)


def seat_volume(back: float) -> float:
    """What one clip seat takes out of a plate `back` thick.

    The frustum plus the slot over the ledge, with no overlap term: every
    point of the slot lies inside the recess's smallest circle, because the
    slot's ends are semicircles and so its furthest point is 7.6 against the
    recess's 7.7. `the_slot_hides_inside_the_recess` in lib.rs pins it.
    """
    cone = atan((SEAT_R_OUT - SEAT_R_IN) / (SEAT_BACK_REF - SEAT_LEDGE))
    recess = back - SEAT_LEDGE
    r_out = SEAT_R_IN + recess * tan(cone)
    frustum = pi / 3 * recess * (SEAT_R_IN**2 + SEAT_R_IN * r_out + r_out**2)
    slot = SEAT_SLOT_W * (SEAT_SLOT_L - SEAT_SLOT_W) + pi * (SEAT_SLOT_W / 2) ** 2
    return frustum + slot * SEAT_LEDGE


def seats(span_x: float) -> tuple[int, float]:
    """How many seats and how far apart: one near each end, as far apart as a
    whole multiple of the board's hole pitch allows."""
    steps = floor((span_x - SEAT_D) / HOLE_PITCH)
    return (2 if steps >= 1 else 1), max(steps * HOLE_PITCH, HOLE_PITCH)


def gusset_reach(gy: int) -> float:
    """Where the brace wants to reach: the middle of the last row.

    Stuart's rule, 2026-12-01. A rib stopping short of the last row leaves the
    part of the deck that bends most unheld; one running the full depth props
    the far edge, where there is least load. 25.25 one row deep, 151.25 four.
    """
    return deck_set(SHELF_BACK) + (gy - 0.5) * PITCH


def brace(gy: int, leg: float, below: float) -> tuple[float, float]:
    """The rib's reach and its depth, as the plugin resolves them.

    The rib is a TRAPEZOID: `reach` along the deck, `leg` down the plate, and
    only the last `leg` of it ramping at 45 degrees. Because its bottom is
    flat, it reaches as far out as it likes at whatever depth the plate
    already has - the plate never grows to carry it. `leg` 0 means auto: take
    the whole plate below the deck, clamped to the reach.
    """
    reach = gusset_reach(gy)
    return reach, (min(below, reach) if leg == 0.0 else leg)


def expected_shelf(gx: int, gy: int, gusset: int = 0, leg: float = SHELF_LEG,
                   below: float = SHELF_BELOW, mount: int = 1,
                   ) -> tuple[float, tuple[float, float, float]]:
    """Volume of the shelf, from the spec. Nothing here reads the model.

    Three pieces that meet across faces and never overlap, so the terms simply
    add: the deck (a baseplate), the back plate behind it, and one rib per cell
    boundary under it. `the_shelf_is_three_pieces_that_never_overlap` in
    `gridfinity-src/src/lib.rs` is the same claim, stated there.
    """
    deck, (px, py, _) = expected_baseplate(gx, gy)
    reach, leg = brace(gy, leg, below)
    height = below + PLATE_H + SHELF_ABOVE
    # The ledge is a plain rectangular strip: expected_baseplate subtracts the
    # same four-corner term whatever the slab's depth, so it cancels here.
    ledge = px * deck_set(SHELF_BACK) * PLATE_H
    v = deck + ledge + px * SHELF_BACK * height
    if gusset:
        v += (gx + 1) * (reach * leg - leg * leg / 2) * SHELF_RIB_T
    if mount:
        v -= seats(px)[0] * seat_volume(SHELF_BACK)
    return v, (px, SHELF_BACK + deck_set(SHELF_BACK) + py, height)


SCOOP_R = 21.0            # DIMENSIONS §6, scoop radius
SHELF_W, SHELF_T = 12.0, 1.2   # DIMENSIONS §6, label shelf width / thickness


def _corner_overlap(height_at, steps: int = 4096) -> float:
    """Volume of a full-width prism that lands in already-solid material.

    The scoop and the label shelf are extruded across the whole compartment,
    but the compartment void is a ROUNDED rectangle, so near its two corners
    the prism sits in material that is already there and adds nothing. At depth
    u into the compartment the void is short of the full width by
    2*(INSIDE_R - sqrt(2*INSIDE_R*u - u^2)) on the two sides together;
    `height_at(u)` is how tall the prism is there. So the overlap is

        INT(0..r) 2*(r - sqrt(2ru - u^2)) * height_at(u) du

    Substituting u = r(1 - cos t) kills the sqrt singularity at the origin,
    which is what made a direct sum need 200,000 steps for a handful of
    decimals: then sqrt(2ru - u^2) = r*sin t and du = r*sin t dt, leaving

        2r^2 INT(0..pi/2) (1 - sin t) * sin t * height_at(r(1 - cos t)) dt

    whose integrand is analytic, so Simpson converges as h^4 and 4096 steps are
    round-off limited. `gridfinity-src/src/volume.rs` carries the same
    derivation and pins it against the closed form that exists for the shelf's
    linear profile.

    Confirmed against the model: 16.1038 mm3 predicted and measured for the
    scoop at INSIDE_R 1.85, scoop radius 14.
    """
    r = INSIDE_R
    h = (pi / 2) / steps

    def f(t: float) -> float:
        return (1 - sin(t)) * sin(t) * height_at(r * (1 - cos(t)))

    total = f(0.0) + f(pi / 2)
    total += sum((2 if i % 2 == 0 else 4) * f(i * h) for i in range(1, steps))
    return 2 * r * r * total * h / 3


def scoop_volume(comp_w: float, top: float) -> float:
    """One compartment's scoop: a 45-degree-tangent fillet of material at the
    floor/front-wall corner, clamped to what the interior height allows."""
    sr = min(SCOOP_R, top - FLOOR_H)
    area = sr * sr * (1 - pi / 4)
    return area * comp_w - _corner_overlap(
        lambda u: sr - sqrt(max(0.0, 2 * sr * u - u * u)))


def shelf_volume(comp_w: float, top: float) -> float:
    """One compartment's label shelf, hung off the back wall with a 45-degree
    underside. The underside drops by the shelf's own width, so a short bin
    gets a narrower shelf rather than one that runs below the floor."""
    sw = min(SHELF_W, top - SHELF_T - FLOOR_H)
    area = sw * SHELF_T + sw * sw / 2
    return area * comp_w - _corner_overlap(lambda u: SHELF_T + sw - u)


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


def expected(gx: int, gy: int, gz: int, dx: int, dy: int, holes: int,
             scoop: int = 0, shelf: int = 0,
             lip: int = 0) -> tuple[float, tuple[float, float, float]]:
    """Volume of the bin, from the spec. Nothing here reads the model."""
    bx, by = gx * PITCH - CLEARANCE, gy * PITCH - CLEARANCE
    bh = gz * UNIT_H + BASE_OFFSET
    v = gx * gy * FOOT + (bx * by - K * R_TOP**2) * (bh - FOOT_H)

    inner_x, inner_y = bx - 2 * WALL, by - 2 * WALL
    comp_w = (inner_x - (dx - 1) * DIV_T) / dx
    comp_d = (inner_y - (dy - 1) * DIV_T) / dy
    v -= dx * dy * (comp_w * comp_d - K * INSIDE_R**2) * (bh - FLOOR_H)

    top = inner_top(bh)
    if scoop or shelf:
        # Both are extruded across the compartment from opposite walls. If they
        # met, this arithmetic would double-count the overlap, so refuse rather
        # than quietly report a wrong expectation.
        reach = (min(SCOOP_R, top - FLOOR_H) if scoop else 0) + \
                (min(SHELF_W, top - SHELF_T - FLOOR_H) if shelf else 0)
        if reach > comp_d:
            raise ValueError(
                f"scoop and shelf reach {reach:.1f} mm into a {comp_d:.1f} mm "
                f"compartment: they would meet, and this model cannot say what that leaves")
    if scoop:
        v += dx * dy * scoop_volume(comp_w, top)
    if shelf:
        v += dx * dy * shelf_volume(comp_w, top)
    if lip:
        v += lip_volume(bx, by, dx, dy, comp_w, comp_d)

    n = 4 * gx * gy
    if holes >= 1:
        v -= n * POCKET_VOID
    if holes >= 2:
        v -= n * SCREW_VOID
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


def sweep_baseplate(a, m: int) -> int:
    cases = [(x, 1) for x in range(1, m + 1)]
    cases += [(1, y) for y in range(2, m + 1)]
    cases += [(3, 2), (m, m)]
    failures = 0
    with tempfile.TemporaryDirectory() as workdir:
        for gx, gy in cases:
            want_v, (px, py, ph) = expected_baseplate(gx, gy)
            t0 = time.monotonic()
            got = measure(a.cli, a.design, {"grid_x": gx, "grid_y": gy}, workdir, a.timeout)
            secs = time.monotonic() - t0
            if "error" in got:
                print(f"FAIL baseplate {gx}x{gy:<3} {secs:6.1f}s  {got['error'][0]}")
                failures += 1
                continue
            bodies, have_v = got.get("body_count"), got.get("total", {}).get("volume_mm3")
            rel = abs(have_v - want_v) / want_v
            ok = rel <= a.tol and bodies == 1
            print(f"{'pass' if ok else 'FAIL'} baseplate {gx}x{gy:<3} {secs:6.1f}s  "
                  f"bodies {bodies}  {have_v:12.4f} mm3  expected {want_v:12.4f}  "
                  f"rel {rel:.2e}  ({px:g} x {py:g} x {ph:g})")
            failures += not ok
    print(f"\n{len(cases) - failures}/{len(cases)} passed")
    return 1 if failures else 0


def sweep_shelf(a, m: int) -> int:
    """Sweep the shelf: the grid it carries, and the brace under it.

    Two patterns follow parameters here rather than the bin's one — the deck's
    pockets at `grid_x` and the ribs at `grid_x + 1` — and the brace is a
    suppression toggle, which `--param` fires exactly as the parameters table
    does.
    """
    # (grid_x, grid_y, gusset, leg, back_below, mount)
    cases = [(x, 1, 0, SHELF_LEG, SHELF_BELOW, 1) for x in range(1, m + 1)]
    cases += [(1, y, 0, SHELF_LEG, SHELF_BELOW, 1) for y in range(2, 5)]
    cases += [(3, 2, 0, SHELF_LEG, SHELF_BELOW, 1), (m, m, 0, SHELF_LEG, SHELF_BELOW, 1)]
    # braced, including the switch back off again and a rib of another size
    cases += [(x, 1, 1, SHELF_LEG, SHELF_BELOW, 1) for x in range(1, m + 1)]
    cases += [(3, 2, 1, SHELF_LEG, SHELF_BELOW, 1), (m, m, 1, SHELF_LEG, SHELF_BELOW, 1),
              (3, 2, 1, 12.0, SHELF_BELOW, 1), (3, 2, 1, 30.0, 35.0, 1),
              (3, 2, 0, 30.0, 35.0, 1)]
    # the mount off, and back on again: the seat count follows the width, so a
    # 1-cell shelf takes one seat and everything wider takes two
    cases += [(x, 1, 0, SHELF_LEG, SHELF_BELOW, 0) for x in (1, 3, m)]
    cases += [(2, 1, 1, SHELF_LEG, SHELF_BELOW, 1), (2, 1, 0, SHELF_LEG, SHELF_BELOW, 0)]
    failures = 0
    with tempfile.TemporaryDirectory() as workdir:
        for gx, gy, gusset, leg, below, mount in cases:
            label = (f"shelf {gx}x{gy}{' braced' if gusset else ''}"
                     f"{'' if mount else ' no mount'}"
                     f"{'' if leg == SHELF_LEG and below == SHELF_BELOW else f' rib {leg:g}/{below:g}'}")
            want_v, (sx, sy, sz) = expected_shelf(gx, gy, gusset, leg, below, mount)
            t0 = time.monotonic()
            params = {f"{a.prefix}grid_x": gx, f"{a.prefix}grid_y": gy,
                      f"{a.prefix}gusset": gusset,
                      f"{a.prefix}mount": mount}
            # An auto rib is an EXPRESSION in the design, so leave it alone:
            # setting gusset_leg to 0 here would mean a rib of no length, not
            # "reach the middle of the last row". back_below goes with it,
            # because the auto expression is what grows the plate to meet it.
            if leg != 0.0 or below != SHELF_BELOW:
                params[f"{a.prefix}back_below"] = below
            if leg != 0.0:
                params[f"{a.prefix}gusset_leg"] = leg
            got = measure(a.cli, a.design, params, workdir, a.timeout)
            secs = time.monotonic() - t0
            if "error" in got:
                print(f"FAIL {label:<30} {secs:6.1f}s  {got['error'][0]}")
                failures += 1
                continue
            bodies, have_v = got.get("body_count"), got.get("total", {}).get("volume_mm3")
            rel = abs(have_v - want_v) / want_v
            ok = rel <= a.tol and bodies == 1
            print(f"{'pass' if ok else 'FAIL'} {label:<30} {secs:6.1f}s  "
                  f"bodies {bodies}  {have_v:12.4f} mm3  expected {want_v:12.4f}  "
                  f"rel {rel:.2e}  ({sx:g} x {sy:g} x {sz:g})")
            failures += not ok
    print(f"\n{len(cases) - failures}/{len(cases)} passed")
    return 1 if failures else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("design")
    ap.add_argument("--max", type=int, default=6, help="largest grid count to try (default 6)")
    ap.add_argument("--heights", default="2,3,6,12", help="grid_z values (default 2,3,6,12)")
    ap.add_argument("--cli", default=os.environ.get("SOLIDCRAFT_CLI")
                    or shutil.which("solidcraft-cli") or "solidcraft-cli")
    ap.add_argument("--tol", type=float, default=1e-6, help="relative tolerance (default 1e-6)")
    ap.add_argument("--kind", choices=("bin", "baseplate", "shelf"), default="bin",
                    help="which family the design is (default bin)")
    ap.add_argument("--prefix", default=None,
                    help="parameter name prefix, for a design the PLUGIN generated rather "
                         "than one hand-built with bare names (default: none for bin and "
                         "baseplate, `shelf_` for shelf)")
    ap.add_argument("--timeout", type=float, default=120.0,
                    help="seconds one case may take before it counts as failed "
                         "(default 120; a rebuild slower than this is a defect)")
    a = ap.parse_args()

    m = a.max
    if a.prefix is None:
        # The bin and baseplate references were hand-built in Phase 0 and carry
        # bare names; the shelf's comes out of the plugin, so it is scoped.
        a.prefix = "shelf_" if a.kind == "shelf" else ""
    if a.kind == "baseplate":
        return sweep_baseplate(a, m)
    if a.kind == "shelf":
        return sweep_shelf(a, m)
    # (grid_x, grid_y, grid_z, div_x, div_y, base_holes)
    cases = [(x, 1, 3, 1, 1, 2) for x in range(1, m + 1)]
    cases += [(1, y, 3, 1, 1, 2) for y in range(2, m + 1)]
    cases += [(m, m, 3, 1, 1, 2), (2, 3, 3, 1, 1, 2)]
    cases += [(2, 1, int(z), 1, 1, 2) for z in a.heights.split(",")]
    # compartments, on a grid big enough for them
    cases += [(3, 2, 6, d, 1, 2) for d in range(1, 5)]
    cases += [(3, 2, 6, 2, d, 2) for d in range(1, 4)]
    # every base_holes style, including the biggest grid with holes on
    cases += [(2, 1, 3, 2, 1, h) for h in (0, 1, 2)]
    cases += [(4, 3, 3, 1, 1, 0), (m, m, 3, 2, 2, 2)]
    cases = [c + (0, 0, 0) for c in cases]
    # scoop and label shelf, on grids where the two cannot meet
    cases += [c + (0,) for c in [(2, 1, 3, 2, 1, 2, 1, 0), (2, 1, 3, 2, 1, 2, 0, 1),
                                 (2, 1, 3, 2, 1, 2, 1, 1), (3, 2, 6, 2, 1, 2, 1, 1),
                                 (2, 2, 6, 1, 1, 2, 1, 1)]]
    # the stacking lip, alone and with everything else on
    cases += [(2, 1, 3, 2, 1, 2, 0, 0, 1), (1, 1, 6, 1, 1, 2, 0, 0, 1),
              (3, 2, 6, 2, 2, 2, 0, 0, 1), (6, 6, 3, 1, 1, 2, 0, 0, 1),
              (2, 1, 3, 2, 1, 0, 0, 0, 1),
              (2, 1, 3, 2, 1, 2, 1, 0, 1), (2, 1, 3, 2, 1, 2, 0, 1, 1),
              (2, 1, 3, 2, 1, 2, 1, 1, 1), (3, 2, 6, 2, 1, 2, 1, 1, 1),
              (4, 2, 9, 2, 2, 2, 1, 1, 1)]

    failures = 0
    with tempfile.TemporaryDirectory() as workdir:
        for gx, gy, gz, dx, dy, holes, scoop, shelf, lip in cases:
            label = (f"{gx}x{gy}x{gz} div {dx}x{dy} h{holes}"
                     f"{' scoop' if scoop else ''}{' shelf' if shelf else ''}"
                     f"{' LIP' if lip else ''}")
            try:
                want_v, (bx, by, bh) = expected(gx, gy, gz, dx, dy, holes, scoop, shelf, lip)
            except ValueError as e:
                print(f"SKIP {label:<30} {e}")
                continue
            t0 = time.monotonic()
            got = measure(a.cli, a.design,
                          {"grid_x": gx, "grid_y": gy, "grid_z": gz,
                           "div_x": dx, "div_y": dy, "base_holes": holes,
                           "scoop": scoop, "label_shelf": shelf,
                           "stacking_lip": lip},
                          workdir, a.timeout)
            secs = time.monotonic() - t0
            if "error" in got:
                print(f"FAIL {label:<30} {secs:6.1f}s  {got['error'][0]}")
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
            print(f"{'pass' if ok else 'FAIL'} {label:<30} {secs:6.1f}s  "
                  f"bodies {bodies}  {have_v:13.4f} mm3  "
                  f"expected {want_v:13.4f}  rel {rel:.2e}")
            failures += not ok

    print(f"\n{len(cases) - failures}/{len(cases)} passed")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
