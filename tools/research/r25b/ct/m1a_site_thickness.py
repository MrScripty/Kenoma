#!/usr/bin/env python3
"""R25b M1(a): the MULTIS analysts' manual skin, fat and muscle thickness at the 24 arm sites, nine donors.

Usage (standard library only; the archive is untrusted data, read only as text):
    python3 -I m1a_site_thickness.py <multis-invitro-r25b dir> <out dir>

Data: MULTIS in vitro (CC BY 4.0; registry ids `multis-simtk`, `schimmoeller2020`; credit "MULTIS on SimTK,
A. Erdemir and colleagues"), donors CMULTIS004-1 ... 012-1, right arms, fresh-frozen cadavers, straight in a neutral
fixture, lying on the back. For each donor and each of the three manual reads
(`TissueThickness/{UltrasoundManual,CTManual_zProbe,MRManual_zProbe}`) the trial the analysts chose per site is the
`Anatomical` file named in that directory's `<donor>_TA_inclusion.xml` ("None" = no read). Each file's <Thickness>
blocks (Skin, Fat, Muscle, mm) are averaged over its frames (ultrasound: the analyst read 1-3 frames of the trial;
CT and MR: one probe-plane slice). The CT/MR probe position (`USPosition CoordinateSys="CT"`, m) is kept in mm.
Demographics (age, sex, height, mass) from `Configuration/<donor>.xml`; BMI = mass / height^2 (derived).

Writes <out>/m1_site_thickness.csv (one row per donor, site, modality), m1_site_summary.csv (site means and SD over
donors per modality and the paired mean differences CT-US, MR-US, CT-MR per site), m1_modality_diff.csv (paired
differences over all sites and donors) and m1_donor_segment_means.csv (each donor's 12-site means per segment).
Prints the summary.
"""
import csv
import math
import os
import re
import sys

DONORS = [f"{i:03d}" for i in range(4, 13)]
MODS = {"US": "UltrasoundManual", "CT": "CTManual_zProbe", "MR": "MRManual_zProbe"}
SEGS = {"UpperArm": "UA", "LowerArm": "LA"}
SIDE = {"Anterior": "A", "Posterior": "P", "Medial": "M", "Lateral": "L"}
LEVEL = {"Proximal": "P", "Central": "C", "Distal": "D"}
NUM = r"([-+0-9.eEnaNinf]+)"
PAIRS = (("CT", "US"), ("MR", "US"), ("CT", "MR"))


def num(s):
    try:
        v = float(s)
    except ValueError:
        return math.nan
    return v if math.isfinite(v) else math.nan


def demographics(root, donor):
    t = open(os.path.join(root, f"CMULTIS{donor}-1", "Configuration", f"CMULTIS{donor}-1.xml"),
             encoding="latin-1").read()
    age = num(re.search(r"<Age type='DBL'>" + NUM + "<", t).group(1))
    sex = re.search(r"<Gender type='Enum U32' sel='(\w+)'", t).group(1)
    h = num(re.search(r"<Height mems='2'>\s*<Magnitude type='DBL'>" + NUM + "<", t).group(1))
    m = num(re.search(r"<Mass mems='2'>\s*<Magnitude type='DBL'>" + NUM + "<", t).group(1))
    return dict(age=age, sex=sex[0], height_cm=h, mass_kg=m, bmi=m / (h / 100) ** 2)


def read_trial(path):
    t = open(path, encoding="latin-1").read()
    vals = {"skin": [], "fat": [], "muscle": []}
    for block in re.findall(r"<Thickness>(.*?)</Thickness>", t, re.S):
        for k, tag in (("skin", "Skin"), ("fat", "Fat"), ("muscle", "Muscle")):
            mm = re.search(rf"<{tag} units=\"mm\">" + NUM + f"</{tag}>", block)
            if mm:
                v = num(mm.group(1))
                if not math.isnan(v):
                    vals[k].append(v)
    out = {k: (sum(v) / len(v) if v else math.nan) for k, v in vals.items()}
    out["frames"] = len(re.findall(r"<Thickness>", t))
    pos = re.search(r'<USPosition CoordinateSys="CT">\s*<x units="m">' + NUM + r'</x>\s*<y units="m">' + NUM +
                    r'</y>\s*<z units="m">' + NUM + "</z>", t)
    if pos:
        out["ct_x_mm"], out["ct_y_mm"], out["ct_z_mm"] = (num(pos.group(i)) * 1000 for i in (1, 2, 3))
    else:
        out["ct_x_mm"] = out["ct_y_mm"] = out["ct_z_mm"] = math.nan
    return out


def stats(v):
    v = [x for x in v if not math.isnan(x)]
    if not v:
        return math.nan, math.nan, 0
    mu = sum(v) / len(v)
    sd = math.sqrt(sum((x - mu) ** 2 for x in v) / (len(v) - 1)) if len(v) > 1 else math.nan
    return mu, sd, len(v)


def fmt(v):
    if isinstance(v, float):
        return "" if math.isnan(v) else round(v, 3)
    return v


