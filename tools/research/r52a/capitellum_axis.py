#!/usr/bin/env python3
"""R52a: where the capitellum's centre lies against the forearm's rotation axis, on the nine MULTIS donors' CT bones,
the atlas as the model seats it, and the mean-bones variant.

    .tools/seg-env/bin/python -I tools/research/r52a/capitellum_axis.py <worktree root> [--variant <dir>] [--write]

Report: docs/plans/accurate-arm-baseline/reports/r52a-capitellum-forearm-axis.md.

Inputs (committed; our own segmentations of MULTIS in vitro CT, CC BY 4.0, `multis-simtk`, `schimmoeller2020`):
  - models/imaging/multis-invitro/bones/d<donor>_{humerus,ulna,radius}.ply (own-mesh stage 1; closed surfaces,
    1.3 mm edges, CT world frame, RAS mm; the arms lie straight, in whatever forearm rotation they were scanned);
  - tools/research/ownmesh1/out/d<donor>_measure.json (sex, age, the humerus's ISB frame and epicondyles, stage 1's
    capitellum radius and rotation proxy);
  - the atlas: models/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ33{68,49,91}.obj, seated by
    models/arm/elbow-seated.json as `../ownmesh1/measure.py`'s `atlas()` seats it, with
    tools/research/ownmesh1/out/atlas_measure.json for its humerus frame;
  - with --variant: the mean-bones variant's build directory (models/arm/variants/mean-bones, not committed; built by
    `KENOMA_VARIANTS=mean-bones cargo run --profile measure -p arm_builder -- --variants`): its fit inputs
    (`fit-inputs/world/FJ33*.obj` and `landmarks.json`, the mean bones as placed) and its elbow-seated.json.
No scan is read: the surfaces are our derived meshes. Every rule below is constructed here (no paper defines them
for this question) unless it names its source. Surfaces are sampled over their triangles about 0.4 mm apart.

The forearm axis, the standard construction (the radial head's centre to the ulnar head's centre or fovea:
`hollister1994`, `vanloon2025`, `oki2019`):
  proximal point, two readings of the radial head's centre
    wall   the side wall sliced square to the proximal radius's principal axis (the proximal 16 % of its length,
           `oki2019`'s morphological axis): 0.5 mm slices 2.5-7.5 mm below the radius's most proximal point; in each
           the outermost point per 6 degree bin, a least-squares circle trimmed twice at 0.5 mm; the centres'
           mean.
    wallh  the same, sliced square to the head's own axis (the normal of the plane through the dish's rim, below),
           3.0-8.0 mm below the rim's highest point.
  and, as a different landmark (not a repeat), the dish's centre:
    dish   in each of 36 sectors about the proximal axis, the most proximal point beyond 70 % of the head's radius
           (`../r24b/elbow_wrist_ct.head_plane_coronoid`'s rim; on these heads it is the dish's edge, 7-10 mm in
           radius); a plane and a circle in it by least squares; the circle's centre.
  distal point, two
    head   the ulnar head's seat: 0.5 mm slices 3-9 mm proximal of the ulna's most distal point along its principal
           axis, outermost points, circle fits trimmed at 0.5 mm; the centres' mean.
    dome   joint round 13's central dome (`../ownmesh1/landmarks.dome_point`), standing for the fovea.
The capitellum's centre, two fits (least-squares spheres, refitted 8 times on the points within 1.5, then 1.0 mm,
of the last sphere), both started 11 mm proximal of the humerus point the radial head faces (on the head's line):
    window the humerus within +/- 0.75 head radii of the radial head's centre side to side, and between -20 and +110
           degrees, from distal towards anterior, seen from the sphere's centre (R24b's window: the capitellum faces
           the radial head distally and anteriorly).
    patch  the humerus within 14 mm of that facing point, no angular window.
The frame at the elbow: a = the forearm axis (pointing proximally); side to side m = a flexion axis made square to
a, pointing lateral; front to back n = a x m, pointing anterior (the humerus's ISB X). Three side-to-side axes:
    flexion R24a's surface of revolution fitted to the humerus within 4 mm of the forearm bones
            (`../r24a/elbow_end_ct.flexion_axis`, as own-mesh stage 1);
    ct      the line from the capitellum's centre to the trochlear groove's centre (the groove: the least mean
            radius about the flexion axis of the humerus within 4 mm of the ulna, R24a's groove rule; its centre a
            circle fitted to that 1 mm band);
    tew     the transepicondylar line EL - EM (stage 1's landmarks).
The frame is fixed to the humerus and, at a given flexion, to the ulna; it does not depend on the forearm's rotation.
The offset: the capitellum's centre less its foot on the axis, along n (+: the centre anterior of the axis) and m
(+: lateral). J24's words: "C 1.5 mm behind the axis" is -1.5 here; "the radius X mm behind C" is about +X.

Repeatability: window and patch are two fits of the centre; wall and wallh two readings of the head's centre; head
and dome two of the distal point; flexion, ct and tew three side-to-side directions. For each pair the mean
difference, the within-donor SD (sqrt(mean d^2 / 2)) and the repeatability coefficient (2.77 times it).

Averages weight the sexes equally (owner, 2026-11-29): the mean of the women's and the men's means; the SD is that
of the equal mixture of the two groups.

--write writes tools/research/r52a/out_capitellum_axis.json and out_tables.txt.
"""
import json
import sys
from pathlib import Path

