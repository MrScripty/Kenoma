#!/usr/bin/env python3
"""R24b: the elbow end and the distal ends of the forearm bones on all nine MULTIS in vitro donors, one rule.

    .tools/opensim-env/bin/python3 -I tools/research/r24b/elbow_wrist_ct.py <worktree root> <research-data dir> [--write]

numpy only (as R24a). The CT slabs are untrusted data (CC BY 4.0, `multis-simtk`, `schimmoeller2020`), read only as
arrays (`donors.py` says where each lies). Derived labels are cached in <research-data>/r24b-derived/.

Per donor (004-012: 4 F, 5 M, 39-65 y; `donors.meta`):

  segmentation  `boneseg.py`'s seeded watershed on intensity, the same rule at the elbow and the wrist (R24a used
                joint round 6's threshold labels at the elbow and a threshold-seed growth at the wrist; why that
                failed is in `boneseg.py`'s docstring). Each bone's surface is the boundary of its filled mask.
  shafts        between the slabs, the radius and the ulna are followed down bone round 2's every 8th slice of the
                whole-arm CT (4.8 mm apart; R24a used every 6th slice from joint round 11) from the elbow slab's most
                distal slice to the wrist slab's most proximal, at 400 HU, each to the piece nearest its last centre
                (jump under 12 mm); this names the wrist's radius and ulna and gives the bones' principal axes.
  elbow         R24a's `elbow_end_ct.measure`, unchanged: the olecranon tip and the coronoid tip beyond the radial
                head's top along the ulna's own axis, the notch's arc, the tips about the fitted flexion axis, the
                trochlear groove's least radius, the rotation proxy. Added here:
                - Doornberg's relation as far as the abstract defines it (`doornberg2006`: "the plane of the radial
                  head's articular surface" against "the coronoid's central ridge"; constructed): the plane fitted
                  (least squares) to the head's proximal rim (in each of 36 sectors about the radius's own axis, the
                  most proximal radius point lying more than 70 % of the head's radius from its axis, within the
                  proximal 8 mm), and the coronoid tip (R24a's rule) measured along the plane's distal normal (+:
                  the coronoid distal of the plane; Doornberg reads +0.8 mm, n 17);
                - the capitellum's radius: the humerus's outer surface (the outermost point per 1 mm x 4 degree bin
                  about the flexion axis) within the radial head's span along the axis and between -20 and +110
                  degrees about it (from the forearm's distal direction towards anterior; the capitellum faces the
                  radial head distally and anteriorly), fitted by a sphere, and the median distance from the axis.
  distal ends   joint round 13's rules (`../jr13/forearm_lengths.py`), as R24a applied them to Andreassen's three CT
                wrists, along the radius's own distal-shaft axis (`shaft_axis`: 1 mm sections 20-35 mm proximal of
                its most distal point): the ulnar styloid's tip beyond the head's central dome (`-central_dome`), the
                ulnar variance (dome against the sigmoid notch's distal rim, `dome_and_rim`), the radial styloid
                beyond that rim. Also the M1 lengths and their difference (R24a's `max_lengths`).
  sensitivity   the distal readings re-measured with the watershed's floor (STOP) at 150 and 250 HU and with MERGE at
                280 and 400 HU.

The atlas row is R24a's (`atlas()`: BodyParts3D, seated), measured with the same added rules.

Prints the tables; --write writes `out_elbow_wrist_ct.json` (the numbers `check_r24b.py`, standard library,
re-derives the report's from).
"""
import json
import os
import sys
from pathlib import Path

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
for sub in ("r24a", "jr13"):
    sys.path.insert(0, os.path.join(HERE, "..", sub))
import boneseg  # noqa: E402
import donors  # noqa: E402
import elbow_end_ct as r24a  # noqa: E402
import forearm_lengths as FL  # noqa: E402
from donors import ctutil  # noqa: E402

PZ = donors.PZ
SHAFT_HU = 400.0
DISTAL = np.array([-1.0, 0.0, 0.0])  # the slabs' z rises proximally
SENSITIVITY = [(150.0, boneseg.MERGE), (250.0, boneseg.MERGE), (boneseg.STOP, 280.0), (boneseg.STOP, 400.0)]


def surface(mask, off, px):
    """Boundary voxels of a mask (whole-volume voxel offset `off`) in mm, (z, y, x)."""
    b = mask & ~ctutil.erode(mask, 1)
    return (np.argwhere(b) + off) * np.array([PZ, px, px])


