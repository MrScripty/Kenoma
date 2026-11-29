#!/usr/bin/env python3
"""R18f: bone as a tissue. Every "computed here" number of
docs/plans/accurate-arm-baseline/reports/r18f-bone-tissue.md.

    python3 -I tools/research/r18f/r18f_bones.py            # check against the report (about 3 s)
    python3 -I tools/research/r18f/r18f_bones.py --print    # print values only, no checks

Inputs (all committed, sha256 checked where they are files; arm.json and the csv are read as they
were in commit 68328eee, the one this script was written against, through `git show`):
- BodyParts3D release 4.0 meshes FJ3368 (humerus), FJ3391 (ulna), FJ3349 (radius), CC BY 4.0,
  checked against models/atlas/bodyparts3d/manifest.json by tools/research/r14/atlas_obj.py;
- models/arm/arm.json (body masses, inertia, joint centres, muscle peak forces and points);
- reference/measurements/c_holzbaur2007mom_table1_max_isometric_moments.csv (elbow flexion);
- numbers printed in papers, written below next to their source id and read depth.

Parameters marked JUDGEMENT are ours, with the range the report states; the report's tables give
the result at both ends of each range where it matters.
"""
import csv
import hashlib
import io
import json
import math
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
import arith  # noqa: E402
import bone_geometry as g  # noqa: E402

PRINT_ONLY = "--print" in sys.argv


def check(label, value, printed, tol=None):
    if PRINT_ONLY:
        print(f"{label}: {value:.6g}")
        return value
    return arith.check(label, value, printed, tol)


note = arith.note

SHA = {
    "models/arm/arm.json": "ed1c0f78b694fa52966937dc4eec25a4eb245e8ea39b0fe966991760e128fef5",
    "reference/measurements/c_holzbaur2007mom_table1_max_isometric_moments.csv":
        "fdb069bed26f722b6fc2bf1ec2d5ba50aade8c63844cbfba484651b1fea68338",
}
# The commit R18f was written against (68328eee, 2026-11-18). The model files
# have changed since (bone round 2, 2026-11-19, owner's item 5): each input is
# read as it was in this commit, by `git show`, so that the report's numbers
# stay reproducible. A working-tree file is used only if it still has the
# sha256 the report used (for example in an export without git history).
WRITTEN_AGAINST = "68328eee856d24195162203b0ebd002c40d6e9da"


def committed(rel):
    """The bytes of `rel` with the sha256 the report used."""
    want = SHA[rel]
    path = os.path.join(ROOT, rel)
    if os.path.exists(path):
        with open(path, "rb") as fh:
            data = fh.read()
        if hashlib.sha256(data).hexdigest() == want:
            return data
    try:
        data = subprocess.run(
            ["git", "-C", ROOT, "show", f"{WRITTEN_AGAINST}:{rel}"],
            check=True, capture_output=True).stdout
    except (OSError, subprocess.CalledProcessError) as error:
        raise SystemExit(f"{rel}: not as the report used it, and git cannot give the version of "
                         f"{WRITTEN_AGAINST[:8]} ({error})")
    got = hashlib.sha256(data).hexdigest()
    if got != want:
        raise SystemExit(f"{rel} at {WRITTEN_AGAINST[:8]}: sha256 {got} differs from {want}")
    return data


ARM = json.loads(committed("models/arm/arm.json"))
BODY = {b["name"]: b for b in ARM["bodies"]}
MUS = {m["name"]: m for m in ARM["muscles"]}

# ---------------------------------------------------------------- material inputs
E_LONG = 17.9e9      # Pa, morgan-bone-2018 Table 1 (full), longitudinal, from Reilly & Burstein 1975
G_SHEAR = 3.3e9      # Pa, morgan-bone-2018 Table 1 (full), the lower of its two values (3.3 and 6.07 GPa)
RHO_TISSUE = 2.0e3   # kg/m^3, morgan-bone-2018 section 2.2.2 (full): tissue density about 2.0 g/cm^3
POROSITY_CORT = 0.05     # JUDGEMENT, range 0.03-0.15 (cortical porosity of healthy adult diaphysis)
RHO_MARROW_YELLOW = 960.0  # kg/m^3, JUDGEMENT: adipose density 0.96 g/cm^3 adopted in r9-fat (yellow marrow is mostly fat)
RHO_MARROW_EPI = 1000.0    # kg/m^3, JUDGEMENT: mixed red and yellow marrow in the ends, range 0.96-1.03
BVTV_ENDS = 0.15     # JUDGEMENT, range 0.08-0.30; morgan-bone-2018: volume fraction <10 % (elderly spine) to 60 % (femoral neck)
T_DIAPH = {"humerus": 4.4e-3,   # m, tingart2003 (abstract): proximal diaphysis cortex 4.4 +/- 1.0 mm, 19 cadaver humeri
           "ulna": 2.5e-3, "radius": 2.5e-3}  # JUDGEMENT for the forearm, range 1.5-3.5 mm
