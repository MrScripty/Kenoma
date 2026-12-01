#!/usr/bin/env python3
"""R54a: measured shoulder attachment sites from the Delft/VU dissection deposit, in the landmark frames
`crates/arm_builder/src/sites.rs` places sites by, beside the model's own (atlas and carried-to-mean) sites.

    .tools/seg-env/bin/python -I tools/research/r54a/delft_sites.py <worktree root> <deposit dir>

<deposit dir> holds the deposit `veeger2024-4tu` (doi 10.4121/61a954ad-43ff-4736-996f-b2dc23683d8f.v1, CC0 1.0;
cited for Klein Breteler's cadaver as `kleinbreteler1996`) unpacked by hand into a git-ignored directory:
  vu/VUstudy_landmarks.htm, vu/VUstudy_propel1.htm, vu/VUstudy_propel2.htm, vu/VUstudy_inertia.htm (VU.zip)
  mayo/Mayo_study_XYZ_1.htm .. _4.htm, mayo/Mayo_study_axes.htm, mayo/Mayo_study_antro.html (Mayo.zip)
  leiden/l1091_2024.dsp (Leiden.zip)
The files are untrusted data: they are read as text, parsed for numbers, and never executed. Nothing from them is
committed except the derived values this script writes.

Specimens (from the deposit's own tables):
- VU study, K1-K7, right shoulders: 5 men, 2 women (K4, K5), 70-90 y, embalmed dissection, "palpator" digitiser
  (SD 0.96 mm per coordinate). Landmarks AC, AA, TS, AI, the glenohumeral rotation centre (sphere fit), EM, EL.
  Attachments as "proportional elements": each muscle element's origin and insertion point, global frame.
- Leiden cadaver l1091r: one man of 56 y (kleinbreteler1996), the Delft shoulder model's data file; nodes in cm.
- Mayo study, specimens 1-4 right: arm muscles only; electromagnetic digitiser (6.4 mm RMS); sex not stated in the
  deposit; the glenohumeral centre is a functional (rotation) centre.

Frames (constructed, the same rules as sites.rs and R44a):
- humerus: superior = GH - mid(EL, EM); lateral = EL - EM made square to it; anterior = superior x lateral;
  offsets in mm from GH. Also given as fractions of |GH - mid(EL, EM)| (the humerus's length in this frame).
- scapula (ISB, wu-isb-upper-limb-2005): origin AA; Zs = (AA - TS) lateral; Xs = (AI - AA) x (TS - AA)
  normalised, forward for a right scapula; Ys = Zs x Xs, up. Offsets in mm from AA.
A site's centroid is the mean of its elements' attachment points (the deposit spreads elements over the
attachment, so this is the attachment's centroid as the elements sample it: derived).

The model's sites (arm.json, the committed atlas line model) are measured in the same frames on the atlas bones as
drawn, and the humeral ones also carried onto the mean bones by R44a's rule (8 nearest drawn vertices, 1/d^2).

Writes tools/research/r54a/out/delft_sites.json and prints the tables.
"""
import html
import json
import re
import sys
from pathlib import Path

import numpy as np

STAGE3 = "models/imaging/multis-invitro/shape/stage3"
# The atlas scapula's ISB landmarks as drawn (models/arm/build-report.md, shoulder girdle line; mm).
ATLAS_SCAPULA = {"AI": [5.4, 1184.0, 94.8], "TS": [11.0, 1298.0, 57.1], "AA": [35.6, 1333.5, 161.8],
                 "AC_centre": [64.9, 1346.1, 141.9]}
VU_SEX = {"K1": "M", "K2": "M", "K3": "M", "K4": "F", "K5": "F", "K6": "M", "K7": "M"}
VU_AGE = {"K1": 76, "K2": 90, "K3": 70, "K4": 86, "K5": 82, "K6": 82, "K7": 74}

