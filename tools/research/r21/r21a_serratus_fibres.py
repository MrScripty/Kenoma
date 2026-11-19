#!/usr/bin/env python3
"""R21a: the serratus anterior's fibre lengths, measured, against the model's bounded ones.

Report: docs/plans/accurate-arm-baseline/reports/r21a-serratus-fibres.md.

Inputs:
- models/arm/arm.json (committed builder output, sha256 below): the three serratus lines, their
  parameters, provenance (path ranges, bounding shares) and points.
- local/research-data/delft-shoulder-4tu/ (git-ignored), the 4TU.ResearchData deposit
  "Anatomical parameters for modeling of the human shoulder" (Veeger and van der Helm 2024,
  doi 10.4121/61a954ad-43ff-4736-996f-b2dc23683d8f.v1, licence CC0 on the record), fetched from
  https://data.4tu.nl/file/61a954ad-43ff-4736-996f-b2dc23683d8f/<file uuid>:
    Leiden.zip (sha256 below) -> Leiden/l1091_2024.dsp, the Delft model's parameter file for
      cadaver l1091r (Klein Breteler's), read in memory;
    VU.zip (sha256 below) -> VUstudy_propel1.htm, VUstudy_propel2.htm (muscle element origins
      and insertions, mm, right shoulders) and VUstudy_inertia.htm (anthropometry, muscle mass).
  The archives are untrusted data: read in memory with zipfile, never extracted or executed.
- Table C2 and Table 2 of Klein Breteler (1996), "Measuring muscle and joint geometry
  parameters for a shoulder model" (Vrije Universiteit research report, in Leiden.zip as
  Klein_Breteler_1996.pdf, a scan), typed in below from the page images (report pages 24 and 81).
- Optional: das3.osim (DAS3, github.com/dasproject/DAS3 commit d6f2ff0d, sha256 below), from the
  local staging copy, to show that DAS3's serratus elements are l1091r's. Skipped if absent.

    python3 -I tools/research/r21/r21a_serratus_fibres.py      # a few seconds

Prints each computed value beside the report's printed one; exits 1 on any mismatch.
"""
import hashlib
import html
import io
import json
import math
import os
import re
import sys
import zipfile
import xml.etree.ElementTree as ET

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
from arith import check, note, summary  # noqa: E402

ARM_SHA = "f07719f7d05dba9fc0adfad0f2e09defa787d092f5c624d5a64e33b68dcc2be6"
DELFT = os.path.join(ROOT, "local", "research-data", "delft-shoulder-4tu")
LEIDEN_SHA = "7fe845849ba58b35dbcd947b0a4c087d7d5126c2855deacdb32813346f3bc292"
VU_SHA = "1aa082899316c78e353b3c8bb867f648196e567d054db997fa81d6ad66d31810"
DAS3 = os.path.join(ROOT, "local", "staging-2026-11-18", "reference-_staging", "opensim", "models",
                    "das3", "das3.osim")
DAS3_SHA = "65371c112f5a2f77aeac51cea1042f33a6ceb11b81255fb8347e5041429e1a17"
ITER = 60  # relaxation sweeps per refinement level; 240 gives the same lengths to 1e-4 cm
OPTIMAL_SARCOMERE_UM = 2.7  # the value Klein Breteler (1996) normalises with (Walker and Schrodt 1974)

