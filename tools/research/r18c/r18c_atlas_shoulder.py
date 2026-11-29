#!/usr/bin/env python3
"""R18c: the shoulder joints of the atlas, measured on its bone surfaces.

Report: docs/plans/accurate-arm-baseline/reports/r18c-shoulder-joints.md, section 1.

Inputs (committed, CC BY 4.0; sha256 checked against models/atlas/bodyparts3d/manifest.json by
tools/research/r14/atlas_obj.py):
- release 4.0 is_a meshes FJ3384 (right scapula), FJ3368 (right humerus), FJ3362 (right clavicle),
  FJ3290 (manubrium), right ribs 2-8 (FJ3336 FJ3338 FJ3340 FJ3342 FJ3344 FJ3346 FJ3347);
- models/atlas/bodyparts3d/landmarks.json: humeral head centre and radius (sphere fit by the builder).

Frames. Atlas coordinates in mm: x to the body's left, y posterior, z superior. The thorax is taken
as upright in the atlas, so the ISB thorax axes are X = -y (forward), Y = z (up), Z = -x (right);
this is the model's own convention (arm.json positions are the atlas's with these axes).

Method (our choices, stated in the report):
- glenoid surface: scapula vertices whose outward normal is within 40 deg of the direction to the
  head centre, that lie less than 5 mm outside the head sphere, connected on the mesh to the vertex
  nearest the head centre;
- glenoid size: extents of that patch along its principal in-plane axis (height) and across it
  (width), in the plane normal to the line from the patch centroid to its fitted sphere centre;
- ISB scapula landmarks picked automatically: AI the lowest vertex; TS the most medial vertex
  (largest x) in the upper 45 % of the scapula's height, where the
  medial border bends at the root of the spine; AA the
  vertex above the head centre that is furthest in the lateral-posterior direction (-x + y)/sqrt 2;
- clavicle: SC the most medial vertex, AC the most lateral;
- angles: ISB scapula and clavicle frames (Wu 2005), decomposed Y-X'-Z'' relative to the thorax;
- glenoid version and inclination: the glenoid normal (patch centroid to its sphere centre) against
  the Friedman line (glenoid centroid minus TS), in and across the plane of TS, AI and the centroid;
- acromion underside: scapula triangles facing down (normal z < -0.5) lying wholly above the head's
  top less 8 mm; acromiohumeral distance = least distance from humerus vertices above the head centre
  to those triangles;
- acromion index (Nyffeler 2006) in 3-D: distances along the glenoid normal from the glenoid centroid
  to the most lateral acromion-underside vertex and to the most lateral humerus vertex within 30 mm of
  the head centre's height;
- critical shoulder angle (Moor 2013): projection on the plane of the glenoid normal and the glenoid
  long axis (a "true AP" view); angle at the inferior glenoid rim between the superior rim and the
  most lateral acromion vertex;
- coracoid: scapula triangles wholly more than 15 mm in front of the head centre and above its level
  less 15 mm; coracohumeral distance = least distance from humerus vertices in front of the centre;
- distances: vertex-to-triangle distances on the meshes (no cartilage is drawn in the atlas).

    python3 -I tools/research/r18c/r18c_atlas_shoulder.py     # about 4 s
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
import arith  # noqa: E402
import atlas_obj  # noqa: E402
from r14m_lib import add, cross, dot, levenberg_marquardt, mean, norm, scale, sub, unit  # noqa: E402

check, note = arith.check, arith.note
ROOT = atlas_obj.ROOT

RIBS = ["FJ3336", "FJ3338", "FJ3340", "FJ3342", "FJ3344", "FJ3346", "FJ3347"]


def vertex_normals(V, F):
    N = [[0.0, 0.0, 0.0] for _ in V]
    for a, b, c in F:
        n = cross(sub(V[b], V[a]), sub(V[c], V[a]))
        for i in (a, b, c):
            N[i] = add(N[i], n)
    return [unit(n) if norm(n) > 0 else n for n in N]


def point_triangle(p, a, b, c):
    """Distance from p to triangle abc (Ericson, Real-Time Collision Detection 5.1.5)."""
    ab, ac, ap = sub(b, a), sub(c, a), sub(p, a)
    d1, d2 = dot(ab, ap), dot(ac, ap)
    if d1 <= 0 and d2 <= 0:
        return norm(ap)
    bp = sub(p, b)
    d3, d4 = dot(ab, bp), dot(ac, bp)
    if d3 >= 0 and d4 <= d3:
        return norm(bp)
    vc = d1 * d4 - d3 * d2
    if vc <= 0 and d1 >= 0 and d3 <= 0:
        v = d1 / (d1 - d3)
        return norm(sub(p, add(a, scale(ab, v))))
    cp = sub(p, c)
    d5, d6 = dot(ab, cp), dot(ac, cp)
    if d6 >= 0 and d5 <= d6:
        return norm(cp)
    vb = d5 * d2 - d1 * d6
    if vb <= 0 and d2 >= 0 and d6 <= 0:
        w = d2 / (d2 - d6)
        return norm(sub(p, add(a, scale(ac, w))))
    va = d3 * d6 - d5 * d4
    if va <= 0 and (d4 - d3) >= 0 and (d5 - d6) >= 0:
        w = (d4 - d3) / ((d4 - d3) + (d5 - d6))
        return norm(sub(p, add(b, scale(sub(c, b), w))))
    denom = 1.0 / (va + vb + vc)
    v, w = vb * denom, vc * denom
    return norm(sub(p, add(a, add(scale(ab, v), scale(ac, w)))))


def nearest_surface(points, V, F, reach=20.0):
    """For each point, the distance to the nearest triangle of (V, F) within `reach` mm (else None)."""
    tris = []
    for a, b, c in F:
        A, B, C = V[a], V[b], V[c]
        lo = [min(A[k], B[k], C[k]) for k in range(3)]
        hi = [max(A[k], B[k], C[k]) for k in range(3)]
        tris.append((A, B, C, lo, hi))
    out = []
    for p in points:
        best = None
        for A, B, C, lo, hi in tris:
            if any(p[k] < lo[k] - reach or p[k] > hi[k] + reach for k in range(3)):
                continue
            d = point_triangle(p, A, B, C)
            if best is None or d < best:
                best = d
        out.append(best)
    return out


def isb_yxz(R):
    """Y-X'-Z'' angles (deg) of a rotation matrix with columns = body axes in thorax ISB axes."""
    # R = Ry(a) Rx(b) Rz(c); R[1][2] = -sin b
    b = math.asin(max(-1.0, min(1.0, -R[1][2])))
    a = math.atan2(R[0][2], R[2][2])
    c = math.atan2(R[1][0], R[1][1])
    return math.degrees(a), math.degrees(b), math.degrees(c)