T_END = 1.0e-3       # m, JUDGEMENT: metaphyseal and epiphyseal shell, range 0.5-2 mm
DIAPH = (0.20, 0.80)  # fraction of length treated as diaphysis; drew2019 (full) uses 20-80 % of humeral length
RHO_CORT = RHO_TISSUE * (1 - POROSITY_CORT)

# ---------------------------------------------------------------- 1. closed meshes and mass properties
note("1. the atlas bones as closed solids")
GEOM = {}
PRINTED_VOL = {"humerus": "155.6", "ulna": "38.25", "radius": "39.39"}
PRINTED_LEN = {"humerus": "309.4", "ulna": "255.1", "radius": "237.6"}
for b, fid in g.BONES.items():
    V, F, closed, n0, n1 = g.welded(fid)
    if not closed:
        raise SystemExit(f"{b}: welded mesh is not closed and consistently oriented")
    vol, cen, I1 = g.mass_properties(V, F)
    c0, ax = g.long_axis(V, F)
    lo, hi = g.extent(V, c0, ax)
    GEOM[b] = dict(V=V, F=F, vol=vol, cen=cen, I1=I1, c0=c0, ax=ax, lo=lo, hi=hi)
    note(f"{b}: {n0} vertices welded to {n1}; closed and oriented")
    check(f"{b}: envelope volume (cm^3)", vol * 1e6, PRINTED_VOL[b])
    check(f"{b}: length along the long axis (mm)", (hi - lo) * 1e3, PRINTED_LEN[b])


# ---------------------------------------------------------------- 2. sections and composition
def level_props(b, frac):
    G = GEOM[b]
    s = G["lo"] + frac * (G["hi"] - G["lo"])
    loops = [l for l in g.section(G["V"], G["F"], G["c0"], G["ax"], s) if len(l) > 3]
    props = [g.polygon_props(l) for l in loops]
    A = sum(p[0] for p in props)
    P = sum(p[1] for p in props)
    big = max(range(len(props)), key=lambda i: props[i][0])
    _, _, (cx, cy), ixx, iyy, ixy = props[big]
    e1, e2 = g.frame(G["ax"])
    centre = [G["c0"][k] + s * G["ax"][k] + cx * e1[k] + cy * e2[k] for k in range(3)]
    # M = [[int x^2, int xy], [int xy, int y^2]] in (e1 anterior-ish, e2) coordinates
    M = [[iyy, ixy], [ixy, ixx]]
    m = 0.5 * (M[0][0] + M[1][1])
    r = math.sqrt((0.5 * (M[0][0] - M[1][1])) ** 2 + M[0][1] ** 2)
    imin, imax = m - r, m + r
    # unit normal of the weakest bending (eigenvector of imin) and the outer fibre along it
    if abs(M[0][1]) > 1e-30:
        n = (imin - M[1][1], M[0][1])
    else:
        n = (1.0, 0.0) if M[0][0] <= M[1][1] else (0.0, 1.0)
    nn = math.hypot(*n)
    n = (n[0] / nn, n[1] / nn)
    pts = loops[big]
    c_min = max(abs((p[0] - cx) * n[0] + (p[1] - cy) * n[1]) for p in pts)
    c_ap = max(abs(p[0] - cx) for p in pts)
    return dict(A=A, P=P, imin=imin, imax=imax, i_ap=M[0][0], c_min=c_min, c_ap=c_ap,
                centre=centre, s=s, M2=M, e=(e1, e2))


def wall(b, frac, A, P, t_diaph=None, t_end=T_END):
    """Cortical area at one level: t_diaph over the diaphysis, tapering linearly (JUDGEMENT) to t_end
    over the next 10 % of length towards each end, t_end beyond."""
    td = T_DIAPH[b] if t_diaph is None else t_diaph
    if DIAPH[0] <= frac <= DIAPH[1]:
        t = td
    elif DIAPH[0] - 0.1 < frac < DIAPH[0]:
        t = t_end + (td - t_end) * (frac - (DIAPH[0] - 0.1)) / 0.1
    elif DIAPH[1] < frac < DIAPH[1] + 0.1:
        t = t_end + (td - t_end) * ((DIAPH[1] + 0.1) - frac) / 0.1
    else:
        t = t_end
    Ac = min(A, P * t - math.pi * t * t)
    return Ac, t


