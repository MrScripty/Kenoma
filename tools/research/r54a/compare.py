#!/usr/bin/env python3
"""R54a: the Delft deposit's shoulder sites against the model's, checks against moatshe2018, and the proposed-site
table.

    python3 -I tools/research/r54a/compare.py <worktree root>

Reads tools/research/r54a/out/delft_sites.json and out/head_axis.json (written by delft_sites.py and head_axis.py
from committed files and the git-ignored deposit). Writes out/compare.json and
docs/plans/accurate-arm-baseline/reports/r54a-proposed-sites.csv.

Rules (constructed):
- Head-region humeral sites (the cuff) are proposed in mm from GH in sites.rs's humeral frame: the sexes weighted
  equally (the mean of the male specimens' mean and the female specimens' mean), band the between-specimen SD.
- Shaft sites (deltoid, pectoralis major, latissimus dorsi, teres major, coracobrachialis) are proposed as a fraction
  of |GH - mid(EL, EM)| along the frame's superior axis (the deposit's humeri are 269-309 mm in this frame, the atlas
  humerus 266 and the mean humerus 275, so a millimetre offset would carry the donors' length), with the anterior and
  lateral offsets in mm. sites.rs takes millimetres only; the mm on each bone are given too.
- Scapular sites in the ISB scapular frame from AA (forward, up, lateral), lateral also as a fraction of |AA - TS|.
- z: (model - measured mean) / between-specimen SD, per axis.
"""
import csv
import json
import math
import sys
from pathlib import Path

ATLAS_LEN = None
HEAD = ["supraspinatus", "infraspinatus", "teres_minor", "subscapularis"]
SHAFT = ["deltoid_clavicular", "deltoid_acromial", "deltoid_spinal", "pectoralis_major", "latissimus_dorsi",
         "teres_major", "coracobrachialis"]
MODEL_OF = {
    "supraspinatus": ["supraspinatus"], "infraspinatus": ["infraspinatus_superior", "infraspinatus_inferior"],
    "teres_minor": ["teres_minor"], "subscapularis": ["subscapularis_superior", "subscapularis_middle",
                                                      "subscapularis_inferior"],
    "deltoid_clavicular": ["deltoid_clavicular"], "deltoid_acromial": ["deltoid_acromial"],
    "deltoid_spinal": ["deltoid_spinal"],
    "pectoralis_major": ["pectoralis_major_clavicular", "pectoralis_major_sternocostal", "pectoralis_major_abdominal"],
    "latissimus_dorsi": ["latissimus_dorsi_superior", "latissimus_dorsi_middle", "latissimus_dorsi_inferior"],
    "teres_major": ["teres_major"], "coracobrachialis": ["coracobrachialis"],
}
SCAP_MODEL_OF = {
    "deltoid_clavicular": ["deltoid_clavicular"], "deltoid_acromial": ["deltoid_acromial"],
    "deltoid_spinal": ["deltoid_spinal"], "supraspinatus": ["supraspinatus"],
    "infraspinatus": ["infraspinatus_superior", "infraspinatus_inferior"], "teres_minor": ["teres_minor"],
    "subscapularis": ["subscapularis_superior", "subscapularis_middle", "subscapularis_inferior"],
    "teres_major": ["teres_major"], "coracobrachialis": ["coracobrachialis"], "biceps_short": ["biceps_short"],
    "biceps_long": ["biceps_long"], "triceps_long": ["triceps_long"],
}
ATLAS_SCAPULA_WIDTH = 113.3  # |AA - TS| on the atlas scapula as drawn (build report landmarks; our arithmetic)
# moatshe2018 (full, Table 3): centre-to-centre distances, mm (10 shoulders, 5 F 5 M, 52 y, Romer arm).
MOATSHE = {("deltoid", "pectoralis_major"): 43.5, ("deltoid", "latissimus_dorsi"): 58.5, ("deltoid", "teres_major"): 49.4,
           ("pectoralis_major", "latissimus_dorsi"): 17.8, ("pectoralis_major", "teres_major"): 16.4,
           ("latissimus_dorsi", "teres_major"): 15.7}


def mean(xs):
    return sum(xs) / len(xs)


def sd(xs):
    m = mean(xs)
    return math.sqrt(sum((x - m) ** 2 for x in xs) / (len(xs) - 1)) if len(xs) > 1 else float("nan")


