#!/usr/bin/env python3
"""R21d: is the elbow's radial-share test (T4) like for like with its sources?

Report: docs/plans/accurate-arm-baseline/reports/r21d-radial-share.md.

    python3 -I tools/research/r21/r21d_radial_share.py

Part 1 reads the committed seated elbow (`models/arm/elbow-seated.json`) and line model
(`models/arm/arm.json`), checked by sha256, and finds where T4's load line
(`real_elbow_round3.rs::axial_loads`: through `humeroulnar.axis_point`, along `joints[5].axis`)
passes relative to the two joints, in the plane square to the load. Part 2 is the lever rule
for a forearm free in varus-valgus. Part 3 is arithmetic on published shares (numbers only,
typed in beside their source id and read depth). Standard library only. Prints computed against
printed values and exits 1 on any mismatch.
"""
import hashlib
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
import arith  # noqa: E402

check, note = arith.check, arith.note

INPUTS = {
    "models/arm/elbow-seated.json": "4f9048b8dd339424770a5b79d65e549b2b9dcdcecb46074678cc912b18187cfd",
    "models/arm/arm.json": "f07719f7d05dba9fc0adfad0f2e09defa787d092f5c624d5a64e33b68dcc2be6",
}


def load(rel):
    path = os.path.join(ROOT, rel)
    with open(path, "rb") as f:
        raw = f.read()
    digest = hashlib.sha256(raw).hexdigest()
    if digest != INPUTS[rel]:
        sys.exit(f"{rel}: sha256 {digest} differs from the one this script was checked on")
    return json.loads(raw)


def sub(p, q):
    return [p[i] - q[i] for i in range(3)]


def add(p, q):
    return [p[i] + q[i] for i in range(3)]


def scale(p, s):
    return [x * s for x in p]


def dot(p, q):
    return sum(p[i] * q[i] for i in range(3))


def unit(p):
    return scale(p, 1.0 / math.sqrt(dot(p, p)))


def mat(r, p):
    return [dot(r[i], p) for i in range(3)]


# ---------------------------------------------------------------- 1. where T4's load line passes
note("1. T4's load line in the seated elbow (plane square to the load; + lateral)")
elbow = load("models/arm/elbow-seated.json")
arm = load("models/arm/arm.json")
a = unit(elbow["joints"][5]["axis"])          # load direction (elbow_axial = seated forearm axis)
hu = unit(elbow["humeroulnar"]["axis"])       # trochlear (flexion) axis
p0 = elbow["humeroulnar"]["axis_point"]       # the load line passes through this point
lat = unit(sub(hu, scale(a, dot(hu, a))))     # lateral direction square to the load


def lateral(p):
    return 1e3 * dot(sub(p, p0), lat)          # mm


seat = elbow["seating"]
check("seated forearm axis equals the load direction (deg)",
      math.degrees(math.acos(min(1.0, dot(unit(seat["forearm_axis"]), a)))), "0.0")
check("trochlear axis to load direction (deg)", math.degrees(math.acos(dot(hu, a))), "84.9")
cap = elbow["humeroradial"]["centre"]
r_cap = check("capitellum centre, lateral of the load line (mm)", lateral(cap), "14.9")
off_axis = math.sqrt(max(0.0, dot(sub(cap, p0), sub(cap, p0)) - dot(sub(cap, p0), hu) ** 2)) * 1e3
check("capitellum centre off the trochlear axis (mm): it stays put as the elbow flexes", off_axis, "0.0")
check("dish (radial head) sphere centre, lateral (mm)", lateral(elbow["humeroradial"]["dish"]["centre"]), "10.9")
along = elbow["humeroulnar"]["notch_along"]
fitted = elbow["humeroulnar"]["notch_along_fitted"]
k = dot(hu, lat)
u_med = check("notch, medial end, lateral (mm)", 1e3 * along[0] * k, "-18.7")
check("notch, lateral end as widened (JR8), lateral (mm)", 1e3 * along[1] * k, "5.6")
check("notch, lateral end as fitted, lateral (mm)", 1e3 * fitted[1] * k, "0.6")
u_mid = 0.5 * (along[0] + along[1]) * 1e3 * k
check("notch middle, lateral (mm)", u_mid, "-6.5")
check("forearm rotation axis, lateral of the load line (mm)", lateral(seat["forearm_point"]), "12.2")
# The wrist centre: arm.json's hand joint centre carried by the seating (ulna move, radius slide).
r_u, t_u, slide = seat["ulna"]["rotation"], seat["ulna"]["translation"], seat["radius_slide"]
hand = next(b for b in arm["bodies"] if b["name"] == "hand")
wrist = add(add(mat(r_u, hand["joint_centre"]), t_u), slide)
x_wrist = check("wrist centre (seated), lateral of the load line (mm)", lateral(wrist), "31.4")
check("wrist centre, distal of the elbow along the load (mm)", -1e3 * dot(sub(wrist, p0), a), "248.8")

# ---------------------------------------------------------------- 2. the lever rule
note("2. lever rule: forearm free in varus-valgus, no ligament moment")
note("   sphere contact: the radiocapitellar force passes through the capitellum centre;")
note("   trochlea: the ulnar force meets the trochlear axis somewhere along the notch.")