def tube(b, L, t=None):
    """Hollow-section stiffness from the solid outline: I_tube = I (1 - s^4), s = sqrt(1 - Ac/A);
    Bredt's J = 4 Am^2 t / Pm with the mid-wall outline scaled by (1 + s) / 2."""
    Ac, tt = wall(b, 0.5, L["A"], L["P"], t)
    s = math.sqrt(max(0.0, 1 - Ac / L["A"]))
    f = 1 - s ** 4
    Am = L["A"] * ((1 + s) / 2) ** 2
    Pm = L["P"] * (1 + s) / 2
    J = 4 * Am * Am * tt / Pm
    return dict(Ac=Ac, s=s, f=f, imin=L["imin"] * f, i_ap=L["i_ap"] * f, J=J)


note("2. midshaft sections (50 % of length) and the hollow-section stiffness")
MID = {}
PR = {"humerus": ("327.0", "65.8", "7291", "10228", "4.4", "0.70", "1.33"),
      "ulna": ("112.1", "40.3", "681", "1564", "2.5", "0.72", "0.138"),
      "radius": ("112.9", "41.3", "701", "1600", "2.5", "0.74", "0.132")}
for b in g.BONES:
    L = level_props(b, 0.5)
    T = tube(b, L)
    MID[b] = (L, T)
    p = PR[b]
    check(f"{b} midshaft: outline area (mm^2)", L["A"] * 1e6, p[0])
    check(f"{b} midshaft: perimeter (mm)", L["P"] * 1e3, p[1])
    check(f"{b} midshaft: solid Imin (mm^4)", L["imin"] * 1e12, p[2], tol=1.0)
    check(f"{b} midshaft: solid Imax (mm^4)", L["imax"] * 1e12, p[3], tol=1.0)
    note(f"{b}: wall thickness used {T_DIAPH[b] * 1e3:.1f} mm")
    check(f"{b} midshaft: cortical share of the outline area", T["Ac"] / L["A"], p[5])
    check(f"{b} midshaft: Bredt torsion constant J (10^4 mm^4)", T["J"] * 1e12 / 1e4, p[6])

# ---------------------------------------------------------------- 3. mass of each bone
note("3. bone mass by slabs: cortex, trabecular ends, marrow (derived)")
N_SLAB = 100


def bone_mass(b, t_diaph=None, t_end=T_END, bvtv=BVTV_ENDS, por=POROSITY_CORT):
    G = GEOM[b]
    h = (G["hi"] - G["lo"]) / N_SLAB
    rc = RHO_TISSUE * (1 - por)
    mass = vol = m_cort = m_marrow_y = 0.0
    first = [0.0, 0.0, 0.0]
    second = [[0.0] * 3 for _ in range(3)]
    for i in range(N_SLAB):
        frac = (i + 0.5) / N_SLAB
        try:
            L = level_props(b, frac)
        except ValueError:
            continue
        Ac, _ = wall(b, frac, L["A"], L["P"], t_diaph, t_end)
        inner = L["A"] - Ac
        if DIAPH[0] <= frac <= DIAPH[1]:
            mi = rc * Ac + RHO_MARROW_YELLOW * inner
            m_marrow_y += RHO_MARROW_YELLOW * inner * h
        else:
            mi = rc * Ac + (bvtv * RHO_TISSUE + (1 - bvtv) * RHO_MARROW_EPI) * inner
        dm = mi * h
        mass += dm
        vol += L["A"] * h
        m_cort += rc * Ac * h
        c = L["centre"]
        # spread within the section: cortex on the outer ring (I (1 - s^4)), the core inside (I s^4)
        sq = math.sqrt(max(0.0, 1 - Ac / L["A"]))
        rho_in = (mi - rc * Ac) / inner if inner > 0 else 0.0
        w = h * (rc * (1 - sq ** 4) + rho_in * sq ** 4)
        e = L["e"]
        for k in range(3):
            first[k] += dm * c[k]
            for j in range(3):
                second[k][j] += dm * c[k] * c[j] + w * sum(
                    L["M2"][p][q] * e[p][k] * e[q][j] for p in range(2) for q in range(2))
    com = [x / mass for x in first]
    S = [[second[k][j] - mass * com[k] * com[j] for j in range(3)] for k in range(3)]
    tr = S[0][0] + S[1][1] + S[2][2]
    I = [[(tr if k == j else 0.0) - S[k][j] for j in range(3)] for k in range(3)]
    return dict(mass=mass, vol=vol, m_cort=m_cort, m_marrow=m_marrow_y, com=com, I=I)


