"""The digit joint table for hand stage H2, from Andreassen 2026's static CT (standard library only).

    python3 -I tools/research/hand2/digit_joints.py            # check models/ct/andreassen2026/digit_joints_h2.json
    python3 -I tools/research/hand2/digit_joints.py --write    # rewrite it

Reads the CC BY 4.0 meshes (local/research-data/andreassen2026/, fetched by r19a_fetch.py; every file
sha256-checked by tools/research/r19a/r19a_lib.py) and measures every joint with the methods of R22c (tools/research/r22c/
r22c_ct_hand.py, whose functions are imported unchanged: two-sphere axes of the PIP, DIP, thumb MCP and IP
heads, a sphere over the finger metacarpal heads, principal axes of the bones).

What the table holds, per participant (with each hand's sex and age) and as the mean of the three hands with
the sexes weighted equally (the model's default; owner's data policy and the owner's rule of 2026-11-29), each in the frame of one bone so that the builder can lay the digit out straight on the atlas:

  Bone frame (e1, e2, e3): e1 the bone's long axis (principal axis of least inertia, pointed distal), e2 the
  volar direction made perpendicular to e1, e3 = e1 x e2 (radial for the fingers of a right hand). The volar
  direction of a finger metacarpal is the participant's +y (R22c: the MCP flexion axis is perpendicular to
  the metacarpal's sagittal plane); that of a bone with a bicondylar head (the phalanges before the PIP, DIP
  and thumb IP, and the thumb metacarpal) is its head's, perpendicular to the condyles' spread (R22c's
  two_sphere_head), so that the axes' tilts in the table are those R22c reports; a distal phalanx takes the
  head's before it. The fingers of a flat hand lie turned about their long axes by up to about 20 degrees
  against the participant's +y (the arch of the hand), so +y is not a phalanx's own volar direction.
  Origin: the joint centre at the bone's proximal end (the MCP centre for a proximal phalanx, the PIP axis'
  midpoint for a middle phalanx, ...); for a metacarpal its base, the proximal end along e1.

  finger metacarpal:  base -> MCP centre (sphere over the head); the head's radius; length (R22c len.mc)
  proximal phalanx:   MCP centre -> PIP centre; the PIP flexion axis (+ is flexion); centroid
  middle phalanx:     PIP centre -> DIP centre; the DIP axis; centroid
  distal phalanx:     DIP centre -> tip (the farthest vertex along e1); centroid
  thumb metacarpal:   base -> MCP centre and the MCP axis (two-sphere); the saddle's CMC axes as R22c measures
                      them (FE: along the trapezium's concave direction through its convex arc's centre; AA:
                      along the metacarpal's concave direction through its convex arc's centre); centroid
  thumb phalanges:    MCP centre -> IP centre and the IP axis; IP centre -> tip; centroids
  every hand bone:    volume (the 8 carpals, 5 metacarpals, 14 phalanges), for the mass split

With the phalanges straight (each frame equal to the metacarpal's) these give the model's zero pose: R22c
section 7, "phalanges straight along the CT axes". The mean of a direction is the normalised weighted mean of
the three unit vectors (P2, the man, 0.5; P1 and P3 0.25 each). Lengths are millimetres; nothing is scaled here (the builder scales by the third metacarpal).
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
DATA = os.path.join(ROOT, "models", "ct", "andreassen2026")
OUT = os.path.join(DATA, "digit_joints_h2.json")
sys.path.insert(0, os.path.join(HERE, "..", "r22c"))
import r22c_ct_hand as C  # noqa: E402
import r22c_lib as H  # noqa: E402

FINGERS = {2: "index", 3: "middle", 4: "ring", 5: "little"}
# Crisco et al. 2015 (crisco2015, full; Results paragraphs 2-3; 44 subjects, 20 M, 24 F, 18-75 y): the mean
# kinematic axes of the first metacarpal on the trapezium in the trapezial frame (+x volar, +y proximal, +z
# radial, origin the saddle's inflection point). FE: 63 deg radial of the dorsal (-x) axis in the X-Z plane,
# elevated 21 deg proximally, crossing the X-Y plane 3.1 mm proximal and 2.1 mm dorsal of the origin. AA: 4 deg
# ulnar of the volar (+x) axis, elevated 25 deg distally, crossing the Y-Z plane 9.2 mm distal and 0.6 mm
# ulnar. Unit vectors from those azimuths and elevations (computed here); mm as printed.
def _azel(x_sign, z_sign, az_deg, el_y):
    a, e = math.radians(az_deg), math.radians(abs(el_y))
    return [x_sign * math.cos(e) * math.cos(a), math.copysign(math.sin(e), el_y), z_sign * math.cos(e) * math.sin(a)]


CRISCO = {
    "fe_dir": _azel(-1.0, +1.0, 63.0, +21.0),  # from -x (dorsal) towards +z (radial); elevated towards +y
    "fe_point": [-2.1, 3.1, 0.0],
    "aa_dir": _azel(+1.0, -1.0, 4.0, -25.0),   # from +x (volar) towards -z (ulnar); elevated towards -y
    "aa_point": [0.0, -9.2, -0.6],
}
CARPALS = ["Scaphoid", "Lunate", "Triquetrum", "Pisiform", "Trapezium", "Trapezoid", "Capitate", "Hamate"]


def frame(L, vref):
    e1 = H.unit(L)
    e2 = H.unit(C.perp(vref, e1))
    e3 = H.cross(e1, e2)
    return e1, e2, e3


def local(F, v):
    return [H.dot(v, e) for e in F]


def r4(v):
    return [round(x, 4) for x in v]


def finger_rows(p):
    fr = C.fingers(DATA, p)
    out = {}
    for d, name in FINGERS.items():
        r = fr[d]
        mc, pp, mp, dp = r["bones"]
        mh, pip, dip, tip = r["mcp"], r["pip"], r["dip"], r["tip"]
        Fmc = frame(mc["L"], C.Y)
        # a phalanx's volar direction is its head's (R22c two_sphere_head: across the condyles' spread), so that
        # the axes' tilts in the table are R22c's; the distal phalanx, with no condyles, takes the DIP head's
        Fpp, Fmp, Fdp = frame(pp["L"], pip["V"]), frame(mp["L"], dip["V"]), frame(dp["L"], dip["V"])
        base = r["mc_base"]
        out[name] = {
            "metacarpal": {
                "base_to_mcp": local(Fmc, H.sub(mh["centre"], base)),
                "mcp_radius": mh["r"],
                "length": H.norm(H.sub(mh["centre"], base)),
                # R22c's bony floors of a moment arm: the head's farthest reach volar and dorsal of the joint
                "floors": {"mcp_volar": mh["volar"], "mcp_dorsal": mh["dorsal"], "pip_volar": pip["volar"],
                           "pip_dorsal": pip["dorsal"], "dip_volar": dip["volar"], "dip_dorsal": dip["dorsal"]},
            },
            "proximal": {
                "to_next": local(Fpp, H.sub(pip["centre"], mh["centre"])),
                "next_axis": local(Fpp, pip["A"]),
                "centroid": local(Fpp, H.sub(pp["c"], mh["centre"])),
            },
            "middle": {
                "to_next": local(Fmp, H.sub(dip["centre"], pip["centre"])),
                "next_axis": local(Fmp, dip["A"]),
                "centroid": local(Fmp, H.sub(mp["c"], pip["centre"])),
            },
            "distal": {
                "to_next": local(Fdp, H.sub(tip, dip["centre"])),
                "centroid": local(Fdp, H.sub(dp["c"], dip["centre"])),
            },
        }
    return out


def thumb_row(p):
    th = C.thumb(DATA, p)
    mc1, pp1, dp1 = th["mc1"], th["pp1"], th["dp1"]
    mcp, ip = th["mcp"], th["ip"]
    vref = th["vref"]
    Fmc, Fpp, Fdp = frame(mc1["L"], mcp["V"]), frame(pp1["L"], ip["V"]), frame(dp1["L"], ip["V"])
    base = H.add(mc1["c"], H.scale(mc1["L"], mc1["hmin"]))
    st, sm = C.saddle(th["tz_patch"]), C.saddle(th["mc_patch"])
    (ka, da), (kb, db) = st["k"]
    (ma, mda), (mb, mdb) = sm["k"]
    if not (ka < 0 < kb and ma < 0):
        raise SystemExit(f"participant {p}: the thumb's saddle is not a saddle")
    fe_dir, fe_pt = db, H.add(st["c"], H.scale(st["n"], 1.0 / ka))
    aa_dir, aa_pt = mdb, H.add(sm["c"], H.scale(sm["n"], 1.0 / ma))
    # The saddle's origin: the centroid of the trapezium's facing patch (judgement: Crisco's origin is the
    # inflection point of the saddle, which the patch's centroid stands for).
    origin = st["c"]
    # Crisco 2015's trapezial frame (full, Methods; from the articular surface's principal directions of
    # curvature, Halilaj 2013): +x volar, +y proximal, +z radial, the X-Z plane the articular plane. Halilaj
    # 2013 (full): Z = the trapezium's ulnar-radial curvature direction, about which flexion-extension turns,
    # Y = Z x k (distal to proximal), X = Y x Z (dorsal to volar); the ISB (wu-isb-upper-limb-2005, after
    # Cooney 1981): X perpendicular to the trapezium's central ridge, Z nearly parallel to it. The ridge runs
    # along the saddle's concave direction (db: a pass between two crests), and the FE axis lies along it
    # through the convex arc's centre, inside the trapezium, as crisco2015 places it. Here: y against the
    # trapezium patch's outward normal, z along the concave direction, x = y z turned volar (towards the
    # participant's +y, the tubercle's side), z = x y. Hand H2e: before, x was laid along the concave
    # direction, which turned the frame 90 deg about y and put crisco2015's FE axis where its AA axis lies.
    yc = H.unit(H.scale(st["n"], -1.0))
    zc = H.unit(C.perp(db, yc))
    xc = H.cross(yc, zc)
    if H.dot(xc, C.Y) < 0:
        xc, zc = H.scale(xc, -1.0), H.scale(zc, -1.0)

    def to_world(v):
        return H.add(H.add(H.scale(xc, v[0]), H.scale(yc, v[1])), H.scale(zc, v[2]))

    k_fe_dir, k_fe_pt = to_world(CRISCO["fe_dir"]), H.add(origin, to_world(CRISCO["fe_point"]))
    k_aa_dir, k_aa_pt = to_world(CRISCO["aa_dir"]), H.add(origin, to_world(CRISCO["aa_point"]))
    tip = mcp["centre"]

    def oriented(d, pt, want):
        # + turns the metacarpal's head along `want`
        return d if H.dot(H.cross(d, H.sub(tip, pt)), want) >= 0 else H.scale(d, -1.0)

    # FE: + is flexion, the head moving towards the trapezium's +x (volar; the ISB's flexion, positive about
    # +Z); AA: + is abduction, the head moving towards the trapezium's +z (palmar abduction: the trapezium's
    # radial side faces the hand's palmar side, and the thumb leaves the palm). Hand H2e: before, they were
    # oriented by the participant's +y and the way away from the index's metacarpal. The saddle's axes are
    # oriented the same way, for comparison.
    k_fe_dir, k_aa_dir = oriented(k_fe_dir, k_fe_pt, xc), oriented(k_aa_dir, k_aa_pt, zc)
    fe_dir, aa_dir = oriented(fe_dir, fe_pt, xc), oriented(aa_dir, aa_pt, zc)
    w = H.unit(H.cross(k_fe_dir, k_aa_dir))
    mc2 = th["mc2"]
    F2 = frame(mc2["L"], C.Y)
    base2 = H.add(mc2["c"], H.scale(mc2["L"], mc2["hmin"]))
    return {
        "metacarpal": {
            "base_to_mcp": local(Fmc, H.sub(mcp["centre"], base)),
            "mcp_axis": local(Fmc, mcp["A"]),
            # the head's volar direction, turned about the long axis from the reference direction (+y plus the
            # way to the second metacarpal, made perpendicular to the long axis; R22c), in degrees: what the
            # builder applies to the atlas's reference direction to find the head's
            "head_volar_turn_deg": H.signed_angle(C.perp(vref, mc1["L"]), mcp["V"], mc1["L"]),
            "floors": {"mcp_volar": mcp["volar"], "mcp_dorsal": mcp["dorsal"], "ip_volar": ip["volar"],
                       "ip_dorsal": ip["dorsal"]},
            "cmc_fe_axis": local(Fmc, k_fe_dir),
            "cmc_fe_point": local(Fmc, H.sub(k_fe_pt, base)),
            "cmc_aa_axis": local(Fmc, k_aa_dir),
            "cmc_aa_point": local(Fmc, H.sub(k_aa_pt, base)),
            "cmc_axes_angle_deg": H.angle_deg(k_fe_dir, k_aa_dir),
            "cmc_axes_distance": abs(H.dot(H.sub(k_aa_pt, k_fe_pt), w)),
            # hand H2c: the trapezial frame itself (+x volar, +y proximal, +z radial), in which the thumb's
            # anatomical zero is set: the ISB's (wu-isb-upper-limb-2005) first-CMC neutral, the metacarpal's frame aligned
            # with the trapezium's
            "trapezium_x_axis": local(Fmc, xc),
            "trapezium_y_axis": local(Fmc, yc),
            "trapezium_z_axis": local(Fmc, zc),
            # hand H2c: what is fixed in the trapezium (its frame and the CMC's FE axis), also in the second
            # metacarpal's frame (a finger metacarpal's: e1 its long axis, e2 the participant's +y made
            # perpendicular; origin its base), so that the builder can lay them on the hand rather than on the
            # first metacarpal, whose posture in the atlas differs from the CT's
            "in_second": {
                "fe_axis": local(F2, k_fe_dir),
                "fe_point": local(F2, H.sub(k_fe_pt, base2)),
                # hand H2e: crisco2015's AA axis as that paper gives it, a line in the trapezial frame, so
                # where it lies with the metacarpal at the CMC's neutral (the metacarpal's frame aligned with
                # the trapezium's); the builder lays it there rather than through this scan's first metacarpal
                "aa_axis_at_neutral": local(F2, k_aa_dir),
                "aa_point_at_neutral": local(F2, H.sub(k_aa_pt, base2)),
                "trapezium_x_axis": local(F2, xc),
                "trapezium_y_axis": local(F2, yc),
                "trapezium_z_axis": local(F2, zc),
                "first_long_axis": local(F2, mc1["L"]),
            },
            "saddle_origin": local(Fmc, H.sub(origin, base)),
            "saddle_fe_axis": local(Fmc, fe_dir),
            "saddle_fe_point": local(Fmc, H.sub(fe_pt, base)),
            "saddle_aa_axis": local(Fmc, aa_dir),
            "saddle_aa_point": local(Fmc, H.sub(aa_pt, base)),
            "centroid": local(Fmc, H.sub(mc1["c"], base)),
            "length": H.norm(H.sub(mcp["centre"], base)),
        },
        "proximal": {
            "to_next": local(Fpp, H.sub(ip["centre"], mcp["centre"])),
            "next_axis": local(Fpp, ip["A"]),
            "centroid": local(Fpp, H.sub(pp1["c"], mcp["centre"])),
        },
        "distal": {
            "to_next": local(Fdp, H.sub(th["tip"], ip["centre"])),
            "centroid": local(Fdp, H.sub(dp1["c"], ip["centre"])),
        },
    }


def volumes(p):
    out = {}
    for b in CARPALS:
        out[b] = C.bone(DATA, p, b, [0.0, 0.0, 0.0])["vol"]
    for bones in H.DIGIT_BONES.values():
        for b in bones:
            out[b] = C.bone(DATA, p, b, [0.0, 0.0, 0.0])["vol"]
    return out


def sex_weights(participants):
    """Each hand's weight in the default, the sexes weighted equally whatever their n (the owner's rule of
    2026-11-29): 1 / (2 n_sex) each, or 1 / n when only one sex is present. With andreassen2026data's three
    hands (P1 F, P2 M, P3 F): P2 0.5, P1 and P3 0.25 each (as tools/research/h2i/h2i_cmc_axes.py)."""
    sexes = [C.H.PARTICIPANTS[p]["sex"] for p in participants]
    if len(set(sexes)) == 1:
        return [1.0 / len(sexes)] * len(sexes)
    return [1.0 / (len(set(sexes)) * sexes.count(x)) for x in sexes]


def mean_of(values, w):
    """Weighted mean (weights w, summing to 1) of a nested structure of numbers and 3-vectors; directions
    (keys ending 'axis') renormalised."""
    first = values[0]
    if isinstance(first, dict):
        return {k: (mean_axis([v[k] for v in values], w) if k.endswith("axis") else mean_of([v[k] for v in values], w))
                for k in first}
    if isinstance(first, list):
        return [sum(wi * v[i] for wi, v in zip(w, values)) for i in range(len(first))]
    return sum(wi * v for wi, v in zip(w, values))


def mean_axis(vs, w):
    # orient each like the first (the scripts orient + as flexion already; this guards the saddle's axes)
    ref = vs[0]
    vs = [v if H.dot(v, ref) >= 0 else H.scale(v, -1) for v in vs]
    return H.unit([sum(wi * v[i] for wi, v in zip(w, vs)) for i in range(3)])


def rounded(x):
    if isinstance(x, dict):
        return {k: rounded(v) for k, v in x.items()}
    if isinstance(x, list):
        return r4(x)
    return round(x, 4)


def build():
    per = {}
    for p in "123":
        per[p] = {"fingers": finger_rows(p), "thumb": thumb_row(p), "volume_mm3": volumes(p)}
    # Hand H2j: the sexes weighted equally (owner, 2026-11-29); until H2j the plain mean of the three hands.
    w = sex_weights("123")
    mean = {
        "fingers": {name: mean_of([per[p]["fingers"][name] for p in "123"], w) for name in FINGERS.values()},
        "thumb": mean_of([per[p]["thumb"] for p in "123"], w),
        "volume_mm3": mean_of([per[p]["volume_mm3"] for p in "123"], w),
    }
    return {
        "schema_version": "1.0",
        "generated_by": "tools/research/hand2/digit_joints.py",
        "report": "docs/plans/accurate-arm-baseline/reports/hand-h2-build.md (method: r22c-hand-h2.md section 1.1)",
        "source_id": "andreassen2026data",
        "licence": "Derived from CC BY 4.0 data: Andreassen TE, Trentadue TP, Thoreson AR, An KN, Kakar S, Zhao KD. "
                   "Rapid Personalized Computational Modeling of the Wrist - Data. Zenodo, 2026, DOI "
                   "10.5281/zenodo.18166549. Measured here (joint centres, axes, lengths, volumes).",
        "units": "mm, mm^3; each vector in the frame of the bone it is listed under (see the script's docstring)",
        "frame": "e1 the bone's long axis (distal), e2 volar perpendicular to e1, e3 = e1 x e2 (radial for the "
                 "fingers of a right hand); positive about a joint axis is flexion",
        "participants": {p: {"sex": C.H.PARTICIPANTS[p]["sex"], "age_y": C.H.PARTICIPANTS[p]["age"],
                             "side": "right", "method": "static CT, hand flat (andreassen2026data)"}
                         for p in "123"},
        "default": "mean of the three hands (n = 3: 2 F, 1 M, 29-39 y), the sexes weighted equally (the owner's "
                   "rule of 2026-11-29: P2 0.5, P1 and P3 0.25 each; until hand H2j the plain mean); a direction is "
                   "the normalised weighted mean of the unit vectors",
        "weights": {p: wi for p, wi in zip("123", w)},
        "mean": rounded(mean),
        "per_participant": rounded(per),
    }


def main(argv):
    text = json.dumps(build(), indent=1) + "\n"
    if "--write" in argv:
        with open(OUT, "w") as fh:
            fh.write(text)
        print(f"wrote {OUT}")
        return 0
    with open(OUT) as fh:
        same = fh.read() == text
    print("digit_joints_h2.json matches" if same else "digit_joints_h2.json DIFFERS; rerun with --write")
    return 0 if same else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