import numpy as np
from scipy.spatial import cKDTree

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "r24a"))
import elbow_end_ct as r24a  # noqa: E402

DONORS = ["004", "005", "006", "007", "008", "009", "010", "011", "012"]
SPACING = 0.4
ATLAS = "models/atlas/bodyparts3d/original/release4.0_isa_obj99"
PRIMARY = "window/wall/head"
OKI_POSTERIOR_MM = 0.4   # oki2019 (abstract): the axis 0.0 mm radial and 0.4 mm posterior of the head's centre


def unit(v):
    return v / np.linalg.norm(v)


# ---------------------------------------------------------------- surfaces
def read_ply(path):
    data = Path(path).read_bytes()
    end = data.index(b"end_header\n") + len(b"end_header\n")
    head = data[:end].decode("ascii").splitlines()
    nv = int(next(h for h in head if h.startswith("element vertex")).split()[2])
    nf = int(next(h for h in head if h.startswith("element face")).split()[2])
    assert "format binary_little_endian 1.0" in head
    assert "property list uchar int vertex_indices" in head
    V = np.frombuffer(data, "<f4", nv * 3, end).reshape(nv, 3).astype(float)
    rec = np.dtype([("n", "u1"), ("i", "<i4", 3)])
    F = np.frombuffer(data, rec, nf, end + nv * 12)
    assert (F["n"] == 3).all()
    return V, F["i"].astype(np.int64)


def to_world(a):
    """Atlas axes to the builder's world axes: (x, y, z) -> (-y, z, -x) (x anterior, y superior, z lateral)."""
    a = np.asarray(a, float)
    return np.c_[-a[..., 1], a[..., 2], -a[..., 0]].reshape(a.shape)


def read_obj(path):
    vs, fs = [], []
    for line in Path(path).read_text().splitlines():
        p = line.split()
        if p and p[0] == "v":
            vs.append([float(t) for t in p[1:4]])
        elif p and p[0] == "f":
            fs.append([int(t.split("/")[0]) - 1 for t in p[1:4]])
    return to_world(np.array(vs)), np.array(fs, np.int64)


def sample(V, F, spacing=SPACING):
    out = [V]
    A, B, C = V[F[:, 0]], V[F[:, 1]], V[F[:, 2]]
    longest = np.max([np.linalg.norm(B - A, axis=1), np.linalg.norm(C - A, axis=1), np.linalg.norm(C - B, axis=1)],
                     axis=0)
    ns = np.maximum(1, np.ceil(longest / spacing).astype(int))
    for n in np.unique(ns):
        sel = ns == n
        i, j = np.meshgrid(np.arange(n + 1), np.arange(n + 1))
        keep = i + j <= n
        u, v = (i[keep] / n), (j[keep] / n)
        a, b, c = A[sel], B[sel], C[sel]
        P = a[:, None, :] + u[None, :, None] * (b - a)[:, None, :] + v[None, :, None] * (c - a)[:, None, :]
        out.append(P.reshape(-1, 3))
    return np.concatenate(out)