MASS = {}
PRM = {"humerus": ("155.7", "0.224", "0.123", "0.018", "12.7"),
       "ulna": ("38.3", "0.057", "0.036", "0.006", "9.9"),
       "radius": ("39.4", "0.058", "0.036", "0.005", "12.3")}
for b in g.BONES:
    M = bone_mass(b)
    MASS[b] = M
    p = PRM[b]
    check(f"{b}: slab volume (cm^3; mesh volume above)", M["vol"] * 1e6, p[0], tol=1.0)
    check(f"{b}: bone mass, central (kg)", M["mass"], p[1])
    check(f"{b}: of which cortex (kg)", M["m_cort"], p[2])
    check(f"{b}: yellow marrow in the diaphysis (kg)", M["m_marrow"], p[3])
    seg = BODY[b]["mass"]
    check(f"{b}: bone mass as % of the model body's mass", 100 * M["mass"] / seg, p[4])

# ranges over the judgement parameters (all low / all high)
lo_hum = bone_mass("humerus", t_diaph=3.4e-3, t_end=0.5e-3, bvtv=0.08, por=0.15)["mass"]
hi_hum = bone_mass("humerus", t_diaph=5.4e-3, t_end=2.0e-3, bvtv=0.30, por=0.03)["mass"]
check("humerus mass, all parameters low (kg)", lo_hum, "0.196")
check("humerus mass, all parameters high (kg)", hi_hum, "0.252")
lo_f = sum(bone_mass(b, t_diaph=1.5e-3, t_end=0.5e-3, bvtv=0.08, por=0.15)["mass"] for b in ("ulna", "radius"))
hi_f = sum(bone_mass(b, t_diaph=3.5e-3, t_end=2.0e-3, bvtv=0.30, por=0.03)["mass"] for b in ("ulna", "radius"))
check("ulna + radius mass, all low (kg)", lo_f, "0.096")
check("ulna + radius mass, all high (kg)", hi_f, "0.133")

# ---------------------------------------------------------------- 4. model inertia comparison
note("4. the model's bodies against the bones alone")


def axis_moment(I, n):
    return sum(n[i] * I[i][j] * n[j] for i in range(3) for j in range(3))


PRI = {"humerus": ("0.365", "33.3", "0.365"), "ulna": ("0.027", "5.49", "0.026"), "radius": ("0.028", "4.43", "0.027")}
for b in g.BONES:
    ax = GEOM[b]["ax"]
    check(f"{b}: bone moment about its own long axis (kg cm^2)", axis_moment(MASS[b]["I"], ax) * 1e4, PRI[b][0])
    check(f"{b}: model body's moment about that axis (kg cm^2)", axis_moment(BODY[b]["inertia"], ax) * 1e4, PRI[b][1])
    # cross-check: the closed mesh at uniform density (the slab mass over the mesh volume)
    rho_mean = MASS[b]["mass"] / GEOM[b]["vol"]
    check(f"{b}:   same, uniform density {rho_mean:.0f} kg/m^3 over the mesh (kg cm^2)",
          axis_moment(GEOM[b]["I1"], ax) * rho_mean * 1e4, PRI[b][2])

# The model gives ulna and radius one shared centre of mass. Where are the bones' own?
d_ur_model = math.dist(BODY["ulna"]["centre_of_mass"], BODY["radius"]["centre_of_mass"])
check("model: distance between ulna and radius centres of mass (mm)", d_ur_model * 1e3, "0.0")
check("atlas: distance between ulna and radius bone centroids (mm)", math.dist(GEOM["ulna"]["cen"], GEOM["radius"]["cen"]) * 1e3, "54.3")
# The radius about the pronation axis
pj = BODY["radius"]["joints"][0]
n = g.unit(pj["axis"])
o = BODY["radius"]["joint_centre"]


def about_axis(I, m, com):
    r = g.sub(com, o)
    d2 = g.dot(r, r) - g.dot(r, n) ** 2
    return axis_moment(I, n) + m * d2, math.sqrt(d2)


Im_ax, dm = about_axis(BODY["radius"]["inertia"], BODY["radius"]["mass"], BODY["radius"]["centre_of_mass"])
Ib_ax, db = about_axis(MASS["radius"]["I"], MASS["radius"]["mass"], MASS["radius"]["com"])
check("model radius body: centre of mass off the pronation axis (mm)", dm * 1e3, "1.6")
check("model radius body: moment about the pronation axis (kg cm^2)", Im_ax * 1e4, "4.65")
check("radius bone: centroid off the pronation axis (mm)", db * 1e3, "13.4")
check("radius bone: moment about the pronation axis (kg cm^2)", Ib_ax * 1e4, "0.18")