# Muscle names as printed (with the deposit's typos) -> this project's names.
VU_NAMES = [
    ("biceps brachii_cb", "biceps_short"), ("biceps brachii_cl", "biceps_long"), ("biceps brachiieps_cl", "biceps_long"),
    ("coracobrachialis", "coracobrachialis"), ("deltoideus_tot", "deltoid_tot"), ("deltoideus", "deltoid"),
    ("infraspinatus", "infraspinatus"), ("latissimus dorsi", "latissimus_dorsi"), ("latissimus dorsiiss", "latissimus_dorsi"),
    ("levator scapulae", "levator_scapulae"), ("pectoralis major", "pectoralis_major"),
    ("pectoralis minor", "pectoralis_minor"), ("rhomboideus", "rhomboideus"), ("serratus anterior", "serratus"),
    ("subscapularis", "subscapularis"), ("supraspinatus", "supraspinatus"), ("supraspinatusa", "supraspinatus"),
    ("m_ter_maj", "teres_major"), ("teres major", "teres_major"), ("m_ter_min", "teres_minor"),
    ("teres minor", "teres_minor"), ("m_trap", "trapezius"), ("trapezius", "trapezius"),
    ("triceps brachii", "triceps_long"),
]
HUMERAL = ["deltoid", "supraspinatus", "infraspinatus", "teres_minor", "subscapularis", "teres_major",
           "latissimus_dorsi", "pectoralis_major", "coracobrachialis"]
SCAPULAR = ["deltoid", "supraspinatus", "infraspinatus", "teres_minor", "subscapularis", "teres_major",
            "coracobrachialis", "biceps_short", "biceps_long", "triceps_long"]


def text_of(path):
    t = Path(path).read_text(encoding="latin-1")
    t = re.sub(r"(?is)<(script|style|xml).*?</\1>", " ", t)
    t = re.sub(r"(?i)</(tr|p|h[1-6]|td|th)>", "\n", t)
    t = re.sub(r"(?i)<br[^>]*>", "\n", t)
    t = re.sub(r"<[^>]+>", "", t)
    t = html.unescape(t).replace("\xa0", " ")
    return [s.strip() for s in t.split("\n") if s.strip()]


def number(s):
    try:
        return float(s.replace(",", "."))
    except ValueError:
        return None


def unit(v):
    return v / np.linalg.norm(v)


def vu_landmarks(path):
    """{specimen: {landmark: xyz}} for the right shoulders (the three numbers before each name)."""
    lines = text_of(path)
    out, current, nums = {}, None, []
    for s in lines:
        m = re.fullmatch(r"NL[-_]K_?(\d)_([RL])", s)
        if m:
            # Each specimen's table is headed "NL_Kn_R" then "NL_Kn_L"; each row prints the right side's three
            # numbers, the landmark's name, then the left side's.
            if m.group(2) == "L":
                continue
            current = "K" + m.group(1)
            if current in out:
                current = None  # the second listing (cylinders) is not read
            else:
                out[current] = {}
            nums = []
            continue
        if s.startswith("Collum"):
            current = None
        if current is None:
            continue
        v = number(s)
        if v is not None:
            nums.append(v)
            continue
        name = {"ac": "AC", "aa": "AA", "ts": "TS", "ai": "AI", "GH rotation center": "GH", "em": "EM", "el": "EL",
                "ole": "OLE", "radius humeral head": "head_radius"}.get(s)
        if name == "head_radius":
            out[current][name] = nums[-1]
            nums = []
        elif name and len(nums) >= 3:
            out[current][name] = np.array(nums[-3:])
            nums = []
    return out


