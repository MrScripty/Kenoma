"""R37a: muscle architecture beyond holzbaur2005's second-hand table.

Run from the repository root with `python3 -I tools/research/r37a/r37a_architecture.py`.
Reads only committed files, plus one local, git-ignored table (riem2026 Table 3, CC BY-NC-ND,
kept out of git by the licence rule) for section 4. Prints every number the report
(docs/plans/accurate-arm-baseline/reports/r37a-architecture.md) quotes and checks them against
the values written in the report; exits 1 on any mismatch.

Method (as R26a, `tools/research/r26a/r26a_fibre_lengths.py`):
- every series normalised by a measured sarcomere length is rescaled to the model's 2.7 um by 2.7/s;
- a muscle measured as compartments is reduced to one length keeping volume and cross-section,
  L = sum(PCSA_i L_i) / sum(PCSA_i);
- series are pooled weighted by specimens; the pooled SD is the mixture SD,
  sqrt((sum (n_i - 1) sd_i^2 + sum n_i (m_i - M)^2) / (N - 1)), a single donor adding only its
  distance from the mean (derived);
- SEM is turned into SD by sqrt(n).
R26a's rule (judged; confirmed by the lead for R26b), stated here for every muscle: a value
moves only where at least two independent sarcomere-normalised series of five or more specimens
are read. Lieber's and Jacobson's series count as read since R26b, R30a and this lane.
"""

import csv
import math
import pathlib
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[3]
M = ROOT / "reference" / "measurements"
S_MODEL = 2.7
LIEBER_S = 2.2  # lieber1990, lieber1992 (Methods p. 789); jacobson1992 by its Methods' reference (derived)


def rows(name):
    with open(M / name, newline="") as f:
        return list(csv.DictReader(f))


def series(mean_cm, sd_cm, n, source, normalised=True, note=""):
    return {"m": mean_cm, "sd": sd_cm, "n": n, "src": source, "norm": normalised, "note": note}


def reduce(parts):
    """(length, pcsa) pairs -> one length keeping volume and cross-section."""
    w = sum(p for _, p in parts)
    return sum(l * p for l, p in parts) / w


def pool(ss):
    use = [s for s in ss if s["norm"]]
    N = sum(s["n"] for s in use)
    M_ = sum(s["m"] * s["n"] for s in use) / N
    within = sum((s["n"] - 1) * (s["sd"] or 0.0) ** 2 for s in use)
    between = sum(s["n"] * (s["m"] - M_) ** 2 for s in use)
    sd = math.sqrt((within + between) / (N - 1)) if N > 1 else float("nan")
    multi = [s for s in use if s["n"] >= 5]
    return M_, sd, N, len(multi) >= 2


# ---------------------------------------------------------------- inputs
L92 = {r["abbreviation_as_printed"]: r for r in rows("b_lieber1992_table1_forearm_architecture_r37a.csv")}
JAC = {r["abbreviation_as_printed"]: r for r in rows("b_jacobson1992_table1_thumb_extrinsic_architecture.csv")}
FRI = {r["muscle"]: r for r in rows("b_friden2001deltoid_table2_deltoid_triceps_architecture.csv")}
VIL = {r["muscle"]: r for r in rows("b_viladieguez2026_table1_shoulder_architecture.csv")}
LAN = rows("b_langenderfer2006_table2_external_rotator_architecture.csv")
WCF = {r["muscle"]: r for r in rows("b_ward2006cuff_table1_rotator_cuff_architecture.csv")}
MAT = {r["muscle"]: r for r in rows("b_mathewson2014_table1_human_rotator_cuff_architecture.csv")}
MIR = {r["muscle_as_printed"]: r for r in rows("b_mirakhorlo2016_table2_forearm_muscle_architecture.csv")}
RUG = {r["muscle_as_printed"]: r for r in rows("b_ruggiero2016_table2_upper_limb_architecture.csv")}
MUR = {r["muscle"]: r for r in rows("a_murray2000_table2_elbow_muscle_summary.csv")}
SPEC = {m["name"]: m for m in tomllib.load(open(ROOT / "models" / "arm" / "spec.toml", "rb"))["muscles"]}


def lieber(ab, s=LIEBER_S):
    r = L92[ab]
    n = int(r["n"])
    k = S_MODEL / s
    return float(r["fibre_length_mm"]) / 10 * k, float(r["fibre_length_sem_mm"]) / 10 * k * math.sqrt(n), n