# ---------------------------------------------------------------- 5. how far the bones bend: strain bound
note("5. rotation and deflection implied by a surface strain (independent of load estimates)")
# Uniform curvature kappa = eps / c over the diaphysis (60 % of the length); end-to-end rotation
# kappa * Ls and mid-span sag kappa * Ls^2 / 8. An upper bound: peak strain is local, not uniform.
PRS = {("humerus", 1000): ("1.08", "0.44"), ("humerus", 2000): ("2.16", "0.87"),
       ("radius", 1000): ("1.51", "0.47"), ("radius", 2000): ("3.01", "0.94")}
for (b, ue), (pt, pd) in PRS.items():
    L, _ = MID[b]
    Ls = 0.6 * (GEOM[b]["hi"] - GEOM[b]["lo"])
    kappa = ue * 1e-6 / L["c_min"]
    check(f"{b} at {ue} microstrain: rotation across the diaphysis (deg)", math.degrees(kappa * Ls), pt)
    check(f"{b} at {ue} microstrain: mid-diaphysis sag (mm)", kappa * Ls * Ls / 8 * 1e3, pd)

# ---------------------------------------------------------------- 6. a load held in the hand, humerus vertical, forearm horizontal
note("6. a load held in the hand: bending moments, strains and rotations")
rows = list(csv.DictReader(io.StringIO(committed(
    "reference/measurements/c_holzbaur2007mom_table1_max_isometric_moments.csv").decode("utf-8"))))
M_FLEX = float([r for r in rows if r["subject"] == "mean male" and r["statistic"] == "mean"][0]["elbow_flexion_moment_Nm"])
check("holzbaur2007mom: male mean maximal elbow flexion moment (N m)", M_FLEX, "79.5")
elbow = BODY["ulna"]["joint_centre"]
hand = BODY["hand"]["centre_of_mass"]
lever = math.dist(elbow, hand)
check("lever from the elbow centre to the hand's centre of mass (m)", lever, "0.314")
W_MAX = M_FLEX / lever
W_DAY = 2.0 * 9.80665   # JUDGEMENT: a 2 kg object (a full kettle) as a daily task
check("hand load that balances the maximal moment (N)", W_MAX, "253")
Lh, Th = MID["humerus"]
Lu, Tu = MID["ulna"]
Lr, Tr = MID["radius"]
# Biceps line (model default pose) at the humerus midshaft
P1 = MUS["biceps_long"]["points"][1]["at"]
P2 = MUS["biceps_long"]["points"][2]["at"]
u = g.unit(g.sub(P2, P1))
r = g.sub(Lh["centre"], P1)
d_b = math.sqrt(max(0.0, g.dot(r, r) - g.dot(r, u) ** 2))
check("biceps line's offset from the humerus midshaft centroid, default pose (mm)", d_b * 1e3, "19.0")
F_b = MUS["biceps_long"]["peak_force"] + MUS["biceps_short"]["peak_force"]
check("biceps peak force in the model, both heads (N)", F_b, "703")
check("humerus midshaft relief by the biceps at peak force on that line (N m)", F_b * d_b, "13.3")
check("humerus midshaft hollow I about the medio-lateral axis (mm^4)", Th["i_ap"] * 1e12, "8090", tol=5.0)
check("humerus midshaft outer fibre, anteroposterior (mm)", Lh["c_ap"] * 1e3, "11.0")
Ls_h = 0.6 * (GEOM["humerus"]["hi"] - GEOM["humerus"]["lo"])
# forearm: radius and ulna in parallel, bending in their anteroposterior plane (forearm supinated)
EI_f = E_LONG * (Tu["i_ap"] + Tr["i_ap"])
check("ulna + radius midshaft hollow I, anteroposterior (mm^4)", (Tu["i_ap"] + Tr["i_ap"]) * 1e12, "1737", tol=1.0)
a = 0.5 * (GEOM["ulna"]["hi"] - GEOM["ulna"]["lo"] + GEOM["radius"]["hi"] - GEOM["radius"]["lo"])
check("forearm bones: mean length (mm)", a * 1e3, "246.4")
P1 = MUS["brachioradialis"]["points"][0]["at"]
P2 = MUS["brachioradialis"]["points"][1]["at"]
mid_f = [0.5 * (Lu["centre"][k] + Lr["centre"][k]) for k in range(3)]
u = g.unit(g.sub(P2, P1))
r = g.sub(mid_f, P1)
d_br = math.sqrt(max(0.0, g.dot(r, r) - g.dot(r, u) ** 2))
check("brachioradialis line's offset from the forearm mid-point (mm)", d_br * 1e3, "21.4")
check("forearm midshaft relief by brachioradialis at peak force (N m)", MUS["brachioradialis"]["peak_force"] * d_br, "5.0")


