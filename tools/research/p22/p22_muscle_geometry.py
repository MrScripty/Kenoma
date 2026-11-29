"""P22 part 2 (reports/p22-volume-curl-and-muscle-geometry.md, section 3): the muscles' geometry
on the atlas surfaces and on the labelled volume's surfaces, against measurements.

What it computes:
- For the nine tissue bodies, from `models/arm/tissue.json` (the atlas surfaces as the solver uses
  them, after the builder's overlap relaxation) and `models/arm/tissue-volume.json` (the labelled
  volume's shared surfaces, round P13):
  - the enclosed volume (divergence theorem over the closed triangle surface);
  - sections every 2 mm square to the muscle's own axis (origin footprint centre to insertion
    footprint centre) and square to the limb segment's axis (the axial MRI slice: shoulder centre
    to elbow centre for the upper arm, elbow centre to wrist centre for the forearm), each
    section's area from the oriented cut segments (holes subtract);
  - the largest anatomical section (ACSA) on the segment axis and its place as a share of the
    muscle's extent from its upper end;
  - the muscle's extent: the run of sections at least 10 % of the largest, around the largest
    (MRI "muscle length" counts the slices in which muscle is seen; the free tendons of these
    surfaces are 2-7 % of the largest section);
  - the belly by the builder's rule (`tissue-report.md`): sections at least 25 % of the largest;
  - the muscle-tendon length: the polyline from the insertion footprint's centre through the
    centres of the own-axis sections to the origin footprint's centre;
  - PCSA as holzbaur2007vol defines it, volume over optimal fibre length (no cos of pennation),
    with the model's optimal fibre lengths (`models/arm/arm.json`, the same for both sets).
- Groups as the measurements give them: biceps (both heads), triceps (three heads); their sections
  are the sum of the heads' at each level of the arm's axis.
- For every muscle label of the volume (`models/arm/volume/volume-report.md`, "Labels"): the
  atlas surface's own volume and the volume's final surface's, for the muscles the volume's box
  holds (claimed within 5 % of the atlas volume; the shoulder muscles cut by the box are left out).
- Against measurements (committed CSVs in `reference/measurements/`):
  holzbaur2007vol (MRI, 5 F + 5 M, 28.6 y, 69.2 kg; volume, PCSA, muscle length, volume fraction),
  vidt2012 (MRI; the men's column: 10 M, 75.6 y, 81.0 kg),
  murray2000 (cadaver, 5 F + 5 M, n 6-10 by head; optimal muscle length, tendon length, PCSA),
  kobayashi2026 (MRI, 11 F + 10 M, young, untrained; largest ACSA and its place, read from a
  figure).
- Size (the project's rule, `reports/scaling-rule-change.md`: scale only what research shows
  follows size): volume and PCSA by body mass (holzbaur2007vol: each muscle a nearly constant
  share of the total, r2 0.85; the model takes total volume to follow body mass); lengths by
  radius length (holzbaur2007vol: radius length explains 48 % of the variance of muscle length);
  sections and their places not scaled (no body size in kobayashi2026's registry rows; a section
  is a volume over a length, so mass over radius would be the factor: printed for reference).
  Size-free check: each muscle's share of the elbow set (biceps, brachialis, brachioradialis,
  pronator teres, triceps) against holzbaur2007vol's volume fractions over the same set's (the SD
  is the fraction's SD over the set's mean fraction; the set's own spread is ignored).
- z = (model - mean x k) / (SD x k), k the size factor.

Run: python3 -I tools/research/p22/p22_muscle_geometry.py          (checks; exit 1 on mismatch)
     python3 -I tools/research/p22/p22_muscle_geometry.py --table  (prints the report's tables)
"""
import csv
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
from arith import check, summary  # noqa: E402

STEP = 0.002  # section spacing (m)
EXTENT_SHARE = 0.10  # muscle seen on the slice
BELLY_SHARE = 0.25  # tissue-report.md's belly rule
TABLE = "--table" in sys.argv


