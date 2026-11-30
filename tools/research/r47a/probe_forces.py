"""R47a: the MULTIS probe's force direction at peak load, per arm site (standard library only).

    python3 -I tools/research/r47a/probe_forces.py <main checkout>/local/research-data/multis-invivo-indent-r25b

For each central arm indentation trial named in R25b's trial table
(`tools/research/r25b/out/r25b_indent_trials.csv`, in vivo), reads the manual-thickness XML the
table was built from (forces at every analysed frame, the probe's own axes: z normal to the face,
x and y in the face), resets the force to its first frame (as R25b, `neumann2023`), and takes the
frame of the largest |F - F0|. Prints per site, with the sexes weighted equally, the median ratio
of the tangential force |(Fx, Fy)| to the normal |Fz| at that frame, and the median peak normal
force, and the force already on the probe at the first analysed frame (|F0|). The XMLs are
untrusted downloads: parsed by pattern, nothing executed.
"""
import csv
import math
import os
import re
import statistics as st
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
TRIALS = os.path.join(HERE, "..", "r25b", "out", "r25b_indent_trials.csv")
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
    rows = [r for r in csv.DictReader(open(TRIALS)) if r["cohort"] == "in vivo"]
    by = {}
    missing = 0
    for r in rows:
        path = index.get(r["trial"])
        if path is None:
            missing += 1
            continue
        fr = frames(path)
        if len(fr) < 2:
            missing += 1
            continue
        f0 = fr[0]
        d = [(a - f0[0], b - f0[1], c - f0[2]) for a, b, c in fr]
        k = max(range(len(d)), key=lambda i: math.sqrt(sum(x * x for x in d[i])))
        fx, fy, fz = d[k]
        ratio = math.hypot(fx, fy) / abs(fz) if abs(fz) > 1e-9 else float("nan")
        by.setdefault((r["site"], r["sex"]), []).append((ratio, abs(fz), math.sqrt(fx * fx + fy * fy + fz * fz),
                                                       math.sqrt(sum(x * x for x in f0))))
    print(f"trials read: {sum(len(v) for v in by.values())}, not found: {missing}")
    print("site   sex      n   tangential/normal at peak: median (IQR)   normal N median   |F| N median   |F0| N median")
    for site in ("UA_A", "UA_P", "LA_A", "LA_P"):
        meds = []
        for sex in ("Female", "Male"):
            v = by.get((site, sex), [])
            if not v:
                continue
            rat = sorted(x[0] for x in v)
            q = st.quantiles(rat, n=4)
            meds.append((st.median(rat), st.median(x[1] for x in v), st.median(x[2] for x in v),
                         st.median(x[3] for x in v)))
            print(f"{site}  {sex:7s} {len(v):3d}   {st.median(rat):.2f} ({q[0]:.2f}-{q[2]:.2f})"
                  f"                      {meds[-1][1]:.2f}             {meds[-1][2]:.2f}          {meds[-1][3]:.2f}")
        if len(meds) == 2:
            print(f"{site}  sexes equal     {0.5 * (meds[0][0] + meds[1][0]):.2f}"
                  f"                                  {0.5 * (meds[0][1] + meds[1][1]):.2f}"
                  f"             {0.5 * (meds[0][2] + meds[1][2]):.2f}          {0.5 * (meds[0][3] + meds[1][3]):.2f}")


if __name__ == "__main__":
    main()
