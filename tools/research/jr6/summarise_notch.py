"""Summarise per-section notch measurements (measure_notch.py output) per donor.

Usage: python3 -I summarise_notch.py <sections.csv> <summary.csv>
Groove section = the section with the smallest r_deepest (the notch's guiding
ridge sits in the trochlear groove). Facet sections = groove -/+ 4 mm along the
axis (medial = towards smaller s_lateral). "Central" = groove +/- 5 mm.
"""
import csv
import statistics as st
import sys

rows = list(csv.DictReader(open(sys.argv[1])))
out = []
for reach in sorted({r["tip_reach_mm"] for r in rows}):
    for d in sorted({r["donor"] for r in rows}):
        R = [r for r in rows if r["donor"] == d and r["tip_reach_mm"] == reach]
        for r in R:
            for k, v in r.items():
                if k != "donor":
                    r[k] = float(v)
        g = min((r for r in R if abs(r["s_lateral_mm"]) < 12), key=lambda r: r["r_deepest_mm"])
        gs = g["s_lateral_mm"]
        by = {round(r["s_lateral_mm"]): r for r in R}
        cen = [r for r in R if abs(r["s_lateral_mm"] - gs) <= 5]
        med = by.get(round(gs - 4))
        lat = by.get(round(gs + 4))
        full = [r for r in R if r["arc_tip_to_tip_deg"] >= 140]
        def f(r, k):
            return "" if r is None else r[k]
        out.append(dict(
            donor=d, tip_reach_mm=reach, groove_s_lateral_mm=gs,
            notch_width_with_arc_ge_140_mm=len(full),
            groove_arc_deg=g["arc_tip_to_tip_deg"], groove_olecranon_tip_deg=g["theta_olecranon_tip_deg"],
            groove_coronoid_tip_deg=g["theta_coronoid_tip_deg"], groove_bisector_deg=g["bisector_deg"],
            groove_r_deepest_mm=g["r_deepest_mm"], groove_notch_radius_mm=g["notch_radius_fit_mm"],
            groove_depth_mm=g["depth_mm"], groove_chord_mm=g["chord_mm"],
            groove_arc_about_notch_circle_deg=g["arc_about_notch_circle_deg"],
            groove_r_olecranon_tip_mm=g["r_olecranon_tip_mm"], groove_r_coronoid_tip_mm=g["r_coronoid_tip_mm"],
            medial_facet_arc_deg=f(med, "arc_tip_to_tip_deg"), lateral_facet_arc_deg=f(lat, "arc_tip_to_tip_deg"),
            central_arc_median_deg=st.median(r["arc_tip_to_tip_deg"] for r in cen),
            central_arc_min_deg=min(r["arc_tip_to_tip_deg"] for r in cen),
            central_arc_max_deg=max(r["arc_tip_to_tip_deg"] for r in cen),
            central_bisector_median_deg=st.median(r["bisector_deg"] for r in cen),
            central_close_arc_median_deg=st.median(r["close_arc_deg"] for r in cen),
        ))
with open(sys.argv[2], "w", newline="") as fh:
    w = csv.DictWriter(fh, fieldnames=list(out[0].keys()))
    w.writeheader()
    w.writerows(out)
for o in out:
    print(o)