def lieber_ed():
    parts = [(float(L92[a]["fibre_length_mm"]) / 10 * S_MODEL / LIEBER_S, float(L92[a]["pcsa_cm2"]))
             for a in ("EDC I", "EDC M", "EDC R", "EDC S")]
    sds = [(float(L92[a]["fibre_length_sem_mm"]) / 10 * S_MODEL / LIEBER_S * math.sqrt(int(L92[a]["n"])),
            float(L92[a]["pcsa_cm2"])) for a in ("EDC I", "EDC M", "EDC R", "EDC S")]
    n = sum(int(L92[a]["n"]) for a in ("EDC I", "EDC M", "EDC R", "EDC S")) / 4  # mean compartment n (derived)
    return reduce(parts), reduce(sds), n


def jac(ab):
    r = JAC[ab]
    k = S_MODEL / LIEBER_S
    return float(r["fibre_length_mm"]) / 10 * k, float(r["fibre_length_sd_mm"]) / 10 * k, int(r["n"])


def fri(m):
    r = FRI[m]
    k = S_MODEL / 2.5
    n = int(r["n_fibre_length"])
    return float(r["fibre_length_mm"]) / 10 * k, float(r["fibre_length_sem_mm"]) / 10 * k * math.sqrt(n), n


def vil(m):
    r = VIL[m]
    return float(r["normalised_fibre_length_mm"]) / 10, float(r["normalised_fibre_length_se_mm"]) / 10 * math.sqrt(12), 12


def mir(*names):
    parts = [(float(MIR[n]["optimum_fibre_length_mm"]) / 10, float(MIR[n]["pcsa_mm2"])) for n in names]
    return reduce(parts)


def rug(*names):
    return reduce([(float(RUG[n]["optimal_fascicle_length_cm"]), float(RUG[n]["pcsa_cm2"])) for n in names])


def lan(muscle, col="optimal_fascicle_length_cm", sdcol="optimal_fascicle_length_sd_cm", scale=S_MODEL / 2.8):
    rs = [r for r in LAN if r["muscle"] == muscle]
    m = reduce([(float(r[col]) * scale, float(r["pcsa_cm2"])) for r in rs])
    sd = reduce([(float(r[sdcol]) * scale, float(r["pcsa_cm2"])) for r in rs])
    return m, sd, 10


def cuff(m):
    w = WCF[m]
    a = MAT[m]
    return (series(float(w["normalised_fibre_length_cm"]), float(w["normalised_fibre_length_se_cm"]) * math.sqrt(10), 10, "ward2006cuff"),
            series(float(a["normalised_fibre_length_mm"]) / 10, float(a["normalised_fibre_length_sem_mm"]) / 10 * math.sqrt(12), 12,
                   "mathewson2014 = viladieguez2026"))


def murray(m):
    r = MUR[m]
    k = S_MODEL / 2.8
    return float(r["optimal_fascicle_length_mean_orig"]) * k, float(r["optimal_fascicle_length_sd_orig"]) * k, int(r["n_architecture"])


S = {}
m_, sd_, n_ = lieber("PL"); S["palmaris_longus"] = [series(m_, sd_, n_, "lieber1992"), series(mir("Palmaris Longus"), None, 1, "mirakhorlo2016")]
m_, sd_, n_ = lieber("PQ"); S["pronator_quadratus"] = [series(m_, sd_, n_, "lieber1992"), series(mir("Pronator Quadratus"), None, 1, "mirakhorlo2016"), series(rug("Pronator Quadratus"), None, 1, "ruggiero2016")]
m_, sd_, n_ = lieber("FPL"); S["flexor_pollicis_longus"] = [series(m_, sd_, n_, "lieber1992"), series(mir("Flexor Pollicis Longus"), None, 1, "mirakhorlo2016"), series(rug("Flexor Pollicis Longus"), None, 1, "ruggiero2016"),
                                                        series(6.5, 0.8, 18, "benoit2025", normalised=False)]
m_, sd_, n_ = lieber_ed(); S["extensor_digitorum"] = [series(m_, sd_, n_, "lieber1992"), series(mir("Extensor Digitorum II", "Extensor Digitorum III+IV"), None, 1, "mirakhorlo2016"),
                                                      series(rug(*[f"Extensor Digitorum {d}" for d in (2, 3, 4, 5)]), None, 1, "ruggiero2016")]