def share(x_load, u, r):
    """Radial fraction when the load line is at x_load and the two reactions at u and r."""
    return (x_load - u) / (r - u)


check("largest radial share, ulnar force at the notch's medial end (%)", 100 * share(0.0, u_med, r_cap), "55.6")
check("radial share, ulnar force at the notch middle (%)", 100 * share(0.0, u_mid, r_cap), "30.5")
for label, s, printed in [("JR3 rigid incongruent mean 40.4 %", 0.404, "-10.1"),
                          ("JR7 default mean 34.6 %", 0.346, "-7.9"),
                          ("JR8 default mean 36.4 %", 0.364, "-8.5"),
                          ("JR3 best cell 60.9 %", 0.609, "-23.2")]:
    check(f"ulnar force position implied by {label} (mm)", -s * r_cap / (1 - s), printed)
note("   -23.2 mm lies beyond the notch's medial end: that cell needs ligament or capsule moment")
for target, printed in [(0.50, "4.2"), (0.60, "6.3")]:
    x = u_mid + target * (r_cap - u_mid)
    check(f"load line needed for {100 * target:.0f} % with the ulnar force mid-notch (mm lateral)", x, printed)
check("load line through the wrist centre: lever share with the ulnar force mid-notch (%)",
      100 * share(x_wrist, u_mid, r_cap), "177")
note("   above 100 %: the ulna would have to pull; a free forearm swings into valgus until the")
note("   medial ligament holds it (markolf1998's valgus case)")

# ---------------------------------------------------------------- 3. the measured shares
note("3. measured shares, arithmetic")
# smithson2021 (full): 57.8 +/- 4.6 % mean +/- SE, 8 specimens.
sd_smithson = check("smithson2021 SD from SE 4.6, n 8 (%)", 4.6 * math.sqrt(8), "13.0")
# kahmann2023 (full): 57.2 +/- 18.2 % (SD), 8 elbows, 1000 N.
check("kahmann2023 mean - 1 SD (%)", 57.2 - 18.2, "39.0")
check("kahmann2023 mean + 1 SD (%)", 57.2 + 18.2, "75.4")
for name, m, printed_s, printed_k in [("JR7 34.6", 34.6, "-1.78", "-1.24"),
                                      ("JR8 36.4", 36.4, "-1.64", "-1.14"),
                                      ("JR3 40.4", 40.4, "-1.34", "-0.92")]:
    check(f"model mean {name} %: z against smithson2021's specimens", (m - 57.8) / sd_smithson, printed_s)
    check(f"model mean {name} %: z against kahmann2023's specimens", (m - 57.2) / 18.2, printed_k)
# Proximal-radius (elbow) share from wrist-loaded shaft load cells (abstracts):
# proximal radius = 100 - distal ulna - IOM transfer.
for name, du, iom, printed in [("shepard2001jbjs valgus", 7.1, 4.0, "88.9"),
                               ("shepard2001jbjs varus", 27.9, 51.2, "20.9"),
                               ("markolf2000 varus", 19.0, 54.0, "27.0")]:
    check(f"{name}: proximal radius share (%)", 100 - du - iom, printed)
check("markolf1998 valgus, neutral: 100 - proximal ulna 11.8 (%)", 100 - 11.8, "88.2")
check("markolf1998 varus, neutral: 100 - proximal ulna 93.0 (%)", 100 - 93.0, "7.0")
check("pfaeffle2005: IOM transfer = distal radius 94 - proximal radius 75 (%)", 94 - 75, "19")
# asik2022 (full, CC BY-NC; numbers only), native head, Table 1, N of 100 N.
asik = {0: (54.56, 49.34, 61.95), 30: (69.13, 68.18, 74.87), 60: (63.15, 62.15, 66.98),
        90: (44.22, 46.69, 49.43), 120: (38.40, 39.80, 40.03)}
printed_asik = {0: "55.3", 30: "70.7", 60: "64.1", 90: "46.8", 120: "39.4"}
for f, v in asik.items():
    check(f"asik2022 {f} deg, mean of supination/neutral/pronation (%)", sum(v) / 3, printed_asik[f])
check("asik2022 0-90 deg mean (the model's flexion range) (%)",
      sum(sum(asik[f]) / 3 for f in (0, 30, 60, 90)) / 4, "59.2")
check("asik2022 pronation minus supination, mean over 0-120 deg (points)",
      sum(asik[f][2] - asik[f][0] for f in asik) / 5, "4.8")
check("asik2022 90 deg over 0 deg, neutral", asik[90][1] / asik[0][1], "0.95")
check("model JR3 rigid incongruent neutral, 90 over 0 deg (31.1 / 40.7)", 31.1 / 40.7, "0.76")
# chadwick2000 (abstract, model): peaks of 1600 N humeroulnar and 800 N humeroradial.
check("chadwick2000 peak ratio 800 / (800 + 1600) (%)", 100 * 800 / 2400, "33.3")

arith.summary()
