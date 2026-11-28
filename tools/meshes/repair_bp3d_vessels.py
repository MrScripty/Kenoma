#!/usr/bin/env python3
"""Repairs the BodyParts3D 4.0 arm vessels into watertight interim surfaces (report
docs/plans/accurate-arm-baseline/reports/vessels-geometry-interim.md; repair list from R18b, sections 2.2 and 6).

    repair_bp3d_vessels.py [--input DIR]          write models/atlas/bodyparts3d/vessels_interim/
    repair_bp3d_vessels.py [--input DIR] --check  fail unless the committed files are exactly what this writes
    repair_bp3d_vessels.py [--input DIR] --output DIR   write to another folder (for trying changes)

Input: the release-4.0 vessel members fetched by tools/research/r18b/r18b_bp3d_vessel_fetch.py, by default from
local/research-data/bp3d-vessels/ under the repository root, or under $KENOMA_LOCAL/research-data/bp3d-vessels/
when KENOMA_LOCAL names another `local/` folder (for example the main checkout's, from a git worktree). Each file
used is checked against the sha256 pinned in VESSELS before it is read; the files are untrusted data and are only
parsed as text ("v" and "f" lines and the "# key : value" header).

What is done to each surface (each step is recorded per file in manifest.json and in the file's header):
1. vertices at exactly the same position are merged. R18b counted 10 pieces in the cephalic vein, 14 in the radial
   vein and open edges in 9 of these 15 files; all of them are seams where the atlas's polygon reduction wrote a
   vertex twice. After merging, every file is one closed tube and no vertex moves;
2. that is then required, not patched: one piece, every edge shared by exactly two faces in opposite directions,
   every vertex a single fan, Euler characteristic 2, positive enclosed volume and no two faces crossing. A file
   that fails stops the run;
3. only where measurements show the atlas is wrong is a size changed: the cephalic vein (CEPHALIC below) is
   scaled toward its centreline to the measured calibre; the radial and ulnar arteries (WRIST_TAPER) are opened
   toward the wrist, the origin kept; the deep brachial artery (DEEP_BRACHIAL) is thinned and cut back to its
   measured length and capped (vessels round 2, owner decision 2026-11-27);
4. the venae comitantes the atlas draws inside or away from their artery (the medial brachial, radial and ulnar
   veins) are moved beside it (VENAE), each rebuilt as a round tube of its own station areas; the junctions with
   the other veins are held in place. The medial brachial vein's station areas are scaled to the measured
   brachial vein (BRACHIAL_VEIN; vessels round 3, research beats the atlas);
5. the second vena comitans of each deep artery, which the atlas lacks, is generated as a tube of its measured
   diameter on the artery's other side (VENAE), joining the first at its upper end.

For each surface a centreline is also extracted (rings of equal surface distance from one end) with the
cross-section area every STATION_MM along it (planar cuts perpendicular to the centreline). Those, the junctions
between vessels and the comparison with measured values are written to manifest.json and centrelines.json.

Units and axes are the atlas's: millimetres; x toward the subject's left, y toward the back, z up.
Only the standard library is used, and the output is the same on every run.
"""
import hashlib
import heapq
import json
import math
import os
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUTPUT = ROOT / "models" / "atlas" / "bodyparts3d" / "vessels_interim"
LANDMARKS = ROOT / "models" / "atlas" / "bodyparts3d" / "landmarks.json"
TOOL = "tools/meshes/repair_bp3d_vessels.py"
ATTRIBUTION = (
    "BodyParts3D, (c) The Database Center for Life Science licensed under CC Attribution 4.0 International"
)
ARCHIVE = "https://dbarchive.biosciencedbc.jp/data/bodyparts3d/20130619/isa_BP3D_4.0_obj_99.zip"

# (file id, short name, kind, sha256 of the release-4.0 member). The selection is R18b's section 6 step 1
# (brachial, radial, ulnar, deep brachial, axillary artery and vein, basilic, cephalic, median cubital, medial
# brachial vein) plus the other main trunks of its section 2.1 table (common and anterior interosseous arteries;
# radial, ulnar and median antebrachial veins). Hand and digital vessels and branches under 2 mm are left out
# (R18b section 4.3).
VESSELS = (
    ("FJ2268", "axillary_artery", "artery", "192c0b2607e669dc89a6eadd2c11f2fff904f010e4dca81822209865df7e5752"),
    ("FJ2271", "brachial_artery", "artery", "ce5b122fcc19c637684c1de1661697b03d487f3b013e8b4313fb095f81118813"),
    ("FJ2277", "deep_brachial_artery", "artery", "dd048b36f91cc5b0f16bc5a7bae5bca66aaaf0e3a95c1e2b5e55c397062c1647"),
    ("FJ2294", "radial_artery", "artery", "cca326b54b9f4e6ed4c4a8ccf258959a3a3c54aff996b894eacca20af05217d2"),
    ("FJ2310", "ulnar_artery", "artery", "6bef22a74e2e6ae2d3033c4982fdb75abbadc9b255e76770211d61b3dd4796c1"),
    ("FJ2275", "common_interosseous_artery", "artery",
     "96afb03f4aa0d1a62ccb95c8b1a7094da8104f9a9cb193e02ea2706707f473ce"),
    ("FJ2266", "anterior_interosseous_artery", "artery",
     "a8b244ec1ae503c6cd71562a8b80427a49459c111dfbd5e4837d1279c7fe07bd"),
    ("FJ2269", "axillary_vein", "vein", "24438422321aa6665de6394aa39e79fdeabdf2bc56427a3419da4dc630546464"),
    ("FJ2341", "medial_brachial_vein", "vein", "0468a157795c7346d964d1884627464d5cfe9c4c8bcc84661aefdb2bc2d18259"),
    ("FJ2270", "basilic_vein", "vein", "9340492869064c52e522a426c4c2bdb73f0ccfc8392dee56f01a8186f6187ba5"),
    ("FJ2272", "cephalic_vein", "vein", "b57bd07b9e940b76500243e88b2d0f32fac59fff6ddea84419b254c82a6256f8"),
    ("FJ2287", "median_cubital_vein", "vein", "82a121207952ed3f38b387186dbccef17f76fd6f2e90b080dc045796430a30f4"),
    ("FJ2296", "radial_vein", "vein", "056273377aef9446e304ea3fd8d5587017b48ddc356b9a981af52da8cd199530"),
    ("FJ2312", "ulnar_vein", "vein", "025b487bc69d73be64f065f36d60a86fac60ed1717fcc158e9eaab8c8cd8787b"),
    ("FJ2286", "median_antebrachial_vein", "vein", "d7f83f57d6c7d22577bf5b5fa8c9f93dab356539dc36c509cff80395ceca75a5"),
)

# The one size correction. R18b (section 2.1) found the atlas cephalic vein about 1.5 times too thick (equivalent
# diameter 4.1 mm) with an 18 mm flare at its deltopectoral end. The measured calibre, all in healthy living adults:
#   cappelletti2022 (full, n = 30, supine, B-mode): cross-section 5.5 mm2, i.e. a circle of 2.65 mm;
#   mukai2020 (full, n = 20, at the elbow, seated): maximum diameter 2.7 +/- 1.4 mm.
# The target is the circle of cappelletti2022's area, the one measured as an area (veins are not round, so an
# area is the right quantity to match). Ultrasound sees the lumen; the cephalic's wall thickness was not found
# (R18b 3.2), so no wall is added: the surface is set to the lumen.
CEPHALIC = {
    "file": "FJ2272",
    "target_diameter_mm": 2 * math.sqrt(5.5 / math.pi),
    "sources": ["cappelletti2022", "mukai2020"],
}
# R18b also reported an 18 mm flare at the cephalic's deltopectoral end. That came from slicing in horizontal (z)
# slabs, which cut the vein lengthwise where it turns medially toward the axillary vein; cuts perpendicular to the
# centreline (profile() below) find no flare (largest station 5.0 mm before the correction), so none is removed.
# ------------------------------------------------------------------ vessels round 2 (owner decision 2026-11-27)
# Report: docs/plans/accurate-arm-baseline/reports/vessels-round2.md. Arteries are compared and corrected at the
# outer wall (lumen + two walls; R18b found the atlas arteries drawn at the outer wall). Wall: radial IMT 0.28 mm
# (laurent1994, abstract), used for the ulnar and deep brachial too (judgement, as in the interim report).
ARTERY_WALL_MM = 0.28
# Radial and ulnar arteries 2 cm above the wrist: lumen 2.8 +/- 0.6 and 2.7 +/- 0.5 mm (zhang2025, full, 304
# healthy adults, 146 M 158 F, 41.7 +/- 11.3 y, supine B-mode). The atlas tapers almost linearly from 3.7 mm at the
# origin to 2.4-2.5 mm at the wrist, 0.6-0.7 mm thin at the measured site. A single scale would make the origin too
# thick (cadaver 2.95 +/- 0.43 mm, haladaj2018), so the correction is a taper: the scale is 1 at the origin and
# grows linearly along the centreline to the value at the wrist end that puts the measured site on target.
WRIST_TAPER = {
    "FJ2294": {"lumen_mm": 2.8, "sd_mm": 0.6, "source": "zhang2025"},
    "FJ2310": {"lumen_mm": 2.7, "sd_mm": 0.5, "source": "zhang2025"},
}
WRIST_SITE_MM = 20.0       # zhang2025's site: 2 cm above the wrist (here the mean height of the styloid tips)
# Deep brachial artery: proximal diameter 2.3 +/- 0.5 mm (vandepol2016, full, 28 arms of 33 healthy young adults,
# 26 M 7 F, 25 y, ultrasound), outer 2.86 mm, against the atlas's 3.42 mm over its first 10 mm; total length median
# 57.64 mm (range 1.41-135.16; 25 cadavers, both limbs; przybycien2025, abstract: the full text is open access but
# could not be fetched by our tools, so the length is an abstract-only input on the gap list) against the atlas's
# 79 mm, which runs on as one tube where the artery divides into the middle and radial collateral arteries. The
# tube is scaled toward its centreline by one factor and cut by the plane perpendicular to its centreline at the
# measured length from where it leaves the brachial artery, then capped.
DEEP_BRACHIAL = {
    "file": "FJ2277",
    "lumen_mm": 2.3, "sd_mm": 0.5, "length_mm": 57.64,
    "sources": ["vandepol2016", "przybycien2025"],
}
# Venae comitantes. Measured: the two radial venae comitantes lie one each side of the artery, "identified as
# circular shapes next to the radial artery" (leclerc2026, full, CC BY 4.0, 147 healthy adults, 63 M 84 F,
# 34.9 +/- 14.4 y, 12 MHz B-mode, arm supinated); their near walls are 0.88 mm (lateral) and 0.40 mm (medial)
# deeper than the artery's at 2 cm above the wrist; areas 1.43/1.29/1.25 mm2 (lateral) and 1.58/1.35/1.32 mm2
# (medial) at 2/4/6 cm. No study gives the distance between an arm artery and its venae comitantes (searched in
# R18b and this round), so each vein is placed beside the artery's outer wall with a wall-to-wall gap of
# VENA_GAP_MM (judgement: they share one sheath and touch; 0.1 mm of its loose tissue keeps the two tubes apart), at the measured depth where it is measured (the radial pair, LECLERC_DEPTH)
# and level with the artery elsewhere (judgement). Each pair lies medial and lateral of its artery (leclerc2026
# for the radial; santos2011, full, "the lateral and medial brachial veins", for the brachial; the ulnar by
# analogy, judgement). The side of the atlas's vein is the side it mostly lies on; the second vein takes the other.
# Second-vein diameters:
#   radial: the circle of leclerc2026's mean area over the three sites, for the side it lies on;
#   ulnar: the smaller of the two, 1.0 mm (larger 1.2 mm; ulnar artery 2.0 mm; yamakawa2023, abstract, 24 living
#     patients 27-79 y; the only ulnar measurement found; abstract-only input on the gap list);
#   brachial: BRACHIAL_VEIN's pooled mean (below), the same as the first vein's size at the measured site.
# A diameter measured at one site is held constant along the vein (judgement).
#
# Brachial venae comitantes (vessels round 3, reports/vessels-round3.md section 1). Research beats the atlas: the
# atlas's single medial brachial vein is 5.35 mm (median of stations) against every measurement of one brachial
# vein. The two full-text measurements, with their subjects:
#   shima1992 (full; Table 4 read from the page image): 52 cadavers (43 M 9 F, 19-95 y, mean 62.3 y), embalmed
#     (10 % formalin through the femoral artery, then 70 % alcohol); 31 bodies, 59 sides measured. Each vein was
#     opened, a 2-3 mm ring cut, its inner circumference measured under a stereo microscope and the lumen
#     diameter taken as circumference / pi. Brachial vena comitans 5 cm above the epicondylar line (site A'):
#     2.7 +/- 0.8 mm right, 2.7 +/- 0.7 mm left; on the epicondylar line (C'): 2.6 +/- 0.9 and 2.5 +/- 0.9 mm;
#     1 cm above the radial-ulnar division (H): 2.5 +/- 0.9 and 2.5 +/- 0.8 mm (the value vessels round 2 quoted).
#     The sides' split of the 59 is not printed, so the two sides' SDs are pooled with equal weight (0.75 mm).
#   decastrosantos2019 (full): 10 living haemodialysis patients (6 M 4 F, 8-74 y, mean 37.5 y), preoperative
#     colour duplex mapping; posture, tourniquet and level not reported; 3.5 +/- 0.77 mm (Table 2, where the row
#     is labelled "recipient vein"). Patients chosen for brachial vein transposition, so possibly the larger veins.
# The default is the subject-weighted mean of the measured distribution, 2.82 mm (pooled SD with the
# between-study spread 0.80 mm) (derived), set at shima1992's site A' (5 cm above the epicondylar line, measured
# here along z: the atlas arm hangs extended). The healthy volunteers' median 2.8 mm (kadiwar2021, preprint
# abstract, n = 63) agrees; it is a cross-check, not an input. A cadaver circumference over pi is the round
# lumen at the vein's own perimeter, which a living vein at its supine pressure also fills (it is round above
# a transmural pressure of a few mmHg; the tube law of reports/vessels-round3.md section 2), so the two kinds of
# measurement are pooled as one quantity: the lumen of the round vein (judgement). The atlas vein is scaled
# by one factor, so it keeps its own widening toward the axilla (judgement; only shima1992's three distal
# sites are measured, and they widen proximally too).
BRACHIAL_VEIN = {
    "studies": (
        {"source": "shima1992", "mean_mm": 2.7, "sd_mm": math.sqrt(0.5 * (0.8 ** 2 + 0.7 ** 2)), "n": 59},
        {"source": "decastrosantos2019", "mean_mm": 3.5, "sd_mm": 0.77, "n": 10},
    ),
    "site_above_epicondyles_mm": 50.0,
    "cross_check": {"source": "shima1992", "site": "on the epicondylar line (C')", "mean_mm": 2.55,
                    "sd_mm": 0.9},
}


