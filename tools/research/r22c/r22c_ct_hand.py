"""R22c section 1: the finger and thumb joints measured on Andreassen 2026's static CT (three right hands).

Usage (repository root; standard library only):
    python3 -I tools/research/r19a/r19a_fetch.py local/research-data/andreassen2026      # once
    python3 -I tools/research/r22c/r22c_ct_hand.py local/research-data/andreassen2026 [--emit]

Every value the report marks "CT, computed here" is printed under a name. With --emit the printed strings are
frozen into r22c_expected_ct.py; every later run compares against that file, prints ok or MISMATCH per value,
and exits 1 if anything differs. About 40 s.

Methods (report section 1.1 says the same in words):
  * Bone frame: L = principal axis of least inertia of the closed mesh, pointed away from the bone before it.
  * Head of a phalanx (PIP, DIP, thumb MCP and IP): the vertices within 6 mm of the distal end; their widest
    direction across L is the side-to-side direction U. The articular faces (normal . L > -0.2 and
    normal . V > -0.2, V the volar direction) are split into the two condyles (|(x - c) . U| > 0.7 mm) and a
    sphere is fitted to each by least squares. The flexion axis is the line through the two sphere centres
    (the two-sphere method); the joint's radius is the mean of the two radii.
  * Head of a finger metacarpal: one sphere over the vertices within 8 mm of the distal end whose normals face
    distal (normal . L > 0); its centre is the MCP centre. The sagittal profile (|u| < 1.5 mm) is fitted by
    circles in three sectors of the outward normal: distal (n . L > 0.7), distal-volar (0.3 < n . V < 0.8 and
    n . L > 0.2) and volar (n . V > 0.8), to show the cam.
  * Base of a phalanx: sphere fitted to its proximal articular face (normal . L < -0.6, within 4 mm of the
    proximal end); its distance from the joint centre of the bone before it measures how well the centre fits.
  * Volar and dorsal reach: the farthest vertex of the head in +V and -V within 1.5 mm of the axis along L;
    the bony floor of a flexor's or extensor's moment arm at that joint.
  * Thumb CMC: the trapezium's distal facet and the first metacarpal's base facet are the vertices of each
    within 2.5 mm of the other mesh. A quadric z = a x^2 + b xy + c y^2 + dx + ey + f is fitted to each in the
    frame of the patch's mean normal; its principal curvatures give the saddle's two arcs and their centres.
  * Kinematics: the 4DCT transforms of the first and second metacarpals relative to the trapezium, trapezoid and
    capitate (participants 2 and 3), as finite helical axes (Spoor & Veldpaus; r19a_lib.helical).
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import r22c_lib as H  # noqa: E402

L = H.L
Y = [0.0, 1.0, 0.0]
RADIAL = [-1.0, 0.0, 0.0]  # right hands in the radius frame: +x ulnar

OUT = {}
ORDER = []


def rec(name, value, fmt="{:.2f}"):
    s = fmt.format(value) if not isinstance(value, str) else value
    OUT[name] = s
    ORDER.append(name)
    return value


def perp(v, n):
    return H.sub(v, H.scale(n, H.dot(v, n)))


def bone(data_dir, p, b, prev_c):
    V, F, N = H.mesh(data_dir, p, b)
    axes, ext, vol, c = H.principal(V, F)
    Lx = axes[0]
    if H.dot(Lx, H.sub(c, prev_c)) < 0:
        Lx = H.scale(Lx, -1)
    h = [H.dot(H.sub(v, c), Lx) for v in V]
    return {"V": V, "F": F, "N": N, "L": Lx, "c": c, "vol": vol, "h": h, "hmax": max(h), "hmin": min(h),
            "name": b}


def spread_axis(P, Lx):
    c0 = [H.mean([x[i] for x in P]) for i in range(3)]
    S = [[0.0] * 3 for _ in range(3)]
    for x in P:
        w = perp(H.sub(x, c0), Lx)
        for i in range(3):
            for j in range(3):
                S[i][j] += w[i] * w[j]
    vals, vecs = L.jacobi(S)
    return H.unit(vecs[max(range(3), key=lambda k: vals[k])])


def two_sphere_head(B, vref, depth=6.0):
    """Flexion axis of a bicondylar head. Returns dict with the axis A (oriented L x V: + is flexion)."""
    V, N, Lx, c, h, hm = B["V"], B["N"], B["L"], B["c"], B["h"], B["hmax"]
    reg = [(v, n) for v, hh, n in zip(V, h, N) if hh > hm - depth]
    P = [v for v, n in reg if H.dot(n, Lx) > 0]
    U = spread_axis(P, Lx)
    Vv = H.unit(H.cross(Lx, U))
    if H.dot(Vv, vref) < 0:
        Vv = H.scale(Vv, -1)
    U = H.cross(Vv, Lx)
    ch = [H.mean([x[i] for x in P]) for i in range(3)]
    art = [v for v, n in reg if H.dot(n, Lx) > -0.2 and H.dot(n, Vv) > -0.2]
    s1 = [v for v in art if H.dot(H.sub(v, ch), U) > 0.7]
    s2 = [v for v in art if H.dot(H.sub(v, ch), U) < -0.7]
    c1, r1, e1 = H.fit_sphere(s1)
    c2, r2, e2 = H.fit_sphere(s2)
    A = H.unit(H.sub(c1, c2))
    if H.dot(A, H.cross(Lx, Vv)) < 0:
        A = H.scale(A, -1)
    mid = H.scale(H.add(c1, c2), 0.5)
    # reach of the head volar and dorsal of the axis, near the axis' plane
    near = [v for v in V if abs(H.dot(H.sub(v, mid), Lx)) < 1.5]
    Vf = H.unit(perp(Vv, A))
    volar = max(H.dot(H.sub(v, mid), Vf) for v in near)
    dorsal = max(-H.dot(H.sub(v, mid), Vf) for v in near)
    return {"A": A, "centre": mid, "r": 0.5 * (r1 + r2), "rms": max(e1, e2), "sep": H.norm(H.sub(c1, c2)),
            "V": Vv, "U": U, "volar": volar, "dorsal": dorsal,
            "from_end": hm - H.dot(H.sub(mid, c), Lx), "volar_offset": H.dot(H.sub(mid, c), Vv)}


def mc_head(B, vref):
    V, N, Lx, c, h, hm = B["V"], B["N"], B["L"], B["c"], B["h"], B["hmax"]
    P = [v for v, hh, n in zip(V, h, N) if hh > hm - 8.0 and H.dot(n, Lx) > 0]
    cs, rs, es = H.fit_sphere(P)
    Vv = H.unit(perp(vref, Lx))
    U = H.cross(Vv, Lx)
    out = {"centre": cs, "r": rs, "rms": es, "V": Vv, "U": U, "A": H.unit(H.cross(Lx, Vv))}
    # sagittal profile sectors
    reg = [(v, n) for v, hh, n in zip(V, h, N) if hh > hm - 14.0 and abs(H.dot(H.sub(v, cs), U)) < 1.5]
    sectors = {
        "distal": lambda n: H.dot(n, Lx) > 0.7,
        "volar": lambda n: H.dot(n, Vv) > 0.8,
    }
    for k, f in sectors.items():
        pts = [(H.dot(H.sub(v, cs), Lx), H.dot(H.sub(v, cs), Vv)) for v, n in reg if f(n)]
        if len(pts) >= 6:
            cc, rr, ee = H.fit_circle_2d(pts)
            out["prof_" + k] = (rr, ee, cc, len(pts))
    near = [v for v in V if abs(H.dot(H.sub(v, cs), Lx)) < 1.5]
    out["volar"] = max(H.dot(H.sub(v, cs), Vv) for v in near)
    out["dorsal"] = max(-H.dot(H.sub(v, cs), Vv) for v in near)
    out["from_end"] = hm - H.dot(H.sub(cs, c), Lx)
    out["volar_offset"] = H.dot(H.sub(cs, c), Vv)
    return out


def base_face(B):
    """The proximal articular face of a phalanx: within 3 mm of its proximal end, facing proximal."""
    V, N, Lx, h, hmin = B["V"], B["N"], B["L"], B["h"], B["hmin"]
    return [v for v, hh, n in zip(V, h, N) if hh < hmin + 3.0 and H.dot(n, Lx) < -0.8]


def concentric(P, centre, axis=None):
    """Mean and SD of the distances of P from a centre (axis None) or from an axis line through it: how well a
    phalanx's base sits round the joint centre or axis that the bone before it defines."""
    d = []
    for x in P:
        w = H.sub(x, centre)
        if axis is not None:
            w = perp(w, axis)
        d.append(H.norm(w))
    return H.mean(d), H.sd(d)


