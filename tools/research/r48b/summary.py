"""R48b: classify each trial's membranous-layer line and summarise the cohort (every number in the report).

Usage (standard library only):
    python3 -I tools/research/r48b/summary.py <out/r48b_auto.csv> <manifest.tsv> <r48a out/r48a_auto.csv> \
        <out/r48b_reader_b.csv> <out/r48b_trials.csv> <out/r48b_site.csv> [<out/r48b_reader_c.csv>]
Prints the summary (saved as out/r48b_summary.txt) and writes the per-trial table (sex, age, BMI,
site, class, SAT, DAT, share, rest-to-peak thinning) and the per-site table. Derived numbers only.

Classes (reader A, R48a's `layers.py`, on the two rest frames; judged rules):
  unambiguous  one candidate line in both rest frames, at depths within 0.5 mm of each other;
  multiple     two or more candidates in either rest frame, or one in each at depths > 0.5 mm apart;
  absent       no candidate in either rest frame; or one in only one of them ("one frame");
               "too thin" marks trials whose MULTIS fat is under 1.0 mm, where the reader's
               margins (0.4 mm below the skin, 0.6 mm above the fascia) leave no room for a line.
Depths come from the deep-fascia line: DAT = fascia line - membranous line; SAT = MULTIS fat - DAT
(`neumann2018`'s readers' fat; measured). Pooled values weight the sexes equally: the mean of the
men's and the women's values (means for thicknesses and shares, medians for ratios).
"""
import csv
import math
import statistics as st
import sys

SITES = ["UA_AC", "UA_PC", "LA_AC", "LA_PC"]
SITE_NAME = {"UA_AC": "central anterior upper arm", "UA_PC": "central posterior upper arm",
             "LA_AC": "central anterior forearm", "LA_PC": "central posterior forearm"}
SEXES = ["Male", "Female"]
MATCH_MM = 0.5
THIN_MM = 1.0
MIN_THIN_MM = 0.3  # the fat's thinning below which a layer's share of it is not computed


def fnum(s):
    return [float(x) for x in s.split()] if s else []


def fmt(x, d=2):
    return "" if x is None or (isinstance(x, float) and math.isnan(x)) else f"{x:.{d}f}"


def msd(v):
    if not v:
        return "n 0"
    return f"n {len(v)}, mean {st.mean(v):.2f}" + (f" ± {st.stdev(v):.2f}" if len(v) > 1 else "") + f", median {st.median(v):.2f}"


def pooled(by_sex, f=st.mean):
    """The mean over the sexes of each sex's statistic f; None unless both sexes have values."""
    if all(by_sex.get(s) for s in SEXES):
        return st.mean(f(by_sex[s]) for s in SEXES)
    return None


def classify(r1, r2):
    n1, n2 = int(r1["A_n_candidates"]), int(r2["A_n_candidates"])
    fat = (float(r1["multis_fat_mm"]) + float(r2["multis_fat_mm"])) / 2
    d1, d2 = fnum(r1["A_candidates_dat_mm"]), fnum(r2["A_candidates_dat_mm"])
    if n1 == 0 and n2 == 0:
        return "absent", ("too thin" if fat < THIN_MM else "none")
    if n1 == 1 and n2 == 1:
        return ("unambiguous", "") if abs(d1[0] - d2[0]) <= MATCH_MM else ("multiple", "moved")
    if max(n1, n2) >= 2:
        return "multiple", f"{max(n1, n2)} lines"
    return "absent", "one frame"