def pooled(studies):
    """The subject-weighted mean and SD of several studies' means and SDs (the SD includes the spread between
    their means)."""
    n = sum(st["n"] for st in studies)
    mean = sum(st["n"] * st["mean_mm"] for st in studies) / n
    ss = sum((st["n"] - 1) * st["sd_mm"] ** 2 + st["n"] * (st["mean_mm"] - mean) ** 2 for st in studies)
    return mean, math.sqrt(ss / (n - 1)), n


BRACHIAL_VEIN_MM, BRACHIAL_VEIN_SD_MM, BRACHIAL_VEIN_N = pooled(BRACHIAL_VEIN["studies"])
VENA_GAP_MM = 0.1
VENA_BLEND_MM = 25.0       # length over which a moved vein returns to the atlas course at a junction (judgement)
VENA_SMOOTH_MM = 10.0      # moving-average window of the displacement along a moved vein (judgement)
LECLERC_AREAS = {"lateral": (1.43, 1.29, 1.25), "medial": (1.58, 1.35, 1.32)}   # mm2 at 2, 4 and 6 cm


def circle_d(area):
    return 2.0 * math.sqrt(area / math.pi)


# Centre depth behind the radial artery's centre (mm), leclerc2026 at 2 cm: near-wall depth plus radius, lateral
# 4.24, medial 3.76, artery 3.36 mm deep, artery area 4.23 mm2 (computed here).
LECLERC_DEPTH = {
    side: (near + 0.5 * circle_d(LECLERC_AREAS[side][0])) - (3.36 + 0.5 * circle_d(4.23))
    for side, near in (("lateral", 4.24), ("medial", 3.76))
}
VENAE = (
    {"artery": "FJ2271", "vein": "FJ2341", "name": "brachial",
     "second_diameter_mm": {"medial": BRACHIAL_VEIN_MM, "lateral": BRACHIAL_VEIN_MM},
     "second_sources": ["shima1992", "decastrosantos2019"], "depth_mm": None,
     "first_size": BRACHIAL_VEIN},
    {"artery": "FJ2294", "vein": "FJ2296", "name": "radial",
     "second_diameter_mm": {s: circle_d(sum(a) / 3.0) for s, a in LECLERC_AREAS.items()},
     "second_sources": ["leclerc2026"], "depth_mm": LECLERC_DEPTH},
    {"artery": "FJ2310", "vein": "FJ2312", "name": "ulnar",
     "second_diameter_mm": {"medial": 1.0, "lateral": 1.0},
     "second_sources": ["yamakawa2023"], "depth_mm": None},
)
STATION_MM = 5.0      # spacing of the cross-section stations along a centreline
BAND_MM = 2.0         # width of the equal-distance rings used to find the centreline
JOIN_MM = 3.0         # a centreline end this close to another vessel's tube is counted as joining it
DIGITS = 4            # decimals written for each coordinate


# ------------------------------------------------------------------ small vector helpers
def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def add(a, b):
    return (a[0] + b[0], a[1] + b[1], a[2] + b[2])


def mul(a, s):
    return (a[0] * s, a[1] * s, a[2] * s)


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def norm(a):
    return math.sqrt(dot(a, a))


def unit(a):
    n = norm(a)
    return mul(a, 1.0 / n) if n > 0 else (0.0, 0.0, 0.0)


def sha256(data):
    return hashlib.sha256(data).hexdigest()


# ------------------------------------------------------------------ reading
def input_dir(argv):
    if "--input" in argv:
        return pathlib.Path(argv[argv.index("--input") + 1])
    local = pathlib.Path(os.environ["KENOMA_LOCAL"]) if os.environ.get("KENOMA_LOCAL") else ROOT / "local"
    return local / "research-data" / "bp3d-vessels"


def read_obj(text):
    vertices, faces, header = [], [], {}
    for line in text.splitlines():
        if line.startswith("v "):
            vertices.append(tuple(float(x) for x in line.split()[1:4]))
        elif line.startswith("f "):
            faces.append(tuple(int(t.split("/")[0]) - 1 for t in line.split()[1:]))
        elif line.startswith("# ") and " : " in line:
            key, _, value = line[2:].partition(" : ")
            header[key.strip()] = value.strip()
        elif line.startswith("# Volume(cm3):"):
            header["Volume(cm3)"] = line.split(":", 1)[1].strip()
    return vertices, faces, header


# ------------------------------------------------------------------ topology repair
def weld(vertices, faces):
    """Merges vertices at the same position; drops faces that collapse or repeat. Returns the welded mesh and
    the counts of merged vertices, collapsed faces and repeated faces."""
    index, remap = {}, []
    for v in vertices:
        remap.append(index.setdefault(v, len(index)))
    welded = list(index)
    kept, seen, collapsed, repeated = [], set(), 0, 0
    for f in faces:
        f = tuple(remap[i] for i in f)
        if len(set(f)) != 3:
            collapsed += 1
            continue
        key = tuple(sorted(f))
        if key in seen:
            repeated += 1
            continue
        seen.add(key)
        kept.append(f)
    return welded, kept, len(vertices) - len(welded), collapsed, repeated


def pieces(n_vertices, faces):
    """Face lists of the connected pieces (sharing a vertex), largest first; ties keep first-face order."""
    parent = list(range(n_vertices))

    def root(i):
        while parent[i] != i:
            parent[i] = parent[parent[i]]
            i = parent[i]
        return i

    for f in faces:
        r = [root(i) for i in f]
        low = min(r)
        for x in r:
            parent[x] = low
    groups = {}
    for f in faces:
        groups.setdefault(root(f[0]), []).append(f)
    return sorted(groups.values(), key=lambda g: -len(g))


def area_of(vertices, faces):
    return sum(0.5 * norm(cross(sub(vertices[b], vertices[a]), sub(vertices[c], vertices[a]))) for a, b, c in faces)


def signed_volume(vertices, faces):
    return sum(dot(vertices[a], cross(vertices[b], vertices[c])) for a, b, c in faces) / 6.0


def edge_faces(faces):
    out = {}
    for fi, f in enumerate(faces):
        for k in range(3):
            a, b = f[k], f[(k + 1) % 3]
            out.setdefault((min(a, b), max(a, b)), []).append(fi)
    return out


def check_closed(vertices, faces):
    """Raises unless the surface is one closed, oriented 2-manifold of genus 0 with positive volume."""
    directed = {}
    for f in faces:
        for k in range(3):
            e = (f[k], f[(k + 1) % 3])
            directed[e] = directed.get(e, 0) + 1
    for (a, b), c in directed.items():
        if c != 1 or directed.get((b, a)) != 1:
            raise ValueError(f"edge {a}-{b} is not shared by exactly two oppositely oriented faces")
    fan = {}
    for f in faces:
        for k in range(3):
            fan.setdefault(f[k], {})[f[(k + 1) % 3]] = f[(k + 2) % 3]
    for v, ring in fan.items():
        start = next(iter(ring))
        x, steps = ring[start], 1
        while x != start:
            x = ring[x]
            steps += 1
        if steps != len(ring):
            raise ValueError(f"vertex {v} is not a single fan (non-manifold vertex)")
    used = {i for f in faces for i in f}
    euler = len(used) - len(directed) // 2 + len(faces)
    if euler != 2:
        raise ValueError(f"Euler characteristic {euler}, not 2")
    if len(pieces(len(vertices), faces)) != 1:
        raise ValueError("more than one piece")
    if signed_volume(vertices, faces) <= 0:
        raise ValueError("enclosed volume is not positive")
    return euler


