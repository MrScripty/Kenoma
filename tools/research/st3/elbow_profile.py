"""ST3: the elbow's subcutaneous fat profile for the skin sleeve, from R25b's nine-donor CT measure (M1).

    python3 -I tools/research/st3/elbow_profile.py      # prints the constants biomech_arm::tissue_soft uses

R25a's T-F2 asks that the donors' profile be scaled by each donor's upper-arm mean. Here each donor's
mean fat at each level within 39 mm of the epicondylar level (R25b's lateral-free mean,
`fat_mean_nolat_mm`; negative levels distal) and at the three measured sites (olecranon, medial
epicondyle, cubital fossa) is divided by the donor's CT upper-arm mean, and the ratios are averaged
with the sexes weighted equally (4 F, 5 M). The model multiplies them by its own upper-arm mean
(the MULTIS young lean men's 12 sites). The profile is then the sleeve's geometry: T-F2 becomes a
build identity, not a check (R39a 2.1).
"""
import csv
import os
import statistics as st

BASE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "r25b", "ct", "out")


def main():
    seg = {(r["donor"], r["modality"], r["segment"]): float(r["fat_mean"])
           for r in csv.DictReader(open(os.path.join(BASE, "m1_donor_segment_means.csv")))}
    sex, prof = {}, {}
    for r in csv.DictReader(open(os.path.join(BASE, "m1_elbow_profile.csv"))):
        sex[r["donor"]] = r["sex"]
        prof.setdefault(int(r["level_mm"]), {})[r["donor"]] = float(r["fat_mean_nolat_mm"])

    def equal(values):
        women = [v for d, v in values.items() if sex[d] == "F"]
        men = [v for d, v in values.items() if sex[d] == "M"]
        return 0.5 * (st.mean(women) + st.mean(men))

    ua = {d: seg[(d, "CT", "UA")] for d in sex}
    print("donors (sex, CT upper-arm mean mm):", ", ".join(f"{d} {sex[d]} {ua[d]:.2f}" for d in sorted(ua)))
    ratios = {z: equal({d: v / ua[d] for d, v in prof[z].items()}) for z in sorted(prof)}
    print("level ratio R(z), z mm from the epicondylar level (negative distal):")
    print("  " + ", ".join(f"({z}, {ratios[z]:.4f})" for z in sorted(ratios)))
    sites = {r["donor"]: r for r in csv.DictReader(open(os.path.join(BASE, "m1_elbow_sites.csv")))}
    for name, col in (("olecranon", "olecranon_mean_mm"), ("medial epicondyle", "medial_epicondyle_mean_mm"),
                      ("cubital fossa", "cubital_fossa_mean_mm")):
        r = equal({d: float(sites[d][col]) / ua[d] for d in sites})
        mm = equal({d: float(sites[d][col]) for d in sites})
        print(f"site {name}: ratio {r:.4f} (sexes-equal mean {mm:.3f} mm)")


if __name__ == "__main__":
    main()
