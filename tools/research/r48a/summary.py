"""R48a: summarise the pilot's readings (every number quoted in the report comes from here).

Usage (standard library only):
    python3 -I tools/research/r48a/summary.py <out/r48a_auto.csv> <out/r48a_reader_b.csv> <cine dir> <out/r48a_layers.csv>
Prints the summary (saved as out/r48a_summary.txt) and writes the derived per-trial table
(sex, age, BMI, site, MULTIS fat, the lines' SAT and DAT under rules S and B; no images).

Reader A: layers.py (derived). Reader B: the visual reading of the unmarked band crops (judged).
SAT and DAT are taken from the deep-fascia line up: DAT = fascia line - membranous line;
SAT = MULTIS fat - DAT (MULTIS's readers' fat; `neumann2018`). Rule S takes the shallowest
candidate line as the membranous layer, rule B the brightest.
"""
import csv
import glob
import os
import re
import statistics as st
import sys

YAMADA_SHARE = 0.13  # R47a 2.2, derived from yamada2024 Table 2 (four lean men, forearm, at the cephalic vein)


def fnum(s):
    return [float(x) for x in s.split()] if s else []


def load(path):
    return list(csv.DictReader(open(path)))


def xml_frames(path):
    txt = open(path, encoding="utf-8", errors="replace").read()
    out = {}
    for m in re.finditer(r'<Frame value="(\d+)">(.*?)</Frame>', txt, re.S):
        g = lambda tag: float(re.search(rf"<{tag}[^>]*>([-0-9.eE]+)</{tag}>", m.group(2)).group(1))
        out[int(m.group(1))] = (g("Skin"), g("Fat"))
    return out


def cls(n):
    return "none" if n == 0 else ("single" if n == 1 else "multiple")