# ---------------------------------------------------------------- fits
def sphere_fit(P):
    a = np.c_[2 * P, np.ones(len(P))]
    b = (P ** 2).sum(1)
    x, *_ = np.linalg.lstsq(a, b, rcond=None)
    c = x[:3]
    return c, float(np.sqrt(x[3] + c @ c))


def circle_fit(q):
    a = np.c_[2 * q, np.ones(len(q))]
    b = (q ** 2).sum(1)
    x, *_ = np.linalg.lstsq(a, b, rcond=None)
    c = x[:2]
    return c, float(np.sqrt(x[2] + c @ c))


def basis(a):
    t = np.array([1.0, 0, 0]) if abs(a[0]) < 0.9 else np.array([0, 1.0, 0])
    e1 = unit(np.cross(a, t))
    return e1, np.cross(a, e1)


def outer_circle(Q, centre, e1, e2, bin_deg=6.0, trims=2, band=0.5):
    q = np.c_[(Q - centre) @ e1, (Q - centre) @ e2]
    ang = np.floor((np.degrees(np.arctan2(q[:, 1], q[:, 0])) + 180) / bin_deg).astype(int)
    r = np.hypot(q[:, 0], q[:, 1])
    order = np.lexsort((-r, ang))
    first = np.r_[True, ang[order][1:] != ang[order][:-1]]
    pts = q[order[first]]
    c, rad = circle_fit(pts)
    for _ in range(trims):
        res = np.abs(np.linalg.norm(pts - c, axis=1) - rad)
        keep = res < band
        if keep.sum() < 12:
            keep = res <= np.median(res)
        pts = pts[keep]
        c, rad = circle_fit(pts)
    return centre + c[0] * e1 + c[1] * e2, rad


def principal(P):
    c = P.mean(0)
    _, _, vt = np.linalg.svd(P - c, full_matrices=False)
    return c, vt[0]


def proximal_axis(R, distal):
    """The principal axis of the proximal 16 % of the radius (oki2019's morphological axis), pointing proximally."""
    _, a = principal(R)
    a = -a if a @ distal > 0 else a
    s = R @ a
    _, ap = principal(R[s > s.max() - 0.16 * (s.max() - s.min())])
    return ap if ap @ a > 0 else -ap


def sliced_centre(P, axis, top, lo, hi, step=0.5, least=40):
    """Mean of the outer circles' centres of 0.5 mm slices lo-hi mm below `top` along `axis` (each centre put back
    on the slice's mid-plane), and their mean radius and transverse scatter."""
    s = P @ axis
    e1, e2 = basis(axis)
    cents, rads = [], []
    for d in np.arange(lo, hi + 1e-9, step):
        Q = P[np.abs(s - (top - d)) < step / 2]
        if len(Q) < least:
            continue
        c0 = Q.mean(0)
        c, r = outer_circle(Q, c0, e1, e2)
        cents.append(c - ((c - c0) @ axis) * axis + (top - d - c0 @ axis) * axis)
        rads.append(r)
    cents = np.array(cents)
    mc = cents.mean(0)
    dev = cents - mc
    dev = dev - np.outer(dev @ axis, axis)
    return mc, float(np.mean(rads)), float(np.sqrt((dev ** 2).sum(1).mean()))


def dish_rim(R, ap, radius):
    s = R @ ap
    head = R[s > s.max() - 8.0]
    c = head.mean(0)
    off = head - c
    off = off - np.outer(off @ ap, ap)
    rad = np.linalg.norm(off, axis=1)
    e1, e2 = basis(ap)
    ang = np.degrees(np.arctan2(off @ e2, off @ e1))
    big = rad > 0.7 * radius
    hs = head @ ap
    rim = []
    for k in range(36):
        sel = big & (ang >= -180 + 10 * k) & (ang < -170 + 10 * k)
        if sel.any():
            idx = np.flatnonzero(sel)
            rim.append(head[idx[np.argmax(hs[idx])]])
    rim = np.array(rim)
    pc = rim.mean(0)
    _, _, vt = np.linalg.svd(rim - pc)
    n = vt[2] if vt[2] @ ap > 0 else -vt[2]
    f1, f2 = basis(n)
    q = np.c_[(rim - pc) @ f1, (rim - pc) @ f2]
    cc, rr = circle_fit(q)
    res = np.abs(np.linalg.norm(q - cc, axis=1) - rr)
    return {"centre": pc + cc[0] * f1 + cc[1] * f2, "normal": n, "radius": rr,
            "rms": float(np.sqrt((res ** 2).mean())), "tilt_deg": float(np.degrees(np.arccos(n @ ap))),
            "top": float((rim @ n).max())}