def load(rel):
    with open(os.path.join(ROOT, rel)) as f:
        return json.load(f)


# R14n withdrew rows of closed sources (vidt2012's tables 1 and 3, holzbaur2007vol's and murray2000's
# specimen rows) to the git-ignored local copy `local/r14n-withdrawn-2026-11-18/` (as
# tools/research/r14a2 reads them): the full tables are read from there when present ($KENOMA_LOCAL,
# else local/ in this checkout, else the main checkout's local/ seen from a worktree under
# .claude/worktrees/); without them the script cannot reproduce the Vidt and size-factor values.
_LOCALS = [os.environ.get("KENOMA_LOCAL", ""), os.path.join(ROOT, "local"),
           os.path.normpath(os.path.join(ROOT, "..", "..", "..", "local"))]


def rows(rel):
    path = os.path.join(ROOT, rel)
    for base in _LOCALS:
        local = os.path.join(base, "r14n-withdrawn-2026-11-18", rel) if base else ""
        if local and os.path.isfile(local):
            path = local
            break
    with open(path, newline="") as f:
        return list(csv.DictReader(f))


def sub(a, b):
    return [a[0] - b[0], a[1] - b[1], a[2] - b[2]]


def add(a, b):
    return [a[0] + b[0], a[1] + b[1], a[2] + b[2]]


def mul(a, s):
    return [a[0] * s, a[1] * s, a[2] * s]


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def unit(a):
    n = math.sqrt(dot(a, a))
    return [a[0] / n, a[1] / n, a[2] / n]


def mean(points):
    n = len(points)
    return [sum(p[i] for p in points) / n for i in range(3)]


def enclosed_volume(v, t):
    return sum(dot(v[a], cross(v[b], v[c])) for a, b, c in t) / 6.0


def sections(v, t, axis, origin):
    """Sections square to `axis` every STEP, at heights k*STEP from `origin` along the axis:
    a list of (height, area, centre)."""
    h = [dot(sub(p, origin), axis) for p in v]
    k_lo, k_hi = math.ceil(min(h) / STEP), math.floor(max(h) / STEP)
    acc = {}
    for a, b, c in t:
        ha, hb, hc = h[a], h[b], h[c]
        k0 = max(k_lo, math.ceil(min(ha, hb, hc) / STEP))
        k1 = min(k_hi, math.floor(max(ha, hb, hc) / STEP))
        if k0 > k1:
            continue
        pa, pb, pc = v[a], v[b], v[c]
        d = cross(axis, cross(sub(pb, pa), sub(pc, pa)))
        for k in range(k0, k1 + 1):
            level = k * STEP
            pts = []
            for (p, hp), (q, hq) in (((pa, ha), (pb, hb)), ((pb, hb), (pc, hc)), ((pc, hc), (pa, ha))):
                sp, sq = hp - level, hq - level
                if (sp < 0) != (sq < 0):
                    pts.append(add(p, mul(sub(q, p), sp / (sp - sq))))
            if len(pts) != 2:
                continue
            p, q = pts
            if dot(sub(q, p), d) < 0:
                p, q = q, p
            o = add(origin, mul(axis, level))
            rp, rq = sub(p, o), sub(q, o)
            area = 0.5 * dot(cross(rp, rq), axis)
            entry = acc.setdefault(k, [0.0, [0.0, 0.0, 0.0]])
            entry[0] += area
            entry[1] = add(entry[1], mul(add(rp, rq), area / 3.0))
    out = []
    for k in sorted(acc):
        area, moment = acc[k]
        if area > 1e-9:
            o = add(origin, mul(axis, k * STEP))
            out.append((k * STEP, area, add(o, mul(moment, 1.0 / area))))
    return out


