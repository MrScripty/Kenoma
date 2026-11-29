"""R37a: build the committed derived table from the lane's verbatim transcriptions.

The verbatim transcriptions of the published tables (Lieber 1992 Table I, Jacobson 1992 Table I,
Friden 2001 Table 2, Vila-Dieguez 2026 Table 1, Langenderfer 2006 Table 2, Llewellyn 2008's text)
are third-party data and stay in git-ignored `local/research-data/r37a/transcriptions/` (owner's
rule, 2026-11-28). This script derives from them the one table that is committed,
`reference/measurements/b_r37a_series_at_2p7um.csv`: each series' optimal fibre length rescaled to
2.7 um, its SD (SEM or SE times sqrt(n)), the weights and angles the pooling uses, and the
in vivo sarcomere means.

Run from the repository root: `python3 -I tools/research/r37a/derive_series.py [--write]`.
Without --write it checks that the committed table matches what the transcriptions give.
"""

import csv
import io
import math
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
CANDIDATES = [ROOT / "local" / "research-data" / "r37a" / "transcriptions",
              ROOT.parents[2] / "local" / "research-data" / "r37a" / "transcriptions"]
OUT = ROOT / "reference" / "measurements" / "b_r37a_series_at_2p7um.csv"
S = 2.7
COLS = ["source_id", "row_key", "muscle", "n", "optimal_fibre_length_cm_at_2p7um", "sd_cm_at_2p7um",
        "pcsa_cm2", "pennation_deg", "sarcomere_length_um", "derivation", "locator"]


def rows(d, name):
    with open(d / name, newline="") as f:
        return list(csv.DictReader(f))


def f4(x):
    return f"{x:.4f}"


def build(d):
    out = []
    for r in rows(d, "b_lieber1992_table1_forearm_architecture_r37a.csv"):
        n = int(r["n"]); k = S / 2.2
        out.append(["lieber1992", r["abbreviation_as_printed"], r["muscle"], n, f4(float(r["fibre_length_mm"]) / 10 * k),
                    f4(float(r["fibre_length_sem_mm"]) / 10 * k * math.sqrt(n)), r["pcsa_cm2"], r["pennation_deg"], "",
                    "fibre length x 2.7/2.2; SD = SEM x sqrt(n)", "Table I, p. 791"])
    for r in rows(d, "b_jacobson1992_table1_thumb_extrinsic_architecture.csv"):
        n = int(r["n"]); k = S / 2.2
        out.append(["jacobson1992", r["abbreviation_as_printed"], r["muscle"], n, f4(float(r["fibre_length_mm"]) / 10 * k),
                    f4(float(r["fibre_length_sd_mm"]) / 10 * k), r["pcsa_cm2"], r["pennation_deg"], "",
                    "fibre length and SD x 2.7/2.2 (2.2 um derived: not printed)", "Table I, p. 806"])
    for r in rows(d, "b_friden2001deltoid_table2_deltoid_triceps_architecture.csv"):
        n = int(r["n_fibre_length"]); k = S / 2.5
        out.append(["friden2001deltoid", r["muscle"], r["muscle"], n, f4(float(r["fibre_length_mm"]) / 10 * k),
                    f4(float(r["fibre_length_sem_mm"]) / 10 * k * math.sqrt(n)), r["pcsa_cm2"], r["pennation_deg"], "",
                    "fibre length x 2.7/2.5; SD = SEM x sqrt(7) (3 of 10 specimens excluded from fibre lengths)", "Table 2, p. 151"])
    for r in rows(d, "b_viladieguez2026_table1_shoulder_architecture.csv"):
        n = int(r["n"])
        out.append(["viladieguez2026", r["muscle"], r["muscle"], n, f4(float(r["normalised_fibre_length_mm"]) / 10),
                    f4(float(r["normalised_fibre_length_se_mm"]) / 10 * math.sqrt(n)), r["pcsa_cm2"], r["pennation_deg"], "",
                    "normalised to 2.7 um by the authors; SD = SE x sqrt(12) (per-muscle n assumed 12)", "Table 1 (PMC13814345)"])
    for r in rows(d, "b_langenderfer2006_table2_external_rotator_architecture.csv"):
        k = S / 2.8
        out.append(["langenderfer2006", f"{r['muscle']} {r['subregion']}", r["muscle"], int(r["n"]),
                    f4(float(r["optimal_fascicle_length_cm"]) * k), f4(float(r["optimal_fascicle_length_sd_cm"]) * k),
                    r["pcsa_cm2"], r["pennation_deg"], r["sarcomere_length_um"],
                    "optimal fascicle length and SD x 2.7/2.8; sarcomere length as printed (fixed, excised fascicles)", "Table 2 (PMC1540460)"])
    lle = rows(d, "h_llewellyn2008_text_extensor_digitorum_sarcomere.csv")
    for key, part in (("fingers fully flexed", lle[:3]), ("fingers fully extended", lle[3:])):
        m = sum(float(r["value_um"]) for r in part) / len(part)
        out.append(["llewellyn2008", key, "extensor digitorum", len(part), "", "", "", "", f"{m:.4f}",
                    "mean of the three subjects' means (each 7-17 trials); wrist braced, angle not stated", "Results and Fig. 4 legend"])
    buf = io.StringIO()
    w = csv.writer(buf, lineterminator="\n")
    w.writerow(COLS)
    w.writerows(out)
    return buf.getvalue()


d = next((p for p in CANDIDATES if p.exists()), None)
if d is None:
    print("transcriptions not found locally (third-party, kept out of git): nothing to check")
    sys.exit(0)
text = build(d)
if "--write" in sys.argv:
    OUT.write_text(text)
    print(f"wrote {OUT.relative_to(ROOT)}")
    sys.exit(0)
ok = OUT.exists() and OUT.read_text() == text
print("derived table matches the transcriptions" if ok else "MISMATCH: derived table differs from the transcriptions")
sys.exit(0 if ok else 1)
