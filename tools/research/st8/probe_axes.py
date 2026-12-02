"""ST8: which of the MULTIS probe's own axes runs across the limb, and the trials' force across it (standard
library only).

    python3 -I tools/research/st8/probe_axes.py <main checkout>/local/research-data/multis-invivo-indent-r25b

MULTIS gives each in vivo indentation trial's force and moment in the probe tip's own axes (`neumann2018`:
"Forces and moments are represented in the probe coordinate system"; z normal to the face), but names neither
of the face's two axes. The probe's face is 45 mm along the array (along the limb: "Images were oriented along
the length of the limbs", `neumann2018`) and 8 or 15 mm across it. So:

- the moment of the face's pressure about the tip, `r x F` for the normal force acting at an offset `r` on the
  face, lies across the arm of that offset: an offset along the array (up to 22 mm) gives a moment about the
  axis across the limb; an offset across (up to 4 or 7 mm) one about the axis along it. The axis that carries
  the larger moment change from the first analysed frame to the peak is the one across the limb (derived);
- the force change along that axis, over the normal force change, is the side force across the limb that a
  plane-strain section can be compared with; the other is along the limb.

For each in vivo central arm trial of R25b's trial table, reads the manual-thickness XML (as ST4's
`probe_preload.py`: every analysed frame's force and moment), takes the change from the first analysed frame
to the frame of the largest force change (R25b's peak), and writes per trial the components over the normal
change. Output `tools/research/st8/out/st8_probe_axes.csv` (derived from the CC BY archive, `multis-simtk`; no
raw stream copied) and, on stdout, the site medians with the sexes weighted equally (the mean of the two sexes'
medians). The XMLs are untrusted downloads: parsed by pattern, nothing executed.
"""
import csv
import math
import os
import re
import statistics as st
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
TRIALS = os.path.join(HERE, "..", "r25b", "out", "r25b_indent_trials.csv")
OUT = os.path.join(HERE, "out", "st8_probe_axes.csv")
FRAME = re.compile(r"<Frame value=\"\d+\">(.*?)</Frame>", re.S)
KEYS = ("Fx", "Fy", "Fz", "Mx", "My", "Mz")
COMP = {k: re.compile(rf"<{k} units=\"N(?:m)?\">([-0-9.eE+]+)</{k}>") for k in KEYS}


def frames(path):
    text = open(path, encoding="utf-8", errors="replace").read()
    out = []
    for block in FRAME.findall(text):
        vals = [COMP[k].search(block) for k in KEYS]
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
        d = [tuple(a - b for a, b in zip(x, f0)) for x in fr]
        k = max(range(len(d)), key=lambda i: math.sqrt(sum(c * c for c in d[i][:3])))
        fx, fy, fz, mx, my, _ = d[k]
        out.append(dict(trial=r["trial"], subject=r["subject"], site=r["site"], sex=r["sex"],
                        dFz_N=f"{fz:.4f}", fx_over_fz=f"{fx / abs(fz):.4f}", fy_over_fz=f"{fy / abs(fz):.4f}",
                        dMx_Nm=f"{mx:.5f}", dMy_Nm=f"{my:.5f}"))
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    with open(OUT, "w", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=list(out[0].keys()))
        w.writeheader()
        w.writerows(out)
    print(f"trials written: {len(out)} of {len(rows)}")
    print("site   n (F/M)   share |dMy| > |dMx|   median |dMx|, |dMy| (N mm)   "
          "|Fx|/Fz, |Fy|/Fz, hypot (sexes equal)   signed Fx/Fz, Fy/Fz")

    def equal(site, f):
        meds = []
        for sex in ("Female", "Male"):
            v = [f(x) for x in out if x["site"] == site and x["sex"] == sex]
            meds.append(st.median(v))
        return 0.5 * (meds[0] + meds[1])

    for site in ("UA_A", "UA_P", "LA_A", "LA_P"):
        here = [x for x in out if x["site"] == site]
        n = {s: sum(1 for x in here if x["sex"] == s) for s in ("Female", "Male")}
        share = sum(abs(float(x["dMy_Nm"])) > abs(float(x["dMx_Nm"])) for x in here) / len(here)
        print(f"{site}   {len(here)} ({n['Female']}/{n['Male']})   {share:.2f}   "
              f"{equal(site, lambda x: abs(float(x['dMx_Nm']))) * 1e3:.1f}, "
              f"{equal(site, lambda x: abs(float(x['dMy_Nm']))) * 1e3:.1f}   "
              f"{equal(site, lambda x: abs(float(x['fx_over_fz']))):.3f}, "
              f"{equal(site, lambda x: abs(float(x['fy_over_fz']))):.3f}, "
              f"{equal(site, lambda x: math.hypot(float(x['fx_over_fz']), float(x['fy_over_fz']))):.3f}   "
              f"{equal(site, lambda x: float(x['fx_over_fz'])):+.3f}, "
              f"{equal(site, lambda x: float(x['fy_over_fz'])):+.3f}")


if __name__ == "__main__":
    main()
