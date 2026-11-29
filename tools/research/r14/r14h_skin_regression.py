"""R14h section 1.2: MULTIS skin thickness regressed on age, sex and BMI (ordinary least squares).

Cleaned from the round's scratch `skin_reg2.py` (same data, exclusions and fit; pure Python).

Inputs: the per-trial and per-subject CSVs written by tools/data/fat/multis_parse.py from the MULTIS
in vivo data (`neumann2018`, CC BY 4.0, http://archive.simtk.org/multis/). They are derived from
downloads and are not committed. To make them (about 25 MB of XML into local/):

    python3 -I tools/data/fat/multis_fetch.py local/research-data/multis
    curl -o local/research-data/multis-TestingNotes.txt http://archive.simtk.org/multis/TestingNotes.txt
    python3 -I tools/data/fat/multis_parse.py local/research-data/multis \
        local/research-data/multis-TestingNotes.txt local/research-data/multis-trials.csv \
        local/research-data/multis-subjects.csv

The round's files had sha256 (check with sha256sum):
    TestingNotes.txt  2036f31cf4d162101b4cf2f829bc1769ec6ea567687c16be50c875927a597480
    trials.csv        d92d282381deac6021ea0075c3541dfee7e85df5856c519fb035ef39e0c32c7e
    subjects.csv      2e7b6a2a9fa5f85685f8ac0df4629f244fbb050df06e71802f4652915a1bd17f

Method: site value = mean skin thickness over a subject's accepted trials at that site (all its
trials if none is accepted), after the six exclusions of tools/data/fat/multis_stats.py. Response:
the mean of a segment's 12 sites (subjects with at least 10), or of one side's three levels (at
least 2). skin = b0 + b1 age + b2 female + b3 BMI, BMI from height and mass.

Command:
    python3 -I tools/research/r14/r14h_skin_regression.py local/research-data/multis-trials.csv \
        local/research-data/multis-subjects.csv

Expected: the ten rows of the section 1.2 table (e.g. upper arm, 12 sites: n 99, mean 1.338 (sd
0.193), b0 1.2113 (SE 0.0850), age -0.0030 (0.0011), female -0.1618 (0.0331), BMI 0.0122 (0.0031),
R2 0.297, residual SD 0.164), the cohort (age 20-82, mean 40.74; BMI 17.3-45.0, mean 27.1), and the
prediction for the model's man (22 y, male, BMI 21.7): upper arm 1.41 mm, forearm 1.33 mm.
"""
import csv
import statistics as st
import sys

EXCLUDE = {("MULTIS015-1", 9), ("MULTIS015-1", 10), ("MULTIS015-1", 11),
           ("MULTIS015-1", 26), ("MULTIS015-1", 29), ("MULTIS040-1", 56)}
MODEL_MAN = dict(age=22.0, female=0, bmi=21.7)


def inv(A):
    """Inverse by Gauss-Jordan elimination with partial pivoting."""
    n = len(A)
    M = [row[:] + [1.0 if i == j else 0.0 for j in range(n)] for i, row in enumerate(A)]
    for c in range(n):
        p = max(range(c, n), key=lambda r: abs(M[r][c]))
        M[c], M[p] = M[p], M[c]
        pv = M[c][c]
        M[c] = [x / pv for x in M[c]]
        for r in range(n):
            if r != c:
                f = M[r][c]
                M[r] = [a - f * b for a, b in zip(M[r], M[c])]
    return [row[n:] for row in M]


def ols(ids, f, info, label):
    ids = [i for i in ids if f(i) is not None and i in info]
    y = [f(i) for i in ids]
    X = [[1.0, info[i]["age"], info[i]["female"], info[i]["bmi"]] for i in ids]
    n, k = len(X), 4
    XtX = [[sum(x[a] * x[b] for x in X) for b in range(k)] for a in range(k)]
    Xty = [sum(x[a] * yy for x, yy in zip(X, y)) for a in range(k)]
    Ai = inv(XtX)
    b = [sum(Ai[a][c] * Xty[c] for c in range(k)) for a in range(k)]
    r = [yy - sum(bb * xx for bb, xx in zip(b, x)) for x, yy in zip(X, y)]
    s2 = sum(e * e for e in r) / (n - k)
    se = [(s2 * Ai[a][a]) ** 0.5 for a in range(k)]
    ym = sum(y) / n
    r2 = 1 - sum(e * e for e in r) / sum((yy - ym) ** 2 for yy in y)
    print(f"{label}: n {n} mean {ym:.3f} sd {st.stdev(y):.3f}")
    for nm, bb, e in zip(["intercept", "age/y", "female", "BMI"], b, se):
        print(f"   {nm:10s} {bb:8.4f}  SE {e:.4f}  t {bb / e:6.2f}")
    print(f"   R2 {r2:.3f} residual SD {s2 ** 0.5:.3f}")
    return b


def main():
    trials = list(csv.DictReader(open(sys.argv[1])))
    subs = {r["subject"]: r for r in csv.DictReader(open(sys.argv[2]))}
    by = {}
    for t in trials:
        if (t["subject"], int(t["run"])) in EXCLUDE or t["skin_mean"] in ("", "None"):
            continue
        by.setdefault((t["subject"], t["location"]), []).append(t)
    site = {}
    for k, ts in by.items():
        acc = [t for t in ts if t["accepted"].upper() == "TRUE"] or ts
        site[k] = st.mean(float(t["skin_mean"]) for t in acc)
    info = {}
    for sid, s in subs.items():
        try:
            h = float(s["height"]) / 100.0
            info[sid] = dict(age=float(s["age"]), female=1 if s["sex"] == "Female" else 0,
                             bmi=float(s["mass"]) / h / h)
        except (ValueError, KeyError):
            pass
    subjects = sorted({k[0] for k in site})
    seg_fit = {}
    for seg in ("UA", "LA"):
        def segmean(i, seg=seg):
            v = [site[(i, f"{seg}_{s}{lv}")] for s in "APML" for lv in "PCD" if (i, f"{seg}_{s}{lv}") in site]
            return st.mean(v) if len(v) >= 10 else None
        seg_fit[seg] = ols(subjects, segmean, info, f"{seg} skin, mean of 12 sites")
        for side in "APML":
            def sidemean(i, seg=seg, side=side):
                v = [site[(i, f"{seg}_{side}{lv}")] for lv in "PCD" if (i, f"{seg}_{side}{lv}") in site]
                return st.mean(v) if len(v) >= 2 else None
            ols(subjects, sidemean, info, f"{seg} skin, side {side}, mean of 3 levels")
    a = [info[i]["age"] for i in subjects if i in info]
    b = [info[i]["bmi"] for i in subjects if i in info]
    print("age", min(a), max(a), st.mean(a), "BMI", round(min(b), 1), round(max(b), 1), round(st.mean(b), 1))
    m = MODEL_MAN
    for seg, name in (("UA", "upper arm"), ("LA", "forearm")):
        c = seg_fit[seg]
        print(f"model man (22 y, male, BMI 21.7), {name}: "
              f"{c[0] + c[1] * m['age'] + c[2] * m['female'] + c[3] * m['bmi']:.2f} mm")
    print(f"upper-arm thinning from 22 to 70 y: {-seg_fit['UA'][1] * 48:.2f} mm")


if __name__ == "__main__":
    main()
