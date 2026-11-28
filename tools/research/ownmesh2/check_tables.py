#!/usr/bin/env python3
"""Own-mesh stage 2: the tables of the shape models and of their measurement check (standard library only).

    python3 -I tools/research/ownmesh2/check_tables.py [--write]

Reads `models/imaging/multis-invitro/shape/shape_model.json` (written by `crates/bone_shape`), this folder's
`out/<case>_measure.json` (`measure_shapes.py`), stage 1's per-donor voxel readings, atlas row and sensitivity runs
(`../ownmesh1/out/`), and the joint fit's relations (`../jr15/joint_fit.py`, read with `ast` by stage 1's
`tables.relations`, not run). Prints the tables; --write also writes them to `out_tables.txt` and the per-quantity
comparison to `ownmesh2_measures.csv`.
"""
import csv
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(HERE, "..", "ownmesh1"))
import tables as T1  # noqa: E402  (stage 1's quantity list and helpers)

OUT = os.path.join(HERE, "out")
STAGE1 = os.path.join(HERE, "..", "ownmesh1", "out")
MODEL = os.path.join(ROOT, "models", "imaging", "multis-invitro", "shape", "shape_model.json")
DONORS = T1.DONORS
# Quantities whose rule needs the forearm's posture (stage 1 section 7.6): the mean placement is a mean pose.
POSTURE = {"coronoid_head_top", "coronoid_rim_plane", "olecranon_projection", "variance", "styloid_radius_shaft",
           "radial_styloid", "rotation_proxy_deg", "flexion_to_forearm_deg"}


def load(path):
    return json.load(open(path)) if os.path.exists(path) else None


def fmt(x, k=2, sign=False):
    if x is None:
        return ""
    return f"{x:+.{k}f}" if sign else f"{x:.{k}f}"


