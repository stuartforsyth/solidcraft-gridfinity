#!/usr/bin/env python3
"""Guard for more than one Gridfinity object in one design.

`plugin test` runs **one entry per case** and measures once, so nothing in the
stock harness can see the thing that actually breaks when a design holds several
objects: SolidCraft's namespaces are design-wide and flat — parameters, feature
names, body names and configuration rule ids — so the second object collides
with the first on every one of them unless it scopes its names.

This drives the real host through `plugin.run`, which is an engine command and
so can be a script step, and checks the four properties that matter:

1. every object builds, and each is **one closed body**;
2. an object built second is **geometrically identical** to the same object
   built alone — scoping changed the names and nothing else;
3. the objects **do not interpenetrate**;
4. a toggle or a grid change on one object **leaves the others alone** — the
   configuration rules and the expressions are scoped, not shared.

    scripts/multi.py                  build and check
    scripts/multi.py --keep DIR       also keep the designs

Property 2 is the one worth the runtime: it is the difference between "the
second object appeared" and "the second object is right".
"""
from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PLUGIN = "gridfinity"
# How far apart the builder places objects; spec::LAYOUT_GAP.
GAP = 10.0
TOL = 1e-9


def cli() -> str:
    found = shutil.which("solidcraft-cli") or os.path.expanduser(
        "~/.local/bin/solidcraft-cli"
    )
    if not os.path.exists(found):
        sys.exit("solidcraft-cli not found; set PATH or install it")
    return found


def run_script(exe: str, commands: list[dict], workdir: str, name: str,
               ) -> tuple[str, list]:
    """Run a command script, save the design, and return (path, results)."""
    script = os.path.join(workdir, f"{name}.json")
    with open(script, "w") as fh:
        json.dump({"commands": commands}, fh)
    out = os.path.join(workdir, f"{name}.sc")
    results = os.path.join(workdir, f"{name}.results.json")
    done = subprocess.run(
        [exe, "run", script, "--save", out, "--quiet", "--json-out", results,
         "--results", "--validation", "each_feature"],
        capture_output=True, text=True)
    if done.returncode != 0:
        sys.exit(f"{name}: {(done.stderr or done.stdout).strip()}")
    with open(results) as fh:
        return out, json.load(fh)


def edit(exe: str, design: str, workdir: str, name: str,
         params: dict[str, object]) -> str:
    """Rebuild `design` with parameters changed, as the parameters table does.

    `--param` fires the configuration rules, the same as `parameters.change`,
    which is what makes this a real test of the toggles. No `--results` here:
    it makes `run` read the positional as a command script, and a design is not
    one.
    """
    out = os.path.join(workdir, f"{name}.sc")
    args = [exe, "run", design, "--save", out, "--quiet",
            "--validation", "each_feature"]
    for k, v in params.items():
        args += ["--param", f"{k}={v}"]
    done = subprocess.run(args, capture_output=True, text=True)
    if done.returncode != 0:
        sys.exit(f"{name}: {(done.stderr or done.stdout).strip()}")
    return out


def measure(exe: str, design: str, workdir: str, name: str) -> dict:
    js = os.path.join(workdir, f"{name}.measured.json")
    done = subprocess.run([exe, "eval", "--in", design, "--json-out", js, "--quiet"],
                          capture_output=True, text=True)
    if done.returncode != 0:
        sys.exit(f"measuring {name}: {(done.stderr or done.stdout).strip()}")
    with open(js) as fh:
        return json.load(fh)


def approval(exe: str, workdir: str) -> str:
    """The hash `plugin.run` needs, which `plugin.inspect` reports."""
    _, results = run_script(
        exe, [{"command": "plugin.inspect", "params": {"path": PLUGIN}}],
        workdir, "inspect")
    return results[0]["approval"]


def call(entry: str, params: dict, hash_: str) -> dict:
    return {"command": "plugin.run",
            "params": {"path": PLUGIN, "entry": entry, "params": params,
                       "approval": hash_}}


def bodies(measured: dict) -> dict[str, dict]:
    return {b["name"]: b for b in measured["bodies"]}