def run(profile, share):
    """The run of sections at least `share` of the largest, around the largest: (lowest height,
    highest height, index of the largest)."""
    big = max(range(len(profile)), key=lambda i: profile[i][1])
    floor = share * profile[big][1]
    i = j = big
    while i > 0 and profile[i - 1][1] >= floor:
        i -= 1
    while j < len(profile) - 1 and profile[j + 1][1] >= floor:
        j += 1
    return profile[i][0], profile[j][0], big


def summarise(profile):
    lo, hi, big = run(profile, EXTENT_SHARE)
    blo, bhi, _ = run(profile, BELLY_SHARE)
    return {
        "acsa": profile[big][1] * 1e4,
        "extent": (hi - lo) * 1e3,
        "place": (hi - profile[big][0]) / (hi - lo),
        "belly": (bhi - blo) * 1e3,
    }


ARM = load("models/arm/arm.json")
LM = {l["name"]: l["at"] for l in ARM["landmarks"]}
FIBRE = {m["name"]: m["optimal_fibre_length"] for m in ARM["muscles"]}
MASS = ARM["subject"]["body_mass_kg"]
UPPER = unit(sub(LM["shoulder_centre"], LM["elbow_centre"]))  # up the arm
FORE = unit(sub(LM["elbow_centre"], LM["wrist_centre"]))  # up the forearm
SEGMENT = {
    "biceps_long": UPPER, "biceps_short": UPPER, "brachialis": UPPER, "triceps_long": UPPER,
    "triceps_lateral": UPPER, "triceps_medial": UPPER, "brachioradialis": FORE,
    "pronator_teres": FORE, "extensor_carpi_radialis_longus": FORE,
}
NINE = list(SEGMENT)
GROUPS = {"biceps": ["biceps_long", "biceps_short"],
          "triceps": ["triceps_long", "triceps_lateral", "triceps_medial"]}


def measure(definition):
    out = {"_bones": {b["name"]: b["surface"] for b in definition["bones"]}}
    for m in definition["muscles"]:
        v, t = m["surface"]["vertices"], m["surface"]["triangles"]
        vol = enclosed_volume(v, t)
        if vol < 0:
            t, vol = [(a, c, b) for a, b, c in t], -vol
        top = mean([v[i] for i in m["origin"]["vertices"]])
        bottom = mean([v[i] for i in m["insertion"]["vertices"]])
        own = unit(sub(top, bottom))
        seg = sections(v, t, SEGMENT[m["name"]], LM["elbow_centre"])
        prof = sections(v, t, own, bottom)
        span = dot(sub(top, bottom), own)
        pts = [bottom] + [c for _, _, c in prof if 0.0 < dot(sub(c, bottom), own) < span] + [top]
        res = summarise(seg)
        res.update({
            "volume": vol * 1e6, "v": v, "t": t, "seg": seg,
            "own_extent": summarise(prof)["extent"],
            "mt": 1e3 * sum(math.dist(pts[i], pts[i + 1]) for i in range(len(pts) - 1)),
            "pcsa": vol / FIBRE[m["name"]] * 1e4,
        })
        out[m["name"]] = res
    for g, names in GROUPS.items():
        acc = {}
        for n in names:
            for level, area, _ in out[n]["seg"]:
                key = round(level / STEP)
                acc[key] = acc.get(key, 0.0) + area
        res = summarise([(k * STEP, acc[k], None) for k in sorted(acc)])
        res["volume"] = sum(out[n]["volume"] for n in names)
        res["pcsa"] = sum(out[n]["pcsa"] for n in names)
        out[g] = res
    return out


def bone_length(surface, axis):
    h = [dot(p, axis) for p in surface["vertices"]]
    return 1e3 * (max(h) - min(h))


ATLAS = measure(load("models/arm/tissue.json"))
VOLUME = measure(load("models/arm/tissue-volume.json"))
RADIUS = bone_length(ATLAS["_bones"]["radius"], FORE)

