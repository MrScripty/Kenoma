#!/usr/bin/env python3
"""R24a: the per-person spread of ulna minus radius length, from `hong2021`'s own per-donor lengths.

    python3 -I tools/research/r24a/hong2021_difference.py <S1.xlsx>

Source: Hong E, Kwak DS, Kim IB (2021), PLoS ONE 16:e0258232, S1 File "Measurement results of all parameters" (CC BY
4.0; https://journals.plos.org/plosone/article/file?type=supplementary&id=10.1371/journal.pone.0258232.s001,
987,799 bytes, sha256 a406ecff...5ca122). 132 Korean cadavers (61 F, mean 62 y; 71 M, mean 60 y), both sides, CT,
3-D models (Mimics), each bone's length "along its anatomical axis, from the most proximal to the most distal point"
(the paper's methods): for the ulna the olecranon tip to the styloid tip, for the radius the head's top to the
radial styloid tip, so Martin's M1 taken along the bone's axis. The workbook is untrusted: it is read as zipped XML
text by `xlsx_read.py` (standard library); nothing in it is run.

Prints, per side and sex, n, the mean radius and ulna lengths, the mean and SD of each donor's ulna minus radius, and
the length correlation, and checks each against the value written in this file (exit 1 on a mismatch). The donor
sex is the ID's letter (e.g. 001F). Donors missing one bone on a side are left out of that side.
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import xlsx_read  # noqa: E402

def stats(v):
    m = sum(v) / len(v)
    return m, math.sqrt(sum((x - m) ** 2 for x in v) / (len(v) - 1))


def corr(a, b):
    ma, sa = stats(a)
    mb, sb = stats(b)
    return sum((x - ma) * (y - mb) for x, y in zip(a, b)) / ((len(a) - 1) * sa * sb)


def table(path):
    S = xlsx_read.sheets(path)
    rad = {r[0].replace("_radius", ""): r[1:5] for r in S["Length+volume_radius"][1:] if r and r[0]}
    uln = {r[0].replace("_ulna", ""): r[1:5] for r in S["Length+volume_ulna"][1:] if r and r[0]}
    rows = {}
    for side, col in (("right", 0), ("left", 2)):
        for sex in ("F", "M", "all"):
            R, U = [], []
            for k in sorted(set(rad) & set(uln)):
                if sex != "all" and not k.endswith(sex):
                    continue
                try:
                    r, u = float(rad[k][col]), float(uln[k][col])
                except (ValueError, IndexError):
                    continue
                R.append(r)
                U.append(u)
            D = [u - r for r, u in zip(R, U)]
            dm, dsd = stats(D)
            rows[(side, sex)] = (len(D), stats(R)[0], stats(R)[1], stats(U)[0], stats(U)[1], dm, dsd, corr(R, U),
                                 min(D), max(D))
    # both sides averaged per donor (the person's own two-side mean), all donors
    D2 = []
    for k in sorted(set(rad) & set(uln)):
        try:
            d = [float(uln[k][c]) - float(rad[k][c]) for c in (0, 2)]
        except (ValueError, IndexError):
            continue
        D2.append(sum(d) / 2)
    rows[("mean of sides", "all")] = (len(D2), float("nan"), float("nan"), float("nan"), float("nan"),
                                      *stats(D2), float("nan"), min(D2), max(D2))
    return rows


# (side, sex): (n, difference mean, difference SD, r); computed here on 2026-11-28 (out_hong2021_difference.txt).
# The IDs' sex letters give 57 F and 75 M; the paper's text says 61 F and 71 M (recorded, not resolved).
EXPECTED = {
    ("right", "F"): (57, 17.27, 3.35, 0.952),
    ("right", "M"): (75, 16.65, 3.11, 0.962),
    ("right", "all"): (132, 16.92, 3.22, 0.975),
    ("left", "F"): (57, 16.90, 2.78, 0.969),
    ("left", "M"): (75, 16.75, 3.43, 0.954),
    ("left", "all"): (132, 16.81, 3.15, 0.976),
    ("mean of sides", "all"): (132, 16.87, 2.80, None),
}


def main():
    rows = table(sys.argv[1])
    print("side | sex | n | radius mean (SD) | ulna mean (SD) | ulna - radius mean (SD) [min, max] | r(radius, ulna)")
    for (side, sex), v in rows.items():
        n, rm, rs, um, us, dm, dsd, r, lo, hi = v
        print(f"{side} | {sex} | {n} | {rm:.2f} ({rs:.2f}) | {um:.2f} ({us:.2f}) | {dm:.2f} ({dsd:.2f}) "
              f"[{lo:.1f}, {hi:.1f}] | {r:.3f}")
    bad = 0
    for key, (n, dm, dsd, r) in EXPECTED.items():
        v = rows[key]
        got = (v[0], round(v[5], 2), round(v[6], 2), round(v[7], 3) if v[7] == v[7] else None)
        ok = got == (n, dm, dsd, r)
        bad += not ok
        print(f"check {key}: computed {got} printed {(n, dm, dsd, r)} {'ok' if ok else 'MISMATCH'}")
    sys.exit(1 if bad or not EXPECTED else 0)


if __name__ == "__main__":
    main()