def dome_point(U, a, within=3.0):
    """Joint round 13's central dome (`../ownmesh1/landmarks.dome_point`); `a` points distally."""
    s = U @ a
    head = U[s > s.max() - 15.0]
    off = head - head.mean(0)
    off = off - np.outer(off @ a, a)
    cand = head[np.linalg.norm(off, axis=1) < within]
    return cand[int(np.argmax(cand @ a))]


def head_line_seed(H, head_c, ap, reach=3.0):
    """The humerus point the radial head faces: of the humerus points within `reach` of the line through the radial
    head's centre along the proximal radius's axis, the nearest to the head along it."""
    q = H - head_c
    t = q @ ap
    off = np.linalg.norm(q - np.outer(t, ap), axis=1)
    idx = np.flatnonzero((off < reach) & (t > 0))
    return H[idx[np.argmin(t[idx])]]


def fit_report(H, sel, c, r):
    Q = H[sel]
    res = np.linalg.norm(Q - c, axis=1) - r
    return c, r, float(np.sqrt((res ** 2).mean())), int(sel.sum())


def capitellum_window(H, seed, up, lat, ant, head_c, head_r):
    c, r = seed + 11.0 * up, 11.0
    for k in range(8):
        band = 1.5 if k < 4 else 1.0
        q = H - c
        th = np.degrees(np.arctan2(q @ ant, -(q @ up)))
        z = (H - head_c) @ lat
        sel = (th > -20) & (th < 110) & (np.abs(z) < 0.75 * head_r) & (np.abs(np.linalg.norm(q, axis=1) - r) < band)
        c, r = sphere_fit(H[sel])
    return fit_report(H, sel, c, r)


def capitellum_patch(H, seed, up, reach=14.0):
    P = H[np.linalg.norm(H - seed, axis=1) < reach]
    c, r = seed + 11.0 * up, 11.0
    for k in range(8):
        band = 1.5 if k < 4 else 1.0
        sel = np.abs(np.linalg.norm(P - c, axis=1) - r) < band
        c, r = sphere_fit(P[sel])
    return fit_report(P, sel, c, r)


def trochlear_groove_centre(Hd, U, fa, fp):
    """R24a's groove (the least mean radius, per 1 mm along the flexion axis, of the outer humerus within 4 mm of the
    ulna) and the centre of a circle fitted to that band, in the plane square to the axis."""
    Hu = Hd[cKDTree(U).query(Hd, distance_upper_bound=4.0)[0] < 4.0]
    Ho = r24a.outer(Hu, fa, fp)
    e1, e2 = basis(fa)
    Q = Ho - fp
    t = Q @ fa
    r = np.hypot(Q @ e1, Q @ e2)
    k = np.floor(t).astype(np.int64)
    k0 = k.min()
    n = np.bincount(k - k0)
    m = np.bincount(k - k0, r) / np.maximum(n, 1)
    m[n < 8] = np.inf
    g = int(np.argmin(m)) + k0
    band = Ho[k == g]
    cc, rr = circle_fit(np.c_[(band - fp) @ e1, (band - fp) @ e2])
    return fp + cc[0] * e1 + cc[1] * e2 + (g + 0.5) * fa, rr, int(len(band))


