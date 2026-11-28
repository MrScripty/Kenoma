"""R22b section 7: what the solver will need for the forearm bodies, as estimates from measured counts
(reports/r22b-forearm-muscles-3d.md).

Standard library only. Run from the repository root:

    python3 -I tools/research/r22b/r22b_costs.py            # checks the report's values; exit 1 on a mismatch

Measured inputs (quoted, not re-measured here):
- P1 (reports/p1-solver-performance.md): the nine bodies on 8 mm cubes are 3,399 bricks and 6,351
  nodes, about 9,300 free coordinates at a factorisation, 9,578 surface vertices, 20 contact pairs;
  76 % of a step is evaluating the energy with its stiffness, contact terms 4 %; the factorisation is
  9-14 % of a phase at 8 mm and grows faster than the rest with finer cubes.
- Tissue round 17: the recorded default 2 kg curl took 25:18 wall (load 20-30), 8,043 Newton
  iterations; the triceps body on 5 mm cubes costs "about four times" its 8 mm run.
- r22b_geometry.py: the cubes each surface touches at 8, 6, 5 and 4 mm (atlas sizes), and here also
  2 mm, and each surface's area.

Estimates (labelled est. in the report): a step's cost scales with the bricks as n^p, p from 1 (the
evaluation-bound profile P1 measured) to 1.5 (R12a's lower bound once the factorisation dominates);
bricks are taken equal to the cubes a body touches (the nine: 3,119 cubes by R14k's rule against
P1's 3,399 bricks, 0.92); the curl's iterations are held at the default's (they are likely to rise
with more contact; not estimated). Surface vertices of a remesh with edge e: area / (0.866 e^2) (an
equilateral mesh has two triangles per vertex).
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
import atlas_obj  # noqa: E402
from arith import check, note, summary  # noqa: E402
import r22b_geometry as g  # noqa: E402

P1_BRICKS, P1_NODES, P1_SURF, P1_PAIRS = 3399, 6351, 9578, 20
CURL_MIN = 25.0 + 18.0 / 60.0
SP = (8.0, 5.0, 4.0, 2.0)


def cubes(vox, h):
    return len({(math.floor((i + 0.5) / h), math.floor((j + 0.5) / h), math.floor((k + 0.5) / h)) for i, j, k in vox})


def main():
    groups = {}
    area = 0.0
    for gname, members in g.GROUPS.items():
        s = {h: 0 for h in SP}
        for fid in members:
            V, F = atlas_obj.load(fid)
            V, F = g.weld(V, F)
            _, a = g.volume_area(V, F)
            area += a
            vox = g.voxelise(V, F)
            for h in SP:
                s[h] += cubes(vox, h)
        groups[gname] = s
    nine8 = 3119
    tot = {h: sum(s[h] for s in groups.values()) for h in SP}
    print("-- cubes of the 21 forearm surfaces at 8 / 5 / 4 / 2 mm: " + " / ".join(str(tot[h]) for h in SP))
    check("all 21 at 2 mm", tot[2.0], "58013", tol=0.5)
    check("bricks per R14k cube (P1 / R14k for the nine)", P1_BRICKS / nine8, "1.09")
    check("nodes per brick (P1)", P1_NODES / P1_BRICKS, "1.87")
    print("-- step cost over today's (nine bodies at 8 mm), forearm bodies added at one spacing; p = 1 / 1.5")
    rows = []
    for h in SP:
        n = (nine8 + tot[h]) / nine8
        lo, hi = n, n ** 1.5
        rows.append((h, n, lo, hi))
        print(f"forearm at {h:.0f} mm: cubes x{n:.2f}; step cost x{lo:.1f} to x{hi:.1f}; "
              f"curl {CURL_MIN * lo / 60:.1f} to {CURL_MIN * hi / 60:.1f} h (est.)")
    want = {8.0: ("2.01", "2.0", "2.9", "0.8", "1.2"), 5.0: ("3.45", "3.5", "6.4", "1.5", "2.7"),
            4.0: ("4.87", "4.9", "10.8", "2.1", "4.5"), 2.0: ("19.60", "19.6", "86.8", "8.3", "36.6")}
    for h, n, lo, hi in rows:
        a, b, c, d, e = want[h]
        check(f"{h:.0f} mm: cubes over today's", n, a)
        check(f"{h:.0f} mm: step cost, p = 1", lo, b)
        check(f"{h:.0f} mm: step cost, p = 1.5", hi, c)
        check(f"{h:.0f} mm: curl hours, p = 1", CURL_MIN * lo / 60, d)
        check(f"{h:.0f} mm: curl hours, p = 1.5", CURL_MIN * hi / 60, e)
    print("-- by group, at 5 mm on top of the nine at 8 mm")
    for gname, s in groups.items():
        n = (nine8 + s[5.0]) / nine8
        print(f"{gname}: cubes x{n:.2f}; step x{n:.2f} to x{n ** 1.5:.2f}")
    gw = {"superficial flexors": "2.03", "deep flexors": "1.38", "extensors": "1.90", "supinator and PQ": "1.14"}
    for gname, printed in gw.items():
        check(f"{gname} at 5 mm: cubes over today's", (nine8 + groups[gname][5.0]) / nine8, printed)
    print("-- surfaces and contact")
    check("21 surfaces' area, cm2", area / 100.0, "1676")
    for e, printed in ((3.0, "21500"), (2.0, "48400")):
        check(f"surface vertices of a remesh at {e:.0f} mm", area / (0.866 * e * e), printed, tol=50)
    check("surface vertices at 3 mm over the nine's today", area / (0.866 * 9.0) / P1_SURF, "2.25")
    # Contact pairs: today's 20 plus r22b_geometry.py's 85 pairs of at least 0.5 cm2 that involve one of
    # the 21 (50 muscle against muscle, 35 against bone or the membrane).
    check("contact pairs with the forearm bodies", P1_PAIRS + 85, "105", tol=0.5)
    check("contact pairs over today's", (P1_PAIRS + 85) / P1_PAIRS, "5.25")
    note("at 8 mm the 21 add about as many cubes as the nine, but every one of them is under one cube thick")
    summary()


if __name__ == "__main__":
    main()
