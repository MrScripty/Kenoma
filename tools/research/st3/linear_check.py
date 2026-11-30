"""ST3: the solver's indentation section against R25b's linear model, where both are linear.

Usage (numpy, scipy):
    <python> -I tools/research/st3/linear_check.py <trials.csv> <solver compliance.csv> [solver csv 2 ...]

For each trial in the solver's file (run with `ST3_SKIN=none` and a small `ST3_PEAK_SCALE`, so that
the neo-Hookean wedges are in their linear range), R25b's plane-strain B-bar model
(`tools/research/r25b/layer_indent_fe.py`) is solved with no skin, the fat sliding on the muscle
(tied normal, free slip; the solver's S T1 is saturated under the probe), at the same moduli. The
ratio of the solver's compliance to R25b's checks the solver's section (3-D wedges, one cell deep,
held in y) against R25b's 2-D section. Prints the ratios per site and overall.
"""
import csv
import os
import statistics as st
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "r25b"))
import layer_indent_fe as fe  # noqa: E402


def main():
    trials = {r["trial"]: r for r in csv.DictReader(open(sys.argv[1])) if r["cohort"] == "in vivo"}
    for path in sys.argv[2:]:
        rows = [r for r in csv.DictReader(open(path)) if r["c_fat_model"]]
        print(f"{path}:")
        by_site = {}
        for r in rows:
            t = trials[r["trial"]]
            hf, hm, a = float(t["fat0_mm"]), float(t["muscle0_mm"]), float(t["half_width_mm"])
            if hf < 0.3 or hm < 0.5:
                continue
            m = fe.Model(0.0, hf, hm, a, fat_muscle="frictionless", n_per_mm=4.0, dx=0.25)
            s = m.response(float(r["mu_fat_Pa"]) * 1e-6, float(r["mu_muscle_Pa"]) * 1e-6, 1.0)
            cf, cm = s["d_fat"] / s["P"], s["d_muscle"] / s["P"]
            by_site.setdefault(r["site"], []).append((float(r["c_fat_model"]) / cf, float(r["c_muscle_model"]) / cm))
        every = []
        for site, v in sorted(by_site.items()):
            every += v
            print(f"  {site} n {len(v)}: solver over R25b, fat {st.median(x for x, _ in v):.3f} "
                  f"(range {min(x for x, _ in v):.3f}-{max(x for x, _ in v):.3f}), "
                  f"muscle {st.median(y for _, y in v):.3f} (range {min(y for _, y in v):.3f}-{max(y for _, y in v):.3f})")
        print(f"  all n {len(every)}: fat {st.median(x for x, _ in every):.3f}, muscle {st.median(y for _, y in every):.3f}")


if __name__ == "__main__":
    main()