def tip_point(B):
    i = max(range(len(B["V"])), key=lambda k: B["h"][k])
    return B["V"][i]


def flexion_angle(L1, L2, A):
    return H.signed_angle(L1, L2, A)


def coupling(A, Lx, Vv, radial):
    """Per degree of flexion about A: deviation of the distal bone towards the radial side, and axial turn
    about +L (positive turns the volar face towards A's side, i.e. towards radial: supination of a right digit).
    Returned as angles of the axis: deviation tilt (deg) and twist tilt (deg)."""
    d = H.cross(A, Lx)  # tip motion direction per unit flexion
    R = H.unit(perp(perp(radial, Lx), Vv))
    dev = math.degrees(math.atan2(H.dot(d, R), H.dot(d, Vv)))
    twist = math.degrees(math.asin(max(-1.0, min(1.0, H.dot(A, Lx)))))
    return dev, twist


def fingers(data_dir, p):
    cap = bone(data_dir, p, "Capitate", [0, 0, 0])
    res = {}
    for d in (2, 3, 4, 5):
        mc, pp, mp, dp = [None] * 4
        prev = cap["c"]
        Bs = []
        for b in H.DIGIT_BONES[d]:
            B = bone(data_dir, p, b, prev)
            prev = B["c"]
            Bs.append(B)
        mc, pp, mp, dp = Bs
        mh = mc_head(mc, Y)
        pip = two_sphere_head(pp, Y)
        dip = two_sphere_head(mp, Y)
        tip = tip_point(dp)
        res[d] = {"bones": Bs, "mcp": mh, "pip": pip, "dip": dip, "tip": tip}
        # how the bases sit on the joint centres (distance mean and SD; the mean less the head's radius is the
        # gap left for the two cartilage layers)
        res[d]["pp_base"] = concentric(base_face(pp), mh["centre"])
        res[d]["mp_base"] = concentric(base_face(mp), pip["centre"], pip["A"])
        res[d]["dp_base"] = concentric(base_face(dp), dip["centre"], dip["A"])
        # proximal end of the metacarpal (its base) along its axis
        mc_base = H.add(mc["c"], H.scale(mc["L"], mc["hmin"]))
        res[d]["mc_base"] = mc_base
    return res


