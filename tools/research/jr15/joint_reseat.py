#!/usr/bin/env python3
"""Joint round 15: re-seat the carpus and the ulna together against the same three CT wrists.

    python3 -I tools/research/jr15/joint_reseat.py --ulna-shortening MM [--druj-seat MM] [--write | --check] [--out F]

Joint round 13 shortened the atlas ulna by 1.70 mm, the most that kept the lunate-ulna joint space inside the three
Andreassen 2026 wrists' CT window (2.04-4.71 mm) with the carpus as carpus round 1 seated it; their mean ulnar
variance (-0.77 mm) asks for 3.88 mm. Carpus round 1's relaxation, re-run against the 3.88 mm ulna, did not converge
(10 of 17 inside; joint-round13.md section 1.3). This script solves the seat as one problem:

  unknowns  every carpal's translation from its adopted pose (carpus_seating.json `adopted`; attitudes kept, so the
            scaphoid, pisiform, trapezium, trapezoid and hamate keep their measured re-posing and the capitate the
            hand's attitude), with the ulna given:
              - shortened by `--ulna-shortening` as the arm builder shortens it (carpus_reseat.shortened_ulna), and
              - with `--druj-seat` its head moved that far towards the radius, square to the ulna's line, by the same
                ramp (none over the proximal 30 % of the line, rigid over the distal 25 mm, linear between), so the
                elbow's surfaces are untouched; the direction is the radius frame's radial axis (-x of the mean RCS)
                made square to the line (constructed);
  windows   the 17 neighbouring joint spaces of carpus round 1 (smallest to largest of the three wrists' static CT),
            and, printed, the distal radio-ulnar joint's space against the same three wrists' (measured here the
            same way: the closest vertex distance in each wrist's static CT);
  objective the least movement from carpus round 1's seat that puts every space inside its window, aiming 0.03 mm (or
            a fifth of a narrow window) inside each edge.

Method: sequential linearisation. At each step every space g_k and the direction n_k that opens it
(carpus_reseat.gap) are measured; the translations solve the quadratic programme
    min sum |d_b|^2  subject to  lo_k + m_k <= g_k + n_k . (d_b - d_a) <= hi_k - m_k
by Hildreth's dual coordinate ascent; the step is limited to 0.4 mm per bone; repeated until every space is inside
(within 0.002 mm) or 60 steps. Standard library only; one step takes about ten seconds. (A second phase that pulled
the seat from there towards carpus round 1's per-bone CT targets was tried and dropped: every step from the window
edges left a space outside, the closest-surface gaps being non-smooth there; joint-round15.md section 1.)

Without --write/--check it prints the result. `--write` writes `--out` (default
tools/research/jr15/out_first_seat.json; superseded, see below), in carpus_seating.json's schema for `adopted` plus the ulna's
correction; `--check` recomputes and compares with that file (exit 1 if it differs).
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "carpus1"))
import carpus_reseat as C  # noqa: E402
sys.path.insert(0, os.path.join(HERE, "..", "ownmesh4"))
import variant_bones as VB  # noqa: E402
from r19a_atlas_carpus import NN  # noqa: E402

L = C.L
ROOT = C.ROOT
# Joint round 15's first solution (superseded by joint_fit.py and write_seating.py, which write
# models/atlas/bodyparts3d/carpus_seating_jr15.json); kept as the record of the windows-only re-seat.
OUT = os.path.join(HERE, "out_first_seat.json")
STEP_MM = 0.4
STEPS = 60
TOL = 0.002
HEAD_MM, RAMP_START = 25.0, 0.30  # the arm builder's ramp (crates/arm_builder/src/ulna_length.rs)


def ulna_line():
    with open(VB.landmarks_path(os.path.join(ROOT, "models", "atlas", "bodyparts3d", "landmarks.json"))) as fh:
        marks = {e["landmark"]: [1000.0 * x for x in e["release4_mesh_m"]]
                 for e in json.load(fh)["landmarks"] if "release4_mesh_m" in e}
    o, s_tip = marks["olecranon_tip"], marks["ulnar_styloid_tip"]
    line = L.sub(s_tip, o)
    return o, line


def druj_direction(radial_axis):
    """The radius frame's radial axis made square to the ulna's line (atlas axes, unit)."""
    _, line = ulna_line()
    along = L.unit(line)
    v = L.sub(radial_axis, L.scale(along, L.dot(radial_axis, along)))
    return L.unit(v)


def corrected_ulna(V, shortening, seat, direction):
    """The atlas ulna shortened by `shortening` (the builder's rule) and its head moved `seat` along `direction`."""
    o, line = ulna_line()
    length = L.norm(line)
    along = L.unit(line)
    start, end = RAMP_START * length, length - HEAD_MM
    out = []
    for v in V:
        s = L.dot(L.sub(v, o), along)
        w = min(1.0, max(0.0, (s - start) / (end - start)))
        out.append(tuple(v[k] - shortening * w * along[k] + seat * w * direction[k] for k in range(3)))
    return out


def clip(mesh_v, mesh_f, distal, keep_mm):
    tip = max(L.dot(v, distal) for v in mesh_v)
    keep = [L.dot(v, distal) > tip - keep_mm for v in mesh_v]
    return C.Mesh(mesh_v, [f for f in mesh_f if all(keep[i] for i in f)])


def ct_druj_spaces():
    """Each wrist's distal radio-ulnar space: the closest vertex distance in its static CT (as the carpal windows)."""
    out = []
    for p in "123":
        Vr = L.load_stl(L.COMMITTED, p, "Radius")[0]
        Vu = L.load_stl(L.COMMITTED, p, "Ulna")[0]
        nn = NN(list(Vu), 2.0)
        lo = [min(v[k] for v in Vu) - 5 for k in range(3)]
        hi = [max(v[k] for v in Vu) + 5 for k in range(3)]
        out.append(min(nn.query(v)[0] for v in Vr if all(lo[k] <= v[k] <= hi[k] for k in range(3))))
    return out


def hildreth(rows, sweeps=4000):
    """min |x|^2 subject to a . x <= beta for (a, beta) in rows; x as a dict of bone -> vector."""
    lam = [0.0] * len(rows)
    x = {}
    for a, _ in rows:
        for b in a:
            x.setdefault(b, [0.0, 0.0, 0.0])
    norms = [sum(L.dot(v, v) for v in a.values()) for a, _ in rows]
    for _ in range(sweeps):
        change = 0.0
        for i, (a, beta) in enumerate(rows):
            r = sum(L.dot(v, x[b]) for b, v in a.items()) - beta
            d = max(-lam[i], r / norms[i])
            if d:
                lam[i] += d
                for b, v in a.items():
                    x[b] = L.sub(x[b], L.scale(v, d))
                change = max(change, abs(d))
        if change < 1e-9:
            break
    return x


def main():
    args = sys.argv[1:]

    def opt(name, default):
        return args[args.index(name) + 1] if name in args else default

    shortening = float(opt("--ulna-shortening", "0"))
    seat = float(opt("--druj-seat", "0"))
    out_path = opt("--out", OUT)
    with open(C.OUT) as fh:
        seating = json.load(fh)
    adopted = seating["adopted"]
    ax = seating["rcs_axes_in_atlas"]
    RRm = [[ax["ulnar"][i], ax["volar"][i], ax["distal"][i]] for i in range(3)]
    distal = ax["distal"]

    def in_rcs(v):
        return L.matvec(L.transpose(RRm), v)

    direction = druj_direction(L.scale(ax["ulnar"], -1.0))
    atl = {b: C.atlas_obj.load(f) for b, f in C.ATLAS.items()}
    atl = {b: ([tuple(v) for v in V], F) for b, (V, F) in atl.items()}
    Vu, Fu = atl["Ulna"]
    atl["Ulna"] = (corrected_ulna(Vu, shortening, seat, direction), Fu)
    poses = {b: (adopted["bones"][b]["rotation"], adopted["bones"][b]["translation"]) for b in L.CARPALS}
    base = {b: C.Mesh(*atl[b]).moved(*poses[b]) for b in L.CARPALS}
    fixed = {b: C.Mesh(*atl[b]) for b in C.FIXED}
    windows = {tuple(k.split("-")): tuple(v["window"]) for k, v in adopted["gaps_mm"].items()}
    shift = {b: [0.0, 0.0, 0.0] for b in L.CARPALS}
    # carpus round 1's targets (the three wrists' mean place of each bone on the atlas radius), recovered from the
    # adopted pose and its recorded offset from the target, for the report
    target = {b: L.matvec(RRm, L.scale(adopted["bones"][b]["from_target_rcs_mm"], -1.0)) for b in L.CARPALS}

    def state():
        s = {b: base[b].moved(C.ident(), shift[b]) for b in L.CARPALS}
        s.update(fixed)
        return s

    print(f"ulna shortened {shortening:.2f} mm, head seated {seat:.2f} mm towards the radius along "
          f"{C.fmt(in_rcs(direction), 3)} (RCS)")
    def measure():
        st = state()
        g = {k: C.gap(st[k[0]], st[k[1]]) for k in windows}
        worst = max(max(lo - g[k][0], g[k][0] - (hi if hi is not None else math.inf), 0.0)
                    for k, (lo, hi) in windows.items())
        outside = sum(1 for k, (lo, hi) in windows.items()
                      if not (lo - TOL <= g[k][0] <= (hi if hi is not None else math.inf) + TOL))
        return g, worst, outside

    def linearised(g, aim=0.03):
        rows = []
        for (a, b), (lo, hi) in windows.items():
            gv, n = g[(a, b)]
            m = min(aim, 0.2 * ((hi if hi is not None else lo + 1.0) - lo))
            grad = {}
            if b in shift:
                grad[b] = n
            if a in shift:
                grad[a] = L.scale(n, -1.0)
            if not grad:
                continue
            rows.append(({k: L.scale(v, -1.0) for k, v in grad.items()}, gv - lo - m))
            if hi is not None:
                rows.append((grad, hi - m - gv))
        return rows

    def step_towards(rows, lead, limit):
        """The step d nearest `lead` that meets the linearised windows, at most `limit` mm per bone."""
        rows = [(a, beta - sum(L.dot(v, lead[b]) for b, v in a.items())) for a, beta in rows]
        y = hildreth(rows)
        d = {b: L.add(y.get(b, [0.0, 0.0, 0.0]), lead[b]) for b in L.CARPALS}
        big = max(L.norm(v) for v in d.values())
        k = min(1.0, limit / big) if big > 0 else 1.0
        return {b: L.scale(v, k) for b, v in d.items()}

    # The smallest step that meets the linearised windows, repeated until all 17 are inside.
    zero = {b: [0.0, 0.0, 0.0] for b in L.CARPALS}
    for step in range(1, STEPS + 1):
        g, worst, outside = measure()
        print(f"   step {step}: {17 - outside} of 17 inside, worst {worst:.3f} mm", flush=True)
        if outside == 0:
            break
        for b, v in step_towards(linearised(g), zero, STEP_MM).items():
            shift[b] = L.add(shift[b], v)
    st = state()
    final = {k: C.gap(st[k[0]], st[k[1]])[0] for k in windows}
    inside = {k: lo - TOL <= final[k] <= (hi if hi is not None else math.inf) + TOL for k, (lo, hi) in windows.items()}
    print("pair | adopted (carpus round 1) | re-seated here | CT window | inside")
    for k, (lo, hi) in windows.items():
        print(f"{k[0]}-{k[1]} | {adopted['gaps_mm']['-'.join(k)]['reseated']:.2f} | {final[k]:.2f} | "
              f"{lo:.2f}-{hi:.2f} | {'yes' if inside[k] else 'NO'}")
    print(f"{sum(inside.values())} of {len(inside)} inside")
    druj = C.gap(clip(*atl["Radius"], distal, 45.0), clip(*atl["Ulna"], distal, 45.0))[0]
    ct = ct_druj_spaces()
    print(f"distal radio-ulnar space: model {druj:.2f} mm; CT {', '.join(f'{x:.2f}' for x in ct)} "
          f"(mean {L.mean(ct):.2f})")
    for b in L.CARPALS:
        off = L.add(adopted["bones"][b]["from_target_rcs_mm"], in_rcs(shift[b]))
        print(f"   {b:10s} moved {C.fmt(in_rcs(shift[b]), 2)} mm (RCS) from the adopted pose; from the CT target "
              f"{C.fmt(off, 2)} ({L.norm(off):.2f}; adopted {L.norm(adopted['bones'][b]['from_target_rcs_mm']):.2f})")
    deepest = 0.0
    names = L.CARPALS + C.FIXED
    for i, a in enumerate(names):
        for b in names[i + 1:]:
            gv = C.gap(st[a], st[b], margin=1.0)[0]
            if gv < 0:
                deepest = max(deepest, -gv)
    print(f"deepest overlap among the ten bones {deepest:.2f} mm")
    mcs = {b: C.Mesh(*C.atlas_obj.load(f)) for b, f in C.METACARPALS.items()}
    hand = adopted["bones"]["Capitate"]["translation"]
    hand = L.add(hand, shift["Capitate"])
    cmc = {f"{a}-{b}": round(C.gap(st[a], mcs[b].moved(C.ident(), hand), margin=3.0)[0], 2) for a, b in C.CMC}
    print(f"carpometacarpal spaces, metacarpals moved with the capitate: {cmc}")

    bones = {}
    for b in L.CARPALS:
        R, t = poses[b]
        entry = dict(adopted["bones"][b])
        entry["translation"] = [C.r9(x) for x in L.add(t, shift[b])]
        entry["moved_from_carpus_round1_rcs_mm"] = [round(x, 3) for x in in_rcs(shift[b])]
        entry["from_target_rcs_mm"] = [round(x, 2) for x in L.sub(in_rcs(shift[b]), in_rcs(target[b]))]
        bones[b] = entry
    result = {
        "schema_version": "1.0",
        "generated_by": "tools/research/jr15/joint_reseat.py",
        "report": "docs/plans/accurate-arm-baseline/reports/joint-round15.md",
        "sources": ["andreassen2026data", "bodyparts3d-2009"],
        "units": seating["units"],
        "meaning": ("The carpus re-seated together with the ulna (joint round 15): every carpal's adopted pose of "
                    "carpus_seating.json translated by the least movement that puts the 17 joint spaces inside the "
                    "three wrists' CT windows against the ulna corrected by `ulna`. `adopted` has carpus_seating.json's "
                    "schema, so the arm builder reads either file."),
        "ulna": {"shortening_mm": shortening, "druj_seat_mm": seat,
                 "druj_direction_atlas": [C.r9(x) for x in direction],
                 "druj_space_mm": round(druj, 2), "druj_space_ct_mm": [round(x, 2) for x in ct]},
        "rcs_axes_in_atlas": seating["rcs_axes_in_atlas"],
        "line_model": seating["line_model"],
        "adopted": dict(adopted, bones=bones,
                        gaps_mm={"-".join(k): {"atlas": adopted["gaps_mm"]["-".join(k)]["atlas"],
                                               "reseated": round(final[k], 2), "window": list(windows[k]),
                                               "inside": inside[k]} for k in windows},
                        hand_translation_rcs_mm=[round(x, 2) for x in in_rcs(hand)],
                        carpometacarpal_gaps_hand_moved_mm=cmc,
                        deepest_overlap_mm=round(deepest, 2)),
    }
    text = json.dumps(result, indent=1) + "\n"
    if "--write" in args:
        with open(out_path, "w") as fh:
            fh.write(text)
        print(f"wrote {out_path}")
    elif "--check" in args:
        with open(out_path) as fh:
            if fh.read() != text:
                raise SystemExit(f"{out_path} differs from what this script computes")
        print(f"{out_path} matches")
    return 0 if all(inside.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