# Klein Breteler (1996) Table C2, m. serratus anterior, parts numbered caudal to cranial (Table 3):
# three sarcomere lengths (um), three fibre bundle lengths (cm), mean sarcomere length (um),
# tendon length (cm; measured muscle length less mean bundle length), measured muscle length (cm),
# modelled muscle length (cm), all in the measured posture.
C2 = [
    ((2.6, 2.6, 2.5), (15.6, 15.1, 16.0), 2.57, 2.5, 18.1, 16.2),
    ((2.7, 2.5, 2.5), (16.0, 17.1, 14.5), 2.57, 0.9, 16.8, 17.0),
    ((2.7, 2.7, 2.5), (16.8, 16.2, 14.4), 2.63, 0.7, 16.5, 17.0),
    ((3.2, 2.9, 3.9), (16.1, 15.7, 15.9), 3.33, 0.0, 15.7, 16.9),
    ((3.0, 3.1, 3.0), (14.1, 14.3, 14.0), 3.03, 1.1, 15.2, 16.3),
    ((3.1, 3.1, 3.0), (12.9, 14.6, 14.1), 3.07, 0.0, 13.8, 15.5),
    ((2.5, 2.7, 2.8), (10.1, 12.1, 11.4), 2.67, 0.9, 12.1, 13.8),
    ((2.9, 2.8, 2.7), (9.0, 7.9, 9.4), 2.80, 1.1, 9.9, 10.3),
    ((2.7, 2.4, 2.2), (6.9, 8.2, 6.5), 2.43, 0.7, 7.9, 9.0),
    ((2.8, 3.0, 2.5), (6.5, 6.8, 7.0), 2.77, 0.5, 7.3, 13.0),
    ((2.3, 2.5, 2.3), (7.4, 8.6, 7.3), 2.37, 0.0, 7.5, 6.9),
    ((2.0, 2.3, 2.3), (7.9, 7.5, 7.7), 2.20, 0.0, 7.4, 10.4),
]
# Klein Breteler (1996) Table 2: the humerus's rotation from the anatomical to the measured posture.
HUMERUS_R = ((0.8907, 0.4464, -0.0861), (0.4524, -0.8890, 0.0705), (0.0451, 0.1018, 0.9938))
GROUPS = {"inferior": (1, 2, 3), "middle": (4, 5, 6, 7, 8, 9), "superior": (10, 11, 12)}


def raw_checked(path, sha):
    if not os.path.exists(path):
        raise SystemExit(f"{path} is missing: fetch it as the docstring says")
    with open(path, "rb") as fh:
        raw = fh.read()
    digest = hashlib.sha256(raw).hexdigest()
    if digest != sha:
        raise SystemExit(f"{path}: sha256 {digest}, expected {sha}")
    return raw


def dist(a, b):
    return math.sqrt(sum((x - y) ** 2 for x, y in zip(a, b)))


def fibre(path, slack, l0, pennation):
    """Normalised fibre length with a rigid tendon, as biomech::muscle::unit (geometry)."""
    along = path - slack
    if along <= 0:
        return float("nan")
    return math.hypot(along, l0 * math.sin(pennation)) / l0


def path_for(norm, slack, l0, pennation):
    """Muscle-tendon length that puts the fibres at `norm` of optimal (rigid tendon)."""
    w = l0 * math.sin(pennation)
    return slack + math.sqrt((norm * l0) ** 2 - w * w)


# ------------------------------------------------------------------ the Delft parameter file
def read_dsp(raw):
    z = zipfile.ZipFile(io.BytesIO(raw))
    text = z.read("Leiden/l1091_2024.dsp").decode("utf-8", errors="replace").replace("\r", "")
    nodes, curves, muspar, ellipsoid = {}, {}, {}, None
    section = None
    for line in text.split("\n"):
        p = line.split()
        if not p:
            continue
        if p[0] == "REM" and "M. Serratus anterior" in line:
            section = "serratus"
        elif p[0] == "REM" and "-- M." in line:
            section = None
        if p[0] == "X":
            nodes[int(p[1])] = tuple(float(v) for v in p[2:5])
        elif p[0] == "CURVE" and section == "serratus":
            curves[int(p[1])] = (int(p[2]), int(p[3]), int(p[5]))
        elif p[0] == "MUSPAR" and section == "serratus":
            muspar[int(p[1])] = tuple(float(v) for v in p[2:7])
        elif p[0] == "ELLIPSO" and p[1] == "1":
            ellipsoid = (tuple(float(v) for v in p[2:5]), tuple(float(v) for v in p[5:8]))
    return nodes, curves, muspar, ellipsoid