# ---------------------------------------------------------------- one arm
def measure(name, H, U, R, Th, el, em, sex):
    """H, U, R: sampled surfaces (mm); Th: the humerus's ISB frame (4x4, columns X anterior, Y proximal, Z lateral
    for a right arm); el, em: the epicondyles."""
    X, Y, Z = Th[:3, 0], Th[:3, 1], Th[:3, 2]
    distal = -Y
    au = principal(U)[1]
    au = au if au @ distal > 0 else -au
    ap = proximal_axis(R, distal)
    wall_c, wall_r, wall_sc = sliced_centre(R, ap, (R @ ap).max(), 2.5, 7.5)
    dish = dish_rim(R, ap, wall_r)
    nh = dish["normal"]
    wallh_c, wallh_r, wallh_sc = sliced_centre(R, nh, dish["top"], 3.0, 8.0)
    uh_c, uh_r, _ = sliced_centre(U, au, (U @ au).max(), 3.0, 9.0, least=30)
    dome = dome_point(U, au)
    Hd = H[(H @ distal) > (H @ distal).max() - 70.0]
    near = cKDTree(np.r_[U, R]).query(Hd, distance_upper_bound=4.0)[0] < 4.0
    fcost, fa, fp = r24a.flexion_axis(Hd[near][::2], Z)
    fa = fa if fa @ Z > 0 else -fa
    seed = head_line_seed(Hd, wall_c, ap)
    lat0 = unit(Z - (Z @ Y) * Y)
    ant0 = unit(np.cross(Y, lat0))
    ant0 = ant0 if ant0 @ X > 0 else -ant0
    caps = {"window": capitellum_window(Hd, seed, Y, lat0, ant0, wall_c, wall_r),
            "patch": capitellum_patch(Hd, seed, Y)}
    T, t_r, t_n = trochlear_groove_centre(Hd, U, fa, fp)
    prox = {"wall": wall_c, "wallh": wallh_c, "dish": dish["centre"]}
    dist = {"head": uh_c, "dome": dome}

    def axis_dist(p, a0, p0):
        q = p - p0
        return float(np.linalg.norm(q - (q @ a0) * a0))

    out = {"name": name, "sex": sex,
           "radial_head": {"wall_radius": wall_r, "wall_scatter": wall_sc, "wallh_radius": wallh_r,
                           "wallh_scatter": wallh_sc, "dish_radius": dish["radius"], "dish_rms": dish["rms"],
                           "dish_plane_tilt_deg": dish["tilt_deg"]},
           "ulnar_head_radius": uh_r,
           "flexion_axis_rms": float(fcost),
           "trochlear_groove": {"radius": t_r, "points": t_n},
           "capitellum": {}, "readings": {}}
    for cap_name, (C, r, rms, npts) in caps.items():
        ct = unit(C - T) if (C - T) @ Z > 0 else unit(T - C)
        out["capitellum"][cap_name] = {"radius": r, "rms": rms, "points": npts,
                                       "from_flexion_axis_mm": axis_dist(C, fa, fp),
                                       "ct_to_flexion_axis_deg": float(np.degrees(np.arccos(abs(ct @ fa))))}
        sides = {"flexion": fa, "ct": ct, "tew": unit(el - em)}
        for pname, P in prox.items():
            for dname, D in dist.items():
                a = unit(P - D)
                v = (C - P) - ((C - P) @ a) * a
                rd = {}
                for mname, mv in sides.items():
                    m = unit(mv - (mv @ a) * a)
                    m = m if m @ Z > 0 else -m
                    n = np.cross(a, m)
                    n = n if n @ X > 0 else -n
                    rd[mname] = {"anterior": float(v @ n), "lateral": float(v @ m)}
                rd["along_axis_from_head"] = float((C - P) @ a)
                rd["flexion_to_forearm_deg"] = float(np.degrees(np.arccos(abs(fa @ a))))
                out["readings"][f"{cap_name}/{pname}/{dname}"] = rd
    v = wall_c - wallh_c
    a = unit(wall_c - uh_c)
    v = v - (v @ a) * a
    out["wall_less_dish_mm"] = float(np.linalg.norm((wall_c - dish["centre"]) - ((wall_c - dish["centre"]) @ a) * a))
    return out


def donor(root, d):
    m = json.loads((root / "tools/research/ownmesh1/out" / f"d{d}_measure.json").read_text())
    pts = {}
    for b in ("humerus", "ulna", "radius"):
        V, F = read_ply(root / "models/imaging/multis-invitro/bones" / f"d{d}_{b}.ply")
        pts[b] = sample(V, F)
    Th = np.array(m["isb_frames"]["humerus"])
    lm = {k: np.array(v) for k, v in m["landmarks_world"].items()}
    out = measure(f"MULTIS {d}", pts["humerus"], pts["ulna"], pts["radius"], Th, lm["EL"], lm["EM"], m["sex"])
    out.update({"donor": d, "age": m["age"], "rotation_proxy_deg": m["rotation_proxy_deg"],
                "stage1_capitellum_radius": m["capitellum_sphere_radius"]})
    return out