def wcsv(path, data, keys=None):
    keys = keys or list(data[0].keys())
    with open(path, "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=keys, extrasaction="ignore")
        w.writeheader()
        for r in data:
            w.writerow({k: fmt(r[k]) for k in keys})


def main():
    root, out_dir = sys.argv[1:3]
    os.makedirs(out_dir, exist_ok=True)
    rows = []
    for donor in DONORS:
        demo = demographics(root, donor)
        for mod, sub in MODS.items():
            d = os.path.join(root, f"CMULTIS{donor}-1", "TissueThickness", sub)
            inc = open(os.path.join(d, f"CMULTIS{donor}-1_TA_inclusion.xml"), encoding="latin-1").read()
            for seg, sc in SEGS.items():
                body = re.search(rf"<{seg}>(.*?)</{seg}>", inc, re.S).group(1)
                for lev, lc in LEVEL.items():
                    for side, s in SIDE.items():
                        site = f"{sc}_{s}{lc}"
                        m = re.search(rf'<{lev}{side} Anatomical="([^"]*)"', body)
                        name = m.group(1) if m else "None"
                        r = dict(donor=donor, site=site, modality=mod, trial=name, **demo)
                        if name == "None" or not os.path.exists(os.path.join(d, name)):
                            r.update(skin=math.nan, fat=math.nan, muscle=math.nan, frames=0,
                                     ct_x_mm=math.nan, ct_y_mm=math.nan, ct_z_mm=math.nan)
                        else:
                            r.update(read_trial(os.path.join(d, name)))
                        rows.append(r)
    wcsv(os.path.join(out_dir, "m1_site_thickness.csv"), rows,
         ["donor", "site", "modality", "skin", "fat", "muscle", "age", "sex", "bmi", "height_cm", "mass_kg",
          "frames", "ct_x_mm", "ct_y_mm", "ct_z_mm", "trial"])
    get = {(r["donor"], r["site"], r["modality"]): r for r in rows}
    sites = list(dict.fromkeys(r["site"] for r in rows))
    summ = []
    for site in sites:
        row = {"site": site}
        for mod in MODS:
            for k in ("skin", "fat", "muscle"):
                mu, sd, n = stats([get[(d, site, mod)][k] for d in DONORS])
                row[f"{mod}_{k}_mean"], row[f"{mod}_{k}_sd"], row[f"{mod}_{k}_n"] = mu, sd, n
        for a, b in PAIRS:
            for k in ("skin", "fat"):
                mu, sd, n = stats([get[(d, site, a)][k] - get[(d, site, b)][k] for d in DONORS])
                row[f"d_{a}-{b}_{k}"], row[f"d_{a}-{b}_{k}_n"] = mu, n
        summ.append(row)
    overall = []
    for a, b in PAIRS:
        for k in ("skin", "fat", "muscle"):
            mu, sd, n = stats([get[(d, s, a)][k] - get[(d, s, b)][k] for d in DONORS for s in sites])
            overall.append(dict(pair=f"{a}-{b}", layer=k, mean_diff=mu, sd_diff=sd, n=n))
    donor_means = []
    for donor in DONORS:
        r0 = get[(donor, sites[0], "CT")]
        for mod in MODS:
            for sc in ("UA", "LA"):
                mu, _, n = stats([get[(donor, s, mod)]["fat"] for s in sites if s.startswith(sc)])
                mus, _, _ = stats([get[(donor, s, mod)]["skin"] for s in sites if s.startswith(sc)])
                donor_means.append(dict(donor=donor, modality=mod, segment=sc, fat_mean=mu, skin_mean=mus, n=n,
                                        sex=r0["sex"], age=r0["age"], bmi=r0["bmi"]))
    wcsv(os.path.join(out_dir, "m1_site_summary.csv"), summ)
    wcsv(os.path.join(out_dir, "m1_modality_diff.csv"), overall)
    wcsv(os.path.join(out_dir, "m1_donor_segment_means.csv"), donor_means)
    for donor in DONORS:
        r = get[(donor, sites[0], "CT")]
        print(f"d{donor} {r['sex']} {r['age']:.0f} y BMI {r['bmi']:.2f}")
    print("site  " + "  ".join(f"{m} fat mean(sd,n)" for m in MODS) + "  CT-US  MR-US fat")
    for row in summ:
        print(row["site"], "  ".join(f"{row[f'{m}_fat_mean']:.2f}({row[f'{m}_fat_sd']:.2f},{row[f'{m}_fat_n']})"
                                     for m in MODS), f"{row['d_CT-US_fat']:+.2f} {row['d_MR-US_fat']:+.2f}")
    for o in overall:
        print("overall", o["pair"], o["layer"], f"mean {o['mean_diff']:+.3f} sd {o['sd_diff']:.3f} n {o['n']}")
    for r in donor_means:
        print("donor-mean", r["donor"], r["modality"], r["segment"],
              f"fat {r['fat_mean']:.2f} skin {r['skin_mean']:.2f} n {r['n']}")


if __name__ == "__main__":
    main()