def overlap(a: dict, b: dict) -> bool:
    """Whether two bounding boxes intersect in all three axes."""
    for axis in range(3):
        if a["bbox"]["max"][axis] <= b["bbox"]["min"][axis] + TOL:
            return False
        if b["bbox"]["max"][axis] <= a["bbox"]["min"][axis] + TOL:
            return False
    return True


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--keep", metavar="DIR", help="keep the designs here")
    args = ap.parse_args()

    exe = cli()
    os.chdir(HERE)  # plugin.run resolves `path` against the working folder
    workdir = args.keep or tempfile.mkdtemp(prefix="gridfinity-multi-")
    os.makedirs(workdir, exist_ok=True)
    failures: list[str] = []

    def check(ok: bool, what: str, detail: str = "") -> None:
        print(f"{'pass' if ok else 'FAIL'}  {what}{'   ' + detail if detail else ''}")
        if not ok:
            failures.append(what)

    hash_ = approval(exe, workdir)

    # The five objects, each its own action, in one design. A second bin is the
    # hard case: on its own, every feature name it wants is already taken. The
    # lid and the shelf are the kinds that would catch a scope which had
    # learned only "bin" and "plate" — and the shelf is the one whose
    # parameters most nearly collide with another object's, since the bin's
    # label shelf calls its own dimensions `shelf_w` and `shelf_t`.
    objects = [
        ("bin", {"grid_x": 2, "grid_y": 1, "grid_z": 3}, "Bin"),
        ("bin", {"grid_x": 1, "grid_y": 1, "grid_z": 3}, "Bin 2"),
        ("baseplate", {"grid_x": 3, "grid_y": 2}, "Baseplate"),
        ("lid", {"grid_x": 2, "grid_y": 1, "style": "stacking"}, "Lid"),
        ("shelf", {"grid_x": 3, "grid_y": 1, "gusset": True}, "Shelf"),
    ]
    together, _ = run_script(
        exe, [call(e, p, hash_) for e, p, _ in objects], workdir, "together")
    got = bodies(measure(exe, together, workdir, "together"))

    check(len(got) == len(objects), "every object built",
          f"{len(got)} bodies, expected {len(objects)}")
    for _, _, body in objects:
        if body not in got:
            check(False, f"{body} is present")
            continue
        check(got[body]["closed"], f"{body} is one closed body")

    # 2. Built second, built alone: the same object either way.
    for i, (entry, params, body) in enumerate(objects):
        if body not in got:
            continue
        alone, _ = run_script(exe, [call(entry, params, hash_)], workdir, f"alone{i}")
        lone = measure(exe, alone, workdir, f"alone{i}")["bodies"][0]["volume_mm3"]
        mine = got[body]["volume_mm3"]
        check(abs(lone - mine) < 1e-6,
              f"{body} is identical to the same object built alone",
              f"{mine:.4f} against {lone:.4f}")

    # 3. Nothing interpenetrates, and the gaps are the ones the builder meant.
    names = [b for _, _, b in objects if b in got]
    clear = True
    for i, a in enumerate(names):
        for b in names[i + 1:]:
            if overlap(got[a], got[b]):
                clear = False
                check(False, f"{a} and {b} do not interpenetrate")
    if clear:
        check(True, "no two objects interpenetrate")
        edges = sorted((got[n]["bbox"]["min"][0], got[n]["bbox"]["max"][0], n)
                       for n in names)
        gaps = [round(edges[i + 1][0] - edges[i][1], 6) for i in range(len(edges) - 1)]
        check(all(abs(g - GAP) < 1e-6 for g in gaps),
              f"each object sits {GAP:g} mm clear of the last", f"gaps {gaps}")

    # 4. One object's switches and grid are its own.
    for param, target, others in [
        ("bin2_stacking_lip=0", "Bin 2", ["Bin", "Baseplate", "Lid", "Shelf"]),
        ("bin_grid_x=3", "Bin", ["Bin 2", "Baseplate", "Lid", "Shelf"]),
        ("plate_grid_y=3", "Baseplate", ["Bin", "Bin 2", "Lid", "Shelf"]),
        # The lid's style is a NUMBER in the design even though the dialog
        # offers names, because the configuration rules compare it with eq.
        # This is the check that the two halves of that arrangement meet.
        ("lid_style=0", "Lid", ["Bin", "Bin 2", "Baseplate", "Shelf"]),
        # The shelf's brace is the same arrangement, and its grid drives three
        # patterns rather than one: the deck's pockets, the ribs, and the clip
        # seats, whose COUNT follows the width through a floor() expression.
        ("shelf_gusset=0", "Shelf", ["Bin", "Bin 2", "Baseplate", "Lid"]),
        ("shelf_mount=0", "Shelf", ["Bin", "Bin 2", "Baseplate", "Lid"]),
        ("shelf_grid_x=4", "Shelf", ["Bin", "Bin 2", "Baseplate", "Lid"]),
    ]:
        name, value = param.split("=")
        edited = edit(exe, together, workdir, f"edit-{name}", {name: value})
        after = bodies(measure(exe, edited, workdir, f"edit-{name}"))
        moved = abs(after[target]["volume_mm3"] - got[target]["volume_mm3"]) > 1e-6
        check(moved, f"{param} changes {target}")
        for other in others:
            still = abs(after[other]["volume_mm3"] - got[other]["volume_mm3"]) < 1e-9
            check(still, f"{param} leaves {other} alone",
                  "" if still else f"{got[other]['volume_mm3']:.4f} "
                                   f"-> {after[other]['volume_mm3']:.4f}")

    if not args.keep:
        shutil.rmtree(workdir, ignore_errors=True)
    print()
    if failures:
        print(f"{len(failures)} failed")
        return 1
    print("all checks passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