def wrapped_length(a, b, ellipsoid):
    """Shortest path from a to b that stays outside the ellipsoid: a taut string relaxed on a
    refined polyline (each interior point to its neighbours' midpoint, then pushed radially
    out of the ellipsoid if inside)."""
    c, r = ellipsoid

    def f(p):
        return sum(((p[i] - c[i]) / r[i]) ** 2 for i in range(3))

    def push(p):
        v = f(p)
        if v >= 1.0:
            return p
        s = 1.0 / math.sqrt(v)
        return tuple(c[i] + (p[i] - c[i]) * s for i in range(3))

    pts = [a, b]
    for n in (4, 8, 16, 32, 64, 128):
        new = [pts[0]]
        for k in range(1, len(pts)):
            m = tuple((pts[k - 1][i] + pts[k][i]) / 2 for i in range(3))
            new += [push(m), pts[k]]
        pts = new
        for _ in range(ITER * n):
            for k in range(1, len(pts) - 1):
                m = tuple((pts[k - 1][i] + pts[k + 1][i]) / 2 for i in range(3))
                pts[k] = push(m)
    return sum(dist(pts[k - 1], pts[k]) for k in range(1, len(pts)))


# ------------------------------------------------------------------ the VU study pages
def vu_tokens(z, name):
    t = z.read(name).decode("latin-1")
    t = html.unescape(re.sub(r"<[^>]+>", " ", t))
    t = re.sub(r"[ \t\r\xa0]+", " ", t)
    return [s.strip() for s in re.split(r"\s*\n\s*", t) if s.strip()]


def vu_serratus(z):
    out = {}
    for name in ("VUstudy_propel1.htm", "VUstudy_propel2.htm"):
        toks = vu_tokens(z, name)
        spec = None
        for i, tk in enumerate(toks):
            if re.fullmatch(r"NL[-_]K\d_R", tk) and i + 1 < len(toks) and toks[i + 1].startswith("Element"):
                spec = re.search(r"K\d", tk).group(0)
            if tk.lower().startswith("serratus"):
                j = i + 1 + (toks[i + 1].lower() == "anterior")
                rows = []
                while j + 6 < len(toks) and re.fullmatch(r"\d+", toks[j]):
                    v = [float(x) for x in toks[j + 1:j + 7]]
                    rows.append((int(toks[j]), v[:3], v[3:]))
                    j += 7
                out[spec] = rows
    return out


def vu_anthropometry(z):
    toks = vu_tokens(z, "VUstudy_inertia.htm")
    g = toks.index("Gender")
    a = toks.index("Age", g)
    s = toks.index("Stature", a)
    m = toks.index("Serratus", toks.index("Muscle mass"))
    sex = toks[g + 1:g + 8]
    age = [int(x) for x in toks[a + 1:a + 8]]
    stature = [float(x) for x in toks[s + 1:s + 8]]
    mass = [float(x) for x in toks[m + 2:m + 9]]
    return sex, age, stature, mass