def main(auto_csv, manifest, r48a_auto, b_csv, out_trials, out_site, c_csv=None):
    A = list(csv.DictReader(open(auto_csv)))
    by = {}
    for r in A:
        by.setdefault(r["trial"], {})[r["role"]] = r
    M = list(csv.DictReader(open(manifest), delimiter="\t"))
    kinds = {}
    for m in M:
        kinds.setdefault(m["kind"], [0, 0])
        kinds[m["kind"]][0] += 1
        kinds[m["kind"]][1] += int(m["bytes"])
    total = sum(v[1] for v in kinds.values())

    print("R48b summary: the membranous layer in the MULTIS in vivo cohort's central arm indentation trials")
    print()
    print("0. Download (manifest)")
    for k, (n, b) in kinds.items():
        print(f"   {k}: {n} requests, {b / 1e6:.2f} MB")
    print(f"   total {total / 1e6:.2f} MB ({total} bytes); cap 150 MB")
    frames = [m for m in M if m["kind"] == "frame"]
    fb = [int(m["bytes"]) for m in frames]
    print(f"   frame item size: median {st.median(fb) / 1e3:.1f} kB, range {min(fb) / 1e3:.1f}-{max(fb) / 1e3:.1f} kB")
    print()

    rows = []
    errors = []
    for t, d in by.items():
        if not all(k in d for k in ("rest1", "rest2", "peak")) or any(d[k].get("error") for k in d):
            errors.append(t)
            continue
        r1, r2, pk = d["rest1"], d["rest2"], d["peak"]
        c, sub = classify(r1, r2)
        f1, f2, fp = float(r1["multis_fat_mm"]), float(r2["multis_fat_mm"]), float(pk["multis_fat_mm"])
        fat = (f1 + f2) / 2
        row = {"subject": r1["subject"], "sex": r1["sex"], "age": r1["age"], "bmi": r1["bmi"], "site": r1["site"],
               "trial": t, "probe": r1["probe"], "frames": f"{r1['frame']} {r2['frame']} {pk['frame']}",
               "multis_fat_mm": round(fat, 3), "n_lines_rest": f"{r1['A_n_candidates']} {r2['A_n_candidates']}",
               "fascia_line_found": f"{r1['A_fascia_line_found']} {r2['A_fascia_line_found']}",
               "class": c, "subclass": sub, "lines_dat_mm_rest1": r1["A_candidates_dat_mm"]}
        if c == "unambiguous":
            dat = (fnum(r1["A_candidates_dat_mm"])[0] + fnum(r2["A_candidates_dat_mm"])[0]) / 2
            row.update({"sat_mm": round(fat - dat, 3), "dat_mm": round(dat, 3), "sat_share": round((fat - dat) / fat, 4)})
            dp = fnum(pk["A_candidates_dat_mm"])
            row["n_lines_peak"] = len(dp)
            if len(dp) == 1:
                d1 = fnum(r1["A_candidates_dat_mm"])[0]
                s1, sp = f1 - d1, fp - dp[0]
                row.update({"F_peak_N": pk["F_N"], "fat_peak_mm": round(fp, 3), "dat_peak_mm": round(dp[0], 3),
                            "sat_peak_mm": round(sp, 3), "d_fat_mm": round(f1 - fp, 3), "d_dat_mm": round(d1 - dp[0], 3),
                            "d_sat_mm": round(s1 - sp, 3), "strain_fat": round((f1 - fp) / f1, 4),
                            "strain_dat": round((d1 - dp[0]) / d1, 4), "strain_sat": round((s1 - sp) / s1, 4)})
        elif c == "multiple":
            d = fnum(r1["A_candidates_dat_mm"]) or fnum(r2["A_candidates_dat_mm"])
            src = r1 if fnum(r1["A_candidates_dat_mm"]) else r2
            con = fnum(src["A_candidates_contrast_mad"])
            f = float(src["multis_fat_mm"])
            dS = max(d)  # the shallowest line has the largest DAT
            dB = d[max(range(len(d)), key=lambda i: con[i])]
            row.update({"rule_S_sat_share": round((f - dS) / f, 4), "rule_B_sat_share": round((f - dB) / f, 4),
                        "rule_S_sat_mm": round(f - dS, 3), "rule_B_sat_mm": round(f - dB, 3)})
        rows.append(row)
    keys = []
    for r in rows:
        for k in r:
            if k not in keys:
                keys.append(k)
    with open(out_trials, "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=keys)
        w.writeheader()
        w.writerows(rows)

    subj = {r["subject"]: r for r in rows}
    print(f"1. Cohort: {len(rows)} trials read on {len(subj)} subjects "
          f"({sum(1 for r in subj.values() if r['sex'] == 'Male')} men, {sum(1 for r in subj.values() if r['sex'] == 'Female')} women); "
          f"not read: {len(errors)} {' '.join(errors)}")
    for s in SEXES:
        v = [r for r in subj.values() if r["sex"] == s]
        print(f"   {s}: age {msd([float(r['age']) for r in v])}; BMI {msd([float(r['bmi']) for r in v])}")
    fl = [x for r in rows for x in r["fascia_line_found"].split()]
    print(f"   rest frames with a deep-fascia line found: {fl.count('1')} of {len(fl)}")
    print()

    print("2. Class by site and sex (trials; share of the site's trials)")
    site_rows = []
    for site in SITES:
        for sex in SEXES + ["both"]:
            v = [r for r in rows if r["site"] == site and (sex == "both" or r["sex"] == sex)]
            cnt = {c: sum(1 for r in v if r["class"] == c) for c in ("unambiguous", "multiple", "absent")}
            subs = {}
            for r in v:
                if r["subclass"]:
                    subs[f"{r['class']}:{r['subclass']}"] = subs.get(f"{r['class']}:{r['subclass']}", 0) + 1
            n = len(v)
            print(f"   {site} {sex:6s} n {n:3d}: unambiguous {cnt['unambiguous']:3d} ({cnt['unambiguous'] / n:.2f}), "
                  f"multiple {cnt['multiple']:3d} ({cnt['multiple'] / n:.2f}), absent {cnt['absent']:3d} ({cnt['absent'] / n:.2f}); "
                  + ", ".join(f"{k} {x}" for k, x in sorted(subs.items())))
        fr = {}
        for sex in SEXES:
            v = [r for r in rows if r["site"] == site and r["sex"] == sex]
            fr[sex] = {c: sum(1 for r in v if r["class"] == c) / len(v) for c in ("unambiguous", "multiple", "absent")}
        pe = {c: st.mean(fr[s][c] for s in SEXES) for c in ("unambiguous", "multiple", "absent")}
        print(f"   {site} sexes weighted equally: unambiguous {pe['unambiguous']:.2f}, multiple {pe['multiple']:.2f}, absent {pe['absent']:.2f}")
        site_rows.append({"site": site, **{f"frac_{c}_sexes_equal": round(x, 3) for c, x in pe.items()},
                          **{f"frac_{c}_{s[0]}": round(fr[s][c], 3) for s in SEXES for c in fr[s]}})
    print()

    print("3. MULTIS fat (mean of the rest frames, mm) by class, all sexes")
    for site in SITES:
        print(f"   {site}: " + "; ".join(
            f"{c} {msd([r['multis_fat_mm'] for r in rows if r['site'] == site and r['class'] == c])}"
            for c in ("unambiguous", "multiple", "absent")))
    print()

    print("4. Where the line is unambiguous: SAT, DAT (mm) and SAT share, by site and sex")
    for site in SITES:
        sr = next(x for x in site_rows if x["site"] == site)
        for q in ("sat_mm", "dat_mm", "sat_share"):
            bs = {s: [r[q] for r in rows if r["site"] == site and r["sex"] == s and r["class"] == "unambiguous"] for s in SEXES}
            p = pooled(bs)
            print(f"   {site} {q:9s} M {msd(bs['Male'])} | F {msd(bs['Female'])} | sexes equal {fmt(p)}")
            sr[f"{q}_M_mean"] = fmt(st.mean(bs["Male"]) if bs["Male"] else None, 3)
            sr[f"{q}_F_mean"] = fmt(st.mean(bs["Female"]) if bs["Female"] else None, 3)
            sr[f"{q}_sexes_equal"] = fmt(p, 3)
            sr[f"{q}_n"] = f"{len(bs['Male'])} {len(bs['Female'])}"
        sh = {s: [r["sat_share"] for r in rows if r["site"] == site and r["sex"] == s and r["class"] == "unambiguous"] for s in SEXES}
        allv = sorted(sh["Male"] + sh["Female"])
        if len(allv) >= 4:
            q = st.quantiles(allv, n=4)
            print(f"   {site} SAT share quartiles (all) {q[0]:.2f} / {q[1]:.2f} / {q[2]:.2f}; range {allv[0]:.2f}-{allv[-1]:.2f}")
    print()

    print("5. Where the line is multiple: SAT share under rule S (shallowest) and rule B (brightest), rest1")
    for site in SITES:
        for rule in ("S", "B"):
            bs = {s: [r[f"rule_{rule}_sat_share"] for r in rows if r["site"] == site and r["sex"] == s and r["class"] == "multiple"] for s in SEXES}
            print(f"   {site} rule {rule}: M {msd(bs['Male'])} | F {msd(bs['Female'])} | sexes equal {fmt(pooled(bs))}")
    print()

    print("6. The posterior upper arm against pirri2022's doubled membranous layer")
    for site in SITES:
        v = [r for r in rows if r["site"] == site]
        nl = [max(int(x) for x in r["n_lines_rest"].split()) for r in v]
        print(f"   {site}: trials with >= 2 lines in a rest frame {sum(1 for x in nl if x >= 2)}/{len(v)} "
              f"({sum(1 for x in nl if x >= 2) / len(v):.2f}); >= 3 lines {sum(1 for x in nl if x >= 3)}; "
              f"lines per trial (max of rest frames) mean {st.mean(nl):.2f}")
    gaps = []
    for r in rows:
        if r["site"] == "UA_PC" and r["class"] == "multiple":
            d = sorted(fnum(r["lines_dat_mm_rest1"]), reverse=True)
            if len(d) >= 2:
                gaps.append(d[0] - d[1])
    print(f"   UA_PC multiple: depth gap between the first two lines {msd(gaps)} mm")
    print()

    print("7. Rest (rest1) to peak force, where both frames show the one line (unambiguous at rest, one line at peak)")
    for site in SITES:
        u = [r for r in rows if r["site"] == site and r["class"] == "unambiguous"]
        v = [r for r in u if "d_fat_mm" in r]
        print(f"   {site}: unambiguous {len(u)}, one line at peak too {len(v)}")
        if not v:
            continue
        for q in ("F_peak_N", "d_fat_mm", "d_sat_mm", "d_dat_mm", "strain_fat", "strain_sat", "strain_dat"):
            bs = {s: [float(r[q]) for r in v if r["sex"] == s] for s in SEXES}
            print(f"      {q:10s} M {msd(bs['Male'])} | F {msd(bs['Female'])} | sexes equal (means) {fmt(pooled(bs))}")
        bs = {s: [r["d_dat_mm"] / r["d_fat_mm"] for r in v if r["sex"] == s and r["d_fat_mm"] >= MIN_THIN_MM] for s in SEXES}
        print(f"      DAT share of the fat's thinning (fat thins >= {MIN_THIN_MM} mm): M {msd(bs['Male'])} | F {msd(bs['Female'])} | "
              f"sexes equal (medians) {fmt(pooled(bs, st.median))}")
        bs = {s: [r["strain_dat"] / r["strain_sat"] for r in v if r["sex"] == s and r["d_fat_mm"] >= MIN_THIN_MM and r["strain_sat"] > 0.02] for s in SEXES}
        print(f"      DAT strain / SAT strain (fat thins >= {MIN_THIN_MM} mm, SAT strain > 0.02): M {msd(bs['Male'])} | F {msd(bs['Female'])} | "
              f"sexes equal (medians) {fmt(pooled(bs, st.median))}")
        sr = next(x for x in site_rows if x["site"] == site)
        for q in ("strain_sat", "strain_dat"):
            bs = {s: [float(r[q]) for r in v if r["sex"] == s] for s in SEXES}
            sr[f"{q}_sexes_equal"] = fmt(pooled(bs), 3)
        bs = {s: [r["d_dat_mm"] / r["d_fat_mm"] for r in v if r["sex"] == s and r["d_fat_mm"] >= MIN_THIN_MM] for s in SEXES}
        sr["dat_share_of_thinning_sexes_equal_median"] = fmt(pooled(bs, st.median), 3)
        sr["n_peak_pairs"] = f"{sum(1 for r in v if r['sex'] == 'Male')} {sum(1 for r in v if r['sex'] == 'Female')}"
    print()

    print("8. Does the SAT share depend on the fat's thickness or BMI? (unambiguous trials; Pearson r)")
    for site in SITES:
        u = [r for r in rows if r["site"] == site and r["class"] == "unambiguous"]
        if len(u) < 5:
            print(f"   {site}: n {len(u)}")
            continue
        sh = [r["sat_share"] for r in u]
        print(f"   {site}: n {len(u)}; r(share, fat) {st.correlation(sh, [r['multis_fat_mm'] for r in u]):.2f}; "
              f"r(SAT, fat) {st.correlation([r['sat_mm'] for r in u], [r['multis_fat_mm'] for r in u]):.2f}; "
              f"r(DAT, fat) {st.correlation([r['dat_mm'] for r in u], [r['multis_fat_mm'] for r in u]):.2f}; "
              f"r(share, BMI) {st.correlation(sh, [float(r['bmi']) for r in u]):.2f}")
    print()

    print("9. Against R48a's pilot (the same reader on the same trials, where R48a read them)")
    P = {}
    for r in csv.DictReader(open(r48a_auto)):
        P.setdefault(r["trial"], {})[r["role"]] = r
    for t, d in P.items():
        if t not in by:
            print(f"   {t}: not in the cohort selection (another trial of that site was chosen)")
            continue
        a, b = d["rest1"], by[t]["rest1"]
        same = a["frame"] == b["frame"]
        print(f"   {t}: frame {a['frame']} vs {b['frame']}; lines {a['A_n_candidates']} vs {b['A_n_candidates']}; "
              f"DAT {a['A_candidates_dat_mm'] or '-'} vs {b['A_candidates_dat_mm'] or '-'}" + ("" if same else " (different frame)"))

    print()
    Bv = list(csv.DictReader(open(b_csv)))
    print(f"10. Reader A against a blind visual reading (reader B, judged) of {len(Bv)} random trials "
          f"({len(Bv) // 8} per site and sex; rest1 frame; two of them pilot trials, not blind)")
    T = {r["trial"]: r for r in rows}
    b3 = {"none": "absent", "single": "unambiguous", "weak": "unambiguous", "multiple": "multiple"}
    cl = ("unambiguous", "multiple", "absent")

    def confusion(pairs, ra, rb):
        conf, agree = {}, 0
        for a, b in pairs:
            conf[(a, b)] = conf.get((a, b), 0) + 1
            agree += a == b
        print(f"   rows {ra}, columns {rb} (weak counted as a single line): " + " / ".join(cl))
        for a in cl:
            print(f"   {ra[-1]} {a:11s}: " + " ".join(f"{conf.get((a, b), 0):3d}" for b in cl))
        n = len(pairs)
        pa = agree / n
        pe = sum((sum(1 for a, _ in pairs if a == c) / n) * (sum(1 for _, b in pairs if b == c) / n) for c in cl)
        print(f"   agreement {agree}/{n} ({pa:.2f}); Cohen's kappa {(pa - pe) / (1 - pe):.2f}")

    confusion([(T[b["trial"]]["class"], b3[b["B_class"]]) for b in Bv], "reader A", "reader B")
    both = sum(1 for b in Bv if b3[b["B_class"]] == "unambiguous" and T[b["trial"]]["class"] == "unambiguous")
    print(f"   B sees a single line in {sum(1 for b in Bv if b3[b['B_class']] == 'unambiguous')}; of those A calls unambiguous {both}")
    print(f"   A calls unambiguous {sum(1 for b in Bv if T[b['trial']]['class'] == 'unambiguous')}; of those B sees a single line {both}")
    print(f"   reader B's class by site (sexes weighted equally; n {len(Bv) // 8} per sex):")
    for site in SITES:
        fr = {}
        for sex in SEXES:
            v = [b for b in Bv if T[b["trial"]]["site"] == site and T[b["trial"]]["sex"] == sex]
            fr[sex] = {c: sum(1 for b in v if b3[b["B_class"]] == c) / len(v) for c in cl}
        print(f"   {site}: " + ", ".join(f"{c} {st.mean(fr[s][c] for s in SEXES):.2f} (M {fr['Male'][c]:.1f}, F {fr['Female'][c]:.1f})" for c in cl))
    print("   reader B's lines: SAT = line depth below the detected surface - MULTIS skin; share = SAT / MULTIS fat (rest1).")
    print("   Single (and weak) lines per trial; for multiple lines the shallowest and deepest give a bracket:")
    Ar1 = {r["trial"]: r for r in A if r["role"] == "rest1"}
    bs = {}
    for b in Bv:
        c = b3[b["B_class"]]
        if c == "absent":
            continue
        a = Ar1[b["trial"]]
        sk, ft = float(a["multis_skin_mm"]), float(a["multis_fat_mm"])
        Ls = fnum(b["B_lines_mm_below_surface"])
        t = T[b["trial"]]
        sh = [(x - sk) / ft for x in Ls]
        if c == "unambiguous":
            for site in (t["site"], "all"):
                bs.setdefault((site, t["sex"], "single"), []).append(sh[0])
                bs.setdefault((site, t["sex"], "single_sat_mm"), []).append(Ls[0] - sk)
                bs.setdefault((site, t["sex"], "single_dat_mm"), []).append(ft - (Ls[0] - sk))
            print(f"   {b['trial']} {t['sex'][0]} {t['site']} ({b['B_class']}): fat {ft:.2f}, SAT {Ls[0] - sk:.2f}, share {sh[0]:.2f}; "
                  f"reader A {t['class']}" + (f" share {t['sat_share']:.2f}" if t.get("sat_share") not in (None, "") else ""))
        else:
            for site in (t["site"], "all"):
                bs.setdefault((site, t["sex"], "shallowest"), []).append(min(sh))
                bs.setdefault((site, t["sex"], "deepest"), []).append(max(sh))
            print(f"   {b['trial']} {t['sex'][0]} {t['site']} (multiple): fat {ft:.2f}, shares " + " ".join(f"{x:.2f}" for x in sh))
    for site in SITES + ["all"]:
        for kind in ("single", "single_sat_mm", "single_dat_mm", "shallowest", "deepest"):
            by_sex = {s: bs.get((site, s, kind), []) for s in SEXES}
            if not any(by_sex.values()):
                continue
            print(f"   B {site} {kind:13s}: M {msd(by_sex['Male'])} | F {msd(by_sex['Female'])} | sexes equal {fmt(pooled(by_sex))}")
    ok = [T[b["trial"]] for b in Bv if b3[b["B_class"]] == "unambiguous" and T[b["trial"]]["class"] == "unambiguous"
          and "d_fat_mm" in T[b["trial"]]]
    print(f"   rest to peak where readers A and B both see one line and A sees it at peak too: {len(ok)} trials")
    for r in ok:
        share = f"{r['d_dat_mm'] / r['d_fat_mm']:.2f}" if r["d_fat_mm"] >= MIN_THIN_MM else "-"
        print(f"   {r['trial']} {r['sex'][0]}: F {r['F_peak_N']} N; fat thins {r['d_fat_mm']:.2f} mm (strain {r['strain_fat']:.2f}); "
              f"SAT strain {r['strain_sat']:.2f}, DAT strain {r['strain_dat']:.2f}; DAT share of the thinning {share}")
    if c_csv:
        print()
        Cv = {r["trial"]: r for r in csv.DictReader(open(c_csv))}
        Bd = {b["trial"]: b for b in Bv}
        common = [t for t in Bd if t in Cv]
        print(f"11. A second blind visual reader (reader C, judged; an independent agent, same protocol) on {len(common)} of reader B's trials")
        confusion([(b3[Bd[t]["B_class"]], b3[Cv[t]["C_class"]]) for t in common], "reader B", "reader C")
        confusion([(T[t]["class"], b3[Cv[t]["C_class"]]) for t in common], "reader A", "reader C")
        d = []
        for t in common:
            if b3[Bd[t]["B_class"]] == "unambiguous" and b3[Cv[t]["C_class"]] == "unambiguous":
                d.append(abs(fnum(Bd[t]["B_lines_mm_below_surface"])[0] - fnum(Cv[t]["C_lines_mm_below_surface"])[0]))
        print(f"   both B and C see one line: {len(d)} trials; |depth B - C| {msd(d)} mm")

    with open(out_site, "w", newline="") as f:
        ks = []
        for r in site_rows:
            for k in r:
                if k not in ks:
                    ks.append(k)
        w = csv.DictWriter(f, fieldnames=ks)
        w.writeheader()
        w.writerows(site_rows)


if __name__ == "__main__":
    if len(sys.argv) not in (7, 8):
        sys.exit(__doc__)
    main(*sys.argv[1:])