m_, sd_, n_ = lieber("EDQ"); S["extensor_digiti_minimi"] = [series(m_, sd_, n_, "lieber1992"), series(mir("Extensor Digiti Minimi"), None, 1, "mirakhorlo2016"), series(rug("Extensor Digiti Minimi"), None, 1, "ruggiero2016")]
m_, sd_, n_ = lieber("EIP"); S["extensor_indicis"] = [series(m_, sd_, n_, "lieber1992"), series(mir("Extensor Indicis"), None, 1, "mirakhorlo2016"), series(rug("Extensor Indicis"), None, 1, "ruggiero2016")]
m_, sd_, n_ = jac("AbPL"); S["abductor_pollicis_longus"] = [series(m_, sd_, n_, "jacobson1992"), series(mir("Abductor Pollicis Longus"), None, 1, "mirakhorlo2016"), series(rug("Abductor Pollicis Longus"), None, 1, "ruggiero2016"),
                                                         series(3.8, 0.4, 18, "benoit2025", normalised=False)]
m_, sd_, n_ = jac("EPB"); S["extensor_pollicis_brevis"] = [series(m_, sd_, n_, "jacobson1992"), series(mir("Extensor Pollicics Brevis"), None, 1, "mirakhorlo2016"), series(rug("Extensor Pollicis Brevis"), None, 1, "ruggiero2016"),
                                                        series(3.7, 0.5, 18, "benoit2025", normalised=False)]
S["supinator"] = [series(mir("Supinator"), None, 1, "mirakhorlo2016"), series(rug("Supinator"), None, 1, "ruggiero2016"), series(3.3, None, 4, "an1981 via holzbaur2005", normalised=False)]
S["anconeus"] = [series(rug("Anconeus"), None, 1, "ruggiero2016"), series(4.4, 0.9, 10, "stevens2014 (90 deg)", normalised=False), series(3.3, 0.4, 5, "dediego2022", normalised=False)]
m_, sd_, n_ = fri("triceps medial head"); S["triceps_medial"] = [series(m_, sd_, n_, "friden2001deltoid"), series(rug("Triceps Brachii Medial Head"), None, 1, "ruggiero2016")]
m_, sd_, n_ = fri("triceps lateral head"); a, b, c = murray("triceps brachii lateral head")
S["triceps_lateral"] = [series(m_, sd_, n_, "friden2001deltoid"), series(a, b, c, "murray2000"), series(rug("Triceps Brachii Lateral Head"), None, 1, "ruggiero2016")]
m_, sd_, n_ = fri("triceps long head"); a, b, c = murray("triceps brachii long head")
S["triceps_long"] = [series(m_, sd_, n_, "friden2001deltoid"), series(a, b, c, "murray2000"), series(rug("Triceps Brachii Long Head"), None, 1, "ruggiero2016")]
m_, sd_, n_ = vil("deltoid anterior"); S["deltoid_clavicular"] = [series(m_, sd_, n_, "viladieguez2026"), series(rug("Anterior Deltoid"), None, 1, "ruggiero2016")]
m_, sd_, n_ = vil("deltoid middle"); S["deltoid_acromial"] = [series(m_, sd_, n_, "viladieguez2026"), series(rug("Middle Deltoid"), None, 1, "ruggiero2016")]
a, b, c = fri("posterior deltoid"); m_, sd_, n_ = vil("deltoid posterior")
S["deltoid_spinal"] = [series(a, b, c, "friden2001deltoid"), series(m_, sd_, n_, "viladieguez2026"), series(rug("Posterior Deltoid"), None, 1, "ruggiero2016")]
m_, sd_, n_ = vil("teres major"); S["teres_major"] = [series(m_, sd_, n_, "viladieguez2026"), series(rug("Teres Major"), None, 1, "ruggiero2016")]
m_, sd_, n_ = vil("pectoralis major clavicular"); S["pectoralis_major_clavicular"] = [series(m_, sd_, n_, "viladieguez2026")]
m_, sd_, n_ = vil("pectoralis major sternocostal"); S["pectoralis_major_sternocostal"] = [series(m_, sd_, n_, "viladieguez2026")]
S["coracobrachialis"] = [series(rug("Coracobrachialis"), None, 1, "ruggiero2016")]
w, a_ = cuff("supraspinatus"); S["supraspinatus"] = [w, a_, series(*lan("supraspinatus"), "langenderfer2006 (mixed-state)", normalised=False), series(rug("Supraspinatus"), None, 1, "ruggiero2016"),
                                                     series(5.98, 0.72, 20, "zhang2024 (DTI)", normalised=False)]
