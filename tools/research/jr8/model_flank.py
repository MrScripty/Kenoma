"""Joint round 8: the seated model's lateral trochlea, printed for checking.

Reads models/arm/elbow-seated.json and prints the trochlea's bone radius
(cartilage surface less the trochlea's mean layer, 0.96 mm) about its axis
past the lateral crest, by 1 mm of position and 20 degrees of angle (from
anterior towards proximal), with the flank (joint round 8) and with the
profile's continuation alone; the fossa sector (40-140 degrees), where the
flank is not fitted, is marked. Compare with trochlea_refit.py's map of the
atlas surface. Also prints where the notch's patch lies in that angle at
the seated pose and at 90 degrees of flexion, and the notch's widened
outline (rows past the fitted range and the angles they keep).

Run: python3 -I model_flank.py <worktree root>
Standard library only.
"""
import json
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "jr6"))
from jr6_atlas_notch import profile_at, dot, cross, unit, sub  # noqa: E402
sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "ownmesh4"))
import variant_bones as VB  # noqa: E402


def flank_q(f, s, theta):
    x = f["side"] * (s - f["start"]) / f["length"]
    if x <= 0:
        return 0.0
    total = 0.0
    for k in range(len(f["coefficients"][0])):
        if k == 0:
            b = 1.0
        else:
            m = (k + 1) // 2
            b = math.cos(m * theta) if k % 2 == 1 else math.sin(m * theta)
        value = slope = 0.0
        at = min(x, 1.0)
        for j, row in enumerate(f["coefficients"]):
            p = j + 3
            value += row[k] * at ** p
            slope += row[k] * p * at ** (p - 1)
        if x > 1:
            value += slope * (x - 1)
        total += value * b
    return total


def main():
    root = Path(sys.argv[1])
    d = json.loads(Path(VB.arm_path("elbow-seated.json")).read_text())
    h = d["humeroulnar"]
    f = h.get("flank")
    if f is None:
        print("no flank in the definition")
        return
    axis = unit(h["axis"])
    zero_f = unit(f["zero_direction"])
    zero_n = unit(h["zero_direction"])
    side_f = cross(axis, zero_f)
    # The notch's zero direction in the flank's angle.
    notch_zero = math.degrees(math.atan2(dot(zero_n, side_f), dot(zero_n, zero_f)))
    a0, a1 = (math.degrees(a) + notch_zero for a in h["notch_angles"])
    print(f"notch at the seated pose spans {a0:+.0f}..{a1:+.0f} deg of the flank's angle; at 90 deg more flexion {a0 + 90:+.0f}..{a1 + 90:+.0f} (flexion turns it towards proximal; atlas pose about 10 deg flexed)")
    start = f["start"]
    angles = list(range(-180, 180, 20))
    print("bone radius (mm) with the flank / continuation only; '*' in the fossa sector")
    print("  past crest " + " ".join(f"{a:+5d}" for a in angles))
    for k in range(0, 9):
        s = start + k * 1e-3
        base = profile_at(h, s) - 0.96e-3
        cells = []
        for a in angles:
            r = base + flank_q(f, s, math.radians(a))
            mark = "*" if 40 <= a <= 140 else " "
            cells.append(f"{1e3 * r:5.1f}{mark}"[:6])
        print(f"  {k:+3d} mm    " + "".join(cells) + f"   cont {1e3 * base:.2f}")
    outline = h.get("outline")
    if outline:
        print("widened rows keep (notch angle, deg):")
        g = h["notch_grid"]
        s0, s1 = h["notch_along"]
        ds = (s1 - s0) / g[0]
        for i in range(g[0]):
            s = s0 + (i + 0.5) * ds
            if s <= outline["from"]:
                continue
            ks = [j for j in range(g[1]) if (i * g[1] + j) in set(h.get("articular_cells") or [])]
            print(f"  s {1e3 * s:+.2f} mm: articular cells {len(ks)} of {g[1]}")


if __name__ == "__main__":
    main()