# ---- measurements -------------------------------------------------------------------------------
HOLZ = {r["abbreviation"]: r for r in rows("reference/measurements/b_holzbaur2007vol_table2_muscle_volumes_pcsa.csv")}
HOLZ_SUBJ = {(r["subject"], r["statistic"]): r for r in rows("reference/measurements/g_holzbaur2007vol_table1_subjects.csv")}
H_MASS = float(HOLZ_SUBJ[("mean total", "mean")]["body_mass_kg"])
H_RADIUS = 10 * float(HOLZ_SUBJ[("mean total", "mean")]["radius_length_orig"])
VIDT = {r["muscle_or_group"]: r for r in rows("reference/measurements/g_vidt2012_table3_older_adult_muscle_volumes.csv")}
VIDT_M = [r for r in rows("reference/measurements/g_vidt2012_table1_older_adult_subjects.csv")
          if r["row_type"].startswith("group") and r["sex"] == "M"][0]
V_MASS = float(VIDT_M["body_mass_kg"])
MURRAY = {r["muscle"]: r for r in rows("reference/measurements/a_murray2000_table2_elbow_muscle_summary.csv")}
M_SPEC = rows("reference/measurements/a_murray2000_table1_specimens.csv")
M_RADIUS = 10 * sum(float(r["radius_length_orig"]) for r in M_SPEC) / len(M_SPEC)
KOBA = rows("reference/measurements/f_kobayashi2026_elbow_flexor_acsa_profiles.csv")


def koba(muscle, what):
    for r in KOBA:
        q = r["quantity"]
        if q.startswith(muscle) and what in q and "incline" in r["group"] and "after" not in q:
            return float(r["value"]), float(r["spread"] or 0)
    raise KeyError(muscle + what)


K_MASS_H = MASS / H_MASS
K_MASS_V = MASS / V_MASS
K_LEN_H = RADIUS / H_RADIUS
K_LEN_M = RADIUS / M_RADIUS

HOLZ_OF = {"biceps": "BIC", "brachialis": "BRA", "brachioradialis": "BRD", "pronator_teres": "PT",
           "extensor_carpi_radialis_longus": "ECRL", "triceps": "TRI"}
VIDT_OF = {"biceps": "Biceps brachii", "brachialis": "Brachialis", "brachioradialis": "Brachioradialis",
           "pronator_teres": "Pronator teres", "triceps": "Triceps brachii"}
MURRAY_OF = {"biceps_long": "biceps brachii long head", "biceps_short": "biceps brachii short head",
             "brachialis": "brachialis", "brachioradialis": "brachioradialis",
             "pronator_teres": "pronator teres", "extensor_carpi_radialis_longus": "extensor carpi radialis longus",
             "triceps_long": "triceps brachii long head", "triceps_lateral": "triceps brachii lateral head"}
KOBA_OF = {"biceps": "Biceps brachii", "brachialis": "Brachialis", "brachioradialis": "Brachioradialis"}
ELBOW_SET = ["biceps", "brachialis", "brachioradialis", "pronator_teres", "triceps"]

H_DESC = "holzbaur2007vol, MRI, n 10 (5 F, 5 M), 28.6 y"
V_DESC = "vidt2012 men, MRI, n 10 M, 75.6 y"
M_DESC_N = "murray2000, cadaver, n {} (of 5 F, 5 M), adult"
K_DESC = "kobayashi2026, MRI, n 21 (11 F, 10 M), young"

LINES = []  # (muscle, measure, atlas, volume, measured text, k, z atlas, z volume)


def z(model, m, s, k):
    return (model - m * k) / (s * k) if s > 0 else float("nan")