def sections(mask, off, px):
    """Each slice's outline at whole-volume z multiples of 8 (the shaft grid), mm."""
    out = []
    for zl in range(mask.shape[0]):
        if (zl + off[0]) % 8 == 0 and mask[zl].any():
            m = mask[zl]
            bd = np.argwhere(m & ~ctutil.erode(m, 1))
            out.append((np.c_[np.full(len(bd), zl), bd] + off) * np.array([PZ, px, px]))
    return out


def track(D, d, emask, eoff, wz_top):
    """The radius's and the ulna's outlines in bone round 2's slices between the slabs, and the radius's centre (y, x
    voxels) at the wrist slab's top."""
    vol, zs = donors.every8(D, d)
    px = donors.meta(D, d)["px"]
    prev, grid = {}, {"radius": [], "ulna": []}
    for b in ("radius", "ulna"):
        yy, xx = np.nonzero(emask[b][0])
        prev[b] = np.array([yy.mean() + eoff[1], xx.mean() + eoff[2]])
    for i in np.argsort(-zs):
        z = int(zs[i])
        if not (wz_top <= z < eoff[0]):
            continue
        sl = np.asarray(vol[i]) > SHAFT_HU
        lab, cnt = ctutil.label(sl)
        cands = []
        for k in np.nonzero(cnt > 15)[0]:
            yy, xx = np.nonzero(lab == k)
            cands.append((k, np.array([yy.mean(), xx.mean()])))
        for b in ("radius", "ulna"):
            k, c = min(cands, key=lambda kc: np.linalg.norm(kc[1] - prev[b]))
            if np.linalg.norm(c - prev[b]) * px > 12.0:
                continue
            prev[b] = c
            m = lab == k
            bd = np.argwhere(m & ~ctutil.erode(m, 1))
            grid[b].append(np.c_[np.full(len(bd), z), bd] * np.array([PZ, px, px]))
    return grid, prev["radius"]


def head_plane_coronoid(R, U, cor, a_r, rounds=5):
    """Doornberg's relation (constructed from the abstract): the coronoid tip `cor` beyond the plane of the radial
    head's proximal rim, along the plane's distal normal (mm, + distal). The rim: in each of 36 sectors about the head's
    axis, the most proximal point of the proximal 8 mm lying more than 70 % of the head's radius from the axis; the
    plane is fitted to them by least squares and its normal becomes the axis for the next round (starting from the
    radius's principal axis), so that a head tilted on its shaft is cut square. Returns (distance, the plane's tilt
    to the radius's principal axis in degrees, the rim points' rms distance from the plane)."""
    axis = a_r
    for _ in range(rounds):
        s = R @ axis
        head = R[s < s.min() + 8.0]
        c = head.mean(0)
        off = head - c
        off = off - np.outer(off @ axis, axis)
        rad = np.linalg.norm(off, axis=1)
        e1, e2 = r24a.frame(axis)
        ang = np.degrees(np.arctan2(off @ e2, off @ e1))
        big = rad > 0.7 * np.percentile(rad, 95)
        hs = head @ axis
        rim = []
        for k in range(36):
            sel = big & (ang >= -180 + 10 * k) & (ang < -170 + 10 * k)
            if sel.any():
                idx = np.flatnonzero(sel)
                rim.append(head[idx[np.argmin(hs[idx])]])
        rim = np.array(rim)
        pc = rim.mean(0)
        _, _, vt = np.linalg.svd(rim - pc)
        n = vt[2] if vt[2] @ a_r > 0 else -vt[2]
        axis = n
    rms = float(np.sqrt((((rim - pc) @ n) ** 2).mean()))
    tilt = float(np.degrees(np.arccos(abs(n @ a_r))))
    return float((cor - pc) @ n), tilt, rms