def main():
    arm = json.loads(raw_checked(os.path.join(ROOT, "models", "arm", "arm.json"), ARM_SHA))
    lines = {m["name"]: m for m in arm["girdle"]["muscles"] if m["name"].startswith("serratus")}
    part = {"superior": "serratus_anterior_superior", "middle": "serratus_anterior_middle",
            "inferior": "serratus_anterior_inferior"}

    # ---- 1. the model as built: the bounding rule and its operating lengths
    print("1. The model's serratus lines (arm.json)")
    model = {}
    printed_bound = {"superior": ("74.1", "0.072"), "middle": ("101.5", "0.0943"),
                     "inferior": ("67.1", "0.0626")}
    printed_ends = {"superior": ("0.76", "1.24"), "middle": ("0.94", "1.06"),
                    "inferior": ("0.41", "1.65")}
    for key, name in part.items():
        m = lines[name]
        prov = {p["of"]: p["note"] for p in m["provenance"]}
        lo, hi = (float(x) / 1e3 for x in re.search(r"The path is ([\d.]+) to ([\d.]+) mm",
                                                      prov["tendon_slack_length"]).groups())
        share = float(re.search(r"longer than ([\d.]+) of the path's middle", prov["optimal_fibre_length"]).group(1))
        mid = (lo + hi) / 2
        l0, ls, pen = m["optimal_fibre_length"], m["tendon_slack_length"], m["pennation"]
        model[key] = (lo, hi, l0, ls, pen)
        check(f"{key}: middle of the path's range (mm)", mid * 1e3, printed_bound[key][0])
        check(f"{key}: share x middle = bounded optimal fibre length (m)", share * mid, printed_bound[key][1])
        check(f"{key}: fibre at the shortest path (of optimal)", fibre(lo, ls, l0, pen), printed_ends[key][0])
        check(f"{key}: fibre at the longest path (of optimal)", fibre(hi, ls, l0, pen), printed_ends[key][1])
    lo, hi, l0, ls, pen = model["inferior"]
    rest = path_for(1.59, ls, l0, pen)
    check("inferior: path at rest implied by 1.59 of optimal (mm)", rest * 1e3, "105.0")
    check("inferior: excursion over the ranges (mm)", (hi - lo) * 1e3, "83.0")
    check("inferior: excursion over the bounded optimal fibre length", (hi - lo) / l0, "1.33")

    # ---- 2. Klein Breteler (1996) Table C2 against the Delft parameter file
    print("2. Klein Breteler (1996) Table C2 against l1091_2024.dsp (cadaver l1091r)")
    nodes, curves, muspar, ellipsoid = read_dsp(raw_checked(os.path.join(DELFT, "Leiden.zip"), LEIDEN_SHA))
    elements = sorted(curves)
    check("serratus elements in the parameter file", len(elements), "12")
    worst = 0.0
    for k, row in enumerate(C2):
        bundles, mls = row[1], row[2]
        mean_sarc = sum(row[0]) / 3
        if abs(mean_sarc - mls) > 0.051:
            note(f"part {k + 1}: mean of the three sarcomere lengths {mean_sarc:.3f} against printed {mls}")
        opt = sum(bundles) / 3 * OPTIMAL_SARCOMERE_UM / mls
        worst = max(worst, abs(opt - muspar[elements[k]][2]))
    check("largest |Table C2 bundles x 2.7/sarcomere - dsp optlen| over 12 parts (cm)", worst, "0.01", tol=0.01)
    pcsa = [muspar[e][0] for e in elements]
    l0s = [muspar[e][2] for e in elements]
    tens = [muspar[e][3] for e in elements]
    pens = [muspar[e][4] for e in elements]
    check("largest pennation angle of the serratus elements in the dsp (deg)", max(pens), "0")
    printed_groups = {"inferior": ("16.43", "0.96", "1.18", "17.1"),
                      "middle": ("11.02", "1.09", "0.53", "12.4"),
                      "superior": ("8.47", "0.89", "0.16", "7.4")}
    for key, idx in GROUPS.items():
        w = [pcsa[i - 1] for i in idx]
        tw = sum(w)
        check(f"{key} (parts {idx[0]}-{idx[-1]}): PCSA-weighted optimal fibre length (cm)",
              sum(pcsa[i - 1] * l0s[i - 1] for i in idx) / tw, printed_groups[key][0])
        check(f"{key}: PCSA-weighted fibre length in the measured posture (of optimal)",
              sum(pcsa[i - 1] * C2[i - 1][2] / OPTIMAL_SARCOMERE_UM for i in idx) / tw, printed_groups[key][1])
        check(f"{key}: PCSA-weighted tendon length (cm)",
              sum(pcsa[i - 1] * tens[i - 1] for i in idx) / tw, printed_groups[key][2])
        check(f"{key}: mean measured muscle length in the measured posture (cm)",
              sum(C2[i - 1][4] for i in idx) / len(idx), printed_groups[key][3])
    lowest = [C2[i][2] / OPTIMAL_SARCOMERE_UM for i in range(3)]
    check("inferior parts 1-3: least fibre length in the measured posture (of optimal)", min(lowest), "0.95")
    check("inferior parts 1-3: greatest (of optimal)", max(lowest), "0.97")
    check("humerus's long axis from the anatomical posture, Table 2 (deg)",
          math.degrees(math.acos(HUMERUS_R[2][2])), "6.4")

    # ---- 3. Path lengths in the Delft cadaver: straight and wrapped round the dsp's thorax
    print("3. Path lengths of the inferior parts in l1091r (cm)")
    printed_paths = {1: ("15.8", "16.5"), 2: ("16.0", "17.2"), 3: ("15.4", "17.2")}
    for k in (1, 2, 3):
        scap, thor, surf = curves[elements[k - 1]]
        a, b = nodes[scap], nodes[thor]
        check(f"part {k}: straight scapula-to-rib distance (cm)", dist(a, b), printed_paths[k][0])
        check(f"part {k}: wrapped round the dsp's thorax ellipsoid (cm)",
              wrapped_length(a, b, ellipsoid), printed_paths[k][1])
    c = ellipsoid[0]
    a, b = nodes[curves[elements[0]][0]], nodes[curves[elements[0]][1]]
    check("part 1: rib attachment below the scapular one (cm)", a[1] - b[1], "8.9")
    for k, printed in ((2, "6.8"), (3, "3.8")):
        a2, b2 = nodes[curves[elements[k - 1]][0]], nodes[curves[elements[k - 1]][1]]
        check(f"part {k}: rib attachment below the scapular one (cm)", a2[1] - b2[1], printed)
    check("part 1: rib attachment's bearing from forward about the ellipsoid's axis (deg)",
          math.degrees(math.atan2(b[0] - c[0], -(b[2] - c[2]))), "80")
    check("part 1: scapular attachment's bearing (deg)",
          math.degrees(math.atan2(a[0] - c[0], -(a[2] - c[2]))), "138")

    # the atlas model's inferior line, same measures (atlas frame: x forward, y up, z right)
    st = arm["girdle"]["scapulothoracic"]["centre"]
    pts = lines[part["inferior"]]["points"]
    org, ins = pts[0]["at"], pts[1]["at"]
    check("model inferior: rib attachment below the scapular one (cm)", (ins[1] - org[1]) * 100, "2.8")
    check("model inferior: straight distance (cm)", dist(org, ins) * 100, "11.1")
    check("model inferior: rib attachment's bearing from forward (deg)",
          math.degrees(math.atan2(org[2] - st[2], org[0] - st[0])), "93")
    check("model inferior: scapular attachment's bearing (deg)",
          math.degrees(math.atan2(ins[2] - st[2], ins[0] - st[0])), "138")

    # ---- 4. Seven VU cadavers (Veeger 1991): straight lengths of the serratus elements
    print("4. VU study (right shoulders): straight lengths of the serratus elements (mm)")
    z = zipfile.ZipFile(io.BytesIO(raw_checked(os.path.join(DELFT, "VU.zip"), VU_SHA)))
    sex, age, stature, mass = vu_anthropometry(z)
    vu = vu_serratus(z)
    check("specimens with serratus elements in the propel pages", len(vu), "6")
    note("specimens " + ", ".join(sorted(vu)) + "; K3 has none listed")
    lows = []
    for spec in sorted(vu):
        rows = vu[spec]
        # the two elements whose scapular end is lowest (largest drop): the inferior angle's
        rows = sorted(rows, key=lambda r: min(r[1][1], r[2][1]))[:2]
        lens = [dist(r[1], r[2]) for r in rows]
        lows += lens
        i = int(spec[1]) - 1
        note(f"K{spec[1]}: {sex[i]}, {age[i]} y, {stature[i]:.1f} cm, serratus mass (left) {mass[i]:.0f} g; "
             f"two lowest elements {lens[0]:.0f} and {lens[1]:.0f} mm")
    check("VU: least straight length of the two lowest elements over 6 cadavers (mm)", min(lows), "149")
    check("VU: greatest (mm)", max(lows), "227")
    check("VU: mean (mm)", sum(lows) / len(lows), "173")
    check("VU: serratus mass, mean of 7 (g)", sum(mass) / 7, "198")
    check("VU: age, mean of 7 (y)", sum(age) / 7, "80.0")

    # ---- 5. DAS3's elements are l1091r's
    print("5. DAS3 (chadwick2014) against the dsp")
    if os.path.exists(DAS3):
        root = ET.fromstring(raw_checked(DAS3, DAS3_SHA))
        das = {}
        for el in root.iter():
            n = el.get("name") or ""
            if n.startswith("serr_ant") and el.find("optimal_fiber_length") is not None:
                k = int(n.replace("serr_ant_", "").replace("serr_ant", ""))
                das[k] = (float(el.find("max_isometric_force").text), float(el.find("optimal_fiber_length").text))
        check("largest |DAS3 L0 - dsp optlen| over 12 elements (mm)",
              max(abs(das[k][1] * 1e3 - l0s[k - 1] * 10) for k in range(1, 13)), "0.0", tol=0.05)
        def fw(ks):
            return sum(das[k][0] * das[k][1] for k in ks) / sum(das[k][0] for k in ks)
        check("DAS3 force-weighted serr_ant_4-11 (the model's middle) (m)", fw(range(4, 12)), "0.104")
        check("DAS3 force-weighted serr_ant_10-12 (m)", fw(range(10, 13)), "0.0847")
        check("DAS3 serr_ant12 alone (the model's superior) (m)", das[12][1], "0.0945")
    else:
        note("das3.osim not present: section 5 skipped")

    # ---- 6. Proposals: measured fibres, and what path they need
    print("6. Proposed fibres against the model's path ranges (rigid tendon, model pennation 0.293 rad)")
    pen = model["inferior"][4]
    L0 = {"inferior": 0.1643, "middle": 0.1102, "superior": 0.0847}
    # inferior, kept on the atlas path with the shortest tendon (1 mm)
    lo, hi = model["inferior"][:2]
    check("inferior L0 16.43 cm on the atlas path, Ls 1 mm: fibre at the shortest path",
          fibre(lo, 0.001, L0["inferior"], pen), "0.33")
    check("  ... at rest (105.0 mm)", fibre(rest, 0.001, L0["inferior"], pen), "0.70")
    check("  ... at the longest path", fibre(hi, 0.001, L0["inferior"], pen), "0.72")
    # inferior, bounded L0 with slack set to the measured rest operating length
    l0b = model["inferior"][2]
    slack_b = rest - math.sqrt((0.96 * l0b) ** 2 - (l0b * math.sin(pen)) ** 2)
    check("bounded L0 6.26 cm, fibres at 0.96 at rest: tendon slack needed (mm)", slack_b * 1e3, "47.7")
    check("  ... shortest path less that slack (mm; negative: infeasible)", (lo - slack_b) * 1e3, "-22.1")
    # inferior, measured L0, measured rest point, measured tendon: the path it needs
    for ls_mm, pen_used, printed in ((7.0, pen, "157.4"), (7.0, 0.0, "164.7"), (25.0, 0.0, "182.7")):
        check(f"inferior L0 16.43 cm, fibres 0.96 at rest, Ls {ls_mm:.0f} mm, pennation {pen_used:.3f}: path at rest (mm)",
              path_for(0.96, ls_mm / 1e3, L0["inferior"], pen_used) * 1e3, printed)
    need = path_for(0.96, 0.007, L0["inferior"], pen)
    check("  ... longer than the atlas path at rest by (mm)", (need - rest) * 1e3, "52.4")
    shift = need - rest
    check("  with that offset and the atlas excursion: fibre at the shortest path",
          fibre(lo + shift, 0.007, L0["inferior"], pen), "0.52")
    check("  ... at the longest path", fibre(hi + shift, 0.007, L0["inferior"], pen), "0.98")
    check("  ... excursion over L0", (hi - lo) / L0["inferior"], "0.51")
    # middle and superior: measured L0 on the atlas paths, slack by the builder's rule (fibres at
    # 1.0 at the middle of the range, never shorter than 1 mm)
    printed_ms = {"middle": ("1.0", "0.90", "1.01"), "superior": ("1.0", "0.71", "1.12")}
    for key in ("middle", "superior"):
        lo, hi = model[key][:2]
        l0 = L0[key]
        mid = (lo + hi) / 2
        ls = max(mid - math.sqrt(l0 ** 2 - (l0 * math.sin(pen)) ** 2), 0.001)
        check(f"{key} L0 {l0 * 100:.2f} cm: tendon slack by the builder's rule (mm)", ls * 1e3, printed_ms[key][0])
        check(f"  ... fibre at the shortest path", fibre(lo, ls, l0, pen), printed_ms[key][1])
        check(f"  ... fibre at the longest path", fibre(hi, ls, l0, pen), printed_ms[key][2])
    summary()


if __name__ == "__main__":
    main()
