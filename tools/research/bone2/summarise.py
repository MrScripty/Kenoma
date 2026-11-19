"""Summarise walls.py's sections: per donor, then across the donors.

Usage: python3 -I summarise.py <sections csv> <summary csv>

Standard library only. For the ulna and radius, the sections are grouped by
fraction of the bone's length, in bins of 0.1 from 0.2 to 0.8 and over the
model's diaphysis (0.2-0.8) and the reported shaft (0.25-0.75). For the
humerus, whose proximal end is potted in this set, by distance from its
distal end in 40 mm bins, and over the band 60-200 mm from it (the distal
two thirds of the shaft, as far as every donor's scan reaches).

A donor's value in a group is the mean of its sections there; the summary
gives the mean over donors, their SD (n - 1), the lowest and highest donor,
and n. Every quantity walls.py writes is summarised: the perimeter-weighted
wall (wall_mm), the model-equivalent wall (t_eq_mm), the cortical share, the
outline's area and perimeter. The per-donor rows for the model's groups are
written too, with each donor's sex, age, height and mass.
"""
import csv
import math
import sys

QUANTITIES = ["wall_mm", "t_eq_mm", "cortical_share", "area_mm2", "perimeter_mm",
              "cortical_area_mm2", "wall_p10_mm", "wall_p90_mm"]


def groups_for(row):
    out = []
    if row["bone"] == "humerus":
        d = float(row["from_distal_mm"])
        lo = int(d // 40) * 40
        out.append(f"{lo}-{lo + 40} mm from the distal end")
        if 60.0 <= d <= 200.0:
            out.append("60-200 mm from the distal end")
    else:
        f = float(row["fraction"])
        if 0.2 <= f < 0.8:
            lo = math.floor(f * 10) / 10
            out.append(f"{lo:.1f}-{lo + 0.1:.1f}")
        if 0.2 <= f <= 0.8:
            out.append("diaphysis 0.2-0.8")
        if 0.25 <= f <= 0.75:
            out.append("shaft 0.25-0.75")
    return out


def main():
    with open(sys.argv[1]) as f:
        rows = list(csv.DictReader(f))
    per_donor = {}
    people = {}
    lengths = {}
    for row in rows:
        people[row["donor"]] = (row["sex"], row["age_years"], row["height_cm"], row["mass_kg"])
        if row["length_mm"]:
            lengths[(row["donor"], row["bone"])] = float(row["length_mm"])
        for group in groups_for(row):
            key = (row["bone"], group, row["donor"])
            per_donor.setdefault(key, []).append(row)
    donor_means = {}
    for key, members in per_donor.items():
        donor_means[key] = {q: sum(float(m[q]) for m in members) / len(members) for q in QUANTITIES}
        donor_means[key]["sections"] = len(members)
    summary = {}
    for (bone, group, donor), means in donor_means.items():
        summary.setdefault((bone, group), []).append((donor, means))
    order = {"humerus": 0, "ulna": 1, "radius": 2}

    def group_key(item):
        bone, group = item
        try:
            first = float(group.split("-")[0].split()[-1])
        except ValueError:
            first = 1e9
        return (order[bone], 0 if group[0].isdigit() else 1, first, group)

    with open(sys.argv[2], "w", newline="") as f:
        out = csv.writer(f, lineterminator="\n")
        out.writerow(["bone", "group", "quantity", "mean", "sd", "lowest", "highest", "n_donors",
                      "sections"])
        for bone, group in sorted(summary, key=group_key):
            entries = sorted(summary[(bone, group)])
            n = len(entries)
            for q in QUANTITIES:
                values = [m[q] for _, m in entries]
                mean = sum(values) / n
                sd = math.sqrt(sum((v - mean) ** 2 for v in values) / (n - 1)) if n > 1 else float("nan")
                digits = 4 if q == "cortical_share" else 3
                out.writerow([bone, group, q, f"{mean:.{digits}f}", f"{sd:.{digits}f}",
                              f"{min(values):.{digits}f}", f"{max(values):.{digits}f}", n,
                              sum(m["sections"] for _, m in entries)])
        out.writerow([])
        out.writerow(["donor", "sex", "age_years", "height_cm", "mass_kg", "bone", "group",
                      "length_mm", "wall_mm", "t_eq_mm", "cortical_share", "area_mm2", "sections"])
        for bone, group in sorted(summary, key=group_key):
            if group not in ("diaphysis 0.2-0.8", "shaft 0.25-0.75", "60-200 mm from the distal end"):
                continue
            for donor, m in sorted(summary[(bone, group)]):
                sex, age, height, mass = people[donor]
                length = lengths.get((donor, bone))
                out.writerow([donor, sex, age, height, mass, bone, group,
                              f"{length:.1f}" if length else "", f"{m['wall_mm']:.3f}",
                              f"{m['t_eq_mm']:.3f}", f"{m['cortical_share']:.4f}",
                              f"{m['area_mm2']:.1f}", m["sections"]])
    for bone, group in sorted(summary, key=group_key):
        entries = summary[(bone, group)]
        w = [m["wall_mm"] for _, m in entries]
        t = [m["t_eq_mm"] for _, m in entries]
        mean = sum(w) / len(w)
        sd = math.sqrt(sum((v - mean) ** 2 for v in w) / (len(w) - 1)) if len(w) > 1 else 0.0
        print(f"{bone:8s} {group:32s} wall {mean:.2f} +/- {sd:.2f} ({min(w):.2f}-{max(w):.2f}) mm, "
              f"t_eq {sum(t) / len(t):.2f} mm, n {len(w)}")


if __name__ == "__main__":
    main()