w, a_ = cuff("infraspinatus"); S["infraspinatus_superior"] = [w, a_, series(*lan("infraspinatus"), "langenderfer2006 (mixed-state)", normalised=False), series(rug("Infraspiantus"), None, 1, "ruggiero2016")]
w, a_ = cuff("teres minor"); S["teres_minor"] = [w, a_, series(*lan("teres minor"), "langenderfer2006 (mixed-state)", normalised=False), series(rug("Teres Minor"), None, 1, "ruggiero2016")]
w, a_ = cuff("subscapularis"); S["subscapularis_superior"] = [w, a_, series(rug("Subscapularis"), None, 1, "ruggiero2016"), series(6.18, 0.87, 20, "zhang2024 (DTI)", normalised=False)]

ON_LIST = ["palmaris_longus", "pronator_quadratus", "flexor_pollicis_longus", "extensor_digitorum", "extensor_digiti_minimi",
           "extensor_indicis", "abductor_pollicis_longus", "extensor_pollicis_brevis", "anconeus", "supinator",
           "deltoid_clavicular", "deltoid_acromial", "deltoid_spinal", "supraspinatus", "infraspinatus_superior",
           "teres_minor", "subscapularis_superior", "teres_major", "pectoralis_major_clavicular",
           "pectoralis_major_sternocostal", "coracobrachialis", "triceps_medial", "triceps_lateral", "triceps_long"]

# ---------------------------------------------------------------- section 2-3: fibre lengths
OUT = {}
print("muscle | series (cm at 2.7 um, n) | pooled | SD | N | qualifies | model | model-pooled % | z | force x")
for name in ON_LIST:
    ss = S[name]
    model = SPEC[name]["fibres"]["optimal_fibre_length_m"] * 100
    if any(s["norm"] for s in ss):
        M_, sd, N, q = pool(ss)
    else:
        M_, sd, N, q = float("nan"), float("nan"), 0, False
    pct = (model - M_) / M_ * 100
    z = (model - M_) / sd if sd == sd and sd > 0 else float("nan")
    force = model / M_  # peak force at fixed volume scales as 1/L0
    OUT[name] = (M_, sd, N, q, model, pct, z, force)
    desc = "; ".join(f"{s['src']} {s['m']:.2f}" + (f" ({s['sd']:.2f})" if s["sd"] else "") + f" n{s['n']:g}" + ("" if s["norm"] else " [not normalised]") for s in ss)
    print(f"{name} | {desc} | {M_:.2f} | {sd:.2f} | {N:g} | {'YES' if q else 'no'} | {model:.2f} | {pct:+.1f} | {z:+.2f} | {force:.3f}")

print("\nsensitivity: langenderfer2006 counted as like for like")
SENS = {}
for name in ("supraspinatus", "infraspinatus_superior", "teres_minor"):
    ss = [dict(x, norm=True) if x["src"].startswith("langenderfer2006") else x for x in S[name]]
    M_, sd, N, q = pool(ss)
    SENS[name] = M_
    model = SPEC[name]["fibres"]["optimal_fibre_length_m"] * 100
    print(f"{name}: {M_:.2f} ({sd:.2f}), N {N}; model {model:.2f} ({(model - M_) / M_ * 100:+.1f} %)")

# ---------------------------------------------------------------- pennation where the rule applies
print("\npennation (deg), series means; pooled weighted by specimens")
PEN = {
    "deltoid_spinal": [(float(FRI["posterior deltoid"]["pennation_deg"]), 7), (float(VIL["deltoid posterior"]["pennation_deg"]), 12)],
    "infraspinatus_superior": [(float(WCF["infraspinatus"]["pennation_deg"]), 10), (float(MAT["infraspinatus"]["pennation_deg"]), 12),
                               (reduce([(float(r["pennation_deg"]), float(r["pcsa_cm2"])) for r in LAN if r["muscle"] == "infraspinatus"]), 10)],
    "teres_minor": [(float(WCF["teres minor"]["pennation_deg"]), 10), (float(MAT["teres minor"]["pennation_deg"]), 12),
                    (float([r for r in LAN if r["muscle"] == "teres minor"][0]["pennation_deg"]), 10)],
    "supraspinatus": [(float(WCF["supraspinatus"]["pennation_deg"]), 10), (float(MAT["supraspinatus"]["pennation_deg"]), 12),
                      (reduce([(float(r["pennation_deg"]), float(r["pcsa_cm2"])) for r in LAN if r["muscle"] == "supraspinatus"]), 10)],
}
PENOUT = {}
for name, ps in PEN.items():
    p = sum(a * n for a, n in ps) / sum(n for _, n in ps)
    model = SPEC[name]["fibres"]["pennation_deg"]
    ratio = math.cos(math.radians(p)) / math.cos(math.radians(model))
    PENOUT[name] = (p, model, ratio)
    print(f"{name}: series {[round(a, 1) for a, _ in ps]} -> {p:.1f} (model {model:.0f}); cos ratio {ratio:.3f}")