def sex_equal(rows, key):
    m = [r[key] for r in rows if r["sex"] == "M"]
    f = [r[key] for r in rows if r["sex"] == "F"]
    if m and f:
        return 0.5 * (mean(m) + mean(f)), mean(m), mean(f)
    a = [r[key] for r in rows]
    return mean(a), (mean(m) if m else None), (mean(f) if f else None)


# Head-frame proposals (a frame sites.rs does not have yet: GH, the head's articular axis and its margin, the clock
# about the axis with 12 o'clock superior and 3 o'clock anterior). Distances are along the bone beyond the articular
# margin, mm. Arithmetic on the cited values; the reasoning is in the report, section 3.
CUFF = {
    # site: (clock source, beyond-margin mm, band, arithmetic)
    "supraspinatus": (8.65, "7.4-8.7", "capsule band at the supraspinatus's posterior edge 5.2 (momma2018 H6) + half "
                      "the tendon's medial-lateral length 6.9 / 2 (mochizuki2008, capsule excluded, the same group's "
                      "definition); dugas2002's definition (capsule within 1 mm, 12.7 / 2 + 1) gives 7.4"),
    "infraspinatus": (11.85, "7.0-11.9", "capsule band 6.75 (mean of momma2018 H6 5.2 and H5 8.3, the edges it spans) + "
                      "10.2 / 2 (mochizuki2008); dugas2002 13.4 / 2 = 6.7 including the capsule gives 7.0"),
    "teres_minor": (14.1, "14-28", "capsule band 8.4 (mean of momma2018 H4 8.5 and H5 8.3) + 11.4 / 2 (dugas2002); "
                    "dugas2002's largest margin-to-cuff distance 13.9 at the inferior teres minor; vanbeesel2025 28.4"),
    "subscapularis": (13.4, "12.8-13.4", "footprint-to-cartilage distance at its middle 5.4 (gabardo2024) + half its "
                      "largest width 16 / 2 (gabardo2024)"),
}
CAPSULE = {
    # line: (dekker2020 humeral clock span, momma2018 band width used, its arithmetic)
    "superior_glenohumeral": ((12 + 55 / 60, 13 + 40 / 60), 5.1, "momma2018 H1 (superior edge of subscapularis) 5.1"),
    "coracohumeral": ((11 + 55 / 60, 12 + 40 / 60), 5.15, "mean of momma2018 H1 5.1 and H6 5.2"),
    "middle_glenohumeral": ((2 + 10 / 60, 3 + 35 / 60), 7.9, "mean of momma2018 H1 5.1 and H2 10.7 (judged: it spans "
                            "the subscapularis's height)"),
    "inferior_glenohumeral_anterior": ((4 + 5 / 60, 5 + 10 / 60), 14.0, "mean of momma2018 H2 10.7 and H3 17.3"),
    "inferior_glenohumeral_posterior": ((7 + 40 / 60, 8 + 50 / 60), 12.9, "mean of momma2018 H3 17.3 and H4 8.5"),
    "posterior_capsule": (None, 8.4, "mean of momma2018 H4 8.5 and H5 8.3; clock 9:30 kept (judged, no source)"),
}


