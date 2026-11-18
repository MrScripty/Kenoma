#!/usr/bin/env python3
"""R18a section 2: the AnatomicMaps "human-nerves" right-arm annotations against the project's atlas.

Report: docs/plans/accurate-arm-baseline/reports/r18a-nerves.md, section 2.3.

Inputs:
- HN_DIR: the files fetched by r18a_human_nerves_fetch.py (Apache-2.0; sha256 checked again here).
- The committed BodyParts3D release 4.0 bones (CC BY 4.0) FJ3368 humerus, FJ3391 ulna, FJ3349
  radius, read through tools/research/r14/atlas_obj.py (sha256 checked against the manifest), and
  models/atlas/bodyparts3d/landmarks.json.
- Optional VESSEL_DIR: R18b's BodyParts3D vessel meshes (r18b_bp3d_vessel_fetch.py); FJ2271 is the
  right brachial artery. Without it the brachial-artery line is skipped (and not counted).

    python3 -I tools/research/r18a/r18a_human_nerves_atlas.py local/research-data/human-nerves \
        [local/research-data/bp3d-vessels]

What it computes (all distances in mm, atlas frame: x to the body's left, y posterior, z up):
1. For each right-arm nerve point, the distance to the nearest bone surface and whether the point is
   inside a bone (ray-parity test), to judge whether the annotations sit in the atlas's frame.
2. Landmark checks: the ulnar-nerve elbow point against the medial epicondyle and olecranon; the
   radial-nerve "lateral humerus" point's height above the lateral epicondyle; the branch points'
   positions along the forearm axis (elbow centre to the mid-styloid point), as % of forearm length.
3. Polyline lengths of the median, ulnar and radial nerves from their annotated points, ordered by
   height (z), as the coarse lengths these annotations imply.
Prints computed values beside the report's and exits 1 on any mismatch.
"""
import hashlib
import json
import math
import os
import sys
import urllib.parse

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
import arith  # noqa: E402
import atlas_obj  # noqa: E402

check, note = arith.check, arith.note
SHA = "3664fcc55d7988d06d47285d9509c50065805822b212ca4d1cc33b776b9300e0"


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def norm(a):
    return math.sqrt(dot(a, a))


def closest_on_tri(p, a, b, c):
    """Closest point to p on triangle abc (Ericson, Real-Time Collision Detection 5.1.5)."""
    ab, ac, ap = sub(b, a), sub(c, a), sub(p, a)
    d1, d2 = dot(ab, ap), dot(ac, ap)
    if d1 <= 0 and d2 <= 0:
        return a
    bp = sub(p, b)
    d3, d4 = dot(ab, bp), dot(ac, bp)
    if d3 >= 0 and d4 <= d3:
        return b
    vc = d1 * d4 - d3 * d2
    if vc <= 0 and d1 >= 0 and d3 <= 0:
        v = d1 / (d1 - d3)
        return (a[0] + v * ab[0], a[1] + v * ab[1], a[2] + v * ab[2])
    cp = sub(p, c)
    d5, d6 = dot(ab, cp), dot(ac, cp)
    if d6 >= 0 and d5 <= d6:
        return c
    vb = d5 * d2 - d1 * d6
    if vb <= 0 and d2 >= 0 and d6 <= 0:
        w = d2 / (d2 - d6)
        return (a[0] + w * ac[0], a[1] + w * ac[1], a[2] + w * ac[2])
    va = d3 * d6 - d5 * d4
    if va <= 0 and (d4 - d3) >= 0 and (d5 - d6) >= 0:
        w = (d4 - d3) / ((d4 - d3) + (d5 - d6))
        return (b[0] + w * (c[0] - b[0]), b[1] + w * (c[1] - b[1]), b[2] + w * (c[2] - b[2]))
    den = 1.0 / (va + vb + vc)
    v, w = vb * den, vc * den
    return (a[0] + ab[0] * v + ac[0] * w, a[1] + ab[1] * v + ac[1] * w, a[2] + ab[2] * v + ac[2] * w)


def surface_distance(p, mesh):
    V, F = mesh
    return min(norm(sub(p, closest_on_tri(p, V[i], V[j], V[k]))) for i, j, k in F)


