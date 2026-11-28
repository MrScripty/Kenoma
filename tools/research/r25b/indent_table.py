"""R25b: the MULTIS indentation trials as one table per trial, with each subject's metadata.

Usage (standard library only; the downloads are untrusted data and are only parsed):
    python3 -I tools/research/r25b/indent_table.py <in vivo dir> <in vitro dir> <out dir>

<in vivo dir>  : local/research-data/multis-invivo-indent-r25b/ (archive.simtk.org/multis, CC BY 4.0)
<in vitro dir> : local/research-data/multis-invitro-r25b/       (archive.simtk.org/multisgamma, CC BY 4.0)
The XML files are untrusted and are parsed by pattern, not by an XML parser.

For each subject and each of the eight indentation sites (UA, LA, UL, LL x anterior, posterior;
central level) it takes the trial the archive's TA_inclusion.xml names (else the last analysed
`_I-` trial) and, as `neumann2023` describes the processing:
  - force reset to zero at the first analysed frame (the start of indentation), magnitude |F - F0|;
  - pressure P = |F - F0| / A, A the probe's face: 9L4 45 x 15 mm, 14L5 45 x 8 mm
    (`schimmoeller2020`; the probe of each trial is named in its State.cfg);
  - displacement = the bulk (skin + fat + muscle) thickness change from the first frame;
  - frames up to the peak force; slopes by least squares through zero.
Per trial it writes the surface stiffness k = dP/d(bulk) (MPa/mm), the fat's, muscle's and skin's
pressure per own thickness change (MPa/mm) and per own strain (apparent modulus, kPa), each layer's
compliance (thinning regressed on pressure through zero, mm/MPa), the
compliance A/k (mm^3/N, neumann2023 eq. 4), peak force, pressure, strains and the ramp rate.

Outputs: <out>/r25b_indent_trials.csv and <out>/r25b_subjects.csv.
"""
import csv
import math
import os
import re
import sys

AREA = {"9L4": 45.0 * 15.0, "14L5": 45.0 * 8.0}   # mm^2, schimmoeller2020
HALF_WIDTH = {"9L4": 7.5, "14L5": 4.0}           # mm
SITES = [("UA", "A"), ("UA", "P"), ("LA", "A"), ("LA", "P"), ("UL", "A"), ("UL", "P"), ("LL", "A"), ("LL", "P")]
INCL = {"UpperArm": "UA", "LowerArm": "LA", "UpperLeg": "UL", "LowerLeg": "LL"}


def _read(path):
    with open(path, "rb") as f:
        return f.read().decode("latin-1")


def _tag(text, tag):
    m = re.search(r"<" + tag + r"\b[^>]*>([^<]*)</" + tag + ">", text)
    return m.group(1).strip() if m else None


def _sel(text, tag):
    m = re.search(r"<" + tag + r"\b[^>]*\bsel='([^']*)'", text)
    return m.group(1).strip() if m else None


def subject_meta(path, cohort):
    """Parsed by pattern, not by an XML parser (the files are untrusted)."""
    t = _read(path)
    hm = re.search(r"<Height\b[^>]*>\s*<Magnitude[^>]*>([^<]*)<", t)
    mm = re.search(r"<Mass\b[^>]*>\s*<Magnitude[^>]*>([^<]*)<", t)
    h, m = float(hm.group(1)), float(mm.group(1))
    act = _sel(t, "Lifestyle") or ""
    meta = {"cohort": cohort, "subject": _tag(t, "Subject_ID"), "age": float(_tag(t, "Age")),
            "sex": _sel(t, "Gender"), "height_cm": h, "mass_kg": m, "bmi": round(m / (h / 100) ** 2, 3),
            "activity": " ".join(act.split())}
    for seg in ("Upper_Arm", "Lower_Arm"):
        blk = re.search(r"<" + seg + r"\b[^>]*>(.*?)</" + seg + ">", t, re.S)
        if not blk:
            continue
        for d, v in re.findall(r"<description[^>]*>([^<]*)</description>\s*<measurement[^>]*>([^<]*)</measurement>", blk.group(1)):
            meta[f"{seg.lower()}_{d.strip().lower().replace(' ', '_')}_cm"] = float(v)
    return meta


def probe_of(state_cfg):
    if not state_cfg or not os.path.exists(state_cfg):
        return None
    with open(state_cfg, "rb") as f:
        head = f.read(4000).decode("latin-1")
    m = re.search(r'Description = "(9L4|14L5) Ultrasound"', head)
    return m.group(1) if m else None


def read_frames(path):
    out = []
    for fr in re.findall(r"<Frame\b[^>]*>(.*?)</Frame>", _read(path), re.S):
        tm = re.search(r'<Time\b[^>]*value="([^"]+)"', fr)
        try:
            t = float(tm.group(1))
            F = [float(_tag(fr, k)) for k in ("Fx", "Fy", "Fz")]
            th = [float(_tag(fr, k)) for k in ("Skin", "Fat", "Muscle")]
        except (AttributeError, TypeError, ValueError):
            continue
        if any(math.isnan(x) for x in th + F):
            continue
        out.append((t, F, th))
    out.sort(key=lambda r: r[0])
    return out


def slope0(x, y):
    sxx = sum(a * a for a in x)
    return sum(a * b for a, b in zip(x, y)) / sxx if sxx > 0 else float("nan")


