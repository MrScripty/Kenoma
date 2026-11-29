#!/usr/bin/env python3
"""Joint round 19: the 17 carpal spaces and the distal radio-ulnar space of a joint fit, by the closest-surface gap,
against the three CT wrists' windows raw and corrected for the CT surfaces' bias (`out_ct_bias.json`).

    python3 -I tools/research/jr19/spaces_in_windows.py FIT.json [FIT.json ...]      (standard library; minutes)

Each FIT is a `joint_fit.py --write` output (the built model's is `../jr15/out_joint_fit.json`). The surfaces are
moved as `../jr15/write_seating.py` moves them (each carpal's adopted pose of carpus round 1 translated by the fit; the
ulna shortened and its head seated by the arm builder's ramp); nothing is written.
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "carpus1"))
sys.path.insert(0, os.path.join(HERE, "..", "jr15"))
import carpus_reseat as C  # noqa: E402
import joint_reseat as JR  # noqa: E402

L = C.L


def spaces(fit, atlas, seating):
    adopted = seating["adopted"]
    ax = seating["rcs_axes_in_atlas"]
    o, line = JR.ulna_line()
    along = L.unit(line)
    length = L.norm(line)
    radial = JR.druj_direction(L.scale(ax["ulnar"], -1.0))
    volar = L.cross(along, radial)
    if L.dot(volar, ax["volar"]) < 0:
        volar = L.scale(volar, -1.0)
    s = fit["scalars_mm"]
    seat = L.add(L.scale(radial, s["dr"]), L.scale(volar, s["dv"]))
    start, end = JR.RAMP_START * length, length - JR.HEAD_MM

    def corrected(V):
        out = []
        for v in V:
            w = min(1.0, max(0.0, (L.dot(L.sub(v, o), along) - start) / (end - start)))
            out.append(tuple(v[k] - s["c"] * w * along[k] + seat[k] * w for k in range(3)))
        return out

    atl = dict(atlas)
    atl["Ulna"] = (corrected(atl["Ulna"][0]), atl["Ulna"][1])
    meshes = {}
    for b in L.CARPALS:
        entry = adopted["bones"][b]
        t = L.add(entry["translation"], fit["carpus_translation_atlas_mm"][b])
        meshes[b] = C.Mesh(*atl[b]).moved(entry["rotation"], t)
    for b in C.FIXED:
        meshes[b] = C.Mesh(*atl[b])
    out = {}
    for k in adopted["gaps_mm"]:
        a, b = k.split("-")
        out[k] = C.gap(meshes[a], meshes[b])[0]
    distal = ax["distal"]
    out["Radius-Ulna"] = C.gap(JR.clip(*atl["Radius"], distal, 45.0), JR.clip(*atl["Ulna"], distal, 45.0))[0]
    return out


def main():
    with open(C.OUT) as fh:
        seating = json.load(fh)
    with open(os.path.join(HERE, "..", "jr15", "ct_relations.json")) as fh:
        parts = json.load(fh)["participants"]
    with open(os.path.join(HERE, "out_ct_bias.json")) as fh:
        bias = json.load(fh)["pairs"]
    atlas = {b: C.atlas_obj.load(f) for b, f in C.ATLAS.items()}
    atlas = {b: ([tuple(v) for v in V], F) for b, (V, F) in atlas.items()}
    fits = sys.argv[1:]
    found = []
    for path in fits:
        with open(path) as fh:
            found.append(spaces(json.load(fh), atlas, seating))
    names = list(found[0])
    print("pair | CT window | corrected window | " + " | ".join(os.path.relpath(p, C.ROOT) for p in fits))
    inside_raw = [0] * len(fits)
    inside_corr = [0] * len(fits)
    for k in names:
        key = k if k in bias else "-".join(reversed(k.split("-")))
        ct_key = key if key in parts["1"]["spaces"] else k
        vals = [parts[p]["spaces"][ct_key] for p in "123"]
        lo, hi = min(vals), max(vals)
        shift = bias[ct_key]["shift_mm"]
        clo, chi = lo + shift, hi + shift
        cells = []
        for i, f in enumerate(found):
            g = f[k]
            raw = lo - 0.005 <= g <= hi + 0.005
            corr = clo - 0.005 <= g <= chi + 0.005
            inside_raw[i] += raw
            inside_corr[i] += corr
            cells.append(f"{g:.2f} ({'in' if raw else 'out'} / {'in' if corr else 'out'})")
        print(f"{k} | {lo:.2f}-{hi:.2f} | {clo:.2f}-{chi:.2f} | " + " | ".join(cells))
    n = len(names)
    print("inside, raw / corrected windows: " + " | ".join(f"{a} / {b} of {n}" for a, b in zip(inside_raw, inside_corr)))


if __name__ == "__main__":
    main()