def inside(p, mesh):
    """Ray parity along a fixed skew direction (Moller-Trumbore)."""
    V, F = mesh
    d = (0.5773, 0.5774, 0.5775)
    hits = 0
    for i, j, k in F:
        a, b, c = V[i], V[j], V[k]
        e1, e2 = sub(b, a), sub(c, a)
        h = cross(d, e2)
        det = dot(e1, h)
        if abs(det) < 1e-12:
            continue
        f = 1.0 / det
        s = sub(p, a)
        u = f * dot(s, h)
        if u < 0 or u > 1:
            continue
        q = cross(s, e1)
        v = f * dot(d, q)
        if v < 0 or u + v > 1:
            continue
        if f * dot(e2, q) > 1e-9:
            hits += 1
    return hits % 2 == 1


def main():
    if len(sys.argv) not in (2, 3):
        raise SystemExit(__doc__)
    hn = os.path.join(sys.argv[1], "nerve_point_annotations.json")
    with open(hn, "rb") as fh:
        raw = fh.read()
    if hashlib.sha256(raw).hexdigest() != SHA:
        raise SystemExit(f"{hn}: sha256 differs from the pinned {SHA}")
    ann = json.loads(raw)
    pts = {}
    for a in ann:
        ident = urllib.parse.unquote(a["item"]["id"]).replace("__annotation/", "")
        nerve, label = ident.split("/", 1)
        if not nerve.startswith("Right "):
            continue
        pts.setdefault(nerve, []).append((label, tuple(a["feature"]["geometry"]["coordinates"][0])))

    with open(os.path.join(atlas_obj.ATLAS, "landmarks.json")) as fh:
        lm = {(l["bone"], l["landmark"]): tuple(1000 * v for v in l["release4_mesh_m"])
              for l in json.load(fh)["landmarks"]}
    bones = {"humerus": atlas_obj.load("FJ3368"), "ulna": atlas_obj.load("FJ3391"),
             "radius": atlas_obj.load("FJ3349")}

    arm = ["Right musculocutaneous nerve", "Right median nerve", "Right ulnar nerve",
           "Right radial nerve", "Right axillary nerve", "Right posterior interosseous nerve",
           "Right superficial branch of radial nerve", "Right medial cutaneous nerve of forearm"]
    note("1. every right-arm point: nearest bone surface (mm) and inside/outside")
    n_pts, n_inside, near = 0, 0, []
    for nv in arm:
        for label, p in pts[nv]:
            best = min((surface_distance(p, m), b) for b, m in bones.items())
            ins = [b for b, m in bones.items() if inside(p, m)]
            n_pts += 1
            n_inside += bool(ins)
            near.append(best[0])
            note(f"{nv} | {label[:70]} | {best[1]} {best[0]:.1f} mm{' INSIDE ' + ins[0] if ins else ''}")
    check("right-arm points examined", n_pts, "39")
    check("points inside a bone", n_inside, "3")
    near.sort()
    check("median nearest-bone distance over the points (mm)", near[len(near) // 2], "6.0")

    note("2. landmark checks")
    me, le = lm[("humerus", "medial_epicondyle")], lm[("humerus", "lateral_epicondyle")]
    ol = lm[("ulna", "olecranon_tip")]
    uln = dict(pts["Right ulnar nerve"])["Point on right ulnar nerve in relation to medial epicondyle of humerus (waypoint)"]
    mid = tuple((me[i] + ol[i]) / 2 for i in range(3))
    check("ulnar elbow point to the medial epicondyle (mm)", norm(sub(uln, me)), "12.6")
    check("ulnar elbow point to the epicondyle-olecranon midpoint (mm)", norm(sub(uln, mid)), "4.6")
    rad = dict(pts["Right radial nerve"])
    lat = rad["Point on right radial nerve in relation to lateral humerus (waypoint)"]
    check("radial 'lateral humerus' point above the lateral epicondyle, z (mm)", lat[2] - le[2], "72.6")
    groove = rad["Point on right radial nerve in relation to radial groove of humerus (waypoint)"]
    hum_len = norm(sub(lm[("humerus", "most_proximal_point")], lm[("humerus", "most_distal_point")]))
    check("atlas humerus length, most proximal to most distal point (mm)", hum_len, "309.7")
    check("radial 'radial groove' point above the medial epicondyle, z (mm)", groove[2] - me[2], "219.5")

    elbow = tuple((lm[("humerus", "capitellum_centre")][i] + lm[("humerus", "trochlea_centre")][i]) / 2
                  for i in range(3))
    wrist = tuple((lm[("radius", "radial_styloid_tip")][i] + lm[("ulna", "ulnar_styloid_tip")][i]) / 2
                  for i in range(3))
    ax = sub(wrist, elbow)
    flen = norm(ax)
    ax = tuple(c / flen for c in ax)
    check("atlas forearm axis length, elbow centre to mid-styloid point (mm)", flen, "247.1")

    def along(p):
        return dot(sub(p, elbow), ax)

    div = rad["Point on right radial nerve where right superficial branch of radial nerve starts (destination)"]
    check("radial division (PIN/SRN) along the forearm axis from the elbow centre (mm)", along(div), "5.4")
    srn = dict(pts["Right superficial branch of radial nerve"])[
        "Point on right superficial branch of radial nerve where right superficial branch of radial nerve lateral branch starts (destination)"]
    check("SRN lateral/medial split, proximal to the mid-styloid point (mm)", flen - along(srn), "48.6")
    du = dict(pts["Right ulnar nerve"])["Point on right ulnar nerve where dorsal branch of right ulnar nerve starts (destination)"]
    check("dorsal ulnar branch origin, proximal to the mid-styloid point (mm)", flen - along(du), "26.8")
    med = dict(pts["Right median nerve"])
    pb = med["Point on right median nmerve where palmar branch of right median nerve starts (destination)"]
    check("median palmar branch origin, proximal to the mid-styloid point (mm)", flen - along(pb), "-0.5")
    ain = med["Point on right median nerve where right anterior interosseous nerve starts (destination)"]
    check("anterior interosseous origin along the forearm axis from the elbow centre (mm)", along(ain), "5.5")

    note("3. coarse polyline lengths (points ordered by height)")
    for nv, printed in (("Right median nerve", "551.8"), ("Right ulnar nerve", "513.8"),
                        ("Right radial nerve", "300.9")):
        ps = sorted({p for _, p in pts[nv]}, key=lambda p: -p[2])
        L = sum(norm(sub(ps[i + 1], ps[i])) for i in range(len(ps) - 1))
        check(f"{nv}: {len(ps)} distinct points, polyline length (mm)", L, printed)

    note("5. distance of the elbow-level nerve points from the elbow flexion axis (capitellum centre to")
    note("   trochlea centre), a coarse moment arm; excursion over 90 deg = arm x pi/2 if the nerve were")
    note("   pinned at both ends and wrapped at that radius")
    cc, tc = lm[("humerus", "capitellum_centre")], lm[("humerus", "trochlea_centre")]
    fa = sub(tc, cc)
    fa = tuple(c / norm(fa) for c in fa)

    def from_axis(p):
        r = sub(p, cc)
        t = dot(r, fa)
        return norm(sub(r, (t * fa[0], t * fa[1], t * fa[2])))

    pt = med["Point on right median nerve in relation to humeral head of pronator teres (waypoint)"]
    r_m = check("median nerve at the pronator teres point, distance from the axis (mm)", from_axis(pt), "15.3")
    check("  its anterior offset (atlas -y) from the axis line (mm)", -(pt[1] - (cc[1] + tc[1]) / 2), "12.2")
    r_u = check("ulnar nerve at the medial-epicondyle point, distance from the axis (mm)", from_axis(uln), "13.3")
    check("  its posterior offset (atlas +y) from the axis line (mm)", uln[1] - (cc[1] + tc[1]) / 2, "7.1")
    check("  excursion over 90 deg at the median's radius (mm)", r_m * math.pi / 2, "24.1")
    check("  excursion over 90 deg at the ulnar's radius (mm)", r_u * math.pi / 2, "20.9")

    if len(sys.argv) == 3:
        note("4. median nerve against R18b's brachial artery mesh (FJ2271)")
        V, F = [], []
        with open(os.path.join(sys.argv[2], "FJ2271.obj")) as fh:
            for line in fh:
                if line.startswith("v "):
                    V.append(tuple(float(x) for x in line.split()[1:4]))
                elif line.startswith("f "):
                    F.append(tuple(int(t.split("/")[0]) - 1 for t in line.split()[1:4]))
        p = med["Point on right median nerve in relation to right brachial artery (waypoint)"]
        check("median 'brachial artery' point to the artery surface (mm)", surface_distance(p, (V, F)), "1.5")
    arith.summary()


if __name__ == "__main__":
    main()