def vu_elements(paths):
    """{specimen: {muscle: [(part, origin, insertion)]}} from the proportional-element pages."""
    segments = {}
    for path in paths:
        lines = text_of(path)
        cur, buf = None, []
        for s in lines + ["NL_K0_R"]:
            m = re.fullmatch(r"NL[-_]K(\d)_R", s)
            if m:
                if cur and len(buf) > len(segments.get(cur, [])):
                    segments[cur] = buf
                cur, buf = "K" + m.group(1), []
                continue
            buf.append(s)
    out = {}
    skip = {"Element nr.", "Origin", "Insertion", "X", "Y", "Z", "Contents"}
    for sp, buf in segments.items():
        muscles, name, words, part, nums, expect_part = {}, None, [], 0, [], False

        def flush():
            for k in range(0, len(nums) - len(nums) % 7, 7):
                g = nums[k:k + 7]
                muscles.setdefault(name, []).append((part, np.array(g[1:4]), np.array(g[4:7])))

        for s in buf:
            if s in skip:
                continue
            v = number(s)
            if v is not None:
                if expect_part:
                    part, expect_part = int(v), False
                    continue
                if words:
                    flush() if name else None
                    joined = " ".join(words)
                    match = [b for a, b in VU_NAMES if a == joined]
                    name, part, nums, words = (match[0] if match else joined), 0, [], []
                nums.append(v)
                continue
            if s.lower() == "part":
                flush()
                nums, expect_part = [], True
                continue
            words.append(s)
        if name:
            flush()
        out[sp] = muscles
    return out


def leiden(path):
    """Landmarks and element attachments of cadaver l1091r (mm), muscles named by the file's headers."""
    lines = Path(path).read_text(encoding="utf-8", errors="replace").splitlines()
    nodes, body, elems, section = {}, {}, [], None
    for line in lines:
        s = line.split()
        if not s:
            continue
        if s[0] == "REM":
            m = re.search(r"-+\s*M\.\s*(.+?)\s*-+\s*$", line)
            if m:
                section = m.group(1)
            m = re.search(r"Gleno-humeral ligaments", line)
            if m:
                section = "glenohumeral ligaments"
            continue
        if s[0] == "X" and len(s) >= 5:
            nodes[int(s[1])] = np.array([float(x) for x in s[2:5]]) * 10.0
        elif s[0] == "MNODE":
            body[int(s[2])] = int(s[1])
        elif s[0] in ("TRUSS", "CURVE") and section:
            elems.append((section, int(s[2]), int(s[3])))
    lm = {"GH": nodes[35], "AC": nodes[45], "AA": nodes[46], "TS": nodes[47], "AI": nodes[48], "EM": nodes[49],
          "EL": nodes[50], "glenoid_centre": nodes[36], "head_radius": 23.1}
    names = {"Deltoideus, scap.": "deltoid_scapular", "Deltoideus, clav.": "deltoid_clavicular",
             "Coracobrachialis": "coracobrachialis", "Infraspinatus": "infraspinatus", "Teres minor": "teres_minor",
             "Teres major": "teres_major", "Supraspinatus": "supraspinatus", "Subscapularis": "subscapularis",
             "Biceps, caput longum (proximal part)": "biceps_long", "Biceps, caput breve": "biceps_short",
             "Triceps, caput longum": "triceps_long", "Latissimus dorsi": "latissimus_dorsi",
             "Pectoralis major, thor.": "pectoralis_major_thoracic", "Pectoralis major, clav": "pectoralis_major_clavicular",
             "glenohumeral ligaments": "glenohumeral_ligament"}
    muscles = {}
    for sec, a, b in elems:
        n = names.get(sec)
        if n is None or a not in nodes or b not in nodes:
            continue
        muscles.setdefault(n, []).append((0, nodes[a], nodes[b], body.get(a), body.get(b)))
    return lm, muscles