def main():
    model = load(MODEL)
    voxel = {d: load(os.path.join(STAGE1, f"d{d}_measure.json")) for d in DONORS}
    atlas = load(os.path.join(STAGE1, "atlas_measure.json"))
    mesh = {d: load(os.path.join(OUT, f"mesh_{d}_measure.json")) for d in DONORS}
    fit = {d: load(os.path.join(OUT, f"fit_{d}_measure.json")) for d in DONORS}
    mean = load(os.path.join(OUT, "mean_measure.json"))
    sens = {d: load(os.path.join(STAGE1, f"d{d}_s250_m330_measure.json")) for d in T1.SENS_DONORS}
    rel = T1.relations()
    lines = []

    def p(s=""):
        lines.append(s)
        print(s)

    p("Own-mesh stage 2: shape models of the humerus, ulna and radius, MULTIS in vitro n 9 (4 F, 5 M, 39-65 y)")
    if model:
        for bone, b in model["bones"].items():
            t = b["template"]
            p(f"\n## {bone}: template d{t['donor']}, {t['vertices']} vertices, {t['triangles']} triangles, Euler "
              f"{t['euler']}; edges p5/median/p95 {t['edge_mm']['p5']:.2f}/{t['edge_mm']['median']:.2f}/"
              f"{t['edge_mm']['p95']:.2f} mm; remeshed triangle centres to the donor's surface mean "
              f"{t['remeshed_centres_to_donor_surface']['mean']:.3f}, max {t['remeshed_centres_to_donor_surface']['max']:.3f} mm")
            p("  template choice, mean surface gap to the others after a landmark similarity (mm): " + ", ".join(
                f"{c['donor']} {c['gap']:.2f}" for c in t["choice_mean_gap_mm"]))
            p("  fit | donor Euler | start scale | both ways mean / p95 / max | fitted->donor mean / p95 | "
              "donor->fitted mean / p95 / max | folds (first pass) | volume ratio | landmark errors (mm)")
            first = {r["donor"]: f"{r['folded_triangles']}; both ways mean {r['both_ways']['mean']:.3f}"
                     for r in b["first_pass"]}
            p(f"  second pass: {b['second_pass_template']}; the mean's folds against it "
              f"{b['mean_folded_against_second_template']}, its Euler characteristic {b['mean_euler']}")
            for f in b["fits"]:
                bw, fd, df = f["both_ways"], f["fitted_to_donor"], f["donor_to_fitted"]
                lm = ", ".join(f"{k} {v:.2f}" for k, v in f["landmark_error_mm"].items())
                p(f"  {f['donor']} | {f['donor_euler']} | {f['start_scale']:.3f} | {bw['mean']:.3f} / {bw['p95']:.3f} "
                  f"/ {bw['max']:.2f} | {fd['mean']:.3f} / {fd['p95']:.3f} | {df['mean']:.3f} / {df['p95']:.3f} / "
                  f"{df['max']:.2f} | {f['folded_triangles']} ({first.get(f['donor'], '')}) | "
                  f"{f['volume_ratio']:.4f} | {lm}")
            for name, s in b["statistics"].items():
                p(f"  {name} ({'size kept' if name == 'form' else 'size removed'}): Procrustes "
                  f"{s['procrustes_iterations']} iterations; total variance {s['total_variance']:.6g}; kept modes "
                  f"{s['kept_modes']}")
                p("    mode | share | cumulative | RMS displacement at 1 SD" +
                  (" (mm)" if name == "form" else " (unit size)"))
                for k, m in enumerate(s["modes"]):
                    p(f"    {k + 1} | {m['share']:.3f} | {m['cumulative']:.3f} | {m['rms_displacement_at_1sd']:.4g}")
                p("    leave-one-out, modes | mean distance mm (SD over donors) | specificity mm")
                for row, spec in zip(s["leave_one_out"], s["specificity"]):
                    p(f"    {row['modes']} | {row['mean_distance']:.3f} ({row['sd']:.3f}) | {spec:.3f}")
                p("    scores (SD units) on modes 1-3: " + "; ".join(
                    f"{sc['donor']} {sc['meta']['sex']} {sc['meta']['age']:.0f} y {sc['meta']['height_cm']:.0f} cm: "
                    + " ".join(f"{x:+.2f}" for x in sc["scores_sd"][:3]) for sc in s["scores"]))

    p("\n## Measurement check: stage 1's rules on surfaces sampled 0.5 mm apart")
    p("voxels: stage 1's readings (n 9); fits: the fitted templates (n 9); surfaces: stage 1's meshes, measured as the "
      "fits (the donors with a surfaces case); STOP 250: stage 1's partial-volume band (largest change over 004, 008, "
      "012); mean shape - fits in SD of the fits")
    p("quantity | voxels mean +/- SD | fits mean +/- SD | fits - voxels, largest |.| (donor) | fit - surface by donor | "
      "surface - voxels by donor | STOP 250 | mean shape | mean shape - fits (SD) | atlas")
    rows = []
    for key, label, g, k in T1.Q:
        vx = {d: T1.value(voxel[d], g) for d in DONORS}
        ms = {d: T1.value(mesh[d], g) for d in DONORS if mesh[d]}
        ft = {d: T1.value(fit[d], g) for d in DONORS if fit[d]}
        vm, vsd, _ = T1.stats(list(vx.values()))
        fm, fsd, fn = T1.stats(list(ft.values()))
        fv = [(d, ft[d] - vx[d]) for d in ft if ft[d] is not None and vx[d] is not None]
        worst = max(fv, key=lambda t: abs(t[1])) if fv else None
        fit_surface = {d: ft[d] - ms[d] for d in ms if d in ft}
        surface_voxel = {d: ms[d] - vx[d] for d in ms}
        sv = [abs(T1.value(sens[d], g) - T1.value(voxel[d], g)) for d in T1.SENS_DONORS if sens[d]]
        band = max(sv) if sv else None
        mv = T1.value(mean, g) if mean else None
        z = (mv - fm) / fsd if mv is not None and fm is not None and fsd else None
        av = T1.value(atlas, g)
        flag = " (posture)" if key in POSTURE else ""

        def by_donor(m):
            return ", ".join(f"{d} {fmt(v, 2, True)}" for d, v in sorted(m.items()))

        p(f"{label}{flag} | {fmt(vm, k)} +/- {fmt(vsd, k)} | {fmt(fm, k)} +/- {fmt(fsd, k)} (n {fn}) | "
          f"{fmt(abs(worst[1]) if worst else None, 2)} ({worst[0] if worst else ''}) | {by_donor(fit_surface)} | "
          f"{by_donor(surface_voxel)} | {fmt(band, 2)} | {fmt(mv, k)} | {fmt(z, 2, True)} | {fmt(av, k)}")
        rows.append({"quantity": key, "label": label, "posture_dependent": key in POSTURE,
                     "voxel_mean": vm, "voxel_sd": vsd, "fit_mean": fm, "fit_sd": fsd, "fit_n": fn,
                     "fit_minus_voxel_largest": abs(worst[1]) if worst else None,
                     "fit_minus_voxel_largest_donor": worst[0] if worst else None,
                     "fit_minus_surface": "; ".join(f"{d} {v:.3f}" for d, v in sorted(fit_surface.items())),
                     "surface_minus_voxel": "; ".join(f"{d} {v:.3f}" for d, v in sorted(surface_voxel.items())),
                     "stop250_sensitivity": band, "mean_shape": mv, "mean_shape_minus_fits_sd": z, "atlas": av})

    p("\n## The joint fit's relations (`../jr15/joint_fit.py`) on the mean shape")
    pairs = [("difference", "difference"), ("styloid", "styloid_ulna_axis"), ("olecranon_span", "olecranon_span"),
             ("radius_m1", "radius_m1_extent"), ("ulna_m1", "ulna_m1_extent"), ("head_coronoid", "coronoid_head_top"),
             ("radial styloid beyond the distal rim", "radial_styloid"),
             ("olecranon tip beyond the radial head's top, ulna's axis", "olecranon_projection"),
             ("coronoid tip beyond the radial head's top, ulna's axis", "coronoid_head_top"),
             ("coronoid tip beyond the head's rim plane (R24b's Doornberg rule)", "coronoid_rim_plane"),
             ("trochlear notch arc", "notch_arc")]
    by = {r["quantity"]: r for r in rows}
    for rk, qk in pairs:
        t = rel.get(rk)
        r = by.get(qk)
        if t is None or r is None:
            continue
        mv, av = r["mean_shape"], r["atlas"]
        zm = (mv - t[0]) / t[1] if mv is not None else None
        za = (av - t[0]) / t[1] if av is not None else None
        p(f"  {rk}: target {t[0]} +/- {t[1]} | mean shape {fmt(mv)} ({fmt(zm, 2, True)} SD) | atlas {fmt(av)} "
          f"({fmt(za, 2, True)} SD)")
    if mean:
        p("\nmean shape frame checks: " + ", ".join(f"{k} {v}" for k, v in mean["frame_checks"].items()))
    if "--write" in sys.argv:
        with open(os.path.join(HERE, "out_tables.txt"), "w") as fh:
            fh.write("\n".join(lines) + "\n")
        with open(os.path.join(HERE, "ownmesh2_measures.csv"), "w", newline="") as fh:
            w = csv.DictWriter(fh, fieldnames=list(rows[0]))
            w.writeheader()
            for r in rows:
                w.writerow({k: (f"{v:.4f}" if isinstance(v, float) and not math.isnan(v) else v) for k, v in r.items()})


if __name__ == "__main__":
    main()