# ---------------------------------------------------------------- sarcomere lengths at stated postures (cuff, arm at the side)
print("\ncuff sarcomere lengths at the side (um) and n = SL/2.7")
SL = {}
for m, op in (("supraspinatus", "supraspinatus"), ("infraspinatus", "infraspinatus"), ("teres minor", "teres_minor"), ("subscapularis", "subscapularis")):
    parts = [(float(WCF[m]["sarcomere_length_um"]), 10), (float(MAT[m]["sarcomere_length_um"]), 12)]
    lr = [r for r in LAN if r["muscle"] == m]
    sl = sum(a * n for a, n in parts) / sum(n for _, n in parts)
    spec_n = tomllib.load(open(ROOT / "models" / "arm" / "spec.toml", "rb"))["operating"][op]["norm_fibre_length"]
    SL[m] = (sl, sl / S_MODEL, spec_n)
    print(f"{m}: {[round(a, 3) for a, _ in parts]} -> {sl:.3f} um, n {sl / S_MODEL:.3f} (spec {spec_n})")
    if lr:  # sensitivity only: fixed, excised fascicles, posture assumed (judged not like for like)
        la = reduce([(float(r["sarcomere_length_um"]), float(r["pcsa_cm2"])) for r in lr])
        print(f"  (langenderfer2006 {la:.3f} um; with it {(sl * 22 + la * 10) / 32:.3f} um)")
LLE = rows("h_llewellyn2008_text_extensor_digitorum_sarcomere.csv")
flex = sum(float(r["value_um"]) for r in LLE[:3]) / 3
ext = sum(float(r["value_um"]) for r in LLE[3:]) / 3
print(f"extensor digitorum in vivo (llewellyn2008, 3 adults): fingers flexed {flex:.2f} um ({flex / S_MODEL:.2f}), extended {ext:.2f} um ({ext / S_MODEL:.2f})")

# ---------------------------------------------------------------- section 4: volumes (riem2026 against holzbaur2007vol)
H = {r["abbreviation"]: float(r["volume_mean_orig"]) for r in rows("b_holzbaur2007vol_table2_muscle_volumes_pcsa.csv")}
RIEM_PATHS = [ROOT / "local" / "research-data" / "r37a" / "riem2026_table3_upper_limb_volumes.csv",
              ROOT.parents[2] / "local" / "research-data" / "r37a" / "riem2026_table3_upper_limb_volumes.csv"]
riem_path = next((p for p in RIEM_PATHS if p.exists()), None)
VOL = {}
if riem_path is None:
    print("\nriem2026 table not found locally (CC BY-NC-ND, kept out of git): section 4 skipped")
