#!/usr/bin/env python3
"""Joint round 15, part 2: the seating file of the chosen joint fit, for the arm builder.

    python3 -I tools/research/jr15/write_seating.py [--check]

Reads carpus round 1's seat (`models/atlas/bodyparts3d/carpus_seating.json`, `adopted`) and the joint fit's chosen
correction (`out_joint_fit.json`, written by `joint_fit.py --write`), and writes
`models/atlas/bodyparts3d/carpus_seating_jr15.json` in the same schema: each carpal's adopted pose translated by the
fit, and `ulna` with the shortening and the ulnar head's seat (atlas millimetres and the builder's world axes,
metres). It then re-measures the 17 joint spaces and the distal radio-ulnar space with carpus round 1's signed
closest-surface gap (`carpus_reseat.gap`) against the corrected ulna, and prints them against the CT windows.
`--check` compares with the committed file instead of writing it. Standard library only; about three minutes.

Joint round 20 (reports/joint-round20.md): `--fit FILE` reads another `joint_fit.py --write` output instead of
`out_joint_fit.json`, `--out FILE` writes (or with `--check` compares) that seating file instead, and `--windows
FILE` (`../jr20/out_windows.json`) records and prints each space against its bias-corrected window (the window's
propagated uncertainty included) instead of the raw CT range. The staged seat of the bias-corrected fit is
`--fit ../jr19/out_joint_fit_bias_carpus.json --windows ../jr20/out_windows.json --out
models/atlas/bodyparts3d/carpus_seating_jr20.json`.
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "carpus1"))
sys.path.insert(0, HERE)
import carpus_reseat as C  # noqa: E402
import joint_reseat as JR  # noqa: E402

L = C.L
OUT = os.path.join(C.ROOT, "models", "atlas", "bodyparts3d", "carpus_seating_jr15.json")


def arg(name, default):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else default


W = [[0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]]  # world = W atlas (crates/arm_builder/src/atlas.rs)


def main():
    with open(C.OUT) as fh:
        seating = json.load(fh)
    fit_path = arg("--fit", os.path.join(HERE, "out_joint_fit.json"))
    out_path = arg("--out", OUT)
    with open(fit_path) as fh:
        fit = json.load(fh)
    adopted = seating["adopted"]
    ax = seating["rcs_axes_in_atlas"]
    RRm = [[ax["ulnar"][i], ax["volar"][i], ax["distal"][i]] for i in range(3)]
    o, line = JR.ulna_line()
    along = L.unit(line)
    length = L.norm(line)
    # the seat's directions, as joint_fit.py: the radius frame's radial axis made square to the ulna's line, and
    # volar square to both
    radial = JR.druj_direction(L.scale(ax["ulnar"], -1.0))
    volar = L.cross(along, radial)
    if L.dot(volar, ax["volar"]) < 0:
        volar = L.scale(volar, -1.0)
    s = fit["scalars_mm"]
    if s["L"] or s["p"]:
        raise SystemExit("the chosen fit moves the radius; the builder corrects the ulna only")
    if s.get("s", 0.0):
        raise SystemExit("the chosen fit reshapes the styloid; the builder has no rule for it (joint-round16.md)")
    seat = L.add(L.scale(radial, s["dr"]), L.scale(volar, s["dv"]))
    seat_world = [sum(W[i][k] * seat[k] for k in range(3)) * 1e-3 for i in range(3)]
    start, end = JR.RAMP_START * length, length - JR.HEAD_MM

    def corrected(V):
        out = []
        for v in V:
            w = min(1.0, max(0.0, (L.dot(L.sub(v, o), along) - start) / (end - start)))
            out.append(tuple(v[k] - s["c"] * w * along[k] + seat[k] * w for k in range(3)))
        return out

    atl = {b: C.atlas_obj.load(f) for b, f in C.ATLAS.items()}
    atl = {b: ([tuple(v) for v in V], F) for b, (V, F) in atl.items()}
    atl["Ulna"] = (corrected(atl["Ulna"][0]), atl["Ulna"][1])
    bones = {}
    meshes = {}
    for b in L.CARPALS:
        entry = dict(adopted["bones"][b])
        delta = fit["carpus_translation_atlas_mm"][b]
        entry["translation"] = [C.r9(x) for x in L.add(entry["translation"], delta)]
        entry["moved_from_carpus_round1_rcs_mm"] = [round(x, 3) for x in L.matvec(L.transpose(RRm), delta)]
        bones[b] = entry
        meshes[b] = C.Mesh(*atl[b]).moved(entry["rotation"], entry["translation"])
    for b in C.FIXED:
        meshes[b] = C.Mesh(*atl[b])
    windows = {tuple(k.split("-")): tuple(v["window"]) for k, v in adopted["gaps_mm"].items()}
    corrected = "--windows" in sys.argv
    if corrected:
        with open(arg("--windows", "")) as fh:
            bias_windows = json.load(fh)["pairs"]
        windows = {k: tuple(bias_windows["-".join(k)]["corrected_window_mm"]) for k in windows}
    gaps = {}
    print("pair | carpus round 1 | this fit | " + ("bias-corrected CT window" if corrected else "CT window")
          + " | inside")
    for k, (lo, hi) in windows.items():
        g = C.gap(meshes[k[0]], meshes[k[1]])[0]
        inside = lo - 0.005 <= g <= hi + 0.005
        gaps["-".join(k)] = {"atlas": adopted["gaps_mm"]["-".join(k)]["atlas"], "reseated": round(g, 2),
                             "window": [lo, hi], "inside": inside}
        print(f"{k[0]}-{k[1]} | {adopted['gaps_mm']['-'.join(k)]['reseated']:.2f} | {g:.2f} | {lo:.2f}-{hi:.2f} | "
              f"{'yes' if inside else 'NO'}")
    print(f"{sum(v['inside'] for v in gaps.values())} of {len(gaps)} inside")
    distal = ax["distal"]
    druj = C.gap(JR.clip(*atl["Radius"], distal, 45.0), JR.clip(*atl["Ulna"], distal, 45.0))[0]
    if corrected:
        lo, hi = bias_windows["Radius-Ulna"]["corrected_window_mm"]
        print(f"distal radio-ulnar space {druj:.2f} mm (bias-corrected CT {lo:.2f}-{hi:.2f})")
    else:
        print(f"distal radio-ulnar space {druj:.2f} mm (CT 0.12-0.28)")
    hand = bones["Capitate"]["translation"]
    out = {
        "schema_version": "1.0",
        "generated_by": "tools/research/jr15/write_seating.py",
        "report": "docs/plans/accurate-arm-baseline/reports/joint-round15.md",
        "sources": ["andreassen2026data", "bodyparts3d-2009"],
        "units": seating["units"],
        "meaning": ("The carpus and the ulna corrected together by one weighted fit of every measured forearm and "
                    "wrist relation (joint round 15, tools/research/jr15/joint_fit.py): every carpal's adopted pose "
                    "of carpus_seating.json translated by the fit, against the ulna shortened by `ulna.shortening_mm` "
                    "and its head moved by `ulna.seat_atlas_mm` into the radius's sigmoid notch (both by the arm "
                    "builder's ramp). `adopted` has carpus_seating.json's schema, so the arm builder reads either "
                    "file; it holds its ulna to `ulna`."),
        "ulna": {"shortening_mm": s["c"], "seat_atlas_mm": [round(x, 6) for x in seat],
                 "seat_world_m": [round(x, 9) for x in seat_world], "druj_space_mm": round(druj, 2),
                 "olecranon_mm": s.get("o", 0.0)},
        "rcs_axes_in_atlas": ax,
        "line_model": seating["line_model"],
        "adopted": dict(adopted, bones=bones, gaps_mm=gaps,
                        hand_translation_rcs_mm=[round(x, 2) for x in L.matvec(L.transpose(RRm), hand)]),
    }
    if "--fit" in sys.argv:
        # joint round 20: a staged seat from another fit (the built model's file keeps the text above)
        out["generated_by"] = "tools/research/jr15/write_seating.py " + " ".join(
            a for a in sys.argv[1:] if a != "--check")
        out["report"] = "docs/plans/accurate-arm-baseline/reports/joint-round20.md"
        out["sources"] = out["sources"] + ["trentadue2024", "miyamura2020", "moore2011carpal", "podolsky2019",
                                           "koff2003"]
        out["meaning"] = ("Staged, not the default (joint round 20). The carpus re-seated by the joint fit against "
                          "the CT joint spaces corrected for the CT surfaces' bias (joint round 19, "
                          "tools/research/jr19/out_ct_bias.json; derived), with the ulna held at the built model's "
                          "correction (joint_fit.py --ct-bias --hold-built --only 1): every carpal's adopted pose of "
                          "carpus_seating.json translated by that fit. `ulna` is the built model's, so the arm "
                          "builder's checks against biomech_arm::forearm_paths hold. `gaps_mm` windows are the "
                          "bias-corrected ones (tools/research/jr20/out_windows.json). Built as the variant "
                          "`carpus-ct-bias` (models/arm/variants.toml).")
    if JR.VB.directory() is not None:
        # own-mesh stage 4a: the same fit on the variant mean-bones' radius and ulna (KENOMA_BONES)
        out["report"] = "docs/plans/accurate-arm-baseline/reports/ownmesh-stage4a.md"
        out["sources"] = ["andreassen2026data", "bodyparts3d-2009", "multis-simtk"]
        out["meaning"] = ("Staged, the variant mean-bones (own-mesh stage 4a). The carpus re-seated by joint round "
                          "15's weighted fit of every measured forearm and wrist relation (joint_fit.py, the three CT "
                          "wrists carried onto the mean radius) against the MULTIS mean radius and ulna, in the frame "
                          "in which the builder seats the atlas carpus before moving it with the hand onto the mean "
                          "radius: every carpal's adopted pose of carpus_seating.json translated by that fit. `ulna` "
                          "is uncorrected: the mean ulna is built as measured.")
    text = json.dumps(out, indent=1) + "\n"
    if "--check" in sys.argv:
        with open(out_path) as fh:
            if fh.read() != text:
                raise SystemExit(f"{out_path} differs from what this script computes")
        print(f"{out_path} matches")
        return
    with open(out_path, "w") as fh:
        fh.write(text)
    print(f"wrote {os.path.relpath(out_path, C.ROOT)}; seat {', '.join(f'{x:.4f}' for x in seat)} atlas mm, world {seat_world} m; "
          f"hand {math.sqrt(sum(x * x for x in hand)):.2f} mm from the atlas")


if __name__ == "__main__":
    main()
