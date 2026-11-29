#!/usr/bin/env python3
"""R17: the atlas radius's own head oval, and where published orientation rules put its long axis.

Report: docs/plans/accurate-arm-baseline/reports/r17-radial-head-valgus.md, section 1.

Inputs (committed, CC BY 4.0, sha256 checked against models/atlas/bodyparts3d/manifest.json by
tools/research/r14/atlas_obj.py):
- FJ3349.obj (radius), FJ3391.obj (ulna), release 4.0 is_a;
- models/atlas/bodyparts3d/landmarks.json (release4_mesh_m: capitellum_centre, trochlea_centre,
  radial_head_centre, radial_styloid_tip, ulnar_styloid_tip, olecranon_tip).

Method (our choices, stated in the report):
- forearm axis as arm_builder skeleton.rs: radial head centre minus the ulnar head centre (mean of ulna
  vertices 5-15 mm short of its distal-most point along olecranon -> ulnar styloid);
- the atlas pose's forearm_pronation as skeleton.rs: angle about the forearm axis from the elbow axis
  (capitellum - trochlea) to (radial styloid - ulnar styloid), minus 90 deg;
- head oval: vertex counts in 2 mm slabs of the articular circumference (too few to fit: a failure);
- styloid direction: radial styloid tip minus the axis, projected; tuberosity: the radius vertex
  18-42 mm below the tip with the largest distance from its own 1 mm slab's centroid (tried and
  failed: the mesh is too coarse);
- radial notch direction: ulna vertices in the 4-8 mm slab within 2 mm of the nearest ulna vertex to
  the axis, mean direction from the axis.
Angles about the forearm axis are right-handed (the sense in which forearm_pronation increases).

    python3 -I tools/research/r17/r17_atlas_head_orientation.py
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
import arith  # noqa: E402
import atlas_obj  # noqa: E402

check, note = arith.check, arith.note
ROOT = atlas_obj.ROOT


def sub(a, b):
    return [x - y for x, y in zip(a, b)]


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def unit(a):
    n = math.sqrt(dot(a, a))
    return [x / n for x in a]


def across(v, axis):
    d = dot(v, axis)
    return [x - d * y for x, y in zip(v, axis)]


def angle_about(axis, frm, to):
    a, b = across(frm, axis), across(to, axis)
    return math.atan2(dot(axis, cross(a, b)), dot(a, b))


def fold180(deg):
    """An axis direction: reduce to (-90, 90]."""
    d = (deg + 90.0) % 180.0 - 90.0
    return 90.0 if d == -90.0 else d


lm = json.load(open(os.path.join(ROOT, "models/atlas/bodyparts3d/landmarks.json")))
L = {e["landmark"] if e["bone"] != "radius" or e["landmark"] != "most_proximal_point" else "radius_tip":
     [1e3 * x for x in e["release4_mesh_m"]] for e in lm["landmarks"]}
VR, _ = atlas_obj.load("FJ3349")
VU, _ = atlas_obj.load("FJ3391")

# ---------------------------------------------------------------- axes and the atlas pose
ud = unit(sub(L["ulnar_styloid_tip"], L["olecranon_tip"]))
far = max(dot(v, ud) for v in VU)
sel = [v for v in VU if 5.0 <= far - dot(v, ud) <= 15.0]
ulnar_head = [sum(v[i] for v in sel) / len(sel) for i in range(3)]
axis = unit(sub(L["radial_head_centre"], ulnar_head))  # points proximally
elbow_axis = unit(sub(L["capitellum_centre"], L["trochlea_centre"]))
pron = math.degrees(angle_about(axis, elbow_axis, sub(L["radial_styloid_tip"], L["ulnar_styloid_tip"]))) - 90.0
check("atlas pose forearm_pronation (deg; joint-round3 prints -77.4, from welded world-frame meshes)", pron, "-77.4", tol=0.1)

# plane basis square to the axis
e1 = unit(across(elbow_axis, axis))
e2 = cross(axis, e1)
origin = L["radial_head_centre"]


def plane(v):
    d = sub(v, origin)
    return dot(d, e1), dot(d, e2), dot(d, axis)


top = max(plane(v)[2] for v in VR)
d_ce = math.sqrt(sum(x * x for x in sub(L["capitellum_centre"], L["medial_epicondyle"])))
check("atlas capitellum centre to medial epicondyle (mm; R17 section 3.2 'about 53')", d_ce, "53", tol=0.5)

# ---------------------------------------------------------------- head oval: a failure
# The release 4.0 radius has 388 vertices in all, so the articular circumference has a handful per
# millimetre of depth: an oval of 1-2 mm diameter difference cannot be read from it.
note(f"radius mesh: {len(VR)} vertices")
for lo, hi in ((3.0, 5.0), (5.0, 7.0), (7.0, 9.0)):
    n = sum(1 for v in VR if lo <= top - plane(v)[2] <= hi)
    note(f"vertices {lo:.0f}-{hi:.0f} mm below the tip: {n} (too few for an oval; reported as a failure)")

# ---------------------------------------------------------------- landmark directions in the plane
def direction_deg(v):
    x, y, _ = plane(v)
    return math.degrees(math.atan2(y, x))


sty = direction_deg(L["radial_styloid_tip"])
best = None
# tuberosity: slab centroids
slabs = {}
for v in VR:
    x, y, z = plane(v)
    d = top - z
    if 18.0 <= d <= 42.0:
        slabs.setdefault(int(d), []).append((x, y))
for s, pts in slabs.items():
    cx = sum(p[0] for p in pts) / len(pts)
    cy = sum(p[1] for p in pts) / len(pts)
    for x, y in pts:
        r = math.hypot(x - cx, y - cy)
        if best is None or r > best[0]:
            best = (r, s, math.degrees(math.atan2(y - cy, x - cx)))
tub = best[2]
note(f"tuberosity prominence {best[1]} mm below the tip, {best[0]:.2f} mm from its slab centroid, at {tub:.1f} deg")
note(f"styloid at {sty:.1f} deg")

for lo, hi, m in ((2, 6, 2), (3, 7, 2), (3, 7, 3), (4, 8, 3), (5, 10, 3), (2, 10, 3)):
    rg = [plane(v) for v in VU if lo <= top - plane(v)[2] <= hi]
    r0 = min(math.hypot(x, y) for x, y, _ in rg)
    nr = [(x, y) for x, y, _ in rg if math.hypot(x, y) <= r0 + m]
    d = math.degrees(math.atan2(sum(p[1] / math.hypot(*p) for p in nr), sum(p[0] / math.hypot(*p) for p in nr)))
    note(f"  notch sensitivity: slab {lo}-{hi} mm, margin {m} mm: {len(nr)} vertices, {d:.1f} deg")
ring = [plane(v) for v in VU if 4.0 <= top - plane(v)[2] <= 8.0]
rmin = min(math.hypot(x, y) for x, y, _ in ring)
near = [(x, y) for x, y, _ in ring if math.hypot(x, y) <= rmin + 2.0]
nx = sum(p[0] / math.hypot(*p) for p in near)
ny = sum(p[1] / math.hypot(*p) for p in near)
notch = math.degrees(math.atan2(ny, nx))
check("radial notch direction (deg; sensitivity 161-187 deg above)", notch, "167.0")
note(f"radial notch direction {notch:.1f} deg ({len(near)} ulna vertices, nearest {rmin:.2f} mm from the axis)")


# ---------------------------------------------------------------- the rules, in the model's coordinate
# A radius-fixed direction at angle d (in the plane, now, in the atlas pose) points at the notch after
# a further right-handed turn of (notch - d), i.e. at forearm_pronation = pron + (notch - d); an axis
# (d and d + 180 alike) is folded to (-90, 90].
def at_notch(d):
    return fold180(pron + fold180(notch - d))


def sep(a, b):
    """Unsigned angle between two axes (0-90 deg)."""
    return abs(fold180(a - b))


ang_ts = (tub - sty + 180.0) % 360.0 - 180.0
note(f"atlas: tuberosity from styloid {ang_ts:.1f} deg (unreliable: 2-5 vertices per slab; the prominence "
     "jumps between -103 and +128 deg as the window moves; a failure, not used)")
# deschrijver2019: in neutral the long axis is square to the plane of the rotation axis and the radial
# styloid (5.28 +/- 15.09 deg, + = supination, n = 27).
rule_d = sty + 90.0
check("styloid rule (deschrijver2019): long axis at the notch at forearm_pronation (deg)", at_notch(rule_d), "-8.5", tol=0.05)
check("  with deschrijver's mean 5.28 deg supination offset (deg)", at_notch(rule_d - 5.28), "-3.3", tol=0.05)
# The atlas's own PRUJ-Neu analogue: the notch direction against the neutral plane's normal (the
# styloid's direction turned 90 deg), the forearm at forearm_pronation 0.
neutral_normal = sty - pron + 90.0  # the styloid direction at forearm_pronation 0, turned 90 deg
check("atlas notch from the neutral plane's normal at pronation 0 (deg; deschrijver PRUJ-Neu 28.18 +/- 7.11)",
      fold180(notch - neutral_normal), "-8.5", tol=0.05)
# The tuberosity rules (zhang2024 50 +/- 6 deg, katchky2013 65 +/- 28 deg) cannot be applied: the atlas
# tuberosity is not resolved (above).
note(f"katchky2013 styloid 82 deg: at the notch at {at_notch(sty + 82.0):.1f} or {at_notch(sty - 82.0):.1f} deg")
arith.summary()