def extras(R, U, H, Raxis, Uaxis, distal_dir, lateral_hint):
    """Doornberg's relation and the capitellum, in the frame `measure` uses (re-fitted with the same functions on
    the same points, so the same axes)."""
    _, _, a_r = r24a.max_lengths(R, Raxis, distal_dir)
    rs = R @ a_r
    head_c = R[rs < rs.min() + 10.0].mean(0)
    _, _, a_u = r24a.max_lengths(U, Uaxis, distal_dir)
    us = U @ a_u
    d = r24a.unit(U[us > us.max() - 12.0].mean(0) - head_c)
    Hn = H[r24a.near(H, np.r_[U, R], 4.0)]
    _, fa, fp = r24a.flexion_axis(Hn, lateral_hint)
    if (R.mean(0) - fp) @ fa < 0:
        fa = -fa
    su = U @ d
    olec = U[int(np.argmin(su))]
    ant = r24a.unit(np.cross(fa, d))
    if (olec - head_c) @ ant > 0:
        ant = -ant
    dd = r24a.unit(d - (d @ fa) * fa)
    QU = U - fp
    ax_u = QU @ fa
    radial_u = QU - np.outer(ax_u, fa)
    rho = np.linalg.norm(radial_u, axis=1)
    theta = np.degrees(np.arctan2(radial_u @ ant, radial_u @ dd))
    ax_h = (Hn - fp) @ fa
    inside = (ax_u > ax_h.min()) & (ax_u < ax_h.max())
    r0 = float(rho[inside].min())
    cand = inside & (rho < r0 + r24a.TIP_REACH) & (theta > -175.0) & (theta < 175.0)
    cor = U[int(np.flatnonzero(cand)[np.argmax(theta[cand])])]
    dpl, tilt, rms = head_plane_coronoid(R, U, cor, a_r)
    # the capitellum
    Ho = r24a.outer(H, fa, fp)
    Q = Ho - fp
    ax = Q @ fa
    rq = Q - np.outer(ax, fa)
    th = np.degrees(np.arctan2(rq @ ant, rq @ dd))
    Rn = R[r24a.near(R, H, 4.0)]
    rax = (Rn - fp) @ fa
    sel = (ax > rax.min()) & (ax < rax.max()) & (th > -20.0) & (th < 110.0)
    cap = Ho[sel]
    centre, radius = FL.sphere_fit(cap)
    return {"coronoid_beyond_head_plane_doornberg": dpl, "head_plane_tilt_deg": tilt, "head_rim_rms_mm": rms,
            "capitellum_sphere_radius": radius, "capitellum_axis_radius_median": float(np.median(np.linalg.norm(rq[sel], axis=1))),
            "capitellum_points": int(sel.sum()), "coronoid_check": [float(v) for v in cor]}


def neck_line(U, a, near=15.0, far=25.0):
    """A point on the ulnar head's centre line: the centroid of the ulna's surface 15-25 mm proximal of its most
    distal point along `a` (the neck and the head's proximal part; constructed)."""
    s = U @ a
    tip = s.max()
    return U[(s > tip - far) & (s < tip - near)].mean(0)


def dome(U, a, within, centre=None):
    """The most distal point along `a` of the ulna's distal 15 mm lying within `within` mm of the centre line
    (joint round 13's rule when `centre` is None: the line through the centroid of that 15 mm, styloid included)."""
    s = U @ a
    head = U[s > s.max() - 15.0]
    c = head.mean(0) if centre is None else centre
    off = head - c
    off = off - np.outer(off @ a, a)
    return float((head[np.linalg.norm(off, axis=1) < within] @ a).max())


def rim(R, U, a, tip, reach=8.0):
    """Joint round 11's rim: the radius's most distal point along `a` within `reach` of the ulna's distal end."""
    su, sr = U @ a, R @ a
    cand = R[sr > tip - 15.0]
    end = U[su > tip - 25.0]
    keep = np.zeros(len(cand), bool)
    for i in range(0, len(cand), 1500):
        d2 = ((cand[i:i + 1500, None, :] - end[None, :, :]) ** 2).sum(-1)
        keep[i:i + 1500] = np.sqrt(d2.min(1)) < reach
    return float((cand[keep] @ a).max())


def distal(R, U, a_u=None, a=None):
    """The distal readings along the radius's distal-shaft axis `a` (found here unless given) and, where the ulna's
    own axis `a_u` is known, the styloid's projection along it (Martin's M1 frame for the ulna).
      jr13 rule: the head's centre line through the centroid of the ulna's distal 15 mm (`../jr13`'s
                 `central_dome`, `dome_and_rim`), as R24a read the Andreassen wrists;
      neck rule: the centre line through the centroid of the ulna 15-25 mm proximal of its tip (constructed here:
                 with a long styloid the distal 15 mm's centroid moves towards the styloid, and the jr13 rule then
                 takes the styloid for the dome; 004 is such a wrist)."""
    a = FL.shaft_axis(R, DISTAL) if a is None else a
    tipU, tipR = float((U @ a).max()), float((R @ a).max())
    c = neck_line(U, a)
    out = {"shaft_axis_vs_scanner_deg": float(np.degrees(np.arccos(abs(a @ DISTAL))))}
    for rule, cen in (("jr13", None), ("neck", c)):
        d3, d6 = dome(U, a, 3.0, cen), dome(U, a, 6.0, cen)
        rm = rim(R, U, a, d6)
        out[rule] = {"ulnar_styloid_beyond_dome": tipU - d3, "variance": d6 - rm, "radial_styloid_beyond_rim": tipR - rm}
        if a_u is not None:
            out[rule]["ulnar_styloid_beyond_dome_ulna_axis"] = float((U @ a_u).max()) - dome(
                U, a_u, 3.0, None if cen is None else neck_line(U, a_u))
    return out