def tri_crossings(vertices, faces):
    """Number of pairs of faces sharing no vertex in which an edge of one passes through the other."""
    def seg_tri(p, q, a, b, c):
        e1, e2 = sub(b, a), sub(c, a)
        d = sub(q, p)
        h = cross(d, e2)
        det = dot(e1, h)
        if abs(det) < 1e-14:
            return False
        s = sub(p, a)
        u = dot(s, h) / det
        if u < 0 or u > 1:
            return False
        qv = cross(s, e1)
        v = dot(d, qv) / det
        if v < 0 or u + v > 1:
            return False
        t = dot(e2, qv) / det
        return 0 < t < 1

    boxes = []
    for f in faces:
        P = [vertices[i] for i in f]
        boxes.append(([min(p[k] for p in P) for k in range(3)], [max(p[k] for p in P) for k in range(3)]))
    cell = 2.0
    grid = {}
    for fi, (lo, hi) in enumerate(boxes):
        r = [range(int(math.floor(lo[k] / cell)), int(math.floor(hi[k] / cell)) + 1) for k in range(3)]
        for i in r[0]:
            for j in r[1]:
                for k in r[2]:
                    grid.setdefault((i, j, k), []).append(fi)
    tested, count = set(), 0
    for members in grid.values():
        for x in range(len(members)):
            for y in range(x + 1, len(members)):
                fi, gj = members[x], members[y]
                key = (fi, gj) if fi < gj else (gj, fi)
                if key in tested:
                    continue
                tested.add(key)
                f, g = faces[fi], faces[gj]
                if set(f) & set(g):
                    continue
                (alo, ahi), (blo, bhi) = boxes[fi], boxes[gj]
                if any(ahi[k] < blo[k] or bhi[k] < alo[k] for k in range(3)):
                    continue
                A = [vertices[i] for i in f]
                B = [vertices[i] for i in g]
                if any(seg_tri(A[k], A[(k + 1) % 3], *B) for k in range(3)) or any(
                        seg_tri(B[k], B[(k + 1) % 3], *A) for k in range(3)):
                    count += 1
    return count


# ------------------------------------------------------------------ centreline and cross-sections
def dijkstra(adj, source):
    dist = [math.inf] * len(adj)
    dist[source] = 0.0
    heap = [(0.0, source)]
    while heap:
        d, v = heapq.heappop(heap)
        if d > dist[v]:
            continue
        for w, l in adj[v]:
            nd = d + l
            if nd < dist[w]:
                dist[w] = nd
                heapq.heappush(heap, (nd, w))
    return dist