def mayo(dirpath):
    """Mayo specimens 1-4 right: landmarks and attachment points (mm)."""
    axes = text_of(Path(dirpath) / "Mayo_study_axes.htm")
    gh = {}
    for i, s in enumerate(axes):
        m = re.fullmatch(r"specimen (\d)_r", s)
        if m and m.group(1) not in gh:
            gh[m.group(1)] = np.array([number(x) for x in axes[i + 1:i + 4]]) * 10.0
    out = {}
    for k in "1234":
        lines = text_of(Path(dirpath) / f"Mayo_study_XYZ_{k}.htm")
        bone, rows, i = None, {}, 0
        while i < len(lines):
            s = lines[i]
            if s in ("Scapula", "Humerus", "Ulna", "Radius"):
                bone = s
                i += 1
                continue
            vals = []
            j = i + 1
            while j < len(lines) and number(lines[j]) is not None:
                vals.append(number(lines[j]))
                j += 1
            if bone and len(vals) >= 3 and len(vals) % 3 == 0:
                pts = [np.array(vals[q:q + 3]) * 10.0 for q in range(0, len(vals), 3)]
                rows.setdefault((bone, s), []).extend(pts)
                i = j
                continue
            i += 1
        lm = {"GH": gh[k]}
        for (bone, s), pts in rows.items():
            if s in ("AC", "AA", "TS", "AI", "EL", "EM"):
                lm[s] = pts[0]
        out["mayo" + k] = (lm, rows)
    return out


def humerus_frame(lm):
    mid = 0.5 * (lm["EL"] + lm["EM"])
    sup = unit(lm["GH"] - mid)
    across = lm["EL"] - lm["EM"]
    lat = unit(across - (across @ sup) * sup)
    return sup, np.cross(sup, lat), lat, float(np.linalg.norm(lm["GH"] - mid))


def scapula_frame(lm):
    z = unit(lm["AA"] - lm["TS"])
    x = unit(np.cross(lm["AI"] - lm["AA"], lm["TS"] - lm["AA"]))
    y = np.cross(z, x)
    return x, y, z


def in_humerus(p, lm):
    sup, ant, lat, length = humerus_frame(lm)
    r = p - lm["GH"]
    return {"proximal": float(r @ sup), "anterior": float(r @ ant), "lateral": float(r @ lat),
            "proximal_fraction": float(r @ sup) / length, "humerus_length": length}


def in_scapula(p, lm):
    x, y, z = scapula_frame(lm)
    r = p - lm["AA"]
    return {"forward": float(r @ x), "up": float(r @ y), "lateral": float(r @ z),
            "scapula_width": float(np.linalg.norm(lm["AA"] - lm["TS"]))}


def deltoid_part(origin, lm):
    """Constructed: a deltoid element's part by where its origin lies, in the ISB scapular frame. Medial of the
    acromioclavicular landmark AC and in front of it: clavicular; behind AA's coronal level and medial of AA:
    spinal; otherwise acromial."""
    o, ac = in_scapula(origin, lm), in_scapula(lm["AC"], lm)
    if o["lateral"] < ac["lateral"] - 2.0 and o["forward"] > ac["forward"] - 5.0:
        return "deltoid_clavicular"
    if o["lateral"] < -2.0 and o["forward"] < 5.0:
        return "deltoid_spinal"
    return "deltoid_acromial"


def summarise(rows, keys):
    """Sex-equal mean: the mean of the male mean and the female mean when both sexes are present."""
    out = {}
    for key in keys:
        vals = {s: [r[key] for r in rows if r["sex"] == s] for s in ("M", "F", "NR")}
        allv = [r[key] for r in rows]
        means = {s: float(np.mean(v)) for s, v in vals.items() if v}
        if "M" in means and "F" in means:
            eq = 0.5 * (means["M"] + means["F"])
        else:
            eq = float(np.mean(allv))
        out[key] = {"sex_equal_mean": eq, "sd_all": float(np.std(allv, ddof=1)) if len(allv) > 1 else None,
                    "min": float(min(allv)), "max": float(max(allv)), "by_sex": means, "n": len(allv)}
    return out


