"""ST5: how long the MULTIS probe rested on the arm before each analysed ramp.

Reads the in vivo indentation trials' manual thickness XMLs (MULTIS, CC BY;
the local copy R25b fetched, `local/research-data/multis-invivo-indent-r25b/`)
and prints, per arm site, the time of the first analysed frame from the
start of the recording (the probe was already on the arm then: a lower bound
on the hold at about the preload), the time from it until the force has
risen by a tenth of its rise to the peak, and the time to the peak.

Usage: python3 -I tools/research/st5/probe_hold.py <multis-invivo-indent-r25b dir> [out.csv]
Only derived numbers: with `out.csv` (committed as
`tools/research/st5/out/st5_probe_hold.csv`), each trial's name and the
time of its first analysed frame, seconds.
"""

import glob
import os
import re
import statistics
import sys


def main(root, out=None):
    rows = []
    pattern = os.path.join(root, "*", "TissueThickness", "UltrasoundManual", "*_I-1_manThick*.xml")
    for path in glob.glob(pattern):
        match = re.search(r"_(UA|LA)_(A|P)C_I-1", os.path.basename(path))
        if not match:
            continue
        site = match.group(1) + "_" + match.group(2)
        text = open(path, encoding="utf-8").read()
        times = [float(x) for x in re.findall(r'<Time units="ms" value="([-0-9.]+)"', text)]
        forces = [float(x) for x in re.findall(r'<Fz units="N">([-0-9.eE]+)</Fz>', text)]
        if len(times) < 3 or len(times) != len(forces):
            continue
        peak = max(range(len(forces)), key=lambda i: forces[i])
        first, top = forces[0], forces[peak]
        tenth = next(
            times[i] for i in range(len(forces)) if forces[i] >= first + 0.1 * (top - first)
        )
        trial = os.path.basename(path).split("_manThick")[0]
        rows.append(
            (site, times[0] / 1e3, (tenth - times[0]) / 1e3, (times[peak] - times[0]) / 1e3, trial)
        )
    for site in ["UA_A", "UA_P", "LA_A", "LA_P"]:
        here = [r for r in rows if r[0] == site]
        if not here:
            continue

        def median(k):
            return statistics.median(r[k] for r in here)

        def centile(k, p):
            values = sorted(r[k] for r in here)
            return values[int(p * (len(values) - 1))]

        print(
            f"{site}: n {len(here)}; first analysed frame at {median(1):.2f} s "
            f"(10th-90th centile {centile(1, 0.1):.2f}-{centile(1, 0.9):.2f}); "
            f"a tenth of the rise after {median(2):.2f} s; the peak after {median(3):.2f} s"
        )


    if out:
        with open(out, "w", encoding="utf-8") as f:
            f.write("trial,site,first_frame_s\n")
            for r in sorted(rows, key=lambda r: r[4]):
                f.write(f"{r[4]},{r[0]},{r[1]:.3f}\n")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else None)