def profile(b, n=60):
    """(x from the proximal end (m), hollow I_ap (m^4), c_ap (m)) at n levels, 2-98 % of length."""
    G = GEOM[b]
    length = G["hi"] - G["lo"]
    out = []
    for i in range(n + 1):
        frac = 0.02 + 0.96 * i / n
        L = level_props(b, frac)
        Ac, _ = wall(b, frac, L["A"], L["P"])
        sq = math.sqrt(max(0.0, 1 - Ac / L["A"]))
        out.append(((1 - frac) * length, L["i_ap"] * (1 - sq ** 4), L["c_ap"]))
    return sorted(out)


def interp(prof, x, k):
    if x <= prof[0][0]:
        return prof[0][k]
    for p0, p1 in zip(prof, prof[1:]):
        if p0[0] <= x <= p1[0]:
            t = (x - p0[0]) / (p1[0] - p0[0])
            return p0[k] + t * (p1[k] - p0[k])
    return prof[-1][k]


PH, PU, PRD = profile("humerus"), profile("ulna"), profile("radius")
len_h = GEOM["humerus"]["hi"] - GEOM["humerus"]["lo"]
check("humerus: smallest hollow I_ap between 20 and 80 % (mm^4)",
      min(p[1] for p in PH if 0.2 * len_h <= p[0] <= 0.8 * len_h) * 1e12, "5370", tol=5)
D_B_ANAT = 0.035   # m, JUDGEMENT: biceps belly centre in front of the humerus axis at 90 deg (bone 10 + brachialis 12 + half biceps 13 mm)
NX = 400


def bend(W, relief_h=0.0, relief_f=0.0):
    """Humerus vertical with constant moment W*lever - relief_h; forearm horizontal from the elbow with
    M(x) = W (lever - x) - relief_f (relief only where M stays positive), radius and ulna in parallel.
    Returns the humerus rotation (2-98 % of length), its peak diaphyseal strain, the forearm rotation
    and deflection at x = a, its peak strain, and the hand displacement."""
    Mh = W * lever - relief_h
    th_h = eps_h = 0.0
    xs = [len_h * (0.02 + 0.96 * i / NX) for i in range(NX + 1)]
    for x0, x1 in zip(xs, xs[1:]):
        xm = 0.5 * (x0 + x1)
        I = interp(PH, xm, 1)
        th_h += Mh / (E_LONG * I) * (x1 - x0)
        if 0.25 * len_h <= xm <= 0.75 * len_h:
            eps_h = max(eps_h, Mh * interp(PH, xm, 2) / (E_LONG * I))
    th_f = de_f = eps_f = 0.0
    xs = [a * (0.02 + 0.96 * i / NX) for i in range(NX + 1)]
    for x0, x1 in zip(xs, xs[1:]):
        xm = 0.5 * (x0 + x1)
        I = interp(PU, xm, 1) + interp(PRD, xm, 1)
        M = max(0.0, W * (lever - xm) - relief_f)
        k = M / (E_LONG * I)
        th_f += k * (x1 - x0)
        de_f += k * (a - xm) * (x1 - x0)
        if 0.25 * a <= xm <= 0.75 * a:
            eps_f = max(eps_f, k * max(interp(PU, xm, 2), interp(PRD, xm, 2)))
    hand_err = th_h * lever + de_f + th_f * (lever - a)
    return th_h, eps_h, th_f, de_f, eps_f, hand_err


relief_b_model = F_b * d_b
relief_b_anat = F_b * D_B_ANAT
check("humerus relief by the biceps at peak force, 35 mm offset (N m)", relief_b_anat, "24.6")
relief_br = MUS["brachioradialis"]["peak_force"] * d_br
CASES = (("daily, no relief", W_DAY, 0.0, 0.0, ("0.69", "625", "1.22", "2.58", "920", "7.8")),
         ("max, no relief", W_MAX, 0.0, 0.0, ("9.0", "8070", "15.8", "33.3", "11880", "101")),
         ("max, biceps on the model line + brachioradialis", W_MAX, relief_b_model, relief_br,
          ("7.5", "6720", "13.9", "30.1", "10790", "87")),
         ("max, biceps at 35 mm + brachioradialis", W_MAX, relief_b_anat, relief_br,
          ("6.2", "5570", "13.9", "30.1", "10790", "80")))