def centreline(vertices, faces):
    """A smoothed centreline polyline (points every ~1 mm) found from rings of equal surface distance from one
    end, and the number of rings that split into more than one loop (a sign of a branch)."""
    adj = [[] for _ in vertices]
    for (a, b) in edge_faces(faces):
        l = norm(sub(vertices[a], vertices[b]))
        adj[a].append((b, l))
        adj[b].append((a, l))
    used = sorted({i for f in faces for i in f})
    d0 = dijkstra(adj, used[0])
    end_a = max(used, key=lambda i: (d0[i], -i))
    da = dijkstra(adj, end_a)
    # vertex areas (a third of each face round it) weight the ring centroids
    va = [0.0] * len(vertices)
    for a, b, c in faces:
        s = 0.5 * norm(cross(sub(vertices[b], vertices[a]), sub(vertices[c], vertices[a]))) / 3.0
        va[a] += s
        va[b] += s
        va[c] += s
    bands = {}
    for i in used:
        bands.setdefault(int(da[i] // BAND_MM), []).append(i)
    pts, split = [], 0
    for k in sorted(bands):
        members = bands[k]
        w = sum(va[i] for i in members)
        if w <= 0:
            continue
        pts.append(mul(
            (sum(vertices[i][0] * va[i] for i in members), sum(vertices[i][1] * va[i] for i in members),
             sum(vertices[i][2] * va[i] for i in members)), 1.0 / w))
        inband = set(members)
        parent = {i: i for i in members}

        def root(i):
            while parent[i] != i:
                parent[i] = parent[parent[i]]
                i = parent[i]
            return i

        for i in members:
            for j, _ in adj[i]:
                if j in inband:
                    parent[root(i)] = root(j)
        groups = {}
        for i in members:
            groups[root(i)] = groups.get(root(i), 0.0) + va[i]
        big = [g for g in groups.values() if g > 0.1 * w]
        if len(big) > 1:
            split += 1
    # moving-average smoothing (window 5), ends kept, then resample every 1 mm
    sm = []
    for i in range(len(pts)):
        lo, hi = max(0, i - 2), min(len(pts), i + 3)
        if i in (0, len(pts) - 1):
            sm.append(pts[i])
            continue
        n = hi - lo
        sm.append(mul((sum(p[0] for p in pts[lo:hi]), sum(p[1] for p in pts[lo:hi]), sum(p[2] for p in pts[lo:hi])),
                      1.0 / n))
    return resample(sm, 1.0), split


def polyline_length(pts):
    return sum(norm(sub(pts[i + 1], pts[i])) for i in range(len(pts) - 1))


def resample(pts, step):
    out, carry = [pts[0]], 0.0
    for i in range(len(pts) - 1):
        a, b = pts[i], pts[i + 1]
        seg = norm(sub(b, a))
        t = step - carry
        while t <= seg:
            out.append(add(a, mul(sub(b, a), t / seg)))
            t += step
        carry = seg - (t - step)
    if norm(sub(out[-1], pts[-1])) > 1e-9:
        out.append(pts[-1])
    return out


def at_arclength(pts, s):
    """Point and unit tangent at arc length s along a polyline."""
    acc = 0.0
    for i in range(len(pts) - 1):
        seg = norm(sub(pts[i + 1], pts[i]))
        if acc + seg >= s or i == len(pts) - 2:
            t = min(1.0, max(0.0, (s - acc) / seg)) if seg > 0 else 0.0
            lo, hi = max(0, i - 2), min(len(pts) - 1, i + 3)
            return add(pts[i], mul(sub(pts[i + 1], pts[i]), t)), unit(sub(pts[hi], pts[lo]))
        acc += seg
    return pts[-1], unit(sub(pts[-1], pts[-2]))


def section_area(vertices, faces, p, n):
    """Area of the cut of the surface by the plane through p with normal n, taking the loop nearest p."""
    sd = [dot(sub(v, p), n) for v in vertices]
    segs = []
    for f in faces:
        cuts = []
        for k in range(3):
            a, b = f[k], f[(k + 1) % 3]
            if (sd[a] >= 0) != (sd[b] >= 0):
                t = sd[a] / (sd[a] - sd[b])
                cuts.append(((min(a, b), max(a, b)), add(vertices[a], mul(sub(vertices[b], vertices[a]), t))))
        if len(cuts) == 2:
            segs.append(cuts)
    if not segs:
        return None
    link = {}
    for s in segs:
        (ka, pa), (kb, pb) = s
        link.setdefault(ka, []).append((kb, pa, pb))
        link.setdefault(kb, []).append((ka, pb, pa))
    u = unit(cross(n, (1.0, 0.0, 0.0) if abs(n[0]) < 0.9 else (0.0, 1.0, 0.0)))
    w = cross(n, u)
    seen, best = set(), None
    for start in link:
        if start in seen:
            continue
        loop, key, prev = [], start, None
        while key not in seen:
            seen.add(key)
            options = [o for o in link[key] if o[0] != prev] or link[key]
            nk, pk, _ = options[0]
            loop.append(pk)
            prev, key = key, nk
        if len(loop) < 3:
            continue
        q = [(dot(sub(x, p), u), dot(sub(x, p), w)) for x in loop]
        area = 0.5 * abs(sum(q[i][0] * q[(i + 1) % len(q)][1] - q[(i + 1) % len(q)][0] * q[i][1]
                             for i in range(len(q))))
        cx = sum(x[0] for x in q) / len(q)
        cy = sum(x[1] for x in q) / len(q)
        dist = math.hypot(cx, cy)
        if best is None or dist < best[0]:
            best = (dist, area)
    return best[1] if best else None


def profile(vertices, faces, line):
    """Cross-section stations every STATION_MM along the centreline, skipping one diameter-ish (4 mm) at each
    end where a cut would meet the cap: (arc length, point, equivalent diameter sqrt(4A/pi))."""
    length = polyline_length(line)
    out, s = [], 4.0
    while s <= length - 4.0:
        p, t = at_arclength(line, s)
        a = section_area(vertices, faces, p, t)
        if a:
            out.append((s, p, 2.0 * math.sqrt(a / math.pi)))
        s += STATION_MM
    return out


def nearest_on_polyline(line, x):
    best = (math.inf, line[0], 0.0)
    acc = 0.0
    for i in range(len(line) - 1):
        a, b = line[i], line[i + 1]
        ab = sub(b, a)
        l2 = dot(ab, ab)
        t = 0.0 if l2 == 0 else min(1.0, max(0.0, dot(sub(x, a), ab) / l2))
        q = add(a, mul(ab, t))
        d = norm(sub(x, q))
        if d < best[0]:
            best = (d, q, acc + t * math.sqrt(l2))
        acc += math.sqrt(l2)
    return best


# ------------------------------------------------------------------ the size correction
def rescale_cephalic(vertices, faces, line):
    """Scales the surface toward its centreline (each vertex toward its nearest centreline point) by the one
    factor that makes the median cross-section the target circle. Returns new vertices, a description and the
    numbers. The atlas's taper along the vein and its course are kept."""
    prof = profile(vertices, faces, line)
    ds = sorted(d for _, _, d in prof)
    median = ds[len(ds) // 2] if len(ds) % 2 else 0.5 * (ds[len(ds) // 2 - 1] + ds[len(ds) // 2])
    target = CEPHALIC["target_diameter_mm"]
    k = target / median
    out = []
    for v in vertices:
        _, q, _ = nearest_on_polyline(line, v)
        out.append(add(q, mul(sub(v, q), k)))
    desc = (f"scaled toward its centreline by {k:.3f}: median cross-section diameter {median:.2f} mm (largest "
            f"{ds[-1]:.2f} mm) to {target:.2f} mm, the circle of the measured 5.5 mm2 (cappelletti2022; mukai2020 "
            "2.7 +/- 1.4 mm at the elbow); taper and course kept")
    return out, desc, {"scale": k, "median_before_mm": median, "largest_before_mm": ds[-1], "target_mm": target}


# ------------------------------------------------------------------ vessels round 2: geometry operations
def arclengths(line):
    out, acc = [0.0], 0.0
    for i in range(len(line) - 1):
        acc += norm(sub(line[i + 1], line[i]))
        out.append(acc)
    return out


def radius_at(prof, s):
    """Half the diameter of the station nearest arc length s."""
    return 0.5 * min(prof, key=lambda t: abs(t[0] - s))[2]


def smoothstep(x):
    x = min(1.0, max(0.0, x))
    return x * x * (3.0 - 2.0 * x)


def scale_toward(vertices, line, k_of_s):
    """Moves each vertex toward its nearest centreline point q (at arc length s) to q + k(s) (v - q)."""
    out = []
    for v in vertices:
        _, q, s = nearest_on_polyline(line, v)
        out.append(add(q, mul(sub(v, q), k_of_s(s))))
    return out


def mean_diameter_near_z(vertices, faces, z, half=5.0):
    line, _ = centreline(vertices, faces)
    ds = [d for _, p, d in profile(vertices, faces, line) if abs(p[2] - z) <= half]
    return sum(ds) / len(ds)


def wrist_taper(fid, vertices, faces, line, site_z):
    """Opens an artery toward the wrist: scale 1 at the origin (the centreline's upper end), rising linearly in arc
    length to k_end at the wrist end; k_end is iterated until the mean station diameter within 5 mm of the site
    height is the measured outer diameter. Returns the new vertices, a description and the numbers."""
    spec = WRIST_TAPER[fid]
    target = spec["lumen_mm"] + 2 * ARTERY_WALL_MM
    length = polyline_length(line)
    wrist_first = line[0][2] < line[-1][2]
    before = mean_diameter_near_z(vertices, faces, site_z)

    def k_of(k_end):
        return lambda s: k_end + (1.0 - k_end) * ((s if wrist_first else length - s) / length)

    # k(site) = k_end + (1 - k_end) u, u the site's share of the length from the wrist end; each pass corrects the
    # site's scale by the ratio still missing (the cut diameter is nearly proportional to it)
    u = site_fraction(line, site_z, wrist_first)
    k_end, out, got, k_site = 1.0, vertices, before, 1.0
    for _ in range(6):
        if abs(got - target) < 0.002:
            break
        k_site *= target / got
        k_end = (k_site - u) / (1.0 - u)
        out = scale_toward(vertices, line, k_of(k_end))
        got = mean_diameter_near_z(out, faces, site_z)
    desc = (f"opened toward the wrist: scaled toward its centreline by 1.000 at the origin rising linearly to "
            f"{k_end:.3f} at the wrist end, so that 2 cm above the styloids the outer diameter is {target:.2f} mm "
            f"(lumen {spec['lumen_mm']} +/- {spec['sd_mm']} mm, {spec['source']}, + 2 x {ARTERY_WALL_MM} mm wall, "
            f"laurent1994); it was {before:.2f} mm")
    return out, desc, {"scale_at_origin": 1.0, "scale_at_wrist_end": k_end, "site_before_mm": before,
                       "site_after_mm": got, "target_outer_mm": target, "sources": [spec["source"], "laurent1994"]}


def site_fraction(line, site_z, wrist_first):
    """The share of the centreline's length from its wrist end to the point nearest the height site_z."""
    s_all = arclengths(line)
    i = min(range(len(line)), key=lambda j: abs(line[j][2] - site_z))
    length = s_all[-1]
    return (s_all[i] if wrist_first else length - s_all[i]) / length


def cut_and_cap(vertices, faces, line, s_cut, margin=8.0):
    """Keeps the part of a closed tube before arc length s_cut along its centreline, cut by the plane perpendicular
    to the centreline there, and closes the cut with a fan round the cut's centroid. A vertex more than `margin`
    (along the centreline) from the cut is classed by its centreline position, nearer ones by the plane, so a tube
    that curves back is not cut twice. Returns vertices and faces, unused vertices dropped."""
    for nudge in range(40):
        p, t = at_arclength(line, s_cut + 0.05 * nudge)
        sd = [dot(sub(v, p), t) for v in vertices]
        near = [abs(nearest_on_polyline(line, v)[2] - s_cut) <= margin for v in vertices]
        if min(abs(sd[i]) for i in range(len(vertices)) if near[i]) > 0.02:
            break
    keep = []
    for i, v in enumerate(vertices):
        s = nearest_on_polyline(line, v)[2]
        keep.append(sd[i] < 0 if near[i] else s < s_cut)
    out_v = list(vertices)
    made = {}

    def cut_point(a, b):
        key = (min(a, b), max(a, b))
        if key not in made:
            if (sd[a] < 0) == (sd[b] < 0):
                raise ValueError("cut: an edge changes side away from the cutting plane")
            u = sd[a] / (sd[a] - sd[b])
            out_v.append(add(vertices[a], mul(sub(vertices[b], vertices[a]), u)))
            made[key] = len(out_v) - 1
        return made[key]

    out_f = []
    for f in faces:
        n = sum(keep[i] for i in f)
        if n == 3:
            out_f.append(f)
            continue
        if n == 0:
            continue
        for r in range(3):
            a, b, c = f[r], f[(r + 1) % 3], f[(r + 2) % 3]
            if n == 1 and keep[a]:
                out_f.append((a, cut_point(a, b), cut_point(a, c)))
                break
            if n == 2 and not keep[c]:
                bc, ca = cut_point(b, c), cut_point(a, c)
                out_f += [(a, b, bc), (a, bc, ca)]
                break
    directed = {(f[k], f[(k + 1) % 3]) for f in out_f for k in range(3)}
    rim = sorted(e for e in directed if (e[1], e[0]) not in directed)
    ring = sorted({a for a, _ in rim})
    centre = mul(tuple(sum(out_v[i][k] for i in ring) for k in range(3)), 1.0 / len(ring))
    out_v.append(centre)
    ci = len(out_v) - 1
    out_f += [(b, a, ci) for a, b in rim]
    used = sorted({i for f in out_f for i in f})
    index = {old: new for new, old in enumerate(used)}
    return [out_v[i] for i in used], [tuple(index[i] for i in f) for f in out_f]


def shorten_deep_brachial(vertices, faces, line, brachial):
    """Thins the deep brachial artery to the measured outer diameter over its first 10 mm and cuts it at the
    measured length from where its centreline leaves the brachial artery's tube."""
    spec = DEEP_BRACHIAL
    target = spec["lumen_mm"] + 2 * ARTERY_WALL_MM
    if tube_gap(brachial, line[-1]) < tube_gap(brachial, line[0]):
        line = line[::-1]              # origin first
    s_all = arclengths(line)
    exit_s = next(s_all[i] for i in range(len(line)) if tube_gap(brachial, line[i]) >= 0.0)
    prof = profile(vertices, faces, line)
    first = [d for s, _, d in prof if s - prof[0][0] <= 10.0]
    before_d = sum(first) / len(first)
    before_len = s_all[-1] - exit_s
    k = target / before_d
    s_cut, got_len = exit_s + spec["length_mm"], None
    for _ in range(3):
        v2, f2 = cut_and_cap(vertices, faces, line, s_cut)
        v2 = scale_toward(v2, line, lambda s: k)
        l2, _ = centreline(v2, f2)
        if tube_gap(brachial, l2[-1]) < tube_gap(brachial, l2[0]):
            l2 = l2[::-1]
        s2 = arclengths(l2)
        e2 = next(s2[i] for i in range(len(l2)) if tube_gap(brachial, l2[i]) >= 0.0)
        got_len = s2[-1] - e2
        if abs(got_len - spec["length_mm"]) < 0.2:
            break
        s_cut += spec["length_mm"] - got_len
    desc = (f"thinned and shortened: scaled toward its centreline by {k:.3f} (first 10 mm {before_d:.2f} mm to the "
            f"measured outer {target:.2f} mm: lumen {spec['lumen_mm']} +/- {spec['sd_mm']} mm, vandepol2016, + 2 x "
            f"{ARTERY_WALL_MM} mm wall) and cut perpendicular to its centreline {spec['length_mm']} mm from where it "
            f"leaves the brachial artery (median length, przybycien2025, abstract), then capped; it ran "
            f"{before_len:.1f} mm, on past the division into the middle and radial collateral arteries")
    return v2, f2, desc, {"scale": k, "first_10mm_before_mm": before_d, "target_outer_mm": target,
                          "length_before_mm": before_len, "length_after_mm": got_len,
                          "target_length_mm": spec["length_mm"], "sources": spec["sources"] + ["laurent1994"]}


def artery_frame(line, s):
    """Point, tangent, medial and posterior unit vectors at arc length s of an arm artery. Medial is toward the
    body's midline (+x for the right arm, x toward the subject's left), posterior is +y; both are made
    perpendicular to the tangent."""
    p, t = at_arclength(line, s)
    m = unit(sub((1.0, 0.0, 0.0), mul(t, t[0])))
    d = unit(cross(t, m))
    if d[1] < 0:
        d = mul(d, -1.0)
    return p, t, m, d


def side_of(vline, art_line):
    """+1 if the vein lies mostly medial of the artery, -1 if lateral."""
    acc = 0.0
    for c in vline:
        _, a, s = nearest_on_polyline(art_line, c)
        _, _, m, _ = artery_frame(art_line, s)
        acc += dot(sub(c, a), m)
    return 1.0 if acc >= 0 else -1.0


def moving_average(vals, half):
    """Moving average of a list of points (tuples) or numbers, the window shrinking at the ends so the ends stay."""
    out = []
    n = len(vals)
    for i in range(n):
        h = min(half, i, n - 1 - i)
        win = vals[i - h:i + h + 1]
        if isinstance(vals[0], tuple):
            out.append(mul(tuple(sum(w[k] for w in win) for k in range(3)), 1.0 / len(win)))
        else:
            out.append(sum(win) / len(win))
    return out


def resample_with(pts, vals, step):
    """Resamples a polyline every `step` mm, interpolating a value carried by each point."""
    s_all = arclengths(pts)
    total = s_all[-1]
    count = max(2, int(round(total / step)) + 1)
    out_p, out_v, j = [], [], 0
    for k in range(count):
        s = total * k / (count - 1)
        while j < len(pts) - 2 and s_all[j + 1] < s:
            j += 1
        seg = s_all[j + 1] - s_all[j]
        u = 0.0 if seg == 0 else min(1.0, max(0.0, (s - s_all[j]) / seg))
        out_p.append(add(pts[j], mul(sub(pts[j + 1], pts[j]), u)))
        out_v.append(vals[j] + (vals[j + 1] - vals[j]) * u)
    return out_p, out_v


def vein_anchors(vline, vprof, joined_by):
    """Arc lengths along a vein's centreline that must stay where the atlas has them: its own ends that join
    another vein, and the points where another vein's end joins it."""
    s_all = arclengths(vline)
    anchors = []
    for end, s in ((vline[0], 0.0), (vline[-1], s_all[-1])):
        if any(tube_gap(g, end) <= JOIN_MM for g in joined_by):
            anchors.append(s)
    for g in joined_by:
        for end in (g[2][0], g[2][-1]):
            d, _, s = nearest_on_polyline(vline, end)
            if d - radius_at(vprof, s) <= JOIN_MM:
                anchors.append(s)
    return sorted(set(round(a, 6) for a in anchors)), s_all


def artery_params(vline, aline):
    """The artery arc length beside each vein centreline point: the nearest point's, made monotone along the vein
    (a vein that strays from its artery would otherwise map back and forth) and smoothed."""
    raw = [nearest_on_polyline(aline, c)[2] for c in vline]
    rising = raw[-1] >= raw[0]
    mono, best = [], raw[0]
    for x in raw:
        best = max(best, x) if rising else min(best, x)
        mono.append(best)
    return moving_average(mono, int(round(0.5 * VENA_SMOOTH_MM)))


def beside(aline, aprof, sa, side, r_own, depth):
    """The point beside the artery at its arc length sa: on side `side` (+1 medial) at centre distance r_artery +
    r_own + VENA_GAP_MM and `depth` mm behind the artery's centre."""
    a, _, m, dpost = artery_frame(aline, sa)
    dist = radius_at(aprof, sa) + r_own + VENA_GAP_MM
    return add(add(a, mul(m, side * dist)), mul(dpost, depth))


def keep_off(artery, pts, radii, skip):
    """Pushes each path point (but those with skip[i]) straight away from the artery's centreline until the tube
    of radius radii[i] round it clears the artery's tube by VENA_GAP_MM: smoothing a path that follows a curved
    artery cuts the inside of the curve."""
    _, _, aline, aprof = artery
    out = []
    for p, r, sk in zip(pts, radii, skip):
        d, q, sa = nearest_on_polyline(aline, p)
        need = radius_at(aprof, sa) + r + VENA_GAP_MM
        out.append(p if sk or d >= need or d == 0 else add(q, mul(sub(p, q), need / d)))
    return out


def relocate_vein(vline, vprof, artery, side, depth, joined_by):
    """The new course of an atlas vena comitans: beside its artery (`beside`), fading back to the atlas course
    within VENA_BLEND_MM of each junction (anchor), smoothed; with the atlas vein's own station radius carried
    along. Returns the path, the radii and numbers."""
    _, _, aline, aprof = artery
    anchors, s_all = vein_anchors(vline, vprof, joined_by)
    sas = artery_params(vline, aline)
    pts, radii, ws = [], [], []
    for c, s, sa in zip(vline, s_all, sas):
        r = radius_at(vprof, s)
        w = min([smoothstep(abs(s - x) / VENA_BLEND_MM) for x in anchors] or [1.0])
        p = add(c, mul(sub(beside(aline, aprof, sa, side, r, depth), c), w))
        pts.append(p)
        radii.append(r)
        ws.append(w)
    pts = moving_average(pts, int(round(0.5 * VENA_SMOOTH_MM)))
    pts = keep_off(artery, pts, radii, [w < 1.0 for w in ws])
    moves = [norm(sub(p, c)) for p, c in zip(pts, vline)]
    path, radii = resample_with(pts, radii, 1.0)
    return path, radii, {"largest_move_mm": max(moves), "median_move_mm": sorted(moves)[len(moves) // 2],
                         "anchors_s_mm": [round(a, 1) for a in anchors], "side": "medial" if side > 0 else "lateral",
                         "centre_depth_behind_artery_mm": depth, "gap_mm": VENA_GAP_MM}


def sweep_tube(path, radii, around=16):
    """A closed tube along a polyline (parallel-transport frames) with radius radii[i] at point i, its ends closed
    by fans."""
    n = len(path)
    tang = [unit(sub(path[min(n - 1, i + 1)], path[max(0, i - 1)])) for i in range(n)]
    u = unit(cross(tang[0], (1.0, 0.0, 0.0) if abs(tang[0][0]) < 0.9 else (0.0, 1.0, 0.0)))
    # the polygon's corners sit a little outside the circle so that its area is the circle's
    grow = math.sqrt(2.0 * math.pi / (around * math.sin(2.0 * math.pi / around)))
    radii = [r * grow for r in radii]
    verts, faces = [], []
    for i in range(n):
        t = tang[i]
        u = unit(sub(u, mul(t, dot(u, t))))
        w = cross(t, u)
        for k in range(around):
            a = 2.0 * math.pi * k / around
            verts.append(add(path[i], add(mul(u, radii[i] * math.cos(a)), mul(w, radii[i] * math.sin(a)))))
    for i in range(n - 1):
        for k in range(around):
            a, b = i * around + k, i * around + (k + 1) % around
            c, d = a + around, b + around
            faces += [(a, b, d), (a, d, c)]
    directed = {(f[k], f[(k + 1) % 3]) for f in faces for k in range(3)}
    rim = sorted(e for e in directed if (e[1], e[0]) not in directed)
    for ring in (range(0, around), range((n - 1) * around, n * around)):
        ring = set(ring)
        centre = mul(tuple(sum(verts[i][k] for i in ring) for k in range(3)), 1.0 / around)
        verts.append(centre)
        ci = len(verts) - 1
        faces += [(b, a, ci) for a, b in rim if a in ring]
    if signed_volume(verts, faces) < 0:
        faces = [(a, c, b) for a, b, c in faces]
    return verts, faces


def second_vena(artery, first_line, side, diameter, depth, both_ends):
    """The path of the second vena comitans: `beside` the artery on side `side`, over the stretch of the artery the
    first vein accompanies; over the last VENA_BLEND_MM toward the first vein's upper end (and its lower end too
    when `both_ends`) it turns round the front of the artery (keeping at least its distance) and runs into the
    first vein, its junction (judgement: the pair unite near the elbow and the axilla, santos2011). Smoothed."""
    _, _, aline, aprof = artery
    low = min((first_line[0], first_line[-1]), key=lambda p: p[2])
    high = max((first_line[0], first_line[-1]), key=lambda p: p[2])
    s_lo, s_hi = sorted((nearest_on_polyline(aline, low)[2], nearest_on_polyline(aline, high)[2]))
    joins = [s_lo, s_hi] if both_ends else [s_hi if aline[-1][2] > aline[0][2] else s_lo]
    pts, ws = [], []
    steps = int(math.floor(s_hi - s_lo))
    for k in range(steps + 1):
        s = s_lo + (s_hi - s_lo) * k / steps
        a, _, m, dpost = artery_frame(aline, s)
        dist = radius_at(aprof, s) + 0.5 * diameter + VENA_GAP_MM
        own = (side * dist, depth)          # offset in the (medial, posterior) plane
        w = max(smoothstep(1.0 - abs(s - x) / VENA_BLEND_MM) for x in joins)
        if w > 0:
            _, q, _ = nearest_on_polyline(first_line, a)
            o = sub(q, a)
            theirs = (dot(o, m), dot(o, dpost))
            r0, r1 = math.hypot(*own), math.hypot(*theirs)
            t0, t1 = math.atan2(own[1], own[0]), math.atan2(theirs[1], theirs[0])
            dt = (t1 - t0 + math.pi) % (2 * math.pi) - math.pi
            if abs(abs(dt) - math.pi) < 0.5:       # opposite sides: go round the front (negative posterior)
                dt = abs(dt) if own[0] < 0 else -abs(dt)
            r = max(dist, r0 + (r1 - r0) * w)
            th = t0 + dt * w
            own = (r * math.cos(th), r * math.sin(th))
        pts.append(add(a, add(mul(m, own[0]), mul(dpost, own[1]))))
        ws.append(w)
    pts = moving_average(pts, int(round(0.5 * VENA_SMOOTH_MM)))
    pts = keep_off(artery, pts, [0.5 * diameter] * len(pts), [w > 0.0 for w in ws])
    return pts, {"s_on_artery_mm": [round(s_lo, 1), round(s_hi, 1)], "joins_at_s_mm": [round(x, 1) for x in joins]}


# ------------------------------------------------------------------ one vessel
def fmt(x):
    s = f"{x:.{DIGITS}f}"
    return "0.0000" if s == "-0.0000" else s


def prepare(fid, slug, kind, data):
    """Reads and welds one atlas surface and requires it closed; returns its stage record."""
    text = data.decode("utf-8", errors="replace")
    V0, F0, header = read_obj(text)
    steps = []
    src_pieces = len(pieces(len(V0), F0))
    V, F, merged, collapsed, repeated = weld(V0, F0)
    steps.append(f"{merged} vertices at the same position merged; {collapsed} collapsed and {repeated} repeated "
                 f"faces dropped")
    if collapsed or repeated:
        raise ValueError(f"{fid}: faces collapse or repeat after merging; the repair does not handle that")
    # The atlas files' open edges and extra "pieces" are seams where the polygon reduction duplicated vertices.
    # Merging those vertices must leave one closed, consistently oriented tube; anything else stops the run
    # rather than being patched over (no hole filling or sliver dropping was needed for these inputs).
    euler = check_closed(V, F)
    if src_pieces > 1 or merged:
        steps.append(f"the {src_pieces} pieces and the open edges of the source were seams of duplicated vertices; "
                     f"after merging the surface is one closed tube (Euler characteristic {euler}), "
                     "every vertex kept in place")
    line, _ = centreline(V, F)
    return {"fid": fid, "slug": slug, "kind": kind, "data": data, "header": header, "source_counts": (len(V0), len(F0)),
            "src_pieces": src_pieces, "V": V, "F": F, "steps": steps, "line": line, "prof": profile(V, F, line),
            "corrections": {}, "file": f"{fid}_{slug}.obj"}


def restage(st):
    """Recomputes a stage record's centreline and stations after its vertices or faces changed."""
    st["line"], _ = centreline(st["V"], st["F"])
    st["prof"] = profile(st["V"], st["F"], st["line"])


def finalize(st):
    """Writes one surface, reads the written text back and checks it, and returns the bytes, the manifest facts,
    the centreline record and the geometry (vertices, faces, centreline, stations) used by the comparisons."""
    V, F, steps, header = st["V"], st["F"], st["steps"], st["header"]
    fid = st["fid"]
    if st.get("generated"):
        lines = [f"# {st['english_name']}: generated by {TOOL} along the centreline of BodyParts3D 4.0 element "
                 f"{st['generated']['artery']} ({st['generated']['artery_name']}):"]
    else:
        lines = [f"# {header.get('English name', fid)}: BodyParts3D 4.0 element {fid} ({header.get('Concept ID', '')}), "
                 f"repaired by {TOOL}:"]
    lines += [f"# - {s}." for s in steps]
    lines += [
        f"# {ATTRIBUTION}.",
        "# https://creativecommons.org/licenses/by/4.0/ ; this file is an adaptation and stays under CC BY 4.0.",
    ]
    if st.get("generated"):
        lines.append(f"# Source: {ARCHIVE} member {st['generated']['artery']}.obj (its repaired centreline), "
                     f"SHA-256 {st['generated']['artery_source_sha256']}")
    else:
        lines.append(f"# Source: {ARCHIVE} member {fid}.obj, SHA-256 {sha256(st['data'])}")
    lines += [
        "# Not covered by the repository's Apache-2.0 licence; provided without warranty. Record: "
        "models/atlas/bodyparts3d/LICENSE-AND-ATTRIBUTION.md.",
        "# Interim geometry: to be replaced by the project's own segmentation of open imaging.",
        "# Units and axes as in the atlas: millimetres; x toward the left, y toward the back, z up.",
    ]
    lines += ["v " + " ".join(fmt(c) for c in v) for v in V]
    lines += ["f " + " ".join(str(i + 1) for i in f) for f in F]
    out = ("\n".join(lines) + "\n").encode("utf-8")
    V, F, _ = read_obj(out.decode("utf-8"))
    euler = check_closed(V, F)
    crossings = tri_crossings(V, F)
    if crossings:
        raise ValueError(f"{fid}: {crossings} face pairs cross after repair")
    line, split = centreline(V, F)
    prof = profile(V, F, line)
    area = area_of(V, F)
    vol = signed_volume(V, F)
    if st.get("generated"):
        facts = {
            "file": st["file"], "atlas_file_id": None, "concept_id": None, "english_name": st["english_name"],
            "kind": st["kind"], "source_sha256": None, "sha256": sha256(out), "source": None,
            "generated": st["generated"],
        }
    else:
        facts = {
            "file": st["file"],
            "atlas_file_id": fid,
            "concept_id": header.get("Concept ID", ""),
            "english_name": header.get("English name", ""),
            "kind": st["kind"],
            "source_sha256": sha256(st["data"]),
            "sha256": sha256(out),
            "source": {"vertices": st["source_counts"][0], "faces": st["source_counts"][1], "pieces": st["src_pieces"],
                       "header_volume_cm3": float(header.get("Volume(cm3)", "nan"))},
        }
    facts["repairs"] = steps
    facts["result"] = {
        "vertices": len(V), "faces": len(F), "pieces": 1, "closed": True, "euler_characteristic": euler,
        "crossing_face_pairs": crossings, "volume_cm3": round(vol / 1000.0, 4), "area_mm2": round(area, 2),
        "equivalent_diameter_mm": round(4 * vol / area, 3),
        "equivalent_length_mm": round(area * area / (4 * math.pi * vol), 1),
        "centreline_length_mm": round(polyline_length(line), 1),
        "centreline_split_rings": split,
    }

    def rounded(d):
        return {k: (round(v, 4) if isinstance(v, float) else v) for k, v in d.items()}

    for key, value in st["corrections"].items():
        facts[key] = rounded(value)
    cl = {
        "points_mm": [[round(c, 2) for c in p] for p in line[::2] + ([line[-1]] if (len(line) - 1) % 2 else [])],
        "stations": [{"s_mm": round(s, 1), "point_mm": [round(c, 2) for c in p], "diameter_mm": round(d, 3)}
                     for s, p, d in prof],
    }
    return out, facts, cl, (V, F, line, prof)


def correct_sizes(stages, site_z):
    """The owner-approved size corrections, each recorded in the surface's steps and its manifest entry."""
    ceph = stages[CEPHALIC["file"]]
    ceph["V"], desc, corr = rescale_cephalic(ceph["V"], ceph["F"], ceph["line"])
    corr["sources"] = CEPHALIC["sources"]
    ceph["steps"].append(desc)
    ceph["corrections"]["size_correction"] = corr
    for fid in WRIST_TAPER:
        st = stages[fid]
        st["V"], desc, corr = wrist_taper(fid, st["V"], st["F"], st["line"], site_z)
        st["steps"].append(desc)
        st["corrections"]["size_correction"] = corr
    st = stages[DEEP_BRACHIAL["file"]]
    b = stages["FJ2271"]
    st["V"], st["F"], desc, corr = shorten_deep_brachial(st["V"], st["F"], st["line"],
                                                         (b["V"], b["F"], b["line"], b["prof"]))
    st["steps"].append(desc)
    st["corrections"]["size_correction"] = corr
    sized_later = {spec["vein"] for spec in VENAE if spec.get("first_size")}   # by place_venae
    for fid, st in stages.items():
        if not st["corrections"] and fid not in sized_later:
            st["steps"].append("size unchanged (no measurement shows it wrong; see "
                               "comparison_with_measurements)")
    for fid in [CEPHALIC["file"], DEEP_BRACHIAL["file"], *WRIST_TAPER]:
        restage(stages[fid])


def geo_of(st):
    return (st["V"], st["F"], st["line"], st["prof"])


def size_first_vein(prof, size):
    """The station profile of an atlas vena comitans scaled by one factor so that the mean station diameter within
    5 mm of the measured site's height is the pooled measured mean. Returns the profile and the record."""
    L = landmarks()
    epi_z = 0.5 * (L[("humerus", "medial_epicondyle")][2] + L[("humerus", "lateral_epicondyle")][2])
    site_z = epi_z + size["site_above_epicondyles_mm"]
    near = [d for _, p, d in prof if abs(p[2] - site_z) <= 5.0]
    if not near:
        sys.exit("the brachial vein has no station within 5 mm of the measured site")
    before = sum(near) / len(near)
    k = BRACHIAL_VEIN_MM / before
    ds = sorted(d for _, _, d in prof)
    record = {
        "site": f"{size['site_above_epicondyles_mm']:.0f} mm above the epicondylar line (shima1992's site A')",
        "atlas_at_site_mm": round(before, 4), "atlas_median_mm": round(ds[len(ds) // 2], 4),
        "target_mm": round(BRACHIAL_VEIN_MM, 4), "target_sd_mm": round(BRACHIAL_VEIN_SD_MM, 4),
        "subjects": BRACHIAL_VEIN_N,
        "studies": [{key: (round(v, 4) if isinstance(v, float) else v) for key, v in st.items()}
                    for st in size["studies"]],
        "scale": round(k, 6),
        "how": "one scale on every station diameter, so the atlas's widening toward the axilla is kept (judgement)",
    }
    return [(s, p, d * k) for s, p, d in prof], record


def place_venae(stages):
    """Moves each atlas vena comitans beside its artery and generates the second one. Returns the new stage
    records of the second veins."""
    veins = [fid for fid, st in stages.items() if st["kind"] == "vein"]
    seconds = []
    for spec in VENAE:
        art, vein = stages[spec["artery"]], stages[spec["vein"]]
        side = side_of(vein["line"], art["line"])
        own = "medial" if side > 0 else "lateral"
        other = "lateral" if side > 0 else "medial"
        depth = spec["depth_mm"][own] if spec["depth_mm"] else 0.0
        joined_by = [geo_of(stages[f]) for f in veins if f != spec["vein"]]
        prof, sized = vein["prof"], None
        if spec.get("first_size"):
            prof, sized = size_first_vein(vein["prof"], spec["first_size"])
            sized["sources"] = spec["second_sources"]
            vein["corrections"]["size_correction"] = sized
        path, radii, moved = relocate_vein(vein["line"], prof, geo_of(art), side, depth, joined_by)
        vein["V"], vein["F"] = sweep_tube(path, radii)
        vein["steps"].append(
            f"moved beside the {spec['name']} artery on its {own} side ({moved['largest_move_mm']:.1f} mm at most, "
            f"median {moved['median_move_mm']:.1f} mm): rebuilt as a round tube of its own cross-section area at "
            f"each station, along a course beside the artery's outer wall (gap {VENA_GAP_MM} mm) "
            + (f"with its centre {depth:+.2f} mm behind the artery's (leclerc2026)" if spec["depth_mm"] else
               "level with it") + f", fading back to the atlas's course within {VENA_BLEND_MM:.0f} mm of its "
            "junctions; "
            + (f"its station areas scaled by {sized['scale'] ** 2:.4f} (diameter x {sized['scale']:.4f}) so that it "
               f"measures {sized['target_mm']:.2f} mm {sized['site']}, the subject-weighted mean of "
               f"{', '.join(sized['sources'])} (reports/vessels-round3.md section 1)"
               if sized else "its size is the atlas's"))
        moved["sources"] = ["leclerc2026", "santos2011"]
        vein["corrections"]["position_correction"] = moved
        restage(vein)
        diameter = spec["second_diameter_mm"][other]
        o_depth = spec["depth_mm"][other] if spec["depth_mm"] else 0.0
        path, where = second_vena(geo_of(art), vein["line"], -side, diameter, o_depth, spec["name"] == "brachial")
        path, radii = resample_with(path, [0.5 * diameter] * len(path), 1.0)
        V, F = sweep_tube(path, radii)
        name = f"{other} {spec['name']} vein (second {spec['name']} vena comitans)"
        st = {
            "fid": f"VC_{spec['name']}_{other}", "slug": f"{spec['name']}_vein_{other}", "kind": "vein",
            "file": f"VC_{spec['name']}_vein_{other}.obj", "english_name": name, "V": V, "F": F,
            "steps": [f"a tube of the measured diameter {diameter:.2f} mm ({', '.join(spec['second_sources'])}) on the "
                      f"{other} side of the {spec['name']} artery, beside its outer wall (gap {VENA_GAP_MM} mm) "
                      + (f"with its centre {o_depth:+.2f} mm behind the artery's (leclerc2026)" if spec["depth_mm"]
                         else "level with it")
                      + f", over the stretch the atlas's {own} vein accompanies; over its last {VENA_BLEND_MM:.0f} mm "
                      f"it turns round the artery into the {own} vein, its junction (judgement)"],
            "corrections": {}, "header": {},
            "generated": {"artery": spec["artery"], "artery_name": art["header"].get("English name", ""),
                          "artery_source_sha256": sha256(art["data"]), "joins": vein["file"], "side": other,
                          "diameter_mm": round(diameter, 4), "sources": spec["second_sources"],
                          "centre_depth_behind_artery_mm": round(o_depth, 4), **where},
        }
        restage(st)
        seconds.append(st)
    return seconds

# ------------------------------------------------------------------ comparison with measurements
def landmarks():
    lm = json.loads(LANDMARKS.read_text())
    return {(x["bone"], x["landmark"]): tuple(1000.0 * c for c in x["release4_mesh_m"]) for x in lm["landmarks"]}


def comparisons(geo):
    """Diameters, branching levels and lengths against R18b's cited values. Each row: what, model value,
    measured value, source and read depth, verdict."""
    L = landmarks()
    epi = mul(add(L[("humerus", "medial_epicondyle")], L[("humerus", "lateral_epicondyle")]), 0.5)
    sty_z = 0.5 * (L[("radius", "radial_styloid_tip")][2] + L[("ulna", "ulnar_styloid_tip")][2])
    med_epi_z = L[("humerus", "medial_epicondyle")][2]

    def stations(fid):
        return geo[fid][3]

    def d_near_z(fid, z, half=5.0):
        ds = [d for _, p, d in stations(fid) if abs(p[2] - z) <= half]
        return (sum(ds) / len(ds), len(ds)) if ds else (None, 0)

    def d_first(fid, mm=20.0, from_top=True):
        st = stations(fid)
        top_first = st[0][1][2] > st[-1][1][2]
        seq = st if top_first == from_top else st[::-1]
        s0 = seq[0][0]
        ds = [d for s, _, d in seq if abs(s - s0) <= mm]
        return sum(ds) / len(ds)

    def interior(fid):
        ds = sorted(d for _, _, d in stations(fid))
        return ds[len(ds) // 2], ds[0], ds[-1]

    def low_end(fid):
        line = geo[fid][2]
        return min(line[0], line[-1], key=lambda p: p[2])

    def high_end(fid):
        line = geo[fid][2]
        return max(line[0], line[-1], key=lambda p: p[2])

    rows = []

    def row(group, what, model, measured, source, verdict):
        rows.append({"group": group, "what": what, "model": model, "measured": measured, "source": source,
                     "verdict": verdict})

    def within(x, lo, hi):
        return "within" if lo <= x <= hi else ("above" if x > hi else "below")

    # --- diameters (atlas arteries are drawn at the outer wall: lumen + 2 x wall)
    bp = d_first("FJ2271", 20.0, True)
    row("diameter", "brachial artery, first 20 mm below its top (outer)", f"{bp:.2f} mm",
        "5.5 mm lumen proximal, young; + 2 x 0.40 mm wall = 6.3 mm", "bjarnegard2010 (abstract)",
        f"{within(bp, 6.3 - 0.8, 6.3 + 0.8)} 6.3 +/- 0.8 mm (judgement band; abstract only)")
    bif = low_end("FJ2271")
    bd, n = d_near_z("FJ2271", bif[2] + 10.0)
    row("diameter", "brachial artery 10 mm above its lower end (outer)", f"{bd:.2f} mm",
        "lumen 3.6 +/- 0.6 mm 1 cm above the bifurcation (n 304, 41.7 y); + 2 x 0.40 mm wall = 4.4 +/- 0.6 mm; "
        "male 20 y 50th percentile lumen 3.80 mm (+ wall 4.6 mm)",
        "zhang2025 (full); holder2021 (full); wall from bjarnegard2010 (abstract)",
        f"{within(bd, 3.8, 5.0)} 4.4 +/- 0.6 mm")
    for fid, name, meas, lum, sd in (("FJ2294", "radial", "2.8 +/- 0.6", 2.8, 0.6),
                                     ("FJ2310", "ulnar", "2.7 +/- 0.5", 2.7, 0.5)):
        d, n = d_near_z(fid, sty_z + 20.0)
        outer = lum + 2 * 0.28
        row("diameter", f"{name} artery 2 cm above the styloids (outer)", f"{d:.2f} mm",
            f"lumen {meas} mm 2 cm above the wrist (n 304); + 2 x 0.28 mm wall = {outer:.2f} mm",
            "zhang2025 (full); radial wall laurent1994 (abstract)", f"{within(d, outer - sd, outer + sd)} "
            f"{outer:.2f} +/- {sd} mm")
    dbp = d_first("FJ2277", 10.0, True)
    row("diameter", "deep brachial artery, first 10 mm (outer)", f"{dbp:.2f} mm",
        "proximal 2.3 +/- 0.5 mm (n 28, living, ultrasound); + 2 x 0.28 mm wall (radial's, judgement) = "
        "2.86 +/- 0.5 mm; origin 2.86 mm (1.74-4.22), cadaver",
        "vandepol2016 (full); przybycien2025 (abstract)", f"{within(dbp, 2.36, 3.36)} 2.86 +/- 0.5 mm; "
        f"{within(dbp, 1.74, 4.22)} the cadaver range")
    am, alo, ahi = interior("FJ2266")
    row("diameter", "anterior interosseous artery, median (range) of stations", f"{am:.2f} ({alo:.2f}-{ahi:.2f}) mm",
        "1.59 +/- 0.05 mm proximal, 1.30 +/- 0.07 mm distal (CT angiography)", "kodaira2026 (abstract)",
        f"{within(am, 1.30, 1.59 + 0.5)} 1.3-1.6 mm plus a wall (lead only)")
    avp = d_first("FJ2269", 20.0, True)
    row("diameter", "axillary vein, 20 mm at its upper (proximal) end", f"{avp:.2f} mm",
        "proximal 10.4 +/- 2.1 mm, cadaver", "ibis2026 (abstract)",
        f"{within(avp, 8.3, 12.5)} 10.4 +/- 2.1 mm; not corrected (owner decision 2026-11-27): one cadaver "
        "abstract is a lead, not a model input, and vein calibre depends on posture and pressure (R18b 4.2)")
    bz = med_epi_z + 30.0
    bb, n = d_near_z("FJ2270", bz, 10.0)
    row("diameter", "basilic vein 2-4 cm above the medial epicondyle", f"{bb:.2f} mm",
        "5.1 +/- 1.3 mm at rest (n 96 veins); CSA 16.9 mm2 = 4.6 mm (n 30)", "mahler2011 (full); cappelletti2022 (full)",
        f"{within(bb, 3.8, 6.4)} 5.1 +/- 1.3 mm")
    cm, clo, chi = interior("FJ2272")
    ce, n = d_near_z("FJ2272", epi[2], 10.0)
    row("diameter", "cephalic vein, median of stations (after correction)", f"{cm:.2f} mm (range {clo:.2f}-{chi:.2f})",
        "CSA 5.5 mm2 = 2.65 mm (n 30, supine); upper arm 3.1 mm (n 12, conference abstract); cadaver lumen 1.8 mm",
        "cappelletti2022 (full); araujo2009 (conf-abs); kiray2013 (full)", "set to 2.65 mm (the correction)")
    row("diameter", "cephalic vein at the epicondyle level (after correction)", f"{ce:.2f} mm",
        "maximum diameter 2.7 +/- 1.4 mm at the elbow (n 20, seated)", "mukai2020 (full)",
        f"{within(ce, 1.3, 4.1)} 2.7 +/- 1.4 mm")
    mc, mlo, mhi = interior("FJ2287")
    row("diameter", "median cubital vein, median of stations", f"{mc:.2f} mm (range {mlo:.2f}-{mhi:.2f})",
        "maximum diameter 4.4 +/- 1.1 mm at the elbow (n 20; veins flattened, so the area-equivalent is smaller)",
        "mukai2020 (full)", f"{within(mc, 3.3, 5.5)} 4.4 +/- 1.1 mm; not corrected")
    vm, vlo, vhi = interior("FJ2341")
    va, _ = d_near_z("FJ2341", epi[2] + BRACHIAL_VEIN["site_above_epicondyles_mm"])
    row("diameter", "medial brachial vein (one of the pair) 5 cm above the epicondylar line (after correction)",
        f"{va:.2f} mm (median of stations {vm:.2f}, range {vlo:.2f}-{vhi:.2f})",
        f"subject-weighted mean {BRACHIAL_VEIN_MM:.2f} +/- {BRACHIAL_VEIN_SD_MM:.2f} mm (n {BRACHIAL_VEIN_N}): "
        "2.7 +/- 0.75 mm at this site (59 cadaver sides, circumference / pi); 3.5 +/- 0.77 mm (10 living "
        "haemodialysis patients, duplex, site not reported); median 2.8 mm (63 healthy volunteers, preprint)",
        "shima1992 (full); decastrosantos2019 (full); kadiwar2021 (preprint abstract)",
        f"set to {BRACHIAL_VEIN_MM:.2f} mm (research beats the atlas; it was 5.35 mm, median of stations)")
    cc = BRACHIAL_VEIN["cross_check"]
    vc, _ = d_near_z("FJ2341", epi[2])
    row("diameter", "medial brachial vein on the epicondylar line (after correction)", f"{vc:.2f} mm",
        f"{cc['mean_mm']} +/- {cc['sd_mm']} mm (59 cadaver sides, both sides' means)", "shima1992 (full)",
        f"{within(vc, cc['mean_mm'] - cc['sd_mm'], cc['mean_mm'] + cc['sd_mm'])} {cc['mean_mm']} +/- "
        f"{cc['sd_mm']} mm (a check, not fitted)")
    for k, cm_ in enumerate((20.0, 40.0, 60.0)):
        rv, _ = d_near_z("FJ2296", sty_z + cm_)
        area, sd = LECLERC_AREAS["medial"][k], (0.98, 0.84, 0.85)[k]
        model_area = math.pi * rv * rv / 4.0
        row("diameter", f"radial vein (the atlas's, medial of the artery) {cm_ / 10:.0f} cm above the styloids",
            f"{rv:.2f} mm ({model_area:.2f} mm2)",
            f"medial radial vein {area} +/- {sd} mm2 = {circle_d(area):.2f} mm (n 147, healthy, B-mode)",
            "leclerc2026 (full)", f"{within(model_area, area - sd, area + sd)} {area} +/- {sd} mm2; not corrected "
            "(not among the owner's approved corrections; put to the owner)")
    um, ulo, uhi = interior("FJ2312")
    row("diameter", "ulnar vein (the atlas's), median of stations", f"{um:.2f} mm (range {ulo:.2f}-{uhi:.2f})",
        "larger of the two ulnar venae comitantes 1.2 mm, smaller 1.0 mm (24 living patients)",
        "yamakawa2023 (abstract)", f"{'above' if um > 1.2 else 'within'} 1.2 mm; not corrected (abstract only)")
    for spec in VENAE:
        for side in ("lateral", "medial"):
            fid = f"VC_{spec['name']}_{side}"
            if fid in geo:
                m, lo, hi = interior(fid)
                row("diameter", f"{side} {spec['name']} vein (generated second vena comitans), median of stations",
                    f"{m:.2f} mm (range {lo:.2f}-{hi:.2f})", f"{spec['second_diameter_mm'][side]:.2f} mm",
                    ", ".join(spec["second_sources"]), "set to the measurement")
    for fid, nm in (("FJ2286", "median antebrachial vein"),
                    ("FJ2275", "common interosseous artery"), ("FJ2268", "axillary artery")):
        m, lo, hi = interior(fid)
        row("diameter", f"{nm}, median of stations", f"{m:.2f} mm (range {lo:.2f}-{hi:.2f})", "not found",
            "R18b section 1", "no measurement to compare")

    # --- branching levels (mm below the epicondyle midpoint, along z; the atlas arm hangs extended)
    rad_top = high_end("FJ2294")
    uln_top = high_end("FJ2310")
    row("level", "brachial artery lower end below the epicondyle midpoint", f"{epi[2] - bif[2]:.1f} mm",
        "radial origin 35.2 +/- 9.4 mm below the intercondylar line (120 limbs)", "haladaj2018 (full)",
        f"{within(epi[2] - bif[2], 25.8, 44.6)} 35.2 +/- 9.4 mm")
    row("level", "radial artery upper end below the epicondyle midpoint", f"{epi[2] - rad_top[2]:.1f} mm",
        "35.2 +/- 9.4 mm", "haladaj2018 (full)", f"{within(epi[2] - rad_top[2], 25.8, 44.6)} 35.2 +/- 9.4 mm")
    rh = L[("radius", "radial_head_centre")]
    ci_top = high_end("FJ2275")
    row("level", "common interosseous artery origin below the radial head centre", f"{rh[2] - ci_top[2]:.1f} mm",
        "just below the radial tuberosity (textbook; not measured)", "R18b 1.1", "no measurement to compare")
    dbt = high_end("FJ2277")
    row("level", "deep brachial artery origin below the humeral head centre",
        f"{L[('humerus', 'humeral_head_centre')][2] - dbt[2]:.1f} mm", "not found", "R18b 1.1",
        "no measurement to compare")
    row("level", "posterior interosseous artery emergence", "absent from the atlas",
        "6.6 +/- 1.0 cm below the lateral epicondyle", "ai2025 (full)", "missing structure")

    # --- lengths
    dline = geo["FJ2277"][2]
    if tube_gap(geo["FJ2271"], dline[-1]) < tube_gap(geo["FJ2271"], dline[0]):
        dline = dline[::-1]
    ds_ = arclengths(dline)
    d_exit = next(ds_[i] for i in range(len(dline)) if tube_gap(geo["FJ2271"], dline[i]) >= 0.0)
    dl = ds_[-1] - d_exit
    row("length", "deep brachial artery, centreline from where it leaves the brachial artery's tube to its end",
        f"{dl:.1f} mm (whole centreline {ds_[-1]:.1f} mm)",
        f"median {DEEP_BRACHIAL['length_mm']} mm (range 1.41-135.16; 25 cadavers, both limbs)",
        "przybycien2025 (abstract)", "set to the measurement (abstract-only input, on the gap list)")
    cl_ = polyline_length(geo["FJ2275"][2])
    row("length", "common interosseous artery centreline", f"{cl_:.1f} mm", "about 1 cm (textbook only)", "R18b 1.1",
        "no measurement to compare")
    for fid, nm in (("FJ2268", "axillary artery"), ("FJ2271", "brachial artery"), ("FJ2294", "radial artery"),
                    ("FJ2310", "ulnar artery")):
        row("length", f"{nm} centreline", f"{polyline_length(geo[fid][2]):.1f} mm", "not found", "R18b 1.1",
            "no measurement to compare")
    return rows


def tube_gap(g, x):
    """Distance from x to the tube (centreline plus local station radius) of vessel g; negative inside."""
    _, _, gline, gprof = g
    d, _, s = nearest_on_polyline(gline, x)
    near = min(gprof, key=lambda t: abs(t[0] - s))
    return d - near[2] / 2


def junctions(geo, names, kinds):
    """Each centreline end and the nearest vessel of the same kind (arteries branch from arteries, veins drain
    into veins): the gap from the end to that vessel's tube, negative when the end lies inside it. An end more
    than JOIN_MM from every same-kind vessel is a free end (it continues into a vessel not included here)."""
    out = []
    for fid, g in geo.items():
        line = g[2]
        for end in (line[0], line[-1]):
            best = min((tube_gap(h, end), gid) for gid, h in geo.items() if gid != fid and kinds[gid] == kinds[fid])
            row = {"vessel": names[fid], "end_mm": [round(c, 1) for c in end]}
            if best[0] <= JOIN_MM:
                row.update(joins=names[best[1]], gap_mm=round(best[0], 2))
            else:
                row.update(joins=None, nearest=names[best[1]], gap_mm=round(best[0], 2))
            out.append(row)
    return out


def overlaps(geo, names):
    """Pairs of surfaces that interpenetrate: the share of one surface's vertices lying inside the other's tube.
    The atlas overlaps vessels at every junction; elsewhere an overlap is a conflict a volume labelling must
    resolve (roadmap step 10)."""
    boxes = {fid: ([min(v[k] for v in g[0]) for k in range(3)], [max(v[k] for v in g[0]) for k in range(3)])
             for fid, g in geo.items()}
    out = []
    for fid, g in geo.items():
        for gid, h in geo.items():
            if gid == fid:
                continue
            (alo, ahi), (blo, bhi) = boxes[fid], boxes[gid]
            if any(ahi[k] < blo[k] - 5 or bhi[k] < alo[k] - 5 for k in range(3)):
                continue
            V = g[0]
            inside = [v for v in V[::4] if all(blo[k] - 5 <= v[k] <= bhi[k] + 5 for k in range(3))
                      and tube_gap(h, v) < -0.05]
            if inside:
                zs = [v[2] for v in inside]
                out.append({"vessel": names[fid], "inside": names[gid],
                            "share_of_vertices_pct": round(100.0 * len(inside) / len(V[::4]), 2),
                            "z_range_mm": [round(min(zs), 1), round(max(zs), 1)]})
    return out


def separations(geo, names, joins):
    """For each vena comitans and its artery, along the course (vertices more than VENA_BLEND_MM + 5 mm from the
    vein's joining ends): the smallest gap from the vein's surface to the artery's tube (centreline plus local
    station radius, the tube the arm volume labels; negative inside it) and the share of vertices inside."""
    out = []
    for spec in VENAE:
        art = geo[spec["artery"]]
        for fid in (spec["vein"], f"VC_{spec['name']}_lateral", f"VC_{spec['name']}_medial"):
            if fid not in geo:
                continue
            ends = [tuple(j["end_mm"]) for j in joins if j["vessel"] == names[fid] and j.get("joins")]
            V = [v for v in geo[fid][0]
                 if all(norm(sub(v, e)) > VENA_BLEND_MM + 5.0 for e in ends)]
            gaps = [tube_gap(art, v) for v in V]
            out.append({"vein": names[fid], "artery": names[spec["artery"]], "vertices_along_course": len(V),
                        "smallest_gap_mm": round(min(gaps), 3),
                        "share_inside_pct": round(100.0 * sum(1 for g in gaps if g < 0) / len(gaps), 2)})
    return out


# ------------------------------------------------------------------ main
def build(src_dir):
    files, facts, cls, geo, names = {}, [], {}, {}, {}
    stages = {}
    for fid, slug, kind, pinned in VESSELS:
        data = (src_dir / f"{fid}.obj").read_bytes()
        got = sha256(data)
        if got != pinned:
            sys.exit(f"{fid}.obj: sha256 {got} differs from the pinned {pinned}; refetch with "
                     "tools/research/r18b/r18b_bp3d_vessel_fetch.py")
        stages[fid] = prepare(fid, slug, kind, data)
    kinds = {fid: st["kind"] for fid, st in stages.items()}
    names = {fid: st["slug"] for fid, st in stages.items()}
    # the vein junctions of the atlas, which moving the venae comitantes must keep
    before = {(j["vessel"], tuple(j["end_mm"])): j.get("joins")
              for j in junctions({f: geo_of(st) for f, st in stages.items()}, names, kinds)}
    L = landmarks()
    sty_z = 0.5 * (L[("radius", "radial_styloid_tip")][2] + L[("ulna", "ulnar_styloid_tip")][2])
    correct_sizes(stages, sty_z + WRIST_SITE_MM)
    for st in place_venae(stages):
        stages[st["fid"]] = st
    for fid, st in stages.items():
        out, fact, cl, g = finalize(st)
        files[fact["file"]] = out
        facts.append(fact)
        cls[fact["file"]] = cl
        geo[fid] = g
        names[fid] = st["slug"]
        kinds[fid] = st["kind"]
        src = fact["source"] or {"pieces": 0, "faces": 0, "header_volume_cm3": float("nan")}
        print(f"{fid:14} {st['slug']:28} {src['pieces']:3d} pieces -> 1; faces {src['faces']:6d} -> "
              f"{fact['result']['faces']:6d}; V {fact['result']['volume_cm3']:.3f} cm3 (header "
              f"{src['header_volume_cm3']:.3f}); d_eq {fact['result']['equivalent_diameter_mm']:.2f} mm; "
              f"centreline {fact['result']['centreline_length_mm']:.0f} mm", flush=True)
        for step in fact["repairs"]:
            print(f"    - {step}")
    rows = comparisons(geo)
    joins = junctions(geo, names, kinds)
    def joined_ends(rows_):
        out = {}
        for vessel, joined in rows_:
            out[vessel] = out.get(vessel, 0) + (1 if joined else 0)
        return out

    had = joined_ends((v, joined) for (v, _), joined in before.items())
    has = joined_ends((j["vessel"], j.get("joins")) for j in joins)
    lost = [v for v, n in had.items() if has.get(v, 0) < n]
    if lost:
        sys.exit(f"moving the venae comitantes broke a junction: {sorted(set(lost))}")
    crossings = overlaps(geo, names)
    apart = separations(geo, names, joins)
    print()
    for x in apart:
        print(f"[separation] {x['vein']} from {x['artery']}: smallest gap {x['smallest_gap_mm']:+.3f} mm, "
              f"{x['share_inside_pct']:.2f} % of {x['vertices_along_course']} vertices inside")
    for j in joins:
        print(f"[end] {j['vessel']} at z {j['end_mm'][2]:.0f}: "
              + (f"joins {j['joins']}" if j["joins"] else f"free end (nearest {j['nearest']})")
              + f", gap {j['gap_mm']:+.2f} mm")
    for o in crossings:
        print(f"[overlap] {o['share_of_vertices_pct']:5.2f} % of {o['vessel']} lies inside {o['inside']} "
              f"(z {o['z_range_mm'][0]:.0f}-{o['z_range_mm'][1]:.0f})")
    manifest = {
        "schema_version": "1.0",
        "description": "Interim arm vessel surfaces repaired from BodyParts3D release 4.0 (watertight, one piece "
                       "each; cephalic vein, radial and ulnar arteries at the wrist, the deep brachial artery and "
                       "the brachial venae comitantes resized to measured calibre and length; the venae comitantes "
                       "moved beside their arteries and the second of each pair generated, VC_*). The arm volume "
                       "reads centrelines.json "
                       "(crates/arm_volume/src/bundles.rs); the solver does not use them yet (roadmap step 10).",
        "generated_by": TOOL,
        "report": "docs/plans/accurate-arm-baseline/reports/vessels-geometry-interim.md; "
                  "docs/plans/accurate-arm-baseline/reports/vessels-round2.md; "
                  "docs/plans/accurate-arm-baseline/reports/vessels-round3.md",
        "licence": "CC-BY-4.0 (adaptation of BodyParts3D release 4.0; see ../LICENSE-AND-ATTRIBUTION.md)",
        "attribution": ATTRIBUTION,
        "changes_notice": "Modified from the original: see `repairs` per file; the VC_* files are generated along "
                          "the repaired atlas arteries' centrelines (see `generated`).",
        "source_archive": ARCHIVE,
        "source_subject": {
            "framework": "TARO Japanese adult male voxel model (nagaoka2002), hand-modelled vessels "
                         "(bodyparts3d-2009; release note: 'the data may still contain many ERRORS')",
            "sex": "male", "age_y": 22, "height_cm": 172.8, "mass_kg": 65,
        },
        "units": "mm; x toward the subject's left, y toward the back, z up (atlas axes)",
        "files": facts,
        "junctions": joins,
        "overlaps": crossings,
        "venae_comitantes_separation": apart,
        "comparison_with_measurements": rows,
    }
    files["manifest.json"] = (json.dumps(manifest, indent=1, ensure_ascii=False) + "\n").encode("utf-8")
    files["centrelines.json"] = (json.dumps({
        "description": "Centrelines (points every ~2 mm) and cross-section stations (every 5 mm; equivalent "
                       "diameter sqrt(4A/pi) of the planar cut perpendicular to the centreline) of each surface",
        "generated_by": TOOL, "units": "mm", "files": cls}, indent=None, separators=(",", ":")) + "\n").encode()
    return files, rows


def main():
    argv = sys.argv[1:]
    src = input_dir(argv)
    files, rows = build(src)
    print()
    for r in rows:
        print(f"[{r['group']}] {r['what']}: model {r['model']} | measured {r['measured']} ({r['source']}) -> "
              f"{r['verdict']}")
    if "--check" in argv:
        bad = []
        for name, data in files.items():
            p = OUTPUT / name
            if not p.exists() or p.read_bytes() != data:
                bad.append(name)
        extra = sorted(p.name for p in OUTPUT.iterdir() if p.name not in files) if OUTPUT.exists() else []
        if bad or extra:
            sys.exit(f"--check: differs: {bad}; not produced by this script: {extra}")
        print(f"\n--check: all {len(files)} committed files match")
        return
    out_dir = pathlib.Path(argv[argv.index("--output") + 1]) if "--output" in argv else OUTPUT
    out_dir.mkdir(parents=True, exist_ok=True)
    for name, data in files.items():
        (out_dir / name).write_bytes(data)
    print(f"\nwrote {len(files)} files to {out_dir}")


if __name__ == "__main__":
    main()