def row(muscle, measure, a, v, m, s, k, desc, unit_fmt="{:.1f}"):
    za, zv = z(a, m, s, k), z(v, m, s, k)
    LINES.append((muscle, measure, unit_fmt.format(a), unit_fmt.format(v),
                  f"{unit_fmt.format(m)} ± {unit_fmt.format(s)} ({desc})", f"{k:.3f}",
                  f"{za:+.2f}" if s > 0 else "—", f"{zv:+.2f}" if s > 0 else "—"))
    return za, zv


# ---- every muscle label of the volume -----------------------------------------------------------
LABELS = []
with open(os.path.join(ROOT, "models/arm/volume/volume-report.md")) as f:
    for line in f:
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) == 13 and cells[2] == "muscle":
            num = lambda c: 0.0 if c == "—" else float(c)  # noqa: E731 (V2: the tendon has no atlas surface)
            LABELS.append({"label": cells[1], "atlas": num(cells[6]), "claimed": num(cells[7]),
                           "surface": num(cells[11])})
LAB = {l["label"]: l for l in LABELS}
WHOLE = {
    "BIC": ["biceps_long", "biceps_short"], "BRA": ["brachialis"], "BRD": ["brachioradialis"],
    "PT": ["pronator_teres", "pronator_teres_ulnar"], "ECRL": ["extensor_carpi_radialis_longus"],
    "ECRB": ["extensor_carpi_radialis_brevis"],
    "TRI": ["triceps_long", "triceps_lateral", "triceps_medial"], "ANC": ["anconeus"], "SUP": ["supinator"],
    "CORACO": ["coracobrachialis"], "TMIN": ["teres_minor"],
    "DELT": ["deltoid_acromial", "deltoid_clavicular", "deltoid_spinal"],
    "EDC": ["extensor_digitorum"], "EDM": ["extensor_digiti_minimi"],
    "ECU": ["extensor_carpi_ulnaris_humeral", "extensor_carpi_ulnaris_ulnar"],
    "APL": ["abductor_pollicis_longus"], "EPL": ["extensor_pollicis_longus"], "EPB": ["extensor_pollicis_brevis"],
    "EIP": ["extensor_indicis"], "FCR": ["flexor_carpi_radialis"], "PL": ["palmaris_longus"],
    "FCU": ["flexor_carpi_ulnaris_humeral", "flexor_carpi_ulnaris_ulnar"],
    "FDS": ["flexor_digitorum_superficialis_humeroulnar", "flexor_digitorum_superficialis_radial"],
    "FDP": ["flexor_digitorum_profundus"], "FPL": ["flexor_pollicis_longus"], "PQ": ["pronator_quadratus"],
    "TMAJ": ["teres_major"], "SUPRA": ["supraspinatus"], "INFRA": ["infraspinatus"],
    "SUBSCAP": ["subscapularis"], "PEC": ["pectoralis_major_clavicular", "pectoralis_major_sternocostal",
                                          "pectoralis_major_abdominal"],
}


# Round V2 (reports/volume-round2.md): the triceps' common tendon is a label of its own; it is part
# of the muscle (the tissue body triceps_long carries it). Absent from the volumes P22 measured.
if "triceps_tendon" in LAB:
    WHOLE["TRI"] = WHOLE["TRI"] + ["triceps_tendon"]


def label_volume(abbr, column):
    return sum(LAB[l][column] for l in WHOLE[abbr])


ALL = ["biceps", "biceps_long", "biceps_short", "brachialis", "brachioradialis", "pronator_teres",
       "extensor_carpi_radialis_longus", "triceps", "triceps_long", "triceps_lateral", "triceps_medial"]