for tag, W, rh, rf, p in CASES:
    th_h, eps_h, th_f, de_f, eps_f, err = bend(W, rh, rf)
    check(f"[{tag}] humerus rotation, elbow relative to shoulder (deg)", math.degrees(th_h), p[0])
    check(f"[{tag}] humerus peak diaphyseal strain (microstrain)", eps_h * 1e6, p[1], tol=10)
    check(f"[{tag}] forearm rotation at the wrist relative to the elbow (deg)", math.degrees(th_f), p[2])
    check(f"[{tag}] forearm deflection at the wrist (mm)", de_f * 1e3, p[3])
    check(f"[{tag}] forearm peak diaphyseal strain (microstrain)", eps_f * 1e6, p[4], tol=10)
    check(f"[{tag}] hand displacement from bending of both segments (mm)", err * 1e3, p[5], tol=0.5)
# scale: strain and rotation are inversely proportional to I; the factor that brings the forearm's
# peak strain at maximal effort down to 3000 microstrain (the top of the measured human range)
_, _, _, _, eps_f, _ = bend(W_MAX, relief_b_anat, relief_br)
check("I factor needed for a 3000 microstrain forearm peak at maximal effort", eps_f / 3000e-6, "3.6")
check("humerus axial shortening under 1 kN through the cortex (mm)", 1000 * Ls_h / (E_LONG * Th["Ac"]) * 1e3, "0.045")
check("hand load for a 2 kg object (N)", W_DAY, "19.6")

# ---------------------------------------------------------------- 7. torsion
note("7. torsion: Bredt's thin-wall J (softer) and the hollow polar moment (stiffer)")
Jp_h = (Lh["imin"] + Lh["imax"]) * Th["f"]
Jp_r = (Lr["imin"] + Lr["imax"]) * Tr["f"]
for tag, J in (("Bredt", Th["J"]), ("polar", Jp_h)):
    per = math.degrees(Ls_h / (G_SHEAR * J))
    check(f"humerus diaphysis twist per N m, {tag} (deg)", per, {"Bredt": "0.24", "polar": "0.20"}[tag])
    check(f"  at 10 N m (deg)", 10 * per, {"Bredt": "2.4", "polar": "2.0"}[tag])
    check(f"  at sabick2004's 92 N m (deg)", 92 * per, {"Bredt": "22", "polar": "19"}[tag], tol=0.5)
Ls_r = 0.6 * (GEOM["radius"]["hi"] - GEOM["radius"]["lo"])
for tag, J in (("Bredt", Tr["J"]), ("polar", Jp_r)):
    check(f"radius diaphysis twist per N m, {tag} (deg)", math.degrees(Ls_r / (G_SHEAR * J)), {"Bredt": "1.87", "polar": "1.15"}[tag])
check("khalid2020: secant torsional stiffness to failure, button group (N m/deg)", 54.11 / 26.87, "2.01")
check("humerus diaphysis elastic torsional stiffness, Bredt to polar (N m/deg), low end", 1 / math.degrees(Ls_h / (G_SHEAR * Th["J"])), "4.1")
check("  high end", 1 / math.degrees(Ls_h / (G_SHEAR * Jp_h)), "4.9")

# ---------------------------------------------------------------- 8. lowest bending frequencies
note("8. lowest bending frequency of each bone carrying the segments beyond it (shoulder or elbow clamped)")
mf = BODY["ulna"]["mass"] + BODY["radius"]["mass"] + BODY["hand"]["mass"]
Lh_len = GEOM["humerus"]["hi"] - GEOM["humerus"]["lo"]
k_h = 3 * E_LONG * Th["i_ap"] / Lh_len ** 3
f_h = math.sqrt(k_h / (mf + 0.236 * BODY["humerus"]["mass"])) / (2 * math.pi)
check("humerus cantilever stiffness at the elbow (N/mm)", k_h / 1e3, "14.7")
check("humerus as a cantilever with the forearm and hand at its tip (Hz)", f_h, "14.1")
k_f = 3 * EI_f / a ** 3
f_f = math.sqrt(k_f / (BODY["hand"]["mass"] + 0.236 * (BODY["ulna"]["mass"] + BODY["radius"]["mass"]))) / (2 * math.pi)
check("forearm cantilever stiffness at the wrist (N/mm)", k_f / 1e3, "6.2")
check("forearm bones as a cantilever with the hand at the tip (Hz)", f_f, "15.7")
check("humerus static sag under the forearm and hand's weight, arm horizontal (mm)", mf * 9.80665 / k_h * 1e3, "0.97")