def head_rows(out_dir, res):
    vb = json.loads((out_dir / "vanbeesel_head.json").read_text())["footprints"]
    ha = json.loads((out_dir / "head_axis.json").read_text())
    model_cuff = {}
    for r in ha["model_humeral"]:
        base = {"infraspinatus_superior": "infraspinatus", "infraspinatus_inferior": "infraspinatus",
                "subscapularis_superior": "subscapularis", "subscapularis_middle": "subscapularis",
                "subscapularis_inferior": "subscapularis"}.get(r["muscle"], r["muscle"])
        model_cuff.setdefault(base, []).append(r)
    rows = []
    res["head_frame"] = {"cuff": {}, "capsule": {}}
    for name, (beyond, band, how) in CUFF.items():
        fp = vb[name]
        mods = model_cuff.get(name, [])
        mtxt = "; ".join(f"{m['muscle']}: {m['atlas']['clock']:.2f} h, {m['atlas']['beyond_margin_mm']:+.1f} mm "
                         f"(mean {m['mean']['clock']:.2f} h, {m['mean']['beyond_margin_mm']:+.1f})" for m in mods)
        res["head_frame"]["cuff"][name] = {"clock": fp["centroid_clock"], "beyond_margin_mm": beyond,
                                           "vanbeesel_beyond_margin_mm": fp["centroid_beyond_margin_mm"], "model": mtxt}
        rows.append({
            "site": f"{name} humeral insertion centroid", "bone": "humerus",
            "frame": "head (new): GH, articular axis and margin, clock 12 superior 3 anterior",
            "proximal": f"clock {fp['centroid_clock']:.2f} h", "anterior_mm": "",
            "lateral_mm": f"{beyond:.1f} mm beyond the articular margin (on the bone, outward along the ray from GH)",
            "band_sd": f"clock span {fp['clock_range'][0]:.1f}-{fp['clock_range'][1]:.1f} h; distance {band} mm",
            "by_sex": "not split in any source used",
            "n": "clock: 1 M (vanbeesel2025); distance: see sources", "label": "derived (clock n 1; distance arithmetic)",
            "source": f"vanbeesel2025 (clock; its centroid {fp['centroid_beyond_margin_mm']:.1f} mm beyond); {how}",
            "model_atlas_z": mtxt, "model_mean_z": "",
            "like_for_like": "distances: yes (from the articular margin, as measured); clock: our rule on one specimen",
        })
    for name, (span, width, how) in CAPSULE.items():
        clock = (0.5 * (span[0] + span[1])) % 12 if span else 9.5
        m = next(r for r in ha["model_capsule"] if r["line"] == name)
        res["head_frame"]["capsule"][name] = {"clock": clock, "beyond_margin_mm": width / 2,
                                              "model_atlas": m["atlas"], "model_mean": m["mean"]}
        rows.append({
            "site": f"{name} humeral end (centre of its attachment band)", "bone": "humerus",
            "frame": "head (new): GH, articular axis and margin, clock 12 superior 3 anterior",
            "proximal": f"clock {clock:.2f} h" + (f" (span {span[0] % 12:.2f}-{span[1] % 12:.2f})" if span else " (judged)"),
            "anterior_mm": "", "lateral_mm": f"{width / 2:.2f} mm beyond the articular margin (half the band width)",
            "band_sd": f"band 0 to {width:.1f} mm beyond the margin; inferior capsule up to 20 mm (sugalski2005)",
            "by_sex": "not split", "n": "dekker2020 10 shoulders (abstract); momma2018 9 shoulders (4 M 7 F donors)",
            "label": "derived" if span else "judged clock, derived distance",
            "source": f"dekker2020 (clock span along the cartilage margin, abstract); {how}",
            "model_atlas_z": f"atlas {m['atlas']['clock']:.2f} h, {m['atlas']['beyond_margin_mm']:+.1f} mm; "
                             f"mean {m['mean']['clock']:.2f} h, {m['mean']['beyond_margin_mm']:+.1f} mm",
            "model_mean_z": "",
            "like_for_like": "yes for the measured definitions; the model's rule is measured from the glenoid's "
                             "facing direction, not the head's axis (not like for like)",
        })
    return rows