def andreassen(root):
    """Andreassen's three CT wrists (`andreassen2026`, CC BY 4.0; joint round 13's loading), radius frame +z distal,
    both rules along each radius's own distal-shaft axis and along z (R24a's frame)."""
    sys.path.insert(0, os.path.join(HERE, "..", "jr11"))
    import druj_relation as jr11  # noqa: E402
    z = np.array([0.0, 0.0, 1.0])
    rows = []
    for p in (1, 2, 3):
        rv, rt = jr11.r19a.load_stl(root / "models/ct/andreassen2026", p, "Radius")
        uv, ut = jr11.r19a.load_stl(root / "models/ct/andreassen2026", p, "Ulna")
        r = jr11.densify(np.array(rv), np.array(rt), 1.0)
        u = jr11.densify(np.array(uv), np.array(ut), 1.0)
        a = FL.shaft_axis(r, z)
        rows.append({"participant": p, "shaft_axis": distal(r, u, a=a), "z": distal(r, u, a=z)})
    return rows


def donor(D, d):
    m = donors.meta(D, d)
    px = m["px"]
    der = os.path.join(D, "r24b-derived")
    os.makedirs(der, exist_ok=True)
    em, eoff, ejoined, _ = donors.elbow_bones(D, d, der)
    wvol, wz = donors.slab(D, d, "wrist")
    grid, rad_yx = track(D, d, em, eoff, int(wz[-1]))
    wm, woff, wjoined = donors.wrist_bones(D, d, der, rad_yx)
    R = np.concatenate([surface(em["radius"], eoff, px), surface(wm["radius"], woff, px)])
    U = np.concatenate([surface(em["ulna"], eoff, px), surface(wm["ulna"], woff, px)])
    H = surface(em["humerus"], eoff, px)
    Rg = np.concatenate(sections(em["radius"], eoff, px) + grid["radius"] + sections(wm["radius"], woff, px))
    Ug = np.concatenate(sections(em["ulna"], eoff, px) + grid["ulna"] + sections(wm["ulna"], woff, px))
    res = r24a.measure(f"MULTIS {d}", R, U, H, Rg, Ug, DISTAL, r24a.ANT_IMAGE, np.array([0, 0, 1.0]))
    res.update(extras(R, U, H, Rg, Ug, DISTAL, np.array([0, 0, 1.0])))
    res.update({"donor": d, "sex": m["sex"], "age": m["age"], "height_cm": m["height_cm"], "mass_kg": m["mass_kg"],
                "meta": m["text"], "px_mm": px, "regions_joined": {"elbow": ejoined, "wrist": wjoined},
                "shaft_sections": {b: len(grid[b]) for b in grid}})
    _, _, a_u = r24a.max_lengths(U, Ug, DISTAL)
    res["distal"] = distal(R, U, a_u)
    sens = {}
    for stop, mh in SENSITIVITY:
        wm2, woff2, _ = donors.wrist_bones(D, d, der, rad_yx, merge_hu=mh, stop=stop)
        R2 = np.concatenate([surface(em["radius"], eoff, px), surface(wm2["radius"], woff2, px)])
        U2 = np.concatenate([surface(em["ulna"], eoff, px), surface(wm2["ulna"], woff2, px)])
        sens[f"stop{int(stop)}_merge{int(mh)}"] = distal(R2, U2, a_u)
    res["distal_sensitivity"] = sens
    # R24a's own elbow labels for 005-007, measured the same way, so the change of segmentation is seen
    if d in donors.OLD:
        jm, joff = donors.jr6_labels(D, d)
        Rj = np.concatenate([surface(jm["radius"], joff, px), surface(wm["radius"], woff, px)])
        Uj = np.concatenate([surface(jm["ulna"], joff, px), surface(wm["ulna"], woff, px)])
        Hj = surface(jm["humerus"], joff, px)
        rj = r24a.measure(f"MULTIS {d} (jr6 labels)", Rj, Uj, Hj, Rg, Ug, DISTAL, r24a.ANT_IMAGE, np.array([0, 0, 1.0]))
        res["with_jr6_elbow_labels"] = {k: rj[k] for k in ("olecranon_beyond_head_top_on_ulna_axis",
                                                            "coronoid_beyond_head_top_on_ulna_axis", "notch_arc_deg",
                                                            "trochlear_groove_radius")}
    return res