def model_offset(seat):
    """The model's own reading: the capitellum's centre against the seated forearm axis (elbow-seated.json), side to
    side along the model's flexion axis (humeroulnar.axis)."""
    C = 1e3 * np.array(seat["humeroradial"]["centre"])
    P = 1e3 * np.array(seat["seating"]["forearm_point"])
    a = unit(np.array(seat["seating"]["forearm_axis"]))
    fa = unit(np.array(seat["humeroulnar"]["axis"]))
    m = unit(fa - (fa @ a) * a)
    m = m if m[2] > 0 else -m                     # world z lateral (right arm)
    n = np.cross(a, m)
    n = n if n[0] > 0 else -n                     # world x anterior
    v = (C - P) - ((C - P) @ a) * a
    return {"anterior": float(v @ n), "lateral": float(v @ m), "along_axis": float((C - P) @ a),
            "flexion_to_forearm_deg": float(np.degrees(np.arccos(abs(fa @ a)))),
            "play_centre_offset_mm": 1e3 * seat["radial_play"]["centre"]["offset"]}


def humerus_frame(gh, el, em):
    """Own-mesh stage 1's option-1 humerus frame (`../ownmesh1/landmarks.humerus_frame`)."""
    y = unit(gh - (el + em) / 2)
    z = unit((el - em) - ((el - em) @ y) * y)
    T = np.eye(4)
    T[:3, 0], T[:3, 1], T[:3, 2], T[:3, 3] = np.cross(y, z), y, z, gh
    return T


def seated_arm(name, obj_dir, seated_json, frame):
    seat = json.loads(Path(seated_json).read_text())
    s = seat["seating"]
    rot = np.array(s["ulna"]["rotation"])
    tr = 1e3 * np.array(s["ulna"]["translation"])
    slide = 1e3 * np.array(s["radius_slide"])
    H = sample(*read_obj(Path(obj_dir) / "FJ3368.obj"))
    U = sample(*read_obj(Path(obj_dir) / "FJ3391.obj")) @ rot.T + tr
    R = sample(*read_obj(Path(obj_dir) / "FJ3349.obj")) @ rot.T + tr + slide
    Th, el, em = frame
    out = measure(name, H, U, R, Th, el, em, "not applicable")
    out["model"] = model_offset(seat)
    return out


def atlas_frame(root):
    am = json.loads((root / "tools/research/ownmesh1/out/atlas_measure.json").read_text())
    lm = am["landmarks_world"]
    return np.array(am["isb_frames"]["humerus"]), np.array(lm["EL"]), np.array(lm["EM"])


def variant_frame(vdir):
    lj = json.loads((Path(vdir) / "fit-inputs/world/landmarks.json").read_text())
    lm = {e["landmark"]: 1e3 * to_world(e["release4_mesh_m"]) for e in lj["landmarks"]}
    gh, el, em = lm["humeral_head_centre"], lm["lateral_epicondyle"], lm["medial_epicondyle"]
    return humerus_frame(gh, el, em), el, em


# ---------------------------------------------------------------- statistics
def sexes_equal(values, sexes):
    v = np.array(values, float)
    s = np.array(sexes)
    groups = [v[s == g] for g in ("F", "M") if (s == g).any()]
    means = [g.mean() for g in groups]
    mean = float(np.mean(means))
    var = float(np.mean([g.var(ddof=1) if len(g) > 1 else 0.0 for g in groups]) +
                np.mean([(mu - mean) ** 2 for mu in means]))
    return mean, float(np.sqrt(var)), [(float(g.mean()), float(g.std(ddof=1)), len(g)) for g in groups]


def repeat(a, b):
    d = np.array(a) - np.array(b)
    sw = float(np.sqrt((d ** 2).mean() / 2))
    return {"mean_difference": float(d.mean()), "sd_difference": float(d.std(ddof=1)), "within_sd": sw,
            "repeatability_coefficient": 2.77 * sw, "largest_abs_difference": float(np.abs(d).max())}