Z = {}
for name in ALL:
    a, v = ATLAS[name], VOLUME[name]
    # volume
    if name in HOLZ_OF:
        r = HOLZ[HOLZ_OF[name]]
        Z[(name, "volume", "holz")] = row(name, "volume (cm³)", a["volume"], v["volume"],
                                          float(r["volume_mean_orig"]), float(r["volume_sd_orig"]), K_MASS_H, H_DESC)
    if name in VIDT_OF:
        r = VIDT[VIDT_OF[name]]
        Z[(name, "volume", "vidt")] = row(name, "volume (cm³)", a["volume"], v["volume"],
                                          float(r["volume_male_mean_orig"]), float(r["volume_male_sd_orig"]), K_MASS_V, V_DESC)
    # share of the elbow set (size free; both heads of pronator teres, from the labels)
    if name in ELBOW_SET:
        abbr = HOLZ_OF[name]
        set_frac = sum(float(HOLZ[HOLZ_OF[n]]["volume_fraction_mean_orig"]) for n in ELBOW_SET)
        r = HOLZ[abbr]
        share_a = 100 * label_volume(abbr, "atlas") / sum(label_volume(HOLZ_OF[n], "atlas") for n in ELBOW_SET)
        share_v = 100 * label_volume(abbr, "surface") / sum(label_volume(HOLZ_OF[n], "surface") for n in ELBOW_SET)
        Z[(name, "share")] = row(name, "share of the elbow set's volume, both heads of PT (%)", share_a, share_v,
                                 100 * float(r["volume_fraction_mean_orig"]) / set_frac,
                                 100 * float(r["volume_fraction_sd_orig"]) / set_frac, 1.0,
                                 "holzbaur2007vol volume fractions, n 10; size free")
        vset = sum(float(VIDT[VIDT_OF[n]]["volume_male_mean_orig"]) for n in ELBOW_SET)
        vr = VIDT[VIDT_OF[name]]
        Z[(name, "share_vidt")] = row(name, "share of the elbow set's volume, both heads of PT (%)", share_a, share_v,
                                      100 * float(vr["volume_male_mean_orig"]) / vset,
                                      100 * float(vr["volume_male_sd_orig"]) / vset, 1.0,
                                      "vidt2012 men, n 10, 75.6 y; SD over the set's mean; size free")
    # PCSA
    if name in HOLZ_OF:
        r = HOLZ[HOLZ_OF[name]]
        Z[(name, "pcsa", "holz")] = row(name, "PCSA = V / L₀ (cm²)", a["pcsa"], v["pcsa"],
                                        float(r["pcsa_mean_orig"]), float(r["pcsa_sd_orig"]), K_MASS_H, H_DESC)
    if name in MURRAY_OF and MURRAY[MURRAY_OF[name]]["pcsa_mean_orig"]:
        r = MURRAY[MURRAY_OF[name]]
        Z[(name, "pcsa", "murray")] = row(name, "PCSA = V / L₀ (cm²)", a["pcsa"], v["pcsa"],
                                          float(r["pcsa_mean_orig"]), float(r["pcsa_sd_orig"]), 1.0,
                                          M_DESC_N.format(r["n_architecture"]) + ", not scaled")
    # largest section and its place
    if name in KOBA_OF:
        m, s = koba(KOBA_OF[name], "largest anatomical cross-section area (mean profile)")
        Z[(name, "acsa")] = row(name, "largest ACSA, axial (cm²)", a["acsa"], v["acsa"], m, s, 1.0,
                                K_DESC + ", not scaled", "{:.2f}")
        m, s = koba(KOBA_OF[name], "place of the largest value")
        Z[(name, "place")] = row(name, "place of the largest ACSA (% of extent from the top)",
                                 100 * a["place"], 100 * v["place"], m, s, 1.0, K_DESC + "; ± reading error",
                                 "{:.0f}")
    else:
        LINES.append((name, "largest ACSA, axial (cm²)", f"{a['acsa']:.2f}", f"{v['acsa']:.2f}", "no measurement registered", "", "—", "—"))
    # lengths
    if name in HOLZ_OF:
        r = HOLZ[HOLZ_OF[name]]
        Z[(name, "extent")] = row(name, "muscle extent, axial slices ≥ 10 % (mm)", a["extent"], v["extent"],
                                  10 * float(r["muscle_length_mean_orig"]), 10 * float(r["muscle_length_sd_orig"]),
                                  K_LEN_H, H_DESC + "; by radius length")
    if name in MURRAY_OF and MURRAY[MURRAY_OF[name]]["optimal_muscle_length_mean_orig"]:
        r = MURRAY[MURRAY_OF[name]]
        lm, slm = 10 * float(r["optimal_muscle_length_mean_orig"]), 10 * float(r["optimal_muscle_length_sd_orig"])
        t, st = 10 * float(r["tendon_length_mean_orig"]), 10 * float(r["tendon_length_sd_orig"])
        Z[(name, "own_extent")] = row(name, "muscle extent along its own axis ≥ 10 % (mm)", a["own_extent"], v["own_extent"],
                                      lm, slm, K_LEN_M, M_DESC_N.format(r["n_architecture"]) + "; optimal muscle length; by radius length", "{:.0f}")
        # Murray's tendon length counts the aponeuroses that run beside the fibres, so muscle plus
        # tendon is longer than the path from origin to insertion: printed, not scored.
        LINES.append((name, "muscle-tendon length, origin to insertion (mm)", f"{a['mt']:.0f}", f"{v['mt']:.0f}",
                      f"not like for like: murray2000 optimal muscle {lm:.0f} + tendon {t:.0f} = {lm + t:.0f} "
                      "(tendon includes the aponeuroses beside the belly)", "", "—", "—"))
    elif name in NINE:
        LINES.append((name, "muscle-tendon length (mm)", f"{a['mt']:.0f}", f"{v['mt']:.0f}", "no measurement registered", "", "—", "—"))
    if name in NINE:
        LINES.append((name, "belly, builder's rule ≥ 25 % (mm)", f"{a['belly']:.0f}", f"{v['belly']:.0f}", "(the model's own rule; no measurement)", "", "—", "—"))

