#!/usr/bin/env python3
"""R25b CT lane (M1-M3): re-read the committed outputs and print every reported number, computed vs printed.

Usage (standard library only):
    python3 -I check_ct.py [out dir]        (default: the `out/` next to this script)

Reads out/m1_site_thickness.csv, m1_modality_diff.csv, m1_donor_segment_means.csv, m1_site_check.csv,
m1_elbow_profile.csv, m1_elbow_sites.csv, m2_filler_levels.csv, m2_humerus_levels.csv, m3_fat_volumes.csv (written by
m1a_site_thickness.py, m1_site_check.py, m1b_elbow_profile.py, wholearm.py and m3_fat_volumes.py from MULTIS in vitro
data, CC BY 4.0, `multis-simtk`, `schimmoeller2020`). Each number reported to the lane is recomputed here from those
files and compared with the value printed in the report (PRINTED below, at the printed precision). Exit 1 on any
mismatch or missing value.
"""
import csv
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
DONORS = ["004", "005", "006", "007", "008", "009", "010", "011", "012"]
R14F = ["0.25", "0.36", "0.5", "0.63", "0.75", "0.82", "0.9", "0.95", "1.0"]

# name: printed value (as in the report); precision = the number of decimals printed
PRINTED = {
    "diff_CT-US_skin_mean": (0.21, 2),
    "diff_CT-US_skin_sd": (0.38, 2),
    "diff_CT-US_fat_mean": (1.05, 2),
    "diff_CT-US_fat_sd": (3.41, 2),
    "diff_MR-US_skin_mean": (0.37, 2),
    "diff_MR-US_skin_sd": (0.55, 2),
    "diff_MR-US_fat_mean": (1.62, 2),
    "diff_MR-US_fat_sd": (3.57, 2),
    "diff_CT-MR_skin_mean": (-0.155, 3),
    "diff_CT-MR_skin_sd": (0.54, 2),
    "diff_CT-MR_fat_mean": (-0.56, 2),
    "diff_CT-MR_fat_sd": (1.45, 2),
    "cohort_US_UA_fat_mean": (9.14, 2),
    "cohort_US_UA_fat_sd": (3.13, 2),
    "cohort_US_LA_fat_mean": (4.05, 2),
    "cohort_US_LA_fat_sd": (1.4, 2),
    "cohort_US_skin_mean": (1.09, 2),
    "cohort_CT_UA_fat_mean": (11.0, 2),
    "cohort_CT_UA_fat_sd": (3.74, 2),
    "cohort_CT_LA_fat_mean": (4.3, 2),
    "cohort_CT_LA_fat_sd": (1.44, 2),
    "cohort_CT_skin_mean": (1.3, 2),
    "cohort_MR_UA_fat_mean": (11.57, 2),
    "cohort_MR_UA_fat_sd": (3.61, 2),
    "cohort_MR_LA_fat_mean": (4.81, 2),
    "cohort_MR_LA_fat_sd": (1.69, 2),
    "cohort_MR_skin_mean": (1.46, 2),
    "d004_bmi": (23.8, 1),
    "d004_CT_UA_fat": (16.6, 1),
    "d004_CT_LA_fat": (6.1, 1),
    "d005_bmi": (24.0, 1),
    "d005_CT_UA_fat": (13.0, 1),
    "d005_CT_LA_fat": (5.6, 1),
    "d006_bmi": (24.4, 1),
    "d006_CT_UA_fat": (8.7, 1),
    "d006_CT_LA_fat": (5.1, 1),
    "d007_bmi": (24.9, 1),
    "d007_CT_UA_fat": (13.2, 1),
    "d007_CT_LA_fat": (4.1, 1),
    "d008_bmi": (20.9, 1),
    "d008_CT_UA_fat": (10.4, 1),
    "d008_CT_LA_fat": (3.1, 1),
    "d009_bmi": (19.2, 1),
    "d009_CT_UA_fat": (5.0, 1),
    "d009_CT_LA_fat": (1.6, 1),
    "d010_bmi": (21.4, 1),
    "d010_CT_UA_fat": (15.1, 1),
    "d010_CT_LA_fat": (5.3, 1),
    "d011_bmi": (25.0, 1),
    "d011_CT_UA_fat": (8.7, 1),
    "d011_CT_LA_fat": (3.3, 1),
    "d012_bmi": (23.1, 1),
    "d012_CT_UA_fat": (8.2, 1),
    "d012_CT_LA_fat": (4.5, 1),
    "check_n": (176.0, 0),
    "check_diff_mean": (-0.46, 2),
    "check_diff_sd": (2.17, 2),
    "check_r": (0.93, 2),
    "d004_m1c_upperarm": (16.7, 1),
    "d004_m1c_forearm": (5.8, 1),
    "d004_elbow_mean": (8.3, 1),
    "d004_elbow_l0": (6.7, 1),
    "d004_elbow_minlevel_mean": (6.3, 1),
    "d004_elbow_minlevel_mm": (-6.0, 0),
    "d004_elbow_minlevel_over_CT_UA": (0.38, 2),
    "d004_olecranon": (0.8, 1),
    "d004_medial_epicondyle": (9.0, 1),
    "d004_cubital_fossa": (6.0, 1),
    "d004_m2_shaft_mid": (0.049, 3),
    "d004_humerus_span": (230.0, 0),
    "d004_pads_total_cm3": (2.58, 2),
    "d004_pad_anterior_cm3": (1.49, 2),
    "d004_pad_posterior_cm3": (1.09, 2),
    "d004_cubital_fossa_cm3": (1.4, 1),
    "d004_cubital_fossa_wide_cm3": (2.0, 1),
    "d004_posterior_subcut_cm3": (34.1, 1),
    "d005_m1c_upperarm": (13.1, 1),
    "d005_m1c_forearm": (5.1, 1),
    "d005_elbow_mean": (6.4, 1),
    "d005_elbow_l0": (5.3, 1),
    "d005_elbow_minlevel_mean": (4.2, 1),
    "d005_elbow_minlevel_mm": (-39.0, 0),
    "d005_elbow_minlevel_over_CT_UA": (0.33, 2),
    "d005_olecranon": (0.1, 1),
    "d005_medial_epicondyle": (6.8, 1),
    "d005_cubital_fossa": (5.0, 1),
    "d005_m2_shaft_mid": (0.052, 3),
    "d005_humerus_span": (262.0, 0),
    "d005_pads_total_cm3": (3.2, 2),
    "d005_pad_anterior_cm3": (2.04, 2),
    "d005_pad_posterior_cm3": (1.16, 2),
    "d005_cubital_fossa_cm3": (2.1, 1),
    "d005_cubital_fossa_wide_cm3": (3.2, 1),
    "d005_posterior_subcut_cm3": (25.0, 1),
    "d006_m1c_upperarm": (8.9, 1),
    "d006_m1c_forearm": (2.4, 1),
    "d006_elbow_mean": (4.0, 1),
    "d006_elbow_l0": (2.4, 1),
    "d006_elbow_minlevel_mean": (2.0, 1),
    "d006_elbow_minlevel_mm": (-12.0, 0),
    "d006_elbow_minlevel_over_CT_UA": (0.23, 2),
    "d006_olecranon": (0.1, 1),
    "d006_medial_epicondyle": (2.9, 1),
    "d006_cubital_fossa": (2.6, 1),
    "d006_m2_shaft_mid": (0.035, 3),
    "d006_humerus_span": (261.0, 0),
    "d006_pads_total_cm3": (2.32, 2),
    "d006_pad_anterior_cm3": (1.5, 2),
    "d006_pad_posterior_cm3": (0.82, 2),
    "d006_cubital_fossa_cm3": (2.7, 1),
    "d006_cubital_fossa_wide_cm3": (4.0, 1),
    "d006_posterior_subcut_cm3": (8.5, 1),
    "d007_m1c_upperarm": (9.7, 1),
    "d007_m1c_forearm": (1.4, 1),
    "d007_elbow_mean": (6.4, 1),
    "d007_elbow_l0": (7.1, 1),
    "d007_elbow_minlevel_mean": (3.0, 1),
    "d007_elbow_minlevel_mm": (-12.0, 0),
    "d007_elbow_minlevel_over_CT_UA": (0.23, 2),
    "d007_olecranon": (0.0, 1),
    "d007_medial_epicondyle": (5.3, 1),
    "d007_cubital_fossa": (8.7, 1),
    "d007_m2_shaft_mid": (0.091, 3),
    "d007_humerus_span": (233.0, 0),
    "d007_pads_total_cm3": (2.66, 2),
    "d007_pad_anterior_cm3": (1.28, 2),
    "d007_pad_posterior_cm3": (1.37, 2),
    "d007_cubital_fossa_cm3": (1.4, 1),
    "d007_cubital_fossa_wide_cm3": (2.4, 1),
    "d007_posterior_subcut_cm3": (8.0, 1),
    "d008_m1c_upperarm": (12.4, 1),
    "d008_m1c_forearm": (3.5, 1),
    "d008_elbow_mean": (5.8, 1),
    "d008_elbow_l0": (5.0, 1),
    "d008_elbow_minlevel_mean": (3.4, 1),
    "d008_elbow_minlevel_mm": (-21.0, 0),
    "d008_elbow_minlevel_over_CT_UA": (0.33, 2),
    "d008_olecranon": (0.1, 1),
    "d008_medial_epicondyle": (8.1, 1),
    "d008_cubital_fossa": (6.2, 1),
    "d008_m2_shaft_mid": (0.044, 3),
    "d008_humerus_span": (290.0, 0),
    "d008_pads_total_cm3": (4.37, 2),
    "d008_pad_anterior_cm3": (2.52, 2),
    "d008_pad_posterior_cm3": (1.84, 2),
    "d008_cubital_fossa_cm3": (3.0, 1),
    "d008_cubital_fossa_wide_cm3": (3.9, 1),
    "d008_posterior_subcut_cm3": (30.8, 1),
    "d009_m1c_upperarm": (3.4, 1),
    "d009_m1c_forearm": (0.3, 1),
    "d009_elbow_mean": (2.0, 1),
    "d009_elbow_l0": (1.0, 1),
    "d009_elbow_minlevel_mean": (0.2, 1),
    "d009_elbow_minlevel_mm": (-12.0, 0),
    "d009_elbow_minlevel_over_CT_UA": (0.03, 2),
    "d009_olecranon": (0.1, 1),
    "d009_medial_epicondyle": (2.3, 1),
    "d009_cubital_fossa": (0.5, 1),
    "d009_m2_shaft_mid": (0.035, 3),
    "d009_humerus_span": (299.0, 0),
    "d009_pads_total_cm3": (3.48, 2),
    "d009_pad_anterior_cm3": (2.28, 2),
    "d009_pad_posterior_cm3": (1.2, 2),
    "d009_cubital_fossa_cm3": (2.9, 1),
    "d009_cubital_fossa_wide_cm3": (3.9, 1),
    "d009_posterior_subcut_cm3": (7.8, 1),
    "d010_m1c_upperarm": (19.1, 1),
    "d010_m1c_forearm": (2.2, 1),
    "d010_elbow_mean": (9.6, 1),
    "d010_elbow_l0": (7.5, 1),
    "d010_elbow_minlevel_mean": (5.8, 1),
    "d010_elbow_minlevel_mm": (-6.0, 0),
    "d010_elbow_minlevel_over_CT_UA": (0.38, 2),
    "d010_olecranon": (1.5, 1),
    "d010_medial_epicondyle": (9.1, 1),
    "d010_cubital_fossa": (9.5, 1),
    "d010_m2_shaft_mid": (0.061, 3),
    "d010_humerus_span": (254.0, 0),
    "d010_pads_total_cm3": (3.52, 2),
    "d010_pad_anterior_cm3": (2.08, 2),
    "d010_pad_posterior_cm3": (1.44, 2),
    "d010_cubital_fossa_cm3": (2.9, 1),
    "d010_cubital_fossa_wide_cm3": (4.4, 1),
    "d010_posterior_subcut_cm3": (23.6, 1),
    "d011_m1c_upperarm": (8.6, 1),
    "d011_m1c_forearm": (1.7, 1),
    "d011_elbow_mean": (3.7, 1),
    "d011_elbow_l0": (3.4, 1),
    "d011_elbow_minlevel_mean": (1.4, 1),
    "d011_elbow_minlevel_mm": (-12.0, 0),
    "d011_elbow_minlevel_over_CT_UA": (0.17, 2),
    "d011_olecranon": (0.7, 1),
    "d011_medial_epicondyle": (2.4, 1),
    "d011_cubital_fossa": (3.1, 1),
    "d011_m2_shaft_mid": (0.024, 3),
    "d011_humerus_span": (283.0, 0),
    "d011_pads_total_cm3": (3.16, 2),
    "d011_pad_anterior_cm3": (1.84, 2),
    "d011_pad_posterior_cm3": (1.31, 2),
    "d011_cubital_fossa_cm3": (5.1, 1),
    "d011_cubital_fossa_wide_cm3": (6.5, 1),
    "d011_posterior_subcut_cm3": (11.1, 1),
    "d012_m1c_upperarm": (8.7, 1),
    "d012_m1c_forearm": (2.2, 1),
    "d012_elbow_mean": (3.0, 1),
    "d012_elbow_l0": (1.8, 1),
    "d012_elbow_minlevel_mean": (1.5, 1),
    "d012_elbow_minlevel_mm": (-3.0, 0),
    "d012_elbow_minlevel_over_CT_UA": (0.19, 2),
    "d012_olecranon": (0.0, 1),
    "d012_medial_epicondyle": (2.3, 1),
    "d012_cubital_fossa": (2.3, 1),
    "d012_m2_shaft_mid": (0.044, 3),
    "d012_humerus_span": (324.0, 0),
    "d012_pads_total_cm3": (3.79, 2),
    "d012_pad_anterior_cm3": (2.72, 2),
    "d012_pad_posterior_cm3": (1.07, 2),
    "d012_cubital_fossa_cm3": (4.8, 1),
    "d012_cubital_fossa_wide_cm3": (6.1, 1),
    "d012_posterior_subcut_cm3": (11.5, 1),
    "cohort_m1c_upperarm_over_CT_UA_mean": (1.0, 2),
    "cohort_olecranon_mean": (0.38, 2),
    "cohort_medial_epicondyle_mean": (5.4, 1),
    "cohort_cubital_fossa_mean": (4.9, 1),
    "cohort_minlevel_over_CT_UA_mean": (0.25, 2),
    "sens_ropen15_elbow_mean_change": (-0.29, 2),
    "sens_ropen15_elbow_max_abs_change": (0.52, 2),
    "first_run_minus_layer_mean": (-0.74, 2),
    "m2_shaft_mid_mean": (0.048, 3),
    "m3_pads_total_cm3_mean": (3.23, 2),
    "m3_pads_total_cm3_sd": (0.65, 2),
    "m3_pad_anterior_cm3_mean": (1.97, 2),
    "m3_pad_posterior_cm3_mean": (1.26, 2),
    "m3_cubital_fossa_cm3_mean": (2.9, 1),
    "m3_cubital_fossa_cm3_sd": (1.3, 1),
    "m3_cubital_fossa_wide_cm3_mean": (4.1, 1),
    "m3_cubital_fossa_wide_cm3_sd": (1.5, 1),
    "m3_posterior_subcut_cm3_mean": (17.8, 1),
    "m3_posterior_subcut_cm3_sd": (10.5, 1),
    "m3_dmax7_pads_total_mean": (3.19, 2),
    "m3_dmax13_pads_total_mean": (3.25, 2),
    "m2_0.25_filler_share_mean": (0.103, 3),
    "m2_0.25_share_mid_mean": (0.072, 3),
    "m2_0.25_share_loose_mean": (0.043, 3),
    "m2_0.25_share_mid_sd": (0.025, 3),
    "m2_0.36_filler_share_mean": (0.086, 3),
    "m2_0.36_share_mid_mean": (0.055, 3),
    "m2_0.36_share_loose_mean": (0.03, 3),
    "m2_0.36_share_mid_sd": (0.02, 3),
    "m2_0.5_filler_share_mean": (0.083, 3),
    "m2_0.5_share_mid_mean": (0.052, 3),
    "m2_0.5_share_loose_mean": (0.026, 3),
    "m2_0.5_share_mid_sd": (0.021, 3),
    "m2_0.63_filler_share_mean": (0.075, 3),
    "m2_0.63_share_mid_mean": (0.046, 3),
    "m2_0.63_share_loose_mean": (0.02, 3),
    "m2_0.63_share_mid_sd": (0.02, 3),
    "m2_0.75_filler_share_mean": (0.07, 3),
    "m2_0.75_share_mid_mean": (0.042, 3),
    "m2_0.75_share_loose_mean": (0.015, 3),
    "m2_0.75_share_mid_sd": (0.019, 3),
    "m2_0.82_filler_share_mean": (0.075, 3),
    "m2_0.82_share_mid_mean": (0.046, 3),
    "m2_0.82_share_loose_mean": (0.015, 3),
    "m2_0.82_share_mid_sd": (0.021, 3),
    "m2_0.9_filler_share_mean": (0.09, 3),
    "m2_0.9_share_mid_mean": (0.057, 3),
    "m2_0.9_share_loose_mean": (0.019, 3),
    "m2_0.9_share_mid_sd": (0.028, 3),
    "m2_0.95_filler_share_mean": (0.163, 3),
    "m2_0.95_share_mid_mean": (0.127, 3),
    "m2_0.95_share_loose_mean": (0.072, 3),
    "m2_0.95_share_mid_sd": (0.039, 3),
    "m2_1.0_filler_share_mean": (0.099, 3),
    "m2_1.0_share_mid_mean": (0.058, 3),
    "m2_1.0_share_loose_mean": (0.032, 3),
    "m2_1.0_share_mid_sd": (0.019, 3),
}