# ---------------------------------------------------------------- 9. entheses: mean stress over the footprint
note("9. mean stress over measured footprints at the model's peak forces")
# footprint areas: athwal2007 (abstract) 108 mm^2 and cho2011 (abstract) 156.3 mm^2 for the biceps;
# kamineni2015-brachialis (full) 224.5 mm^2; wegmann2022 (full) triceps 218.2 + 138.1 mm^2.
# Tendon CSA: smart2021 (full) 23.0 mm^2 (young men, ultrasound).
check("biceps: peak force over 108 mm^2 (MPa)", F_b / 108.0, "6.5")
check("biceps: peak force over 156.3 mm^2 (MPa)", F_b / 156.3, "4.5")
check("biceps tendon: peak force over 23.0 mm^2 (MPa)", F_b / 23.0, "30.6")
check("brachialis: peak force over 224.5 mm^2 (MPa)", MUS["brachialis"]["peak_force"] / 224.5, "2.0")
F_t = sum(MUS[k]["peak_force"] for k in ("triceps_long", "triceps_lateral", "triceps_medial"))
check("triceps: peak force over 218.2 + 138.1 mm^2 (MPa)", F_t / (218.2 + 138.1), "4.6")

# ---------------------------------------------------------------- 10. arithmetic on printed values
note("10. arithmetic on numbers printed in the sources")
# morgan-bone-2018 Table 1 (full)
check("cortical anisotropy: longitudinal / transverse modulus (17.9 / 10.1 GPa)", 17900 / 10100, "1.77")
check("cortical: compressive / tensile ultimate stress, longitudinal (205 / 135 MPa)", 205 / 135, "1.52")
check("cortical: tensile yield strain over the 2000 microstrain in vivo peak (0.67 % / 0.2 %)", 0.67 / 0.2, "3.35")
check("cortical: tensile yield stress / modulus as a check on the yield strain (71.56 / 18160) (%)", 100 * 71.56 / 18160, "0.39")
# morgan2003 (abstract): modulus-density exponents 1.49-2.18; a 10 % fall in apparent density
check("trabecular modulus lost for a 10 % density fall, exponent 1.49 (%)", 100 * (1 - 0.9 ** 1.49), "14.5")
check("  exponent 2.18 (%)", 100 * (1 - 0.9 ** 2.18), "20.5")
check("trabecular apparent density at BV/TV 0.15 and tissue density 2.0 (g/cm^3)", 0.15 * 2.0, "0.30")
# sabick2004 (abstract): 92 N m is 48 % of the theoretical torsional strength
check("sabick2004: implied humeral torsional strength (N m)", 92 / 0.48, "192")
# burr1996 (abstract): nearly 2000 microstrain, about three times walking
check("burr1996: implied walking strain (microstrain)", 2000 / 3, "670", tol=5)
# mcbride2011 (full text, sheep femur): axial stiff region over toe and over circumferential
check("mcbride2011: axial stiff-region / toe modulus (25.67 / 1.93)", 25.67 / 1.93, "13.3")
check("mcbride2011: axial / circumferential modulus (25.67 / 4.41)", 25.67 / 4.41, "5.8")
# proposed trabecular law (derived): E = a rho^1.8, a set so that rho = 2.0 g/cm^3 gives E_LONG
a_tr = E_LONG / 1e9 / 2.0 ** 1.8
check("derived trabecular law: leading coefficient a (GPa per (g/cm^3)^1.8)", a_tr, "5.1")
check("  E at apparent density 0.30 g/cm^3 (GPa)", a_tr * 0.30 ** 1.8, "0.6")
check("  as % of cortical", 100 * a_tr * 0.30 ** 1.8 / (E_LONG / 1e9), "3")
check("rate effect on modulus from 0.01/s to 1/s, exponent 0.06 (ratio)", 100 ** 0.06, "1.32")
check("1 mm attachment shift as % of a 35 mm moment arm", 100 * 1.0 / 35.0, "3", tol=0.5)
# footprint over tendon area: how much the enthesis spreads the biceps load
check("biceps footprint / tendon cross-section (108 to 156.3 over 23.0 mm^2), low", 108 / 23.0, "4.7")
check("  high", 156.3 / 23.0, "6.8")

if not PRINT_ONLY:
    arith.summary()
