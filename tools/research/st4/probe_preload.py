"""ST4: each MULTIS arm indentation trial's preload and side load (standard library only).

    python3 -I tools/research/st4/probe_preload.py <main checkout>/local/research-data/multis-invivo-indent-r25b

For each in vivo central arm trial of R25b's trial table (`tools/research/r25b/out/r25b_indent_trials.csv`),
reads the manual-thickness XML the table was built from (as R47a's `probe_forces.py`: the force at every
analysed frame, in the probe's own axes, z normal to the face) and writes, per trial:

- the force already on the probe at the first analysed frame (the preload: its normal part |Fz0| and its
  magnitude |F0|), from which R25b (as `neumann2023`) read the thinning and the force |F - F0|;
- the tangential over the normal part of F - F0 at the frame of the largest |F - F0| (R47a 4.2).

Output `tools/research/st4/out/st4_probe_preload.csv` (derived from the CC BY archive, `multis-simtk`;
no raw stream copied) and, on stdout, the site medians with the sexes weighted equally (the mean of the two
sexes' medians). The XMLs are untrusted downloads: parsed by pattern, nothing executed.
"""
import csv
import math
import os
import re
import statistics as st
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
TRIALS = os.path.join(HERE, "..", "r25b", "out", "r25b_indent_trials.csv")
OUT = os.path.join(HERE, "out", "st4_probe_preload.csv")
FRAME = re.compile(r"<Frame value=\"\d+\">(.*?)</Frame>", re.S)
COMP = {k: re.compile(rf"<{k} units=\"N\">([-0-9.eE+]+)</{k}>") for k in ("Fx", "Fy", "Fz")}


def frames(path):
    text = open(path, encoding="utf-8", errors="replace").read()
    out = []
    for block in FRAME.findall(text):
        vals = [COMP[k].search(block) for k in ("Fx", "Fy", "Fz")]
        if all(vals):
            out.append(tuple(float(v.group(1)) for v in vals))
    return out


def main():
    root = sys.argv[1]
    index = {}
    for dirpath, _, files in os.walk(root):
        for f in files:
            if "_I-" in f and f.endswith(".xml") and "manThick" in f:
                index.setdefault(f.split("_manThick")[0], os.path.join(dirpath, f))
    rows = [r for r in csv.DictReader(open(TRIALS)) if r["cohort"] == "in vivo"
            and r["site"] in ("UA_A", "UA_P", "LA_A", "LA_P")]
    out = []
    for r in rows:
        path = index.get(r["trial"])
        fr = frames(path) if path else []
        if len(fr) < 2:
            continue
        f0 = fr[0]
        d = [(a - f0[0], b - f0[1], c - f0[2]) for a, b, c in fr]
        k = max(range(len(d)), key=lambda i: math.sqrt(sum(x * x for x in d[i])))
        fx, fy, fz = d[k]
        ratio = math.hypot(fx, fy) / abs(fz) if abs(fz) > 1e-9 else float("nan")
        out.append(dict(trial=r["trial"], subject=r["subject"], site=r["site"], sex=r["sex"],
                        preload_normal_N=f"{abs(f0[2]):.4f}", preload_N=f"{math.sqrt(sum(x * x for x in f0)):.4f}",
                        side_over_normal_at_peak=f"{ratio:.4f}"))
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    with open(OUT, "w", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=list(out[0].keys()))
        w.writeheader()
        w.writerows(out)
    print(f"trials written: {len(out)} of {len(rows)}")
    print("site   preload normal N (F / M / sexes equal)   side/normal at peak (sexes equal)")
    for site in ("UA_A", "UA_P", "LA_A", "LA_P"):
        meds, sides = [], []
        for sex in ("Female", "Male"):
            v = [row for row in out if row["site"] == site and row["sex"] == sex]
            meds.append(st.median(float(x["preload_normal_N"]) for x in v))
            sides.append(st.median(float(x["side_over_normal_at_peak"]) for x in v))
        print(f"{site}   {meds[0]:.2f} / {meds[1]:.2f} / {0.5 * (meds[0] + meds[1]):.2f}"
              f"                     {0.5 * (sides[0] + sides[1]):.2f}")


if __name__ == "__main__":
    main()