VIDT_LAB = {"BIC": "Biceps brachii", "BRA": "Brachialis", "BRD": "Brachioradialis", "PT": "Pronator teres",
            "TRI": "Triceps brachii", "ANC": "Anconeus", "SUP": "Supinator", "CORACO": "Coracobrachialis",
            "TMIN": "Teres minor", "DELT": "Deltoid", "FCR": "Flexor carpi radialis", "FCU": "Flexor carpi ulnaris",
            "PQ": "Pronator quadratus", "TMAJ": "Teres major"}
LABEL_LINES, LABEL_Z, CUT = [], {}, []
for abbr, labels in WHOLE.items():
    atlas = sum(LAB[l]["atlas"] for l in labels)
    claimed = sum(LAB[l]["claimed"] for l in labels)
    surface = sum(LAB[l]["surface"] for l in labels)
    if claimed < 0.95 * atlas:
        CUT.append(f"{abbr} (box holds {claimed:.1f} of {atlas:.1f} cm³)")
        continue
    r = HOLZ[abbr]
    m, s = float(r["volume_mean_orig"]), float(r["volume_sd_orig"])
    za, zv = z(atlas, m, s, K_MASS_H), z(surface, m, s, K_MASS_H)
    vid = "—"
    if abbr in VIDT_LAB:
        vr = VIDT[VIDT_LAB[abbr]]
        vm, vs = float(vr["volume_male_mean_orig"]), float(vr["volume_male_sd_orig"])
        vid = f"{vm:.1f} ± {vs:.1f}; z {z(atlas, vm, vs, K_MASS_V):+.2f} / {z(surface, vm, vs, K_MASS_V):+.2f}"
    LABEL_Z[abbr] = (atlas, surface, za, zv)
    LABEL_LINES.append((abbr, " + ".join(labels), f"{atlas:.1f}", f"{surface:.1f}", f"{surface / atlas:.2f}",
                        f"{m:.1f} ± {s:.1f}", f"{za:+.2f}", f"{zv:+.2f}", vid))