def read_ply(path):
    import struct
    raw = path.read_bytes()
    end = raw.index(b"end_header\n") + len(b"end_header\n")
    header = raw[:end].decode("ascii").splitlines()
    nv = next(int(h.split()[2]) for h in header if h.startswith("element vertex"))
    props = [h.split()[2] for h in header if h.startswith("property float")]
    vals = np.frombuffer(raw[end:end + 4 * len(props) * nv], dtype="<f4").reshape(nv, len(props)).astype(float)
    return vals[:, :3], vals[:, 3:6]


def carry(p, drawn, mean, k=8):
    d = np.linalg.norm(drawn - p, axis=1)
    idx = np.argsort(d)[:k]
    w = 1.0 / np.maximum(d[idx], 1e-3) ** 2
    return p + ((mean[idx] - drawn[idx]) * w[:, None]).sum(0) / w.sum(), float(d[idx[0]])


def model_sites(root):
    arm = json.loads((root / "models/arm/arm.json").read_text())
    amap = json.loads((root / STAGE3 / "atlas_map.json").read_text())
    lm = {"atlas": {}, "mean": {}}
    for b, v in amap["bones"].items():
        for name, pair in v["landmarks_world_mm"].items():
            for k in ("atlas", "mean"):
                lm[k][name] = np.array(pair[k])
    drawn, mean = read_ply(root / STAGE3 / "humerus_atlas_map.ply")
    scap = {k: np.array(v) for k, v in ATLAS_SCAPULA.items()}
    scap["AC"] = scap["AC_centre"]
    out = {"humeral": [], "scapular": [], "capsule": []}
    shoulder = ["deltoid_clavicular", "deltoid_acromial", "deltoid_spinal", "supraspinatus", "infraspinatus_superior",
                "infraspinatus_inferior", "teres_minor", "subscapularis_superior", "subscapularis_middle",
                "subscapularis_inferior", "teres_major", "pectoralis_major_clavicular", "pectoralis_major_sternocostal",
                "pectoralis_major_abdominal", "coracobrachialis", "latissimus_dorsi_superior", "latissimus_dorsi_middle",
                "latissimus_dorsi_inferior", "biceps_long", "biceps_short", "triceps_long"]
    for m in arm["muscles"]:
        if m["name"] not in shoulder:
            continue
        pts = m["points"]
        if pts[-1]["body"] == "humerus":
            p = 1e3 * np.array(pts[-1]["at"])
            q, gap = carry(p, drawn, mean)
            out["humeral"].append({"muscle": m["name"], "atlas": in_humerus(p, lm["atlas"]),
                                   "mean": in_humerus(q, lm["mean"]), "atlas_to_drawn_surface_mm": gap,
                                   "carried_by_mm": float(np.linalg.norm(q - p))})
        if pts[0]["body"] == "thorax" and m["name"] not in ("pectoralis_major_sternocostal", "pectoralis_major_abdominal") \
                and not m["name"].startswith("latissimus"):
            p = 1e3 * np.array(pts[0]["at"])
            out["scapular"].append({"muscle": m["name"], "atlas": in_scapula(p, scap)})
    for c in arm["girdle"]["capsule"]:
        p = 1e3 * np.array(c["humerus"])
        q, gap = carry(p, drawn, mean)
        centre = 1e3 * np.array(c["head_centre"])
        out["capsule"].append({"line": c["name"], "atlas": in_humerus(p, lm["atlas"]), "mean": in_humerus(q, lm["mean"]),
                               "from_head_centre_mm": float(np.linalg.norm(p - centre)),
                               "atlas_to_drawn_surface_mm": gap})
    return out