def trial_row(path, probe):
    fr = read_frames(path)
    if len(fr) < 4 or probe is None:
        return None
    t0, F0, th0 = fr[0]
    P, db, ds, df, dm = [], [], [], [], []
    for t, F, th in fr:
        mag = math.sqrt(sum((a - b) ** 2 for a, b in zip(F, F0)))
        P.append(mag / AREA[probe])                      # N/mm^2 = MPa
        ds.append(th0[0] - th[0])
        df.append(th0[1] - th[1])
        dm.append(th0[2] - th[2])
        db.append(sum(th0) - sum(th))
    ipk = max(range(len(P)), key=lambda i: P[i])
    sl = slice(0, ipk + 1)
    P, db, ds, df, dm = P[sl], db[sl], ds[sl], df[sl], dm[sl]
    if len(P) < 4:
        return None
    k_bulk = slope0(db, P)
    k_fat = slope0(df, P)
    k_mus = slope0(dm, P)
    ef = [d / th0[1] for d in df]
    em = [d / th0[2] for d in dm]
    eb = [d / sum(th0) for d in db]
    return {
        "probe": probe, "area_mm2": AREA[probe], "half_width_mm": HALF_WIDTH[probe], "frames": len(P),
        "skin0_mm": th0[0], "fat0_mm": th0[1], "muscle0_mm": th0[2], "bulk0_mm": sum(th0),
        "F_peak_N": P[-1] * AREA[probe] if P else float("nan"), "P_peak_kPa": max(P) * 1000,
        "ramp_s": (fr[ipk][0] - t0) / 1000.0,
        "d_bulk_peak_mm": db[-1], "d_fat_peak_mm": df[-1], "d_muscle_peak_mm": dm[-1], "d_skin_peak_mm": ds[-1],
        "strain_bulk_peak": eb[-1], "strain_fat_peak": ef[-1], "strain_muscle_peak": em[-1],
        "k_bulk_MPa_per_mm": k_bulk, "compliance_A_over_k_mm3_per_N": 1.0 / k_bulk if k_bulk > 0 else float("nan"),
        "k_fat_MPa_per_mm": k_fat, "k_muscle_MPa_per_mm": k_mus,
        "E_app_fat_kPa": slope0(ef, P) * 1000, "E_app_muscle_kPa": slope0(em, P) * 1000,
        "E_app_bulk_kPa": slope0(eb, P) * 1000,
        "rate_mm_per_s": db[-1] / ((fr[ipk][0] - t0) / 1000.0) if fr[ipk][0] > t0 else float("nan"),
        # compliances: each layer's thinning regressed on pressure through zero (mm per MPa); robust
        # where a layer barely thins (the fat's share is 6-25 % of the bulk's)
        "c_fat_mm_per_MPa": slope0(P, df), "c_muscle_mm_per_MPa": slope0(P, dm),
        "c_skin_mm_per_MPa": slope0(P, ds), "c_bulk_mm_per_MPa": slope0(P, db),
    }


def inclusion(path):
    """{(seg, side): trial file} from TA_inclusion.xml, central level (parsed by pattern)."""
    out = {}
    if not os.path.exists(path):
        return out
    t = _read(path)
    for tag, seg in INCL.items():
        blk = re.search(r"<" + tag + r">(.*?)</" + tag + ">", t, re.S)
        if not blk:
            continue
        for side, f in re.findall(r'<Central(Anterior|Posterior)\b[^>]*\bIndentation="([^"]+)"', blk.group(1)):
            out[(seg, side[0])] = f
    return out


def process(base, cohort, rows, subjects):
    for sid in sorted(os.listdir(base)):
        d = os.path.join(base, sid)
        cfg = os.path.join(d, "Configuration", sid + ".xml")
        if not os.path.isdir(d) or not os.path.exists(cfg):
            continue
        meta = subject_meta(cfg, cohort)
        subjects.append(meta)
        um = os.path.join(d, "TissueThickness", "UltrasoundManual")
        files = sorted(f for f in os.listdir(um) if "_I-" in f and f.endswith(".xml")) if os.path.isdir(um) else []
        inc = inclusion(os.path.join(um, sid + "_TA_inclusion.xml"))
        for seg, side in SITES:
            pat = f"_{seg}_{side}C_I-"
            cands = [f for f in files if pat in f]
            chosen = inc.get((seg, side))
            how = "inclusion"
            if chosen not in cands:
                chosen = cands[-1] if cands else None
                how = "last analysed" if chosen else ""
            if not chosen:
                continue
            stem = chosen.split("_manThick")[0]
            state = os.path.join(d, "Configuration", stem + "_State.cfg")
            r = trial_row(os.path.join(um, chosen), probe_of(state))
            if r is None:
                continue
            row = {"cohort": cohort, "subject": meta["subject"], "site": f"{seg}_{side}", "trial": stem,
                   "chosen_by": how, "age": meta["age"], "sex": meta["sex"], "bmi": meta["bmi"],
                   "activity": meta["activity"]}
            row.update(r)
            rows.append(row)


def main():
    vivo, vitro, out = sys.argv[1:4]
    os.makedirs(out, exist_ok=True)
    rows, subjects = [], []
    process(vivo, "in vivo", rows, subjects)
    process(vitro, "in vitro", rows, subjects)
    keys = list(rows[0].keys())
    with open(os.path.join(out, "r25b_indent_trials.csv"), "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=keys)
        w.writeheader()
        for r in rows:
            w.writerow({k: (f"{v:.6g}" if isinstance(v, float) else v) for k, v in r.items()})
    skeys = []
    for s in subjects:
        for k in s:
            if k not in skeys:
                skeys.append(k)
    with open(os.path.join(out, "r25b_subjects.csv"), "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=skeys)
        w.writeheader()
        for s in subjects:
            w.writerow(s)
    print(len(subjects), "subjects;", len(rows), "trials")


if __name__ == "__main__":
    main()
