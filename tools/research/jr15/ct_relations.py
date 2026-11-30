#!/usr/bin/env python3
"""Joint round 15, part 2: every measured wrist relation of the three Andreassen 2026 CT wrists, per participant,
carried onto the atlas radius, for the joint fit (`joint_fit.py`).

    python3 -I tools/research/jr15/ct_relations.py [--cache FILE]

Standard library only. The registrations are carpus round 1's (`carpus_reseat.registrations`: each participant's
distal radius onto the atlas radius by a similarity fit, each carpal onto the atlas carpal); `--cache FILE` keeps
them between runs (about five minutes to compute). Writes `tools/research/jr15/ct_relations.json`:

  per participant, in atlas millimetres (atlas axes), on the atlas radius:
  - `carpals`: where each atlas carpal's centroid would lie if it were that participant's bone, with the
    participant's carpus moved to the atlas hand's posture by the measured two-row coupling (carpus round 1 step 3,
    the same rule, recomputed here);
  - `ulnar_head`: the centroid of the participant's ulna within 12 mm of its most distal point along the mean
    radius frame's distal axis (as `ulna_relation.py`);
  - `spaces`: the 17 neighbouring joint spaces and the distal radio-ulnar joint's, in the participant's own static
    CT (the closest vertex distance, unscaled, as carpus round 1's windows).
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "carpus1"))
sys.path.insert(0, HERE)
import carpus_reseat as C  # noqa: E402
from r19a_atlas_carpus import NN  # noqa: E402
import ulna_relation as U  # noqa: E402

L = C.L
OUT = os.path.join(HERE, "ct_relations.json")
# own-mesh stage 4a: `--out FILE` writes elsewhere (with `KENOMA_BONES` the CT wrists are carried onto the variant's
# radius, `../ownmesh4/variant_bones.py`)
if "--out" in sys.argv:
    OUT = os.path.abspath(sys.argv[sys.argv.index("--out") + 1])


def main():
    args = sys.argv[1:]
    cache = args[args.index("--cache") + 1] if "--cache" in args else None
    atl = {b: C.atlas_obj.load(f) for b, f in C.ATLAS.items()}
    atl = {b: ([tuple(v) for v in V], F) for b, (V, F) in atl.items()}
    ds = {p: {b: L.load_stl(L.COMMITTED, p, b) for b in L.CARPALS + C.FIXED} for p in "123"}
    reg, bone = U.load_registrations(atl, ds, cache)
    with open(C.OUT) as fh:
        seating = json.load(fh)
    ax = seating["rcs_axes_in_atlas"]
    distal = ax["distal"]
    windows = [tuple(k.split("-")) for k in seating["adopted"]["gaps_mm"]]
    out = {"generated_by": "tools/research/jr15/ct_relations.py", "sources": ["andreassen2026data"],
           "units": "mm, atlas axes", "rcs_axes_in_atlas": ax, "participants": {}}
    for p in "123":
        sR, RR, tR = reg[p]
        # carpus round 1 step 3: the participant's carpus in the atlas hand's posture, then onto the atlas radius
        Vc = ds[p]["Capitate"][0]
        pole = min(Vc, key=lambda v: v[2])
        c_rc = L.add(pole, [0.0, 0.0, C.RADIOCARPAL_MM])
        c_mc = L.add(pole, [0.0, 0.0, C.MIDCARPAL_MM])
        delta = L.matmul(L.transpose(RR), bone[p]["Capitate"]["R"])
        fe, rud, _ = L.angles(delta)
        phi = C.rot_from_vec([-(C.ROW_FE_PER_FE * fe + C.ROW_FE_PER_RUD * rud), C.ROW_RUD_PER_RUD * rud, 0.0])
        row = C.about(phi, c_rc)
        mid = C.about(L.matmul(delta, L.transpose(phi)), L.apply(row[0], row[1], c_mc))
        hand = C.compose(mid, row)
        carpals = {}
        for b in L.CARPALS:
            A = row if b in C.PROXIMAL else hand
            cd = L.apply(A[0], A[1], bone[p][b]["cd"])
            carpals[b] = [round(x, 6) for x in L.add(L.scale(L.matvec(RR, cd), sR), tR)]
        ulna = [L.add(L.scale(L.matvec(RR, v), sR), tR) for v in ds[p]["Ulna"][0]]
        head, _ = U.head_centre(ulna, distal)
        spaces = {}
        nnm = {b: NN(list(ds[p][b][0]), 2.0) for b in L.CARPALS + C.FIXED}
        for a, b in windows + [("Radius", "Ulna")]:
            Va, Vb = ds[p][a][0], ds[p][b][0]
            lo = [min(v[k] for v in Vb) - 5.0 for k in range(3)]
            hi = [max(v[k] for v in Vb) + 5.0 for k in range(3)]
            cand = [v for v in Va if all(lo[k] <= v[k] <= hi[k] for k in range(3))]
            spaces[f"{a}-{b}"] = round(min(nnm[b].query(v)[0] for v in cand), 4)
        out["participants"][p] = {"carpals": carpals, "ulnar_head": [round(x, 6) for x in head], "spaces": spaces,
                                  "registration_scale": round(sR, 6)}
        print(f"P{p}: done; DRUJ {spaces['Radius-Ulna']:.2f} mm, lunate-ulna {spaces['Lunate-Ulna']:.2f} mm",
              flush=True)
    with open(OUT, "w") as fh:
        fh.write(json.dumps(out, indent=1) + "\n")
    print(f"wrote {OUT}")


if __name__ == "__main__":
    main()