def fmt_groups(gs):
    return "; ".join(f"{g[0]:+.2f} {g[1]:.2f} n{g[2]}" for g in gs)


def tables(rows, arms):
    L = ["R52a: the capitellum's centre against the forearm's rotation axis (mm; + anterior, + lateral)",
         f"Primary reading {PRIMARY} (capitellum fit / radial head centre / distal point), side to side along the "
         "fitted flexion axis made square to the forearm axis.", "",
         "donor | sex | age | rotation proxy (deg; 0 supinated, 90 about neutral) | capitellum r window / patch / "
         "stage 1 (rms window) | head r wall | anterior | lateral | C along axis above head centre | C from "
         "flexion axis | C-T line to flexion axis (deg) | flexion axis rms | flexion-forearm (deg)"]
    for r in rows:
        rd = r["readings"][PRIMARY]
        cw = r["capitellum"]["window"]
        L.append(f"{r['donor']} | {r['sex']} | {r['age']:.0f} | {r['rotation_proxy_deg']:.1f} | "
                 f"{cw['radius']:.2f} / {r['capitellum']['patch']['radius']:.2f} / "
                 f"{r['stage1_capitellum_radius']:.2f} ({cw['rms']:.2f}) | {r['radial_head']['wall_radius']:.2f} | "
                 f"{rd['flexion']['anterior']:+.2f} | {rd['flexion']['lateral']:+.2f} | "
                 f"{rd['along_axis_from_head']:.2f} | {cw['from_flexion_axis_mm']:.2f} | "
                 f"{cw['ct_to_flexion_axis_deg']:.1f} | {r['flexion_axis_rms']:.2f} | "
                 f"{rd['flexion_to_forearm_deg']:.1f}")
    L.append("")
    sexes = [r["sex"] for r in rows]
    L.append("reading (side-to-side axis) | anterior: sexes equal mean +/- SD [F mean SD n; M mean SD n] | "
             "lateral: the same")
    pooled = {}
    for key in rows[0]["readings"]:
        for mname in ("flexion", "ct", "tew"):
            an = [r["readings"][key][mname]["anterior"] for r in rows]
            la = [r["readings"][key][mname]["lateral"] for r in rows]
            ma, sa, ga = sexes_equal(an, sexes)
            ml, sl, gl = sexes_equal(la, sexes)
            pooled[f"{key} ({mname})"] = {"anterior": [ma, sa, ga], "lateral": [ml, sl, gl],
                                          "anterior_by_number": [float(np.mean(an)), float(np.std(an, ddof=1))]}
            L.append(f"{key} ({mname}) | {ma:+.2f} +/- {sa:.2f} [{fmt_groups(ga)}] | {ml:+.2f} +/- {sl:.2f} "
                     f"[{fmt_groups(gl)}]")
    an = [r["readings"][PRIMARY]["flexion"]["anterior"] + OKI_POSTERIOR_MM for r in rows]
    ma, sa, ga = sexes_equal(an, sexes)
    L.append(f"{PRIMARY} (flexion), axis moved {OKI_POSTERIOR_MM} mm posterior of the head's centre (oki2019) | "
             f"{ma:+.2f} +/- {sa:.2f} [{fmt_groups(ga)}] | unchanged")
    L.append("")
    L.append("repeatability | quantity | mean difference | SD of differences | within-donor SD | repeatability "
             "coefficient | largest |difference|")
    pairs = [("capitellum fit: window - patch", "window/wall/head", "patch/wall/head", "flexion", "flexion"),
             ("head centre: wall - wallh", "window/wall/head", "window/wallh/head", "flexion", "flexion"),
             ("distal point: head - dome", "window/wall/head", "window/wall/dome", "flexion", "flexion"),
             ("side axis: flexion - ct", PRIMARY, PRIMARY, "flexion", "ct"),
             ("side axis: flexion - tew", PRIMARY, PRIMARY, "flexion", "tew"),
             ("landmark, not a repeat: head centre (wall) - dish centre", "window/wall/head", "window/dish/head",
              "flexion", "flexion")]
    rep = {}
    for label, k1, k2, f1, f2 in pairs:
        for q in ("anterior", "lateral"):
            st = repeat([r["readings"][k1][f1][q] for r in rows], [r["readings"][k2][f2][q] for r in rows])
            rep[f"{label} ({q})"] = st
            L.append(f"{label} | {q} | {st['mean_difference']:+.2f} | {st['sd_difference']:.2f} | "
                     f"{st['within_sd']:.2f} | {st['repeatability_coefficient']:.2f} | "
                     f"{st['largest_abs_difference']:.2f}")
    L.append("")
    an = np.array([r["readings"][PRIMARY]["flexion"]["anterior"] for r in rows])
    rot = np.array([r["rotation_proxy_deg"] for r in rows])
    slope, icept = np.polyfit(rot, an, 1)
    rr = float(np.corrcoef(rot, an)[0, 1])
    L.append(f"anterior offset against the rotation proxy: slope {slope * 90:+.2f} mm per 90 deg, r = {rr:+.2f} "
             f"(n {len(rows)}; at 90 deg {icept + 90 * slope:+.2f} mm)")
    sz = np.array([r["radial_head"]["wall_radius"] for r in rows])
    rs = float(np.corrcoef(sz, an)[0, 1])
    L.append(f"anterior offset against the radial head's radius: r = {rs:+.2f}")
    L.append("")
    for arm in arms:
        rd = arm["readings"][PRIMARY]
        mo = arm["model"]
        L.append(f"{arm['name']}: this script's rules {PRIMARY}: anterior {rd['flexion']['anterior']:+.2f} "
                 f"(ct {rd['ct']['anterior']:+.2f}), lateral {rd['flexion']['lateral']:+.2f} (ct "
                 f"{rd['ct']['lateral']:+.2f}); patch {arm['readings']['patch/wall/head']['flexion']['anterior']:+.2f}"
                 f"; wallh {arm['readings']['window/wallh/head']['flexion']['anterior']:+.2f}; dish centre "
                 f"{arm['readings']['window/dish/head']['flexion']['anterior']:+.2f}; capitellum r "
                 f"{arm['capitellum']['window']['radius']:.2f} (rms {arm['capitellum']['window']['rms']:.2f}), "
                 f"{arm['capitellum']['window']['from_flexion_axis_mm']:.2f} mm from the flexion axis; head r "
                 f"{arm['radial_head']['wall_radius']:.2f}")
        L.append(f"    the model's own axis and capitellum centre (elbow-seated.json; play centre offset "
                 f"{mo['play_centre_offset_mm']:.2f} mm): anterior {mo['anterior']:+.2f}, lateral {mo['lateral']:+.2f}"
                 f", centre {mo['along_axis']:.2f} mm along the axis from its point, flexion-forearm "
                 f"{mo['flexion_to_forearm_deg']:.1f} deg")
    return "\n".join(L) + "\n", {"pooled": pooled, "repeatability": rep,
                                 "rotation_slope_mm_per_90deg": float(slope * 90), "rotation_r": rr,
                                 "head_radius_r": rs}


def main():
    root = Path(sys.argv[1]).resolve()
    rows = []
    for d in DONORS:
        rows.append(donor(root, d))
        rd = rows[-1]["readings"][PRIMARY]["flexion"]
        print(d, rows[-1]["sex"], f"anterior {rd['anterior']:+.2f} lateral {rd['lateral']:+.2f}", flush=True)
    arms = [seated_arm("atlas (seated)", root / ATLAS, root / "models/arm/elbow-seated.json", atlas_frame(root))]
    if "--variant" in sys.argv:
        vdir = Path(sys.argv[sys.argv.index("--variant") + 1]).resolve()
        arms.append(seated_arm("mean-bones variant (seated)", vdir / "fit-inputs/world", vdir / "elbow-seated.json",
                               variant_frame(vdir)))
    text, summary = tables(rows, arms)
    print(text)
    if "--write" in sys.argv:
        (HERE / "out_tables.txt").write_text(text)
        res = {"donors": rows, "arms": arms, "summary": summary}
        (HERE / "out_capitellum_axis.json").write_text(
            json.dumps(res, indent=1, sort_keys=True, default=float) + "\n")


if __name__ == "__main__":
    main()