def main():
    root = Path(sys.argv[1]).resolve()
    dep = Path(sys.argv[2]).resolve()
    vlm = vu_landmarks(dep / "vu/VUstudy_landmarks.htm")
    vel = vu_elements([dep / "vu/VUstudy_propel1.htm", dep / "vu/VUstudy_propel2.htm"])
    llm, lel = leiden(dep / "leiden/l1091_2024.dsp")
    my = mayo(dep / "mayo")

    specimens = []
    for sp in sorted(vel):
        lm = vlm[sp]
        muscles = {}
        for name, items in vel[sp].items():
            if name == "deltoid_tot":
                continue
            for part, o, i in items:
                key = deltoid_part(o, lm) if name == "deltoid" else name
                muscles.setdefault(key, []).append((o, i))
        specimens.append({"id": "VU-" + sp, "sex": VU_SEX[sp], "age": VU_AGE[sp], "study": "VU", "lm": lm,
                          "muscles": muscles})
    lmus = {}
    for name, items in lel.items():
        for _, o, i, bo, bi in items:
            key = name
            if name == "deltoid_scapular":
                key = deltoid_part(o, llm)
            if name.startswith("pectoralis_major"):
                key = "pectoralis_major"
            lmus.setdefault(key, []).append((o, i))
    specimens.append({"id": "Leiden-l1091r", "sex": "M", "age": 56, "study": "Leiden", "lm": llm, "muscles": lmus})

    rows = {"humeral": {}, "scapular": {}, "checks": []}
    for spc in specimens:
        lm = spc["lm"]
        for name, pairs in spc["muscles"].items():
            ins = np.array([i for _, i in pairs])
            ori = np.array([o for o, _ in pairs])
            base = name.split("_")[0] if name.startswith("deltoid") else name
            if base in HUMERAL or name.startswith("deltoid"):
                c = ins.mean(0)
                h = in_humerus(c, lm)
                spread = [in_humerus(p, lm) for p in ins]
                h["proximal_range"] = [min(s["proximal"] for s in spread), max(s["proximal"] for s in spread)]
                h["from_GH_mm"] = float(np.linalg.norm(c - lm["GH"]))
                h.update({"specimen": spc["id"], "sex": spc["sex"], "age": spc["age"], "elements": len(ins)})
                rows["humeral"].setdefault(name, []).append(h)
            if base in SCAPULAR or name.startswith("deltoid"):
                c = ori.mean(0)
                s = in_scapula(c, lm)
                s.update({"specimen": spc["id"], "sex": spc["sex"], "age": spc["age"], "elements": len(ori)})
                rows["scapular"].setdefault(name, []).append(s)
    # Mayo: coracobrachialis insertion; biceps and triceps long head origins (arm muscles only).
    for sid, (lm, pts) in my.items():
        for (bone, s), p in pts.items():
            if bone == "Humerus" and s == "Coracobrachialis":
                h = in_humerus(np.mean(p, 0), lm)
                h.update({"specimen": sid, "sex": "NR", "age": None, "elements": len(p)})
                rows["humeral"].setdefault("coracobrachialis_mayo", []).append(h)
            if bone == "Scapula" and s in ("Biceps long head", "Biceps short head", "Coracobrachialis",
                                           "Triceps long head"):
                sc = in_scapula(np.mean(p, 0), lm)
                sc.update({"specimen": sid, "sex": "NR", "age": None, "elements": len(p)})
                rows["scapular"].setdefault(s.lower().replace(" ", "_") + "_mayo", []).append(sc)
    # Glenohumeral ligament trusses of l1091r, humeral ends.
    for o, i in lmus.get("glenohumeral_ligament", []):
        rows["checks"].append({"leiden_gh_ligament_humeral_end": in_humerus(i, llm),
                               "from_head_centre_mm": float(np.linalg.norm(i - llm["GH"]))})

    keys_h = ["proximal", "anterior", "lateral", "proximal_fraction", "humerus_length", "from_GH_mm"]
    keys_s = ["forward", "up", "lateral"]
    pooled = {"humeral": {m: summarise(r, [k for k in keys_h if k in r[0]]) for m, r in rows["humeral"].items()},
              "scapular": {m: summarise(r, keys_s) for m, r in rows["scapular"].items()}}
    model = model_sites(root)
    out = {"note": "written by tools/research/r54a/delft_sites.py; mm; frames in the docstring; derived values only",
           "per_specimen": rows, "pooled": pooled, "model": model,
           "landmark_check": {s["id"]: {"humerus_length_mm": humerus_frame(s["lm"])[3],
                                        "head_radius_mm": s["lm"].get("head_radius")} for s in specimens}}
    (root / "tools/research/r54a/out").mkdir(parents=True, exist_ok=True)
    (root / "tools/research/r54a/out/delft_sites.json").write_text(json.dumps(out, indent=1, default=float) + "\n")

    print("Humeral insertions, offsets from GH (mm): sex-equal mean [min, max] (n; M/F)")
    for m, p in sorted(pooled["humeral"].items()):
        n = p["proximal"]["n"]
        sx = "/".join(f"{k}{len([r for r in rows['humeral'][m] if r['sex'] == k])}" for k in ("M", "F", "NR"))
        print(f"  {m:28s} n {n} {sx:10s} prox {p['proximal']['sex_equal_mean']:7.1f} "
              f"[{p['proximal']['min']:6.1f},{p['proximal']['max']:6.1f}]  ant {p['anterior']['sex_equal_mean']:6.1f} "
              f"[{p['anterior']['min']:6.1f},{p['anterior']['max']:6.1f}]  lat {p['lateral']['sex_equal_mean']:6.1f} "
              f"[{p['lateral']['min']:6.1f},{p['lateral']['max']:6.1f}]  frac {p['proximal_fraction']['sex_equal_mean']:.3f}")
    print("Scapular origins, offsets from AA (ISB frame, mm): forward, up, lateral")
    for m, p in sorted(pooled["scapular"].items()):
        print(f"  {m:28s} n {p['forward']['n']} fwd {p['forward']['sex_equal_mean']:7.1f} up {p['up']['sex_equal_mean']:7.1f} "
              f"lat {p['lateral']['sex_equal_mean']:7.1f}   [sd {p['forward']['sd_all'] or 0:.1f} {p['up']['sd_all'] or 0:.1f} "
              f"{p['lateral']['sd_all'] or 0:.1f}]")
    print("Model (atlas | carried to mean): humeral sites from GH")
    for r in model["humeral"]:
        a, b = r["atlas"], r["mean"]
        print(f"  {r['muscle']:30s} {a['proximal']:7.1f} {a['anterior']:6.1f} {a['lateral']:6.1f} {a['proximal_fraction']:.3f} | "
              f"{b['proximal']:7.1f} {b['anterior']:6.1f} {b['lateral']:6.1f} {b['proximal_fraction']:.3f}")
    print("Model scapular origins from AA")
    for r in model["scapular"]:
        a = r["atlas"]
        print(f"  {r['muscle']:30s} {a['forward']:7.1f} {a['up']:7.1f} {a['lateral']:7.1f}")
    print("Model capsule humeral ends (atlas | mean)")
    for r in model["capsule"]:
        a, b = r["atlas"], r["mean"]
        print(f"  {r['line']:34s} {a['proximal']:6.1f} {a['anterior']:6.1f} {a['lateral']:6.1f} | {b['proximal']:6.1f} "
              f"{b['anterior']:6.1f} {b['lateral']:6.1f}  r {r['from_head_centre_mm']:.1f}")
    print("Landmark check:", {k: round(v["humerus_length_mm"], 1) for k, v in out["landmark_check"].items()})
    for c in rows["checks"]:
        h = c["leiden_gh_ligament_humeral_end"]
        print(f"  l1091r GH ligament humeral end {h['proximal']:6.1f} {h['anterior']:6.1f} {h['lateral']:6.1f} "
              f"r {c['from_head_centre_mm']:.1f}")


if __name__ == "__main__":
    main()