def to_isb(v):
    """Atlas vector -> thorax ISB components (X forward, Y up, Z right)."""
    return [-v[1], v[2], -v[0]]


def frame(xa, ya, za):
    """Matrix with columns xa, ya, za (each already in ISB thorax components)."""
    return [[xa[0], ya[0], za[0]], [xa[1], ya[1], za[1]], [xa[2], ya[2], za[2]]]


def main():
    lm = json.load(open(os.path.join(ROOT, "models/atlas/bodyparts3d/landmarks.json")))
    head = [x for x in lm["landmarks"] if x["landmark"] == "humeral_head_centre"][0]
    c = [1000.0 * x for x in head["release4_mesh_m"]]
    R = lm["fit_details"]["humerus"]["release4"]["humeral_head_radius"]
    S, SF = atlas_obj.load("FJ3384")
    H, HF = atlas_obj.load("FJ3368")
    C, CF = atlas_obj.load("FJ3362")
    SN = vertex_normals(S, SF)

    print("== 1. Glenoid surface")
    P, sph, rms, n, height, width, ax3, cen = glenoid(S, SF, SN, c, R, 5.0, 40.0)
    note(f"glenoid patch: {len(P)} vertices; sphere fit rms {rms:.2f} mm")
    check("glenoid bone radius of curvature (mm)", sph[3], "26.5")
    check("humeral head radius (builder sphere fit, mm)", R, "22.9")
    check("bony radial mismatch glenoid - head (mm)", sph[3] - R, "3.6")
    check("glenoid height, long axis of the bony patch (mm)", height, "32.8")
    check("glenoid width across it (mm)", width, "26.0")
    check("glenoid width / height", width / height, "0.80")
    check("glenoid height / head diameter", height / (2 * R), "0.71")
    check("glenoid width / head diameter", width / (2 * R), "0.57")
    sens = [glenoid(S, SF, SN, c, R, gm, an) for gm in (4.0, 5.0, 6.0) for an in (40.0, 55.0)]
    check("sensitivity: smallest height over thresholds 4-6 mm, 40-55 deg", min(x[4] for x in sens), "31.4")
    check("sensitivity: largest height", max(x[4] for x in sens), "34.4")
    check("sensitivity: smallest width", min(x[5] for x in sens), "24.1")
    check("sensitivity: largest width", max(x[5] for x in sens), "26.6")
    check("sensitivity: smallest bony radius", min(x[1][3] for x in sens), "26.1")
    check("sensitivity: largest bony radius", max(x[1][3] for x in sens), "29.3")
    gaps = sorted(norm(sub(p, c)) - R for p in P)
    check("bone gap to the head sphere, minimum over the patch (mm)", gaps[0], "2.0")
    check("bone gap to the head sphere, median (mm)", gaps[len(gaps) // 2], "3.4")
    check("bone gap to the head sphere, 90th percentile (mm)", gaps[int(0.9 * len(gaps))], "4.4")
    d_mesh = nearest_surface(P[::4], H, HF, reach=10.0)
    d_mesh = sorted(d for d in d_mesh if d is not None)
    check("bone gap to the humerus mesh, minimum (mm, every 4th vertex)", d_mesh[0], "0.9")
    check("bone gap to the humerus mesh, median (mm)", d_mesh[len(d_mesh) // 2], "2.3")

    print("== 2. ISB landmarks and resting angles")
    zs = [v[2] for v in S]
    AI = min(S, key=lambda v: v[2])
    TS = pick_ts(S, AI, max(zs))
    above = [v for v in S if v[2] > c[2]]
    AA = max(above, key=lambda v: (-v[0] + v[1]) / math.sqrt(2))
    note(f"AI {fmt(AI)}  TS {fmt(TS)}  AA {fmt(AA)}  (atlas mm)")
    Zs = unit(to_isb(sub(AA, TS)))
    Xs = unit(cross(to_isb(sub(AI, AA)), to_isb(sub(TS, AA))))
    if Xs[0] < 0:
        Xs = scale(Xs, -1.0)
    Ys = cross(Zs, Xs)
    a, b, g = isb_yxz(frame(Xs, Ys, Zs))
    note(f"scapula Y-X'-Z'' (deg): {a:.1f}, {b:.1f}, {g:.1f}")
    # Signs for a right scapula with ISB axes: +Y rotation = internal rotation (protraction);
    # -X' rotation = upward (lateral) rotation; +Z'' rotation = posterior tilt.
    check("scapular internal rotation (protraction) at rest (deg)", a, "13.2")
    check("scapular upward rotation at rest (deg)", -b, "18.2")
    check("scapular posterior tilt at rest (deg; negative = anterior)", g, "-6.7")
    # The same angles in the atlas's own ISB thorax frame, built by the builder's rule
    # (crates/arm_builder/src/borrowed.rs): IJ highest manubrium point within 3 mm of the midline,
    # PX lowest point of the xiphoid, C7 and T8 the rearmost points of those vertebrae.
    IJ = max((v for v in atlas_obj.load("FJ3290")[0] if abs(v[0]) <= 3.0), key=lambda v: v[2])
    PX = min(atlas_obj.load("FJ3153")[0], key=lambda v: v[2])
    C7 = max(atlas_obj.load("FJ3172")[0], key=lambda v: v[1])
    T8 = max(atlas_obj.load("FJ3174")[0], key=lambda v: v[1])
    low = scale(add(PX, T8), 0.5)
    Yt = unit(to_isb(sub(scale(add(IJ, C7), 0.5), low)))
    Zt = unit(cross(to_isb(sub(C7, IJ)), to_isb(sub(low, IJ))))
    Xt = cross(Yt, Zt)
    check("atlas thorax: forward lean of its ISB up axis (deg; + forward)", math.degrees(math.atan2(Yt[0], Yt[1])), "-7.3")

    def in_thorax(v):
        return [dot(v, Xt), dot(v, Yt), dot(v, Zt)]

    a2, b2, g2 = isb_yxz(frame(in_thorax(Xs), in_thorax(Ys), in_thorax(Zs)))
    check("scapular internal rotation in the atlas thorax frame (deg)", a2, "15.5")
    check("scapular upward rotation in the atlas thorax frame (deg)", -b2, "17.1")
    check("scapular posterior tilt in the atlas thorax frame (deg)", g2, "-14.4")
    mb = to_isb(sub(TS, AI))
    check("medial border TS-AI from the vertical, in the frontal plane (deg)",
          math.degrees(math.atan2(-mb[2], mb[1])), "18.2")
    # glenoid version and inclination against the Friedman line (glenoid centre to TS)
    G = cen
    f = unit(sub(G, TS))
    Xp = unit(cross(sub(AI, TS), sub(G, TS)))
    if to_isb(Xp)[0] < 0:
        Xp = scale(Xp, -1.0)  # forward
    Yp = cross(f, Xp)
    if Yp[2] < 0:
        Yp = scale(Yp, -1.0)
    ver = math.degrees(math.atan2(dot(n, Xp), dot(n, f)))
    inc = math.degrees(math.atan2(dot(n, Yp), dot(n, f)))
    check("glenoid version against the Friedman line (deg; + anteversion)", ver, "-6.9")
    check("glenoid inclination in the scapular plane (deg; + superior)", inc, "4.2")
    SC = max(C, key=lambda v: v[0])
    AC = min(C, key=lambda v: v[0])
    Zc = unit(to_isb(sub(AC, SC)))
    check("clavicle retraction at rest (deg)", math.degrees(math.atan2(-Zc[0], Zc[2])), "23.0")
    check("clavicle elevation at rest (deg)", math.degrees(math.asin(Zc[1])), "13.2")
    Zc2 = unit(in_thorax(Zc))
    check("clavicle retraction in the atlas thorax frame (deg)", math.degrees(math.atan2(-Zc2[0], Zc2[2])), "21.2")
    check("clavicle elevation in the atlas thorax frame (deg)", math.degrees(math.asin(Zc2[1])), "16.6")
    check("clavicle length, most medial to most lateral vertex (mm)", norm(sub(AC, SC)), "151")

    print("== 3. Coracoacromial arch and subacromial space")
    # acromion underside: scapula triangles above the head's top less 8 mm whose normal faces down
    FN = [unit(cross(sub(S[b_], S[a_]), sub(S[d_], S[a_]))) for a_, b_, d_ in SF]
    under = [f_ for f_, nn in zip(SF, FN) if nn[2] < -0.5 and min(S[i][2] for i in f_) > c[2] + R - 8.0]
    hum_top = [v for v in H if v[2] > c[2]]
    d = [x for x in nearest_surface(hum_top, S, under, reach=20.0) if x is not None]
    check("acromiohumeral distance, bone to bone, atlas pose (mm)", min(d), "6.0")
    acro = {i for f_ in under for i in f_}
    lat = max((S[i] for i in acro), key=lambda v: dot(v, n))
    gl = dot(G, n)
    hum_lat = max(H, key=lambda v: dot(v, n) if abs(v[2] - c[2]) < 30.0 else -1e9)
    check("acromion index GA/GH (Nyffeler), 3-D along the glenoid normal", (dot(lat, n) - gl) / (dot(hum_lat, n) - gl), "0.56")
    # critical shoulder angle (Moor): true-AP projection on the plane of n and the glenoid long axis
    gl_sup = max(P, key=lambda v: dot(v, ax3))
    gl_inf = min(P, key=lambda v: dot(v, ax3))

    def proj(v):
        return (dot(v, n), dot(v, ax3))

    def ang2(u, w):
        return math.degrees(math.acos((u[0] * w[0] + u[1] * w[1]) / (math.hypot(*u) * math.hypot(*w))))

    pi, ps, pl = proj(gl_inf), proj(gl_sup), proj(lat)
    check("critical shoulder angle (deg)", ang2((ps[0] - pi[0], ps[1] - pi[1]), (pl[0] - pi[0], pl[1] - pi[1])), "28.3")
    cor_faces = [f_ for f_ in SF if all(dot(sub(S[i], c), [0.0, -1.0, 0.0]) > 15.0 and S[i][2] > c[2] - 15.0 for i in f_)]
    hum_front = [v for v in H if v[2] > c[2] - 30.0 and v[1] < c[1]]
    d = [x for x in nearest_surface(hum_front, S, cor_faces, reach=25.0) if x is not None]
    check("coracohumeral distance, bone to bone (mm)", min(d), "12.0")

    print("== 4. Scapula on the rib cage")
    ribV, ribF = [], []
    for fid in RIBS:
        V, F = atlas_obj.load(fid)
        off = len(ribV)
        ribV += V
        ribF += [(a + off, b + off, d + off) for a, b, d in F]
    for name, p in (("AI", AI), ("TS", TS)):
        dd = nearest_surface([p], ribV, ribF, reach=60.0)[0]
        check(f"{name} to the nearest rib surface (mm)", dd, {"AI": "8.9", "TS": "12.7"}[name])
    arith.summary()


def glenoid(S, SF, SN, c, R, gap_max, cone_deg):
    """Glenoid patch and its measures (see the module docstring)."""
    cand = set()
    for i, v in enumerate(S):
        if norm(sub(v, c)) - R < gap_max and dot(SN[i], unit(sub(c, v))) > math.cos(math.radians(cone_deg)):
            cand.add(i)
    adj = {i: set() for i in cand}
    for a, b, d in SF:
        for x, y in ((a, b), (b, d), (d, a)):
            if x in cand and y in cand:
                adj[x].add(y)
                adj[y].add(x)
    seed = min(cand, key=lambda i: norm(sub(S[i], c)))
    patch, stack = {seed}, [seed]
    while stack:
        i = stack.pop()
        for j in adj[i]:
            if j not in patch:
                patch.add(j)
                stack.append(j)
    P = [S[i] for i in sorted(patch)]
    cen = [mean([p[k] for p in P]) for k in range(3)]
    sph = levenberg_marquardt(lambda x: [norm(sub(p, x[:3])) - x[3] for p in P], list(c) + [R + 5.0])
    rms = math.sqrt(mean([(norm(sub(p, sph[:3])) - sph[3]) ** 2 for p in P]))
    n = unit(sub(sph[:3], cen))  # glenoid normal, out of the socket toward the head
    e1 = unit(cross(n, [0.0, 0.0, 1.0]))
    e2 = cross(n, e1)
    q = [(dot(sub(p, cen), e1), dot(sub(p, cen), e2)) for p in P]
    sxx = mean([a * a for a, _ in q])
    syy = mean([b * b for _, b in q])
    sxy = mean([a * b for a, b in q])
    th = 0.5 * math.atan2(2 * sxy, sxx - syy)
    ax = [math.cos(th), math.sin(th)]
    long_ = [a * ax[0] + b * ax[1] for a, b in q]
    across = [-a * ax[1] + b * ax[0] for a, b in q]
    ax3 = unit(add(scale(e1, ax[0]), scale(e2, ax[1])))
    if ax3[2] < 0:
        ax3 = scale(ax3, -1.0)  # long axis pointing up
    return P, sph, rms, n, max(long_) - min(long_), max(across) - min(across), ax3, cen


def pick_ts(S, AI, zmax):
    """TS: the most medial vertex (largest x) in the upper 45 % of the scapula's height."""
    zcut = AI[2] + 0.55 * (zmax - AI[2])
    return max((v for v in S if v[2] > zcut), key=lambda v: v[0])


def fmt(v):
    return "(" + ", ".join(f"{x:.1f}" for x in v) + ")"


if __name__ == "__main__":
    main()
