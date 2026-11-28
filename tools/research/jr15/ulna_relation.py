#!/usr/bin/env python3
"""Joint round 15, diagnosis: where the three CT ulnae sit on the atlas radius, against the atlas ulna.

    python3 -I tools/research/jr15/ulna_relation.py [--cache FILE] [--ulna-shortening MM] [--seating FILE]

Each participant's distal radius is registered to the atlas radius by carpus round 1's similarity fit
(`carpus_reseat.registrations`); the same transform carries that participant's ulna and lunate. In the mean radius
frame (RCS: +x ulnar, +y volar, +z distal) this prints, per participant and for the atlas (ulna shortened by MM,
default 0, as the builder shortens it; lunate at the adopted pose of --seating, default carpus round 1's
carpus_seating.json):
  - the ulnar head's centre (centroid of the ulna within 12 mm of its most distal point along z),
  - the lunate's centroid, and the lunate's centroid relative to the ulnar head,
  - the lunate-ulna joint space (carpus_reseat.gap, signed closest surface distance).
Standard library only.
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "carpus1"))
import carpus_reseat as C  # noqa: E402

L = C.L


def head_centre(V, distal):
    tip = max(L.dot(v, distal) for v in V)
    pts = [v for v in V if L.dot(v, distal) > tip - 12.0]
    return [L.mean([p[i] for p in pts]) for i in range(3)], tip


def load_registrations(atl, ds, cache):
    if cache and os.path.exists(cache):
        with open(cache) as fh:
            cc = json.load(fh)
        return {p: tuple(v) for p, v in cc["reg"].items()}, cc["bone"]
    reg, bone = C.registrations(atl, ds)
    if cache:
        with open(cache, "w") as fh:
            json.dump({"reg": reg, "bone": bone}, fh)
    return reg, bone


def main():
    args = sys.argv[1:]
    cache = args[args.index("--cache") + 1] if "--cache" in args else None
    c = float(args[args.index("--ulna-shortening") + 1]) if "--ulna-shortening" in args else 0.0
    atl = {b: C.atlas_obj.load(f) for b, f in C.ATLAS.items()}
    atl = {b: ([tuple(v) for v in V], F) for b, (V, F) in atl.items()}
    ds = {p: {b: L.load_stl(L.COMMITTED, p, b) for b in L.CARPALS + C.FIXED} for p in "123"}
    reg, _ = load_registrations(atl, ds, cache)
    with open(args[args.index("--seating") + 1] if "--seating" in args else C.OUT) as fh:
        seating = json.load(fh)
    ax = seating["rcs_axes_in_atlas"]
    RRm = [[ax["ulnar"][i], ax["volar"][i], ax["distal"][i]] for i in range(3)]
    distal = ax["distal"]

    def in_rcs(v):
        return L.matvec(L.transpose(RRm), v)

    rows = []
    for p in "123":
        s, R, t = reg[p]
        U = [L.add(L.scale(L.matvec(R, v), s), t) for v in ds[p]["Ulna"][0]]
        Lu = [L.add(L.scale(L.matvec(R, v), s), t) for v in ds[p]["Lunate"][0]]
        hc, _ = head_centre(U, distal)
        lc = L.centroid_volume(Lu, ds[p]["Lunate"][1])[1]
        g = C.gap(C.Mesh(Lu, ds[p]["Lunate"][1]), C.Mesh(U, ds[p]["Ulna"][1]))[0]
        rows.append((f"P{p}", hc, lc, g))
    Va, Fa = atl["Ulna"]
    if c:
        Va = C.shortened_ulna(Va, c)
    lun = seating["adopted"]["bones"]["Lunate"]
    LV = C.move(atl["Lunate"][0], lun["rotation"], lun["translation"])
    hc, _ = head_centre(Va, distal)
    lc = L.centroid_volume(LV, atl["Lunate"][1])[1]
    g = C.gap(C.Mesh(LV, atl["Lunate"][1]), C.Mesh(Va, Fa))[0]
    rows.append((f"atlas (ulna -{c:.2f} mm)", hc, lc, g))
    ref = rows[-1]
    print("in the mean RCS (x ulnar, y volar, z distal), mm; atlas frame origin")
    print("row | ulnar head centre | lunate centroid | lunate - head | lunate-ulna space | head vs atlas")
    for name, h, lcent, gg in rows:
        hr, lr = in_rcs(h), in_rcs(lcent)
        print(f"{name} | {C.fmt(hr, 2)} | {C.fmt(lr, 2)} | {C.fmt(L.sub(lr, hr), 2)} | {gg:.2f} | "
              f"{C.fmt(L.sub(hr, in_rcs(ref[1])), 2)}")
    m = [L.mean([in_rcs(r[1])[i] for r in rows[:3]]) for i in range(3)]
    print(f"CT mean head centre {C.fmt(m, 2)}; atlas minus CT mean {C.fmt(L.sub(in_rcs(ref[1]), m), 2)}")
    ml = [L.mean([L.sub(in_rcs(r[2]), in_rcs(r[1]))[i] for r in rows[:3]]) for i in range(3)]
    al = L.sub(in_rcs(ref[2]), in_rcs(ref[1]))
    print(f"CT mean lunate - head {C.fmt(ml, 2)}; atlas {C.fmt(al, 2)}; atlas off the CT mean {C.fmt(L.sub(al, ml), 2)} "
          f"({L.norm(L.sub(al, ml)):.2f} mm)")


if __name__ == "__main__":
    main()