def atlas_row(root):
    res = r24a.atlas(root)
    A = root / r24a.jr9.ATLAS
    hum = 1e3 * r24a.jr9.load_obj(A / "FJ3368.obj", 0.5e-3)
    rad = 1e3 * r24a.jr9.load_obj(A / "FJ3349.obj", 0.5e-3)
    uln = 1e3 * r24a.jr9.load_obj(A / "FJ3391.obj", 0.5e-3)
    seat = json.loads((root / "models/arm/elbow-seated.json").read_text())["seating"]
    rot = np.array(seat["ulna"]["rotation"])
    tr = 1e3 * np.array(seat["ulna"]["translation"])
    slide = 1e3 * np.array(seat["radius_slide"])
    U = uln @ rot.T + tr
    R = rad @ rot.T + tr + slide
    distal_dir = -r24a.unit(np.array(seat["forearm_axis"]))
    res.update(extras(R, U, hum, R, U, distal_dir, np.array([0, 0, 1.0])))
    _, _, a_u = r24a.max_lengths(U, U, distal_dir)
    res["distal"] = distal(R, U, a_u, a=FL.shaft_axis(R, distal_dir))
    res["distal_forearm_axis"] = distal(R, U, a=distal_dir)
    return res


def main():
    root = Path(sys.argv[1]).resolve()
    D = sys.argv[2]
    rows = [donor(D, d) for d in donors.DONORS]
    rows.append(atlas_row(root))
    andre = andreassen(root)
    keys = ["olecranon_beyond_head_top_on_ulna_axis", "coronoid_beyond_head_top_on_ulna_axis",
            "coronoid_beyond_head_plane_doornberg", "head_plane_tilt_deg", "notch_arc_deg", "notch_tip_to_tip_mm",
            "olecranon_tip_from_flexion_axis", "olecranon_tip_angle_deg", "coronoid_tip_from_flexion_axis",
            "coronoid_tip_angle_deg", "flexion_axis_to_forearm_axis_deg", "trochlear_groove_radius",
            "capitellum_sphere_radius", "capitellum_axis_radius_median", "flexion_axis_rms_mm", "rotation_proxy_deg",
            "radius_m1_extent", "ulna_m1_extent"]
    print("arm | meta | " + " | ".join(keys))
    for r in rows:
        print(f"{r['name']} | {r['meta']} | " + " | ".join(f"{r[k]:.2f}" for k in keys))
    print("\ndistal ends along the radius's distal-shaft axis, jr13 rule / neck rule: ulnar styloid beyond dome | "
          "variance | radial styloid beyond rim | ulnar styloid beyond dome along the ulna's own axis")

    def line(dd):
        return " || ".join(f"{dd[k]['ulnar_styloid_beyond_dome']:.2f} | {dd[k]['variance']:+.2f} | "
                           f"{dd[k]['radial_styloid_beyond_rim']:.2f} | "
                           f"{dd[k].get('ulnar_styloid_beyond_dome_ulna_axis', float('nan')):.2f}" for k in ("jr13", "neck"))
    for r in rows:
        print(f"{r['name']} | {line(r['distal'])}")
        for k, s2 in r.get("distal_sensitivity", {}).items():
            print(f"    {k}: {line(s2)}")
    print(f"atlas along the seated forearm axis | {line(rows[-1]['distal_forearm_axis'])}")
    for a in andre:
        print(f"Andreassen {a['participant']}, own distal-shaft axis | {line(a['shaft_axis'])}")
        print(f"Andreassen {a['participant']}, radius frame z | {line(a['z'])}")
    for r in rows[:-1]:
        print(f"{r['name']}: regions joined {r['regions_joined']}, shaft sections {r['shaft_sections']}, "
              f"capitellum points {r['capitellum_points']}, head rim rms {r['head_rim_rms_mm']:.2f} mm"
              + (f", with jr6 labels {r['with_jr6_elbow_labels']}" if "with_jr6_elbow_labels" in r else ""))
    if "--write" in sys.argv:
        with open(os.path.join(HERE, "out_elbow_wrist_ct.json"), "w") as fh:
            json.dump({"note": "written by elbow_wrist_ct.py; mm and degrees", "arms": rows, "andreassen": andre}, fh, indent=1,
                      sort_keys=True, default=float)
            fh.write("\n")


if __name__ == "__main__":
    main()