else:
    R = {r["muscle"]: r for r in csv.DictReader(open(riem_path, newline=""))}
    # Riem's groups, matched to holzbaur2007vol's rows (judged: 'digit extensors' = EDC + EDM,
    # 'deep forearm extensors' = APL + EPB + EPL + EIP; Riem's atlas does not list their parts).
    GROUPS = [
        ("anconeus", ["ANC"]), ("supinator", ["SUP"]), ("pronator quadratus", ["PQ"]),
        ("extensor carpi radialis", ["ECRL", "ECRB"]), ("extensor carpi ulnaris", ["ECU"]),
        ("flexor carpi radialis and palmaris longus", ["FCR", "PL"]), ("flexor digitorum superficialis", ["FDS"]),
        ("flexor carpi ulnaris", ["FCU"]), ("flexor digitorum profundus", ["FDP"]), ("flexor pollicis longus", ["FPL"]),
        ("digit extensors", ["EDC", "EDM"]), ("deep forearm extensors", ["APL", "EPB", "EPL", "EIP"]),
    ]
    ELBOW = [("biceps brachii", ["BIC"]), ("brachialis", ["BRA"]), ("brachioradialis", ["BRD"]), ("pronator teres", ["PT"]), ("triceps brachii", ["TRI"])]
    SHOULDER = [("deltoid", ["DELT"]), ("supraspinatus", ["SUPRA"]), ("infraspinatus and teres minor", ["INFRA", "TMIN"]),
                ("subscapularis", ["SUBSCAP"]), ("teres major", ["TMAJ"]), ("pectoralis major", ["PEC"]), ("coracobrachialis", ["CORACO"])]
    for label, groups in (("forearm set", GROUPS), ("shoulder set", SHOULDER)):
        for col in ("combined", "female", "male"):
            rt = sum(float(R[g][f"{col}_mean_ml"]) for g, _ in groups)
            ht = sum(H[a] for _, ab in groups for a in ab)
            if col == "combined":
                print(f"\n{label}: riem2026 total {rt:.1f} mL, holzbaur2007vol {ht:.1f} cm3")
            for g, ab in groups:
                rs = float(R[g][f"{col}_mean_ml"]) / rt
                hs = sum(H[a] for a in ab) / ht
                VOL[(label, col, g)] = (rs, hs, rs / hs)
                if col == "combined":
                    print(f"  {g}: riem share {rs * 100:.2f} %, holzbaur {hs * 100:.2f} %, ratio {rs / hs:.3f};"
                          f" female {float(R[g]['female_mean_ml']) / sum(float(R[x]['female_mean_ml']) for x, _ in groups) * 100:.2f} %,"
                          f" male {float(R[g]['male_mean_ml']) / sum(float(R[x]['male_mean_ml']) for x, _ in groups) * 100:.2f} %")
    ft = sum(float(R[g]["combined_mean_ml"]) for g, _ in GROUPS)
    et = sum(float(R[g]["combined_mean_ml"]) for g, _ in ELBOW)
    hf = sum(H[a] for _, ab in GROUPS for a in ab)
    he = sum(H[a] for _, ab in ELBOW for a in ab)
    VOL["fe"] = (ft / et, hf / he)
    print(f"\nforearm set / elbow set: riem2026 {ft / et:.3f}, holzbaur2007vol {hf / he:.3f}")
    # n-weighted pooled share (derived): riem 102, holzbaur 10
    for g, ab in GROUPS:
        rs, hs, _ = VOL[("forearm set", "combined", g)]
        VOL[("pooled", g)] = (rs * 102 + hs * 10) / 112
        print(f"  pooled share (riem 102, holzbaur 10) {g}: {VOL[('pooled', g)] * 100:.2f} %, x{VOL[('pooled', g)] / hs:.3f} of holzbaur's;"
              f" with the set total at riem's forearm/elbow proportion x{VOL[('pooled', g)] / hs * (ft / et) / (hf / he):.3f}")

# ---------------------------------------------------------------- checks against the report's quoted values
EXPECT = {
    ("pool", "palmaris_longus"): 6.74, ("pool", "pronator_quadratus"): 2.79, ("pool", "flexor_pollicis_longus"): 5.48,
    ("pool", "extensor_digitorum"): 6.14, ("pool", "extensor_digiti_minimi"): 6.08, ("pool", "extensor_indicis"): 5.57,
    ("pool", "abductor_pollicis_longus"): 6.60, ("pool", "extensor_pollicis_brevis"): 6.14,
    ("pool", "deltoid_spinal"): 11.91, ("pool", "supraspinatus"): 5.12, ("pool", "infraspinatus_superior"): 7.00,
    ("pool", "teres_minor"): 6.59, ("pool", "subscapularis_superior"): 6.09, ("pool", "triceps_lateral"): 7.92,
    ("pool", "triceps_long"): 10.58, ("pool", "triceps_medial"): 6.50, ("pool", "teres_major"): 10.19,
    ("pool", "deltoid_clavicular"): 11.95, ("pool", "deltoid_acromial"): 10.12, ("pool", "supinator"): 2.48,
}
bad = 0
checked = 0
for (kind, name), want in EXPECT.items():
    got = OUT[name][0]
    checked += 1
    if abs(got - want) > 0.005 + 1e-9:
        bad += 1
        print(f"MISMATCH {name}: {got:.4f} against {want}")
QUAL = {n for n, v in OUT.items() if v[3]}
WANT_QUAL = {"deltoid_spinal", "supraspinatus", "infraspinatus_superior", "teres_minor", "subscapularis_superior", "triceps_lateral", "triceps_long"}
checked += 1
if QUAL != WANT_QUAL:
    bad += 1
    print(f"MISMATCH qualifying set: {sorted(QUAL)}")
print(f"\nchecks: {checked - bad} of {checked} match")
sys.exit(1 if bad else 0)
