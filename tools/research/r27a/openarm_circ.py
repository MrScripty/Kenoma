"""Copy OpenArm 2.0's per-subject arm circumferences into a committed table (R27a).

Usage (standard library; the release is untrusted, so run with -I):
    python3 -I openarm_circ.py "<main checkout>/local/openarm2/OpenArm 2.0/demographics.csv" out/openarm2_circumferences.csv

Source: OpenArm 2.0 (`openarm_simtk`; Nozik, Hallock et al. 2019, EMBC), CC BY 4.0,
demographics.csv of the release. Per subject: age, sex, MVC, upper-arm and forearm
lengths, and four tape circumferences: elbow and "medial upper-arm" (mid upper arm)
circumference, each at full extension and at 90 deg elbow flexion. The release and the
paper do not describe how the circumferences were taken (tape, posture, muscle state);
R27a reads them as tape girths of the relaxed arm at the two elbow angles (judged).
The file is parsed as text only; only these columns are copied.
"""
import csv
import sys

COLUMNS = {
    "Identifier": "subject",
    "Age (Yr)": "age_y",
    "Sex": "sex",
    "MVC (N)": "mvc_n",
    "upper-arm length (cm)": "upper_arm_length_cm",
    "forearm length (cm)": "forearm_length_cm",
    "proximal upper-arm circumference (cm)": "proximal_upper_arm_circ_cm",
    "elbow circumference, full extension (cm)": "elbow_circ_ext_cm",
    "elbow circumference, 90deg elbow flexion (cm)": "elbow_circ_90_cm",
    "medial upper-arm circumference, full extension (cm)": "mid_upper_arm_circ_ext_cm",
    "medial upper-arm circumference, 90deg elbow flexion (cm)": "mid_upper_arm_circ_90_cm",
}


def main():
    src, dst = sys.argv[1:3]
    with open(src, newline="", encoding="utf-8") as fh:
        rows = list(csv.DictReader(fh))
    with open(dst, "w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh, lineterminator="\n")
        w.writerow(list(COLUMNS.values()) + ["source"])
        for r in rows:
            out = []
            for k in COLUMNS:
                v = r[k].strip()
                if k == "MVC (N)":
                    v = f"{float(v):.1f}"
                out.append(v)
            w.writerow(out + ["openarm_simtk demographics.csv (CC BY 4.0)"])
    print(f"{len(rows)} subjects -> {dst}")


if __name__ == "__main__":
    main()
