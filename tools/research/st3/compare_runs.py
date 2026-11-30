"""ST3: two runs of the solver's indentation measurement compared, trial by trial (standard library).

    python3 -I tools/research/st3/compare_runs.py <base.csv> <other.csv> [label]

Prints, per site, the median ratio other / base of the fat's, the muscle's and the bulk's compliance.
"""
import csv
import statistics as st
import sys


def main():
    base = {r["trial"]: r for r in csv.DictReader(open(sys.argv[1])) if r["c_fat_model"]}
    other = {r["trial"]: r for r in csv.DictReader(open(sys.argv[2])) if r["c_fat_model"]}
    label = sys.argv[3] if len(sys.argv) > 3 else sys.argv[2]
    by_site = {}
    for k, b in base.items():
        o = other.get(k)
        if o is None:
            continue
        ratios = tuple(float(o[c]) / float(b[c]) for c in ("c_fat_model", "c_muscle_model", "c_bulk_model"))
        by_site.setdefault(b["site"], []).append(ratios)
    print(f"{label} over base:")
    for site, v in sorted(by_site.items()):
        print(f"  {site} n {len(v)}: fat x{st.median(r[0] for r in v):.3f}, muscle x{st.median(r[1] for r in v):.3f}, "
              f"bulk x{st.median(r[2] for r in v):.3f}")


if __name__ == "__main__":
    main()