def main(auto_csv, b_csv, cine_dir, out_csv):
    A = load(auto_csv)
    B = {(r["subject"], r["site"]): r for r in load(b_csv)}
    by = {}
    for r in A:
        by.setdefault((r["subject"], r["site"]), {})[r["role"]] = r
    trials = list(by)

    print("R48a summary: MULTIS cine pilot, the membranous layer inside the arm's fat")
    print(f"{len(trials)} trials, {len(set(t[0] for t in trials))} subjects "
          f"({sum(1 for s in set(t[0] for t in trials) if by[[t for t in trials if t[0] == s][0]]['rest1']['sex'] == 'Male')} men)")
    print()
    print("1. Visibility (rest1 frame): reader A's candidate count against reader B's class")
    agree = 0
    counts = {"A": {}, "B": {}}
    for t in trials:
        r1 = by[t]["rest1"]
        a = cls(int(r1["A_n_candidates"]))
        b = B[t]["B_class"]
        bb = "single" if b == "weak" else b
        agree += a == bb
        counts["A"][a] = counts["A"].get(a, 0) + 1
        counts["B"][b] = counts["B"].get(b, 0) + 1
        print(f"   {t[0]} {r1['sex'][0]} {t[1]} probe {r1['probe']}: A {a} ({r1['A_n_candidates']}), B {b}")
    print(f"   agreement on the class (B's 'weak' counted as single): {agree}/{len(trials)}")
    print(f"   reader A: {counts['A']}; reader B: {counts['B']}")
    print()

    print("2. Reader A against reader B: DAT of each line B saw (B fascia - B line) against A's nearest")
    diffs = []
    for t in trials:
        b = B[t]
        lines = fnum(b["B_lines_mm"])
        if not lines:
            continue
        a_dat = fnum(by[t]["rest1"]["A_candidates_dat_mm"])
        for L in lines:
            db = float(b["B_fascia_mm"]) - L
            if not a_dat:
                print(f"   {t}: B line DAT {db:.2f} mm, A none")
                continue
            da = min(a_dat, key=lambda x: abs(x - db))
            diffs.append(abs(da - db))
            print(f"   {t[0]} {t[1]}: B {db:.2f}  A {da:.2f}  |diff| {abs(da - db):.2f} mm ({b['B_class']})")
    print(f"   |A - B|: median {st.median(diffs):.2f} mm, max {max(diffs):.2f} mm over {len(diffs)} lines")
    print()

    print("3. Two frames (reader A, rest1 against rest2, both at the least load)")
    fd, changed = [], []
    for t in trials:
        d1 = fnum(by[t]["rest1"]["A_candidates_dat_mm"])
        d2 = fnum(by[t]["rest2"]["A_candidates_dat_mm"])
        if len(d1) != len(d2):
            changed.append(f"{t[0]} {t[1]} ({len(d1)} vs {len(d2)})")
        for x in d1:
            if d2:
                fd.append(abs(min(d2, key=lambda y: abs(y - x)) - x))
    print(f"   matched lines {len(fd)}: |diff| median {st.median(fd):.2f} mm, max {max(fd):.2f} mm")
    print(f"   candidate count changed between the frames in {len(changed)} of {len(trials)} trials: {', '.join(changed) or '-'}")
    regs = [abs(float(by[t][k]["A_registration_mm"])) for t in trials for k in ("rest1", "rest2") if by[t][k]["A_fascia_line_found"] == "1"]
    print(f"   fascia-line registration (|surface-based - fascia-based|): median {st.median(regs):.2f} mm, max {max(regs):.2f} mm (n {len(regs)})")
    print()

    print("4. SAT and DAT per trial (reader A, mean of the two rest frames), rules S and B")
    rows = []
    for t in trials:
        r1, r2 = by[t]["rest1"], by[t]["rest2"]
        fat = (float(r1["multis_fat_mm"]) + float(r2["multis_fat_mm"])) / 2
        row = {"subject": t[0], "sex": r1["sex"], "age": r1["age"], "bmi": r1["bmi"], "site": t[1],
               "probe": r1["probe"], "frames": f"{r1['frame']} {r2['frame']}", "multis_fat_mm": round(fat, 2),
               "class_A": cls(int(r1["A_n_candidates"])), "class_B": B[t]["B_class"],
               "lines_dat_mm": r1["A_candidates_dat_mm"]}
        for tag in ("S", "B"):
            v = [r[f"A_{tag}_dat_mm"] for r in (r1, r2) if r.get(f"A_{tag}_dat_mm")]
            if len(v) == 2 and r1["A_n_candidates"] == r2["A_n_candidates"]:
                dat = st.mean(float(x) for x in v)
            elif v:
                dat = float(r1[f"A_{tag}_dat_mm"]) if r1.get(f"A_{tag}_dat_mm") else float(v[0])
            else:
                dat = None
            row[f"{tag}_sat_mm"] = "" if dat is None else round(fat - dat, 2)
            row[f"{tag}_dat_mm"] = "" if dat is None else round(dat, 2)
            row[f"{tag}_sat_share"] = "" if dat is None else round((fat - dat) / fat, 3)
        rows.append(row)
        print(f"   {t[0]} {row['sex'][0]} {row['age']} y BMI {row['bmi']} {t[1]}: fat {fat:.2f}; "
              f"S SAT/DAT {row['S_sat_mm']}/{row['S_dat_mm']} (share {row['S_sat_share']}); "
              f"B {row['B_sat_mm']}/{row['B_dat_mm']} (share {row['B_sat_share']})")
    with open(out_csv, "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
        w.writeheader()
        w.writerows(rows)
    print()

    print("5. Per site, sexes weighted equally (the mean of the sexes' values; n = 1 per sex at most)")
    for site in sorted(set(t[1] for t in trials)):
        for tag in ("S", "B"):
            per_sex = {}
            for r in rows:
                if r["site"] == site and r[f"{tag}_sat_share"] != "":
                    per_sex.setdefault(r["sex"], []).append(r[f"{tag}_sat_share"])
            if not per_sex:
                print(f"   {site} rule {tag}: no line in either sex")
                continue
            means = {s: st.mean(v) for s, v in per_sex.items()}
            pooled = st.mean(means.values())
            both = "both sexes" if len(means) == 2 else f"{list(means)[0]} only"
            print(f"   {site} rule {tag}: SAT share {pooled:.2f} ({both}; " + ", ".join(f"{s} {m:.2f}" for s, m in means.items()) + ")")
    print()

    print(f"6. Against yamada2024's derived forearm share {YAMADA_SHARE} (R47a 2.2)")
    fore = [r for r in rows if r["site"].startswith("LA")]
    seen = [r for r in fore if r["S_sat_share"] != ""]
    print(f"   forearm trials {len(fore)}; with a candidate line {len(seen)}; shares (rule S) "
          + ", ".join(f"{r['subject']} {r['site']} {r['S_sat_share']}" for r in seen))
    print(f"   lowest forearm share seen {min(r['S_sat_share'] for r in seen):.2f}; "
          f"a line at {YAMADA_SHARE} of the fat would lie {YAMADA_SHARE * st.mean(r['multis_fat_mm'] for r in fore):.2f} mm "
          f"below the skin on these forearms (mean fat {st.mean(r['multis_fat_mm'] for r in fore):.2f} mm)")
    print()

    print("7. Under the probe (indentation trials, rest1 against the peak-force frame, reader A)")
    for t in trials:
        if "peak" not in by[t]:
            continue
        r1, pk = by[t]["rest1"], by[t]["peak"]
        d1, dp = fnum(r1["A_candidates_dat_mm"]), fnum(pk["A_candidates_dat_mm"])
        f1, fp = float(r1["multis_fat_mm"]), float(pk["multis_fat_mm"])
        msg = f"   {t[0]} {t[1]}: F {r1['Fz_N']} -> {pk['Fz_N']} N, MULTIS fat {f1:.2f} -> {fp:.2f} mm"
        if d1 and len(d1) == len(dp):
            msg += "; lines' DAT " + " ".join(f"{a:.2f}->{b:.2f}" for a, b in zip(d1, dp))
            msg += f"; shallowest line's SAT {f1 - d1[0]:.2f} -> {fp - dp[0]:.2f}"
            msg += f"; share of the fat's thinning below it {(d1[0] - dp[0]) / (f1 - fp):.2f}"
        else:
            msg += f"; candidates {len(d1)} -> {len(dp)} (not matched)"
        print(msg)
    print()

    print("8. MULTIS's own repeated readings (trials whose thickness was read three times)")
    for t in trials:
        trial = by[t]["rest1"]["trial"]
        xmls = sorted(glob.glob(os.path.join(cine_dir, t[0], "TissueThickness", "UltrasoundManual", trial + "_manThick*.xml")))
        if len(xmls) < 2:
            continue
        X = [xml_frames(p) for p in xmls]
        common = sorted(set.intersection(*(set(x) for x in X)))
        dfat = [max(x[k][1] for x in X) - min(x[k][1] for x in X) for k in common]
        dskin = [max(x[k][0] for x in X) - min(x[k][0] for x in X) for k in common]
        users = [re.search(r'user="([^"]*)"', open(p, encoding="utf-8", errors="replace").read()) for p in xmls]
        nusers = len(set(u.group(1) for u in users if u))
        print(f"   {t[0]} {t[1]}: {len(xmls)} readings by {nusers} distinct user ids, {len(common)} common frames; "
              f"fat range max {max(dfat):.2f} mm, skin range max {max(dskin):.2f} mm")


if __name__ == "__main__":
    if len(sys.argv) != 5:
        sys.exit(__doc__)
    main(*sys.argv[1:])