def rd(path):
    with open(path, newline="") as f:
        return list(csv.DictReader(f))


def mean(v):
    return sum(v) / len(v)


def sd(v):
    m = mean(v)
    return math.sqrt(sum((x - m) ** 2 for x in v) / (len(v) - 1))


def pearson(a, b):
    ma, mb = mean(a), mean(b)
    num = sum((x - ma) * (y - mb) for x, y in zip(a, b))
    return num / math.sqrt(sum((x - ma) ** 2 for x in a) * sum((y - mb) ** 2 for y in b))


def compute(out):
    c = {}
    # M1a: demographics, paired modality differences, donor segment means
    site = rd(os.path.join(out, "m1_site_thickness.csv"))
    for d in DONORS:
        r = next(x for x in site if x["donor"] == d)
        c[f"d{d}_age"] = float(r["age"])
        c[f"d{d}_bmi"] = float(r["bmi"])
    for r in rd(os.path.join(out, "m1_modality_diff.csv")):
        c[f"diff_{r['pair']}_{r['layer']}_mean"] = float(r["mean_diff"])
        c[f"diff_{r['pair']}_{r['layer']}_sd"] = float(r["sd_diff"])
    seg = rd(os.path.join(out, "m1_donor_segment_means.csv"))
    for r in seg:
        c[f"d{r['donor']}_{r['modality']}_{r['segment']}_fat"] = float(r["fat_mean"])
    for mod in ("US", "CT", "MR"):
        for sg in ("UA", "LA"):
            v = [float(r["fat_mean"]) for r in seg if r["modality"] == mod and r["segment"] == sg]
            c[f"cohort_{mod}_{sg}_fat_mean"] = mean(v)
            c[f"cohort_{mod}_{sg}_fat_sd"] = sd(v)
        v = [float(r["skin_mean"]) for r in seg if r["modality"] == mod]
        c[f"cohort_{mod}_skin_mean"] = mean(v)
    # M1 check: automatic vs manual CT at the sites (probe within 5 mm of the outline)
    chk = [r for r in rd(os.path.join(out, "m1_site_check.csv"))
           if r["diff_mm"] not in ("", "nan") and float(r["probe_to_skin_mm"]) <= 5.0]
    dd = [float(r["diff_mm"]) for r in chk]
    c["check_n"] = len(dd)
    c["check_diff_mean"] = mean(dd)
    c["check_diff_sd"] = sd(dd)
    c["check_r"] = pearson([float(r["manual_ct_fat_mm"]) for r in chk], [float(r["auto_fat_mm"]) for r in chk])
    # M1b: elbow profile (without the lateral sector)
    prof = rd(os.path.join(out, "m1_elbow_profile.csv"))
    sites = {r["donor"]: r for r in rd(os.path.join(out, "m1_elbow_sites.csv"))}
    for d in DONORS:
        p = [r for r in prof if r["donor"] == d]
        lv = {int(r["level_mm"]): float(r["fat_mean_nolat_mm"]) for r in p}
        c[f"d{d}_elbow_mean"] = mean(list(lv.values()))
        c[f"d{d}_elbow_l0"] = lv[0]
        lmin = min(lv, key=lambda k: lv[k])
        c[f"d{d}_elbow_minlevel_mean"] = lv[lmin]
        c[f"d{d}_elbow_minlevel_mm"] = lmin
        c[f"d{d}_elbow_minlevel_over_CT_UA"] = lv[lmin] / c[f"d{d}_CT_UA_fat"]
        c[f"d{d}_elbow_minus39"] = lv[-39]
        c[f"d{d}_elbow_plus39"] = lv[39]
        s = sites[d]
        for k in ("olecranon", "medial_epicondyle", "lateral_epicondyle", "cubital_fossa"):
            c[f"d{d}_{k}"] = float(s[f"{k}_mean_mm"])
    for k in ("olecranon", "medial_epicondyle", "cubital_fossa"):
        v = [c[f"d{d}_{k}"] for d in DONORS]
        c[f"cohort_{k}_mean"] = mean(v)
        c[f"cohort_{k}_min"] = min(v)
        c[f"cohort_{k}_max"] = max(v)
    v = [c[f"d{d}_elbow_minlevel_over_CT_UA"] for d in DONORS]
    c["cohort_minlevel_over_CT_UA_mean"] = mean(v)
    # sensitivity: opening radius 1.5 mm instead of 2.0 (mean over donors of the change in the +-39 mm mean)
    sens = rd(os.path.join(out, "m1_elbow_profile_ropen1.5.csv"))
    dv = []
    for d in DONORS:
        m15 = mean([float(r["fat_mean_nolat_mm"]) for r in sens if r["donor"] == d])
        dv.append(m15 - c[f"d{d}_elbow_mean"])
    c["sens_ropen15_elbow_mean_change"] = mean(dv)
    c["sens_ropen15_elbow_max_abs_change"] = max(abs(x) for x in dv)
    v = [float(r["first_run_mean_mm"]) - float(r["fat_mean_mm"]) for r in prof]
    c["first_run_minus_layer_mean"] = mean(v)
    # M2: filler shares at the R14f levels
    lev = rd(os.path.join(out, "m2_filler_levels.csv"))
    for L in R14F:
        rows = [r for r in lev if r["level"] == L]
        for k in ("filler_share", "share_mid", "share_loose"):
            v = [float(r[k]) for r in rows]
            c[f"m2_{L}_{k}_mean"] = mean(v)
            c[f"m2_{L}_{k}_sd"] = sd(v)
        c[f"m2_{L}_n"] = len(rows)
    shaft = [float(r["share_mid"]) for r in lev if r["level"] in ("0.36", "0.5", "0.63", "0.75", "0.82")]
    c["m2_shaft_mid_mean"] = mean(shaft)
    for d in DONORS:
        v = [float(r["share_mid"]) for r in lev if r["donor"] == d and r["level"] in ("0.36", "0.5", "0.63", "0.75",
                                                                                     "0.82")]
        c[f"d{d}_m2_shaft_mid"] = mean(v)
    for r in rd(os.path.join(out, "m2_humerus_levels.csv")):
        c[f"d{r['donor']}_humerus_span"] = float(r["span_z_mm"])
        c[f"d{r['donor']}_humerus_tilt"] = float(r["tilt_deg"])
    # M1c: whole-arm fat (all valid rays), upper arm f 0.25-0.85 and forearm 40-150 mm distal
    bud = rd(os.path.join(out, "m2_filler_budget.csv"))
    for d in DONORS:
        ua = [float(r["fat_mean_mm"]) for r in bud if r["donor"] == d and 0.25 <= float(r["f"]) <= 0.85]
        fa = [float(r["fat_mean_mm"]) for r in bud
              if r["donor"] == d and -150.0 <= float(r["mm_from_epicondyles"]) <= -40.0]
        c[f"d{d}_m1c_upperarm"] = mean(ua)
        c[f"d{d}_m1c_forearm"] = mean(fa)
        c[f"d{d}_m1c_upperarm_over_CT_UA"] = mean(ua) / c[f"d{d}_CT_UA_fat"]
    v = [c[f"d{d}_m1c_upperarm_over_CT_UA"] for d in DONORS]
    c["cohort_m1c_upperarm_over_CT_UA_mean"] = mean(v)
    # M3
    vol = rd(os.path.join(out, "m3_fat_volumes.csv"))
    for k in ("pads_total_cm3", "pad_anterior_cm3", "pad_posterior_cm3", "cubital_fossa_cm3", "cubital_fossa_wide_cm3",
              "posterior_subcut_cm3"):
        v = [float(r[k]) for r in vol]
        c[f"m3_{k}_mean"] = mean(v)
        c[f"m3_{k}_sd"] = sd(v)
        c[f"m3_{k}_min"] = min(v)
        c[f"m3_{k}_max"] = max(v)
        for r in vol:
            c[f"d{r['donor']}_{k}"] = float(r[k])
    for dm in ("7", "13"):
        v = [float(r["pads_total_cm3"]) for r in rd(os.path.join(out, f"m3_fat_volumes_dmax{dm}.csv"))]
        c[f"m3_dmax{dm}_pads_total_mean"] = mean(v)
    return c


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else os.path.join(HERE, "out")
    c = compute(out)
    bad = 0
    for k, v in c.items():
        if k in PRINTED:
            pv, prec = PRINTED[k]
            ok = abs(round(v, prec) - pv) < 0.5 * 10 ** (-prec) + 1e-9
            print(f"{k}: computed {v:.{prec}f}  printed {pv:.{prec}f}  {'ok' if ok else 'MISMATCH'}")
            bad += not ok
        else:
            print(f"{k}: computed {v:.4f}  (not printed)")
    for k in PRINTED:
        if k not in c:
            print(f"{k}: printed but not computed  MISSING")
            bad += 1
    print("all printed values match" if not bad else f"{bad} mismatch(es)")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