def thumb(data_dir, p):
    cap = bone(data_dir, p, "Capitate", [0, 0, 0])
    tz = bone(data_dir, p, "Trapezium", cap["c"])
    mc2 = bone(data_dir, p, "Mc2", cap["c"])
    mc1 = bone(data_dir, p, "Mc1", tz["c"])
    pp1 = bone(data_dir, p, "Fp1", mc1["c"])
    dp1 = bone(data_dir, p, "Tp1", pp1["c"])
    # the thumb's volar face looks towards the palm: the fingers' volar direction plus the way to the index
    vref = H.unit(H.add(Y, H.unit(H.sub(mc2["c"], mc1["c"]))))
    mcp = two_sphere_head(mc1, vref)
    ip = two_sphere_head(pp1, vref)
    # saddle
    tz_patch, mc_patch = proximity_patches(tz, mc1, 2.5)
    return {"tz": tz, "mc1": mc1, "pp1": pp1, "dp1": dp1, "mcp": mcp, "ip": ip, "tip": tip_point(dp1),
            "tz_patch": tz_patch, "mc_patch": mc_patch, "vref": vref, "mc2": mc2}


def proximity_patches(A, B, dist):
    """Vertices of A within dist of B's vertices and vice versa (hash grid)."""
    gA = L.Grid(A["V"], dist)
    gB = L.Grid(B["V"], dist)
    pa = [(v, n) for v, n in zip(A["V"], A["N"]) if gB.nearest(v, dist)[0] is not None]
    pb = [(v, n) for v, n in zip(B["V"], B["N"]) if gA.nearest(v, dist)[0] is not None]
    return pa, pb


