"""R28a: copy the measured coordinate tables of mirakhorlo2016's supplement into CSV.

mirakhorlo2016 (Mirakhorlo et al. 2016, International Biomechanics 3:40-49; one fresh-frozen
right arm, F 87 y; Optotrak digitising) deposits its supplementary tables on figshare
(doi 10.6084/m9.figshare.4434791.v1, file Suppl2.docx, CC BY 4.0). This script reads that
docx as a zip of XML text (untrusted input, never executed) and writes, to out/:

- mirakhorlo2016_joint_axes.csv: Table 3, the functional joint axes (direction, pivot point);
- mirakhorlo2016_landmarks.csv: Table 4, bony landmarks;
- mirakhorlo2016_muscle_points.csv: Table 7, muscle origins, insertions and via points.

All coordinates in mm relative to the ulnar styloid, as printed (+x radial, +y proximal,
+z dorsal, read from the landmarks; see r28a_thumb_levers.py). Values are copied as printed;
the two rows the report flags as misprints are kept and marked in the `flag` column.

Run from the repository root:
    python3 -I tools/research/r28a/mirakhorlo_tables.py <path to Suppl2.docx>
The download sits in the main checkout's git-ignored local/research-data/r28a/mirakhorlo2016/
(sha256 08c6f55d0428ba584b56f198d4911d4839cd7651dc3aba32841e229760a4e64b).
"""
import csv
import hashlib
import os
import re
import sys
import zipfile

SHA256 = "08c6f55d0428ba584b56f198d4911d4839cd7651dc3aba32841e229760a4e64b"
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "out")

# Rows the report reads as misprints (r28a-hand-gaps.md section 1.1).
FLAGS = {
    ("FPBd", "O", "9.1"): "second origin 150 mm from every other thumb point: misprint",
    ("FDM", "I", "14.7"): "insertion printed at the carpus (y -21) and origin at the PP5 base: labels read swapped",
}


def cells(tr):
    out = []
    for c in re.findall(r"<w:tc>.*?</w:tc>", tr, re.S):
        out.append(re.sub(r"<[^>]+>", "", c).strip())
    return out


def rows_of(table):
    return [cells(tr) for tr in re.findall(r"<w:tr[ >].*?</w:tr>", table, re.S)]


def number(s):
    s = s.replace("–", "-").replace("−", "-").replace(",", ".")
    return float(s)


def main():
    path = sys.argv[1]
    with open(path, "rb") as fh:
        digest = hashlib.sha256(fh.read()).hexdigest()
    if digest != SHA256:
        sys.exit(f"sha256 mismatch: {digest}")
    xml = zipfile.ZipFile(path).read("word/document.xml").decode("utf-8")
    tables = re.findall(r"<w:tbl>.*?</w:tbl>", xml, re.S)
    os.makedirs(OUT, exist_ok=True)

    # Table 3 (third table): joint axes.
    axes = []
    joint = ""
    for r in rows_of(tables[2])[2:]:
        if len(r) < 10:
            continue
        joint = r[0] or joint
        try:
            vals = [number(v) for v in (r[2], r[3], r[4], r[6], r[7], r[8])]
        except ValueError:
            continue
        axes.append([joint, r[1], *vals])
    with open(os.path.join(OUT, "mirakhorlo2016_joint_axes.csv"), "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["joint", "axis", "dx", "dy", "dz", "px_mm", "py_mm", "pz_mm"])
        w.writerows(axes)

    # Table 4 (fourth table): landmarks.
    marks = []
    for r in rows_of(tables[3])[1:]:
        if len(r) < 5 or r[2] in ("", "*"):
            continue
        try:
            marks.append([r[0], r[1], number(r[2]), number(r[3]), number(r[4])])
        except ValueError:
            continue
    with open(os.path.join(OUT, "mirakhorlo2016_landmarks.csv"), "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["landmark", "name", "x_mm", "y_mm", "z_mm"])
        w.writerows(marks)

    # Table 7 (seventh table): muscle points.
    pts = []
    muscle = abb = ""
    for r in rows_of(tables[6])[2:]:
        if len(r) < 7:
            continue
        if r[0]:
            muscle = r[0]
            half = len(r[1]) // 2
            abb = r[1][:half] if half and r[1][:half] == r[1][half:] else r[1]
        try:
            x, y, z = number(r[4]), number(r[5]), number(r[6])
        except ValueError:
            continue
        flag = FLAGS.get((abb, r[2], r[4]), "")
        pts.append([muscle, abb, r[2], r[3], x, y, z, r[7] if len(r) > 7 else "", flag])
    with open(os.path.join(OUT, "mirakhorlo2016_muscle_points.csv"), "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["muscle", "abbreviation", "point", "segment", "x_mm", "y_mm", "z_mm", "info", "flag"])
        w.writerows(pts)
    print(f"axes {len(axes)}, landmarks {len(marks)}, muscle points {len(pts)}")


if __name__ == "__main__":
    main()