def main():
    root = Path(sys.argv[1]).resolve()
    out_dir = root / "tools/research/r54a/out"
    d = json.loads((out_dir / "delft_sites.json").read_text())
    per = d["per_specimen"]
    model = {r["muscle"]: r for r in d["model"]["humeral"]}
    mscap = {r["muscle"]: r for r in d["model"]["scapular"]}
    atlas_len = model["deltoid_acromial"]["atlas"]["humerus_length"]
    mean_len = model["deltoid_acromial"]["mean"]["humerus_length"]
    res = {"humeral": {}, "scapular": {}, "moatshe_check": {}, "lengths": {"atlas": atlas_len, "mean": mean_len}}
    table = []

    for name in HEAD + SHAFT:
        rows = per["humeral"][name]
        keys = ["proximal", "anterior", "lateral", "proximal_fraction"]
        stat = {k: {"sex_equal": sex_equal(rows, k)[0], "male": sex_equal(rows, k)[1], "female": sex_equal(rows, k)[2],
                    "sd": sd([r[k] for r in rows])} for k in keys}
        ms = MODEL_OF[name]
        comp = {}
        for col in ("atlas", "mean"):
            vals = {k: mean([model[m][col][k] for m in ms]) for k in keys}
            ln = atlas_len if col == "atlas" else mean_len
            want_prox = stat["proximal"]["sex_equal"] if name in HEAD else stat["proximal_fraction"]["sex_equal"] * ln
            band_prox = stat["proximal"]["sd"] if name in HEAD else stat["proximal_fraction"]["sd"] * ln
            comp[col] = {
                "model": vals,
                "z_proximal": (vals["proximal"] - want_prox) / band_prox,
                "z_anterior": (vals["anterior"] - stat["anterior"]["sex_equal"]) / stat["anterior"]["sd"],
                "z_lateral": (vals["lateral"] - stat["lateral"]["sex_equal"]) / stat["lateral"]["sd"],
                "proposed_proximal_mm_on_this_bone": want_prox,
                "distance_mm": math.dist([vals["proximal"], vals["anterior"], vals["lateral"]],
                                         [want_prox, stat["anterior"]["sex_equal"], stat["lateral"]["sex_equal"]]),
            }
        n = len(rows)
        nm = len([r for r in rows if r["sex"] == "M"])
        res["humeral"][name] = {"n": n, "men": nm, "women": n - nm, "stat": stat, "model": comp}
        table.append({
            "site": f"{name} humeral insertion centroid", "bone": "humerus", "frame": "humerus (sites.rs): from GH",
            "proximal": (f"{stat['proximal']['sex_equal']:.1f} mm" if name in HEAD
                         else f"{stat['proximal_fraction']['sex_equal']:.3f} of GH-epicondyle length "
                              f"(atlas {stat['proximal_fraction']['sex_equal'] * atlas_len:.1f} mm, "
                              f"mean {stat['proximal_fraction']['sex_equal'] * mean_len:.1f} mm)"),
            "anterior_mm": f"{stat['anterior']['sex_equal']:.1f}", "lateral_mm": f"{stat['lateral']['sex_equal']:.1f}",
            "band_sd": (f"{stat['proximal']['sd']:.1f} / {stat['anterior']['sd']:.1f} / {stat['lateral']['sd']:.1f} mm" if name in HEAD
                        else f"{stat['proximal_fraction']['sd']:.3f} / {stat['anterior']['sd']:.1f} / {stat['lateral']['sd']:.1f} mm"),
            "by_sex": (f"M {stat['proximal']['male']:.1f}, {stat['anterior']['male']:.1f}, {stat['lateral']['male']:.1f}; "
                       f"F {stat['proximal']['female']:.1f}, {stat['anterior']['female']:.1f}, {stat['lateral']['female']:.1f}"
                       if name in HEAD else
                       f"M {stat['proximal_fraction']['male']:.3f}, {stat['anterior']['male']:.1f}, {stat['lateral']['male']:.1f}; "
                       f"F {stat['proximal_fraction']['female']:.3f}, {stat['anterior']['female']:.1f}, {stat['lateral']['female']:.1f}"),
            "n": f"{n} ({nm} M, {n - nm} F)", "label": "derived",
            "source": "veeger2024-4tu (VU study, 1991-92 dissections); kleinbreteler1996 (l1091r)",
            "model_atlas_z": f"{comp['atlas']['z_proximal']:+.1f} / {comp['atlas']['z_anterior']:+.1f} / {comp['atlas']['z_lateral']:+.1f}",
            "model_mean_z": f"{comp['mean']['z_proximal']:+.1f} / {comp['mean']['z_anterior']:+.1f} / {comp['mean']['z_lateral']:+.1f}",
            "like_for_like": "frame: yes (GH sphere centre, EL, EM); GH fitted with larger radii than CT (judged near)"
                             if name in HEAD else "frame: yes; proximal scaled by length (sites.rs needs a fraction option)",
        })

    for name, ms in SCAP_MODEL_OF.items():
        rows = per["scapular"].get(name)
        if not rows:
            continue
        for r in rows:
            r["lateral_fraction"] = r["lateral"] / r["scapula_width"]
        keys = ["forward", "up", "lateral", "lateral_fraction"]
        stat = {k: {"sex_equal": sex_equal(rows, k)[0], "sd": sd([r[k] for r in rows])} for k in keys}
        vals = {k: mean([mscap[m]["atlas"][k] for m in ms]) for k in ("forward", "up", "lateral")}
        vals["lateral_fraction"] = vals["lateral"] / ATLAS_SCAPULA_WIDTH
        z = {k: (vals[k] - stat[k]["sex_equal"]) / stat[k]["sd"] for k in ("forward", "up", "lateral_fraction")}
        n = len(rows)
        nm = len([r for r in rows if r["sex"] == "M"])
        res["scapular"][name] = {"n": n, "men": nm, "stat": stat, "model_atlas": vals, "z": z}
        table.append({
            "site": f"{name} scapular origin centroid", "bone": "scapula", "frame": "ISB scapula: from AA",
            "proximal": f"up {stat['up']['sex_equal']:.1f} mm",
            "anterior_mm": f"forward {stat['forward']['sex_equal']:.1f}",
            "lateral_mm": f"{stat['lateral']['sex_equal']:.1f} ({stat['lateral_fraction']['sex_equal']:.3f} of AA-TS; "
                          f"atlas {stat['lateral_fraction']['sex_equal'] * ATLAS_SCAPULA_WIDTH:.1f})",
            "band_sd": f"{stat['forward']['sd']:.1f} / {stat['up']['sd']:.1f} / {stat['lateral']['sd']:.1f} mm",
            "by_sex": "", "n": f"{n} ({nm} M, {n - nm} F)", "label": "derived",
            "source": "veeger2024-4tu; kleinbreteler1996",
            "model_atlas_z": f"fwd {z['forward']:+.1f} / up {z['up']:+.1f} / lat {z['lateral_fraction']:+.1f}",
            "model_mean_z": "same scapula", "like_for_like": "frame: yes (ISB AA, TS, AI on both)",
        })

    # moatshe2018 check: centre-to-centre distances from the deposit's centroids, per specimen, against Table 3.
    import itertools
    sp = {}
    for name in ["deltoid_clavicular", "deltoid_acromial", "deltoid_spinal", "pectoralis_major", "latissimus_dorsi",
                 "teres_major"]:
        for r in per["humeral"][name]:
            sp.setdefault(r["specimen"], {})[name] = r
    for (a, b), want in MOATSHE.items():
        dists = []
        for s, rs in sp.items():
            def pt(n):
                if n == "deltoid":
                    parts = [rs[k] for k in ("deltoid_clavicular", "deltoid_acromial", "deltoid_spinal") if k in rs]
                    return [mean([p[k] for p in parts]) for k in ("proximal", "anterior", "lateral")]
                return [rs[n][k] for k in ("proximal", "anterior", "lateral")]
            if (a == "deltoid" or a in rs) and b in rs:
                dists.append(math.dist(pt(a), pt(b)))
        res["moatshe_check"][f"{a}-{b}"] = {"deposit_mean": mean(dists), "deposit_sd": sd(dists), "n": len(dists),
                                             "moatshe2018": want}
    table += head_rows(out_dir, res)
    (out_dir / "compare.json").write_text(json.dumps(res, indent=1) + "\n")
    path = root / "docs/plans/accurate-arm-baseline/reports/r54a-proposed-sites.csv"
    with path.open("w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(table[0].keys()))
        w.writeheader()
        w.writerows(table)
    print(f"lengths: atlas {atlas_len:.1f}, mean {mean_len:.1f} mm")
    for name, r in res["humeral"].items():
        s = r["stat"]
        print(f"{name:20s} n{r['n']} prox {s['proximal']['sex_equal']:7.1f}({s['proximal']['sd']:4.1f}) frac "
              f"{s['proximal_fraction']['sex_equal']:.3f}({s['proximal_fraction']['sd']:.3f}) ant {s['anterior']['sex_equal']:6.1f}"
              f"({s['anterior']['sd']:4.1f}) lat {s['lateral']['sex_equal']:6.1f}({s['lateral']['sd']:4.1f}) | atlas z "
              f"{r['model']['atlas']['z_proximal']:+.1f} {r['model']['atlas']['z_anterior']:+.1f} {r['model']['atlas']['z_lateral']:+.1f}"
              f" d {r['model']['atlas']['distance_mm']:.1f} | mean z {r['model']['mean']['z_proximal']:+.1f} "
              f"{r['model']['mean']['z_anterior']:+.1f} {r['model']['mean']['z_lateral']:+.1f} d {r['model']['mean']['distance_mm']:.1f}")
    for name, r in res["scapular"].items():
        s = r["stat"]
        print(f"{name:20s} n{r['n']} fwd {s['forward']['sex_equal']:6.1f}({s['forward']['sd']:4.1f}) up {s['up']['sex_equal']:6.1f}"
              f"({s['up']['sd']:4.1f}) lat {s['lateral']['sex_equal']:7.1f}({s['lateral']['sd']:4.1f}) frac "
              f"{s['lateral_fraction']['sex_equal']:.3f} | model {r['model_atlas']['forward']:6.1f} {r['model_atlas']['up']:6.1f} "
              f"{r['model_atlas']['lateral']:7.1f} ({r['model_atlas']['lateral_fraction']:.3f}) z {r['z']['forward']:+.1f} "
              f"{r['z']['up']:+.1f} {r['z']['lateral_fraction']:+.1f}")
    for k, v in res["moatshe_check"].items():
        print(f"moatshe {k:36s} deposit {v['deposit_mean']:5.1f} ({v['deposit_sd']:4.1f}, n {v['n']}) vs {v['moatshe2018']}")


if __name__ == "__main__":
    main()