def saddle(patch):
    P = [v for v, n in patch]
    n0 = H.unit([H.mean([n[i] for v, n in patch]) for i in range(3)])
    (k1, d1), (k2, d2), rms, c0 = H.fit_quadric_patch(P, n0)
    # z along the outward normal n0: z = 0.5 k s^2. k < 0: the surface falls away from +n0 (convex);
    # k > 0: it rises towards +n0 (concave). Centre of curvature at c0 + n0 / k.
    return {"n": n0, "c": c0, "k": [(k1, d1), (k2, d2)], "rms": rms, "n_pts": len(P)}


# ------------------------------------------------------------------ main
def main(argv):
    emit = "--emit" in argv
    args = [a for a in argv if not a.startswith("--")]
    data_dir = args[0] if args else os.path.join(HERE, "..", "..", "..", "local", "research-data",
                                                 "andreassen2026")
    rows = {}
    for p in "123":
        meta = H.PARTICIPANTS[p]
        print(f"\n== Participant {p} ({meta['sex']}, {meta['age']} y)")
        fr = fingers(data_dir, p)
        th = thumb(data_dir, p)
        rows[p] = (fr, th)
        for d, r in fr.items():
            mc, pp, mp, dp = r["bones"]
            mh, pip, dip = r["mcp"], r["pip"], r["dip"]
            k = f"P{p}.D{d}"
            # bone volumes
            for B in r["bones"]:
                rec(f"{k}.vol.{B['name']}", B["vol"] / 1000.0, "{:.2f}")
            # link lengths
            rec(f"{k}.len.mc", H.norm(H.sub(mh["centre"], r["mc_base"])), "{:.1f}")
            rec(f"{k}.len.pp", H.norm(H.sub(pip["centre"], mh["centre"])), "{:.1f}")
            rec(f"{k}.len.mp", H.norm(H.sub(dip["centre"], pip["centre"])), "{:.1f}")
            rec(f"{k}.len.dp", H.norm(H.sub(r["tip"], dip["centre"])), "{:.1f}")
            # MCP head
            rec(f"{k}.mcp.r", mh["r"])
            rec(f"{k}.mcp.rms", mh["rms"])
            for s in ("distal", "volar"):
                if "prof_" + s in mh:
                    rr, ee, cc, n = mh["prof_" + s]
                    rec(f"{k}.mcp.prof.{s}.r", rr)
                    rec(f"{k}.mcp.prof.{s}.rms", ee)
                    rec(f"{k}.mcp.prof.{s}.dc_distal", cc[0])  # the circle centre from the sphere centre
                    rec(f"{k}.mcp.prof.{s}.dc_volar", cc[1])
            rec(f"{k}.mcp.volar", mh["volar"])
            rec(f"{k}.mcp.dorsal", mh["dorsal"])
            rec(f"{k}.mcp.from_end", mh["from_end"])
            rec(f"{k}.mcp.volar_offset", mh["volar_offset"])
            rec(f"{k}.pp_base.dist", r["pp_base"][0])
            rec(f"{k}.pp_base.dist_sd", r["pp_base"][1])
            rec(f"{k}.pp_base.gap", r["pp_base"][0] - mh["r"])
            # PIP and DIP
            for name, J, Bp, base in (("pip", pip, pp, "mp_base"), ("dip", dip, mp, "dp_base")):
                dev, tw = coupling(J["A"], Bp["L"], J["V"], RADIAL)
                rec(f"{k}.{name}.r", J["r"])
                rec(f"{k}.{name}.rms", J["rms"])
                rec(f"{k}.{name}.sep", J["sep"])
                rec(f"{k}.{name}.dev_tilt", dev, "{:.1f}")
                rec(f"{k}.{name}.twist_tilt", tw, "{:.1f}")
                rec(f"{k}.{name}.volar", J["volar"])
                rec(f"{k}.{name}.dorsal", J["dorsal"])
                rec(f"{k}.{name}.from_end", J["from_end"])
                rec(f"{k}.{name}.volar_offset", J["volar_offset"])
                rec(f"{k}.{name}.base_dist_sd", r[base][1])
                rec(f"{k}.{name}.base_gap", r[base][0] - J["r"])
            # scan posture
            rec(f"{k}.pose.mcp_flex", flexion_angle(mc["L"], pp["L"], mh["A"]), "{:.1f}")
            rec(f"{k}.pose.mcp_abd_radial", flexion_angle(mc["L"], pp["L"], H.scale(mh["V"], -1)) *
                (1 if H.dot(H.cross(H.scale(mh["V"], -1), mc["L"]), RADIAL) > 0 else -1), "{:.1f}")
            rec(f"{k}.pose.pip_flex", flexion_angle(pp["L"], mp["L"], pip["A"]), "{:.1f}")
            rec(f"{k}.pose.dip_flex", flexion_angle(mp["L"], dp["L"], dip["A"]), "{:.1f}")
        # thumb
        k = f"P{p}.D1"
        for B in (th["mc1"], th["pp1"], th["dp1"]):
            rec(f"{k}.vol.{B['name']}", B["vol"] / 1000.0)
        mcp, ip = th["mcp"], th["ip"]
        for name, J, Bp in (("mcp", mcp, th["mc1"]), ("ip", ip, th["pp1"])):
            dev, tw = coupling(J["A"], Bp["L"], J["V"], H.unit(H.sub(Bp["c"], th["mc2"]["c"])))
            rec(f"{k}.{name}.r", J["r"])
            rec(f"{k}.{name}.rms", J["rms"])
            rec(f"{k}.{name}.sep", J["sep"])
            rec(f"{k}.{name}.dev_tilt_away_from_index", dev, "{:.1f}")
            rec(f"{k}.{name}.twist_tilt", tw, "{:.1f}")
            rec(f"{k}.{name}.volar", J["volar"])
            rec(f"{k}.{name}.dorsal", J["dorsal"])
        rec(f"{k}.pose.mcp_flex", flexion_angle(th["mc1"]["L"], th["pp1"]["L"], mcp["A"]), "{:.1f}")
        rec(f"{k}.pose.ip_flex", flexion_angle(th["pp1"]["L"], th["dp1"]["L"], ip["A"]), "{:.1f}")
        # saddle
        st, sm = saddle(th["tz_patch"]), saddle(th["mc_patch"])
        rec(f"{k}.cmc.tz_pts", st["n_pts"], "{:d}")
        rec(f"{k}.cmc.mc_pts", sm["n_pts"], "{:d}")
        for tag, S in (("tz", st), ("mc", sm)):
            (ka, da), (kb, db) = S["k"]
            rec(f"{k}.cmc.{tag}.k_min", ka, "{:.4f}")
            rec(f"{k}.cmc.{tag}.k_max", kb, "{:.4f}")
            rec(f"{k}.cmc.{tag}.rms", S["rms"], "{:.3f}")
        # The two saddles are reciprocal: the trapezium's convex arc (k < 0) lies along the metacarpal's concave
        # one, and the trapezium's concave arc along the metacarpal's convex one (checked and printed below).
        # FE (Hollister's axis in the trapezium): the metacarpal rolls along the trapezium's convex arc, about an
        # axis along the trapezium's concave direction through the convex arc's centre (inside the trapezium).
        # AA (Hollister's axis in the metacarpal): the metacarpal's convex arc rolls in the trapezium's concave
        # one, about an axis along the metacarpal's concave direction through its convex arc's centre (inside the
        # metacarpal). The two directions come from two different surfaces, so their angle is measured, not set.
        (ka, da), (kb, db) = st["k"]
        (ma, mda), (mb, mdb) = sm["k"]
        rec(f"{k}.cmc.reciprocal_convex_tz_vs_concave_mc", abs(H.dot(da, mdb)), "{:.2f}")
        rec(f"{k}.cmc.reciprocal_concave_tz_vs_convex_mc", abs(H.dot(db, mda)), "{:.2f}")
        if ka < 0 < kb and ma < 0:
            fe_dir, fe_pt = db, H.add(st["c"], H.scale(st["n"], 1.0 / ka))
            aa_dir, aa_pt = mdb, H.add(sm["c"], H.scale(sm["n"], 1.0 / ma))
            rec(f"{k}.cmc.tz_convex_radius", -1.0 / ka, "{:.1f}")
            rec(f"{k}.cmc.tz_concave_radius", 1.0 / kb, "{:.1f}")
            rec(f"{k}.cmc.mc_convex_radius", -1.0 / ma, "{:.1f}")
            rec(f"{k}.cmc.mc_concave_radius", (1.0 / mb) if mb > 0 else float("inf"), "{:.1f}")
            ang = H.angle_deg(fe_dir, aa_dir)
            rec(f"{k}.cmc.axis_angle", min(ang, 180 - ang), "{:.1f}")
            w = H.unit(H.cross(fe_dir, aa_dir))
            rec(f"{k}.cmc.axis_offset", abs(H.dot(H.sub(aa_pt, fe_pt), w)), "{:.1f}")
            rec(f"{k}.cmc.fe_depth_in_tz", -1.0 / ka, "{:.1f}")
            rec(f"{k}.cmc.aa_depth_in_mc", -1.0 / ma, "{:.1f}")
            # the convex trapezium arc's direction in the participant's radius frame (|x| radio-ulnar, |y|
            # dorso-volar, |z| along the forearm), to name the arcs anatomically
            rec(f"{k}.cmc.tz_convex_dir_abs_x", abs(da[0]), "{:.2f}")
            rec(f"{k}.cmc.tz_convex_dir_abs_y", abs(da[1]), "{:.2f}")
            rec(f"{k}.cmc.tz_concave_dir_abs_x", abs(db[0]), "{:.2f}")
            rec(f"{k}.cmc.tz_concave_dir_abs_y", abs(db[1]), "{:.2f}")
            th["fe"] = (fe_dir, fe_pt)
            th["aa"] = (aa_dir, aa_pt)
        # link lengths: CMC (FE axis point) to MCP, MCP to IP, IP to tip
        if "fe" in th:
            rec(f"{k}.len.mc", H.norm(H.sub(mcp["centre"], th["fe"][1])), "{:.1f}")
        rec(f"{k}.len.pp", H.norm(H.sub(ip["centre"], mcp["centre"])), "{:.1f}")
        rec(f"{k}.len.dp", H.norm(H.sub(th["tip"], ip["centre"])), "{:.1f}")

    # ------------------------------------------------------------ kinematics of the first two metacarpals
    print("\n== 4DCT: first and second metacarpals")
    for p, motion in (("2", "Unresisted"), ("2", "Resisted"), ("3", "Resisted")):
        T = L.load_trial(data_dir, p, motion)
        fr, th = rows[p]
        rel = {}
        for b, ref in (("Mc1", "Trapezium"), ("Mc2", "Trapezoid"), ("Mc2", "Capitate")):
            if b not in T:
                continue
            seq = []
            for (t, R, tt), (_, Rr, tr) in zip(T[b], T[ref]):
                R, Rr = L.orthonormalise(R), L.orthonormalise(Rr)
                Rrel = L.matmul(L.transpose(Rr), R)
                trel = L.matvec(L.transpose(Rr), H.sub(tt, tr))
                seq.append((Rrel, trel))
            rel[(b, ref)] = seq
            angs = [L.angle_of(Rx) for Rx, _ in seq]
            key = f"K.P{p}.{motion}.{b}_on_{ref}"
            rec(key + ".from_static_min", min(angs), "{:.1f}")
            rec(key + ".from_static_max", max(angs), "{:.1f}")
            # largest motion within the trial
            best = (0.0, 0, 0)
            for i in range(len(seq)):
                for j in range(i + 1, len(seq)):
                    a = L.angle_of(L.matmul(seq[j][0], L.transpose(seq[i][0])))
                    if a > best[0]:
                        best = (a, i, j)
            rec(key + ".within_trial", best[0], "{:.1f}")
            if b == "Mc1" and "fe" in th:
                # helical axis of the static-to-trial motion and of the largest within-trial motion, against the
                # saddle's axes (both in the trapezium's static frame, which the relative transforms use)
                fe_dir, fe_pt = th["fe"]
                aa_dir, aa_pt = th["aa"]
                I = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
                mid = len(seq) // 2
                for tag, (R1, t1), (R2, t2) in (("static_to_mid", (I, [0.0, 0.0, 0.0]), seq[mid]),
                                                ("within", seq[best[1]], seq[best[2]])):
                    th_deg, n, s, pt = L.helical(R1, t1, R2, t2)
                    a_fe = H.angle_deg(n, fe_dir)
                    a_aa = H.angle_deg(n, aa_dir)
                    rec(f"{key}.{tag}.angle", th_deg, "{:.1f}")
                    rec(f"{key}.{tag}.to_fe_axis", min(a_fe, 180 - a_fe), "{:.1f}")
                    rec(f"{key}.{tag}.to_aa_axis", min(a_aa, 180 - a_aa), "{:.1f}")
                    rec(f"{key}.{tag}.to_mc1_long", min(H.angle_deg(n, th["mc1"]["L"]),
                                                       180 - H.angle_deg(n, th["mc1"]["L"])), "{:.1f}")
                    # split the rotation vector on the two saddle axes and the metacarpal's long axis
                    rv = H.scale(n, th_deg)
                    basis = [fe_dir, aa_dir, th["mc1"]["L"]]
                    import linalg
                    comp = linalg.solve([[basis[j][i] for j in range(3)] for i in range(3)], rv)
                    rec(f"{key}.{tag}.on_fe", abs(comp[0]), "{:.1f}")
                    rec(f"{key}.{tag}.on_aa", abs(comp[1]), "{:.1f}")
                    rec(f"{key}.{tag}.on_long", abs(comp[2]), "{:.1f}")

    # ------------------------------------------------------------ pooled summaries (means over 3 hands)
    print("\n== Pooled (mean, SD over the three hands; per digit)")
    pooled_keys = sorted({".".join(n.split(".")[1:]) for n in ORDER if n.startswith("P1.")})
    for pk in pooled_keys:
        vals = []
        for p in "123":
            s = OUT.get(f"P{p}.{pk}")
            if s is None:
                break
            try:
                vals.append(float(s))
            except ValueError:
                break
        if len(vals) == 3 and all(not math.isnan(v) for v in vals):
            rec(f"mean.{pk}", H.mean(vals))
            rec(f"sd.{pk}", H.sd(vals))

    # ------------------------------------------------------------ print / emit / compare
    exp_path = os.path.join(HERE, "r22c_expected_ct.py")
    if emit:
        with open(exp_path, "w") as fh:
            fh.write('"""Frozen values of r22c_ct_hand.py (written with --emit)."""\nEXPECTED = {\n')
            for n in ORDER:
                fh.write(f"    {n!r}: {OUT[n]!r},\n")
            fh.write("}\n")
        for n in ORDER:
            print(f"{n} = {OUT[n]}")
        print(f"\nemitted {len(ORDER)} values to {exp_path}")
        return 0
    sys.path.insert(0, HERE)
    from r22c_expected_ct import EXPECTED
    bad = 0
    for n in ORDER:
        e = EXPECTED.get(n)
        st = "ok" if e == OUT[n] else "MISMATCH"
        bad += st != "ok"
        print(f"{n} = {OUT[n]}  (report {e})  {st}")
    missing = [n for n in EXPECTED if n not in OUT]
    print(f"\n{len(ORDER) - bad} of {len(ORDER)} values match; {len(missing)} expected values not computed")
    return 1 if bad or missing else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