# ---- what the elbow set would hold at the measured shares ----------------------------------------
# The atlas's elbow set (both heads of PT) kept at its own total, each muscle given holzbaur2007vol's
# share of it: the factor its volume would need (size free, so the atlas man's total is kept).
TARGET_LINES = []
SET_ATLAS = sum(label_volume(HOLZ_OF[n], "atlas") for n in ELBOW_SET)
SET_FRAC = sum(float(HOLZ[HOLZ_OF[n]]["volume_fraction_mean_orig"]) for n in ELBOW_SET)
TARGET = {}
for n in ELBOW_SET:
    abbr = HOLZ_OF[n]
    want = SET_ATLAS * float(HOLZ[abbr]["volume_fraction_mean_orig"]) / SET_FRAC
    TARGET[n] = (want, want / label_volume(abbr, "atlas"))
    TARGET_LINES.append((n, f"{label_volume(abbr, 'atlas'):.1f}", f"{want:.1f}", f"{want / label_volume(abbr, 'atlas'):.2f}"))


def tables():
    out = ["| Muscle | Measure | Atlas | Volume | Measured mean ± SD (source, method, n, sex, age) | Size factor k | z atlas | z volume |",
           "|---|---|---|---|---|---|---|---|"]
    out += ["| " + " | ".join(line) + " |" for line in LINES]
    out += ["", "| Holzbaur muscle | Labels | Atlas surface (cm³) | Volume surface (cm³) | Volume ÷ atlas | holzbaur2007vol mean ± SD (n 10) | z atlas | z volume | vidt2012 men mean ± SD; z atlas / volume |",
            "|---|---|---|---|---|---|---|---|---|"]
    out += ["| " + " | ".join(line) + " |" for line in LABEL_LINES]
    out += ["", "| Muscle (both heads of PT) | Atlas volume (cm³) | At holzbaur2007vol's share of the atlas's elbow set (cm³) | Factor |",
            "|---|---|---|---|"]
    out += ["| " + " | ".join(line) + " |" for line in TARGET_LINES]
    return out


if __name__ == "__main__" and TABLE:
    print(f"atlas radius {RADIUS:.1f} mm; holzbaur radius {H_RADIUS:.0f}, murray radius {M_RADIUS:.1f}; "
          f"k mass holz {K_MASS_H:.3f}, vidt {K_MASS_V:.3f}; k len holz {K_LEN_H:.3f}, murray {K_LEN_M:.3f}; "
          f"mass/radius for sections {K_MASS_H / K_LEN_H:.3f}")
    print("\n".join(tables()))
    print("left out, cut by the volume's box: " + "; ".join(CUT))
    sys.exit(0)

# ---- checks against the report ------------------------------------------------------------------
if __name__ == "__main__":
    check("atlas subject body mass (kg)", MASS, "65.0")
    check("atlas radius length along the forearm axis (mm)", RADIUS, "237.7")
    check("holzbaur2007vol mean body mass (kg)", H_MASS, "69.2")
    check("murray2000 mean radius length (mm)", M_RADIUS, "239.2")
    check("size factor, volume, holzbaur", K_MASS_H, "0.939")
    check("size factor, volume, vidt men", K_MASS_V, "0.802")
    check("size factor, length, holzbaur", K_LEN_H, "0.990")
    check("size factor, length, murray", K_LEN_M, "0.994")
    check("atlas elbow set volume, both heads of PT (cm³)", SET_ATLAS, "669.7")
    # every table row this script computes must stand in the report as printed
    REPORT = os.path.join(ROOT, "docs/plans/accurate-arm-baseline/reports/p22-volume-curl-and-muscle-geometry.md")
    with open(REPORT) as f:
        printed = set(line.strip() for line in f)
    for line in tables():
        if line.startswith("| ") and not line.startswith("|---"):
            check("report row: " + line[:70], 1.0 if line in printed else 0.0, "1")
    summary()
