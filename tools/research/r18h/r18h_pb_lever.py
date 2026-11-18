"""R18h questions 3 and 5: the posterior bundle's lever about a valgus axis at 90 degrees, the
notch's yaw clearance, and the Solitro rig's series compliance.

Inputs: `models/arm/elbow-seated.json` and `models/arm/arm.json` (committed model files).
Printed literature numbers are typed in beside their source ids.

The valgus moment in Solitro's rig is a torque about the humerus's long axis at 90 degrees of
flexion. A force contributes to it only through its components square to that axis, so the
lever of a ligament about a valgus pivot P is |((I - P) x f) . e_prox|, with I a point on the
ligament, f its unit direction and e_prox the humeral long axis (shoulder centre to elbow
centre, made square to the flexion axis). The ulna is turned about the fitted flexion axis from
the seated pose (12.7 degrees, measured here from the wrist landmark) to 90 degrees.
Run: python3 -I tools/research/r18h/r18h_pb_lever.py
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
sys.path.insert(0, HERE)
from arith import check, note, summary  # noqa: E402
from r18h_lib import add, cross, dot, load, mul, norm, profile, rot, sub, unit  # noqa: E402

E = load("models/arm/elbow-seated.json")
ARM = load("models/arm/arm.json")
lm = {l["name"]: l["at"] for l in ARM["landmarks"]}
hu = E["humeroulnar"]
C, lat = hu["axis_point"], unit(hu["axis"])
prox = sub(lm["shoulder_centre"], lm["elbow_centre"])
prox = unit(sub(prox, mul(dot(prox, lat), lat)))
ant = cross(prox, lat)


def frame(p, o=C):
    v = sub(p, o)
    return [1000 * dot(v, ant), 1000 * dot(v, prox), 1000 * dot(v, lat)]


fw = frame(lm["wrist_centre"])
th0 = math.degrees(math.atan2(fw[0], -fw[1]))
check("seated pose flexion (deg)", th0, "12.7")


def flexed(p, deg):
    return rot(p, C, lat, math.radians(deg - th0))


# sense check: the wrist goes anterior on flexion
assert frame(flexed(lm["wrist_centre"], 90))[0] > 200
cap = E["humeroradial"]["centre"]
mid = add(C, mul(hu["profile_centre"], lat))
fa = unit(E["seating"]["forearm_axis"])  # points proximally
fa90 = sub(flexed(add(C, fa), 90), flexed(C, 90))
contact = sub(cap, mul(E["humeroradial"]["radius"] + 0.00108, unit(fa90)))
check("radiocapitellar contact at 90 deg: anterior of the axis (mm)", frame(contact)[0], "12.4")
check("capitellum centre lateral of the trochlea's middle (mm)", frame(cap)[2] - 1000 * hu["profile_centre"], "24.0")


def lever(lig, deg, pivot):
    O = lig["points"][0]["at"]
    I = flexed(lig["points"][1]["at"], deg)
    f = unit(sub(O, I))
    return 1000 * dot(cross(sub(I, pivot), f), prox), f


ligs = {l["name"]: l for l in E["ligaments"]}
pb = ligs["mcl_posterior_bundle"]
lv, f = lever(pb, 90, contact)
check("PB at 90 deg: component along the humerus", dot(f, prox), "0.76")
check("PB at 90 deg: component square to the humerus", math.sqrt(1 - dot(f, prox) ** 2), "0.65")
check("PB at 90 deg: lever about the radiocapitellar contact (mm)", lv, "-8.1")
check("PB at 90 deg: lever about the capitellum centre (mm)", lever(pb, 90, cap)[0], "0.0", tol=0.06)
check("PB at 90 deg: lever about the trochlea's middle (mm)", lever(pb, 90, mid)[0], "-1.1")
check("PB at 60 deg: lever about the 90-deg contact point (mm)", lever(pb, 60, contact)[0], "-28.1")
check("PB at 120 deg: lever about the 90-deg contact point (mm)", lever(pb, 120, contact)[0], "10.9")
fan = [lever(ligs[f"mcl_posterior_bundle_fan_{i}"], 90, contact)[0] for i in range(1, 6)]
check("PB fan at 90 deg: most negative lever about the contact (mm)", min(fan), "-17.9")
check("PB fan at 90 deg: most positive lever about the contact (mm)", max(fan), "1.4")
check("AOL anterior band at 90 deg: lever about the contact (mm)",
      lever(ligs["mcl_anterior_bundle_anterior_band"], 90, contact)[0], "29.3")
check("AOL anterior band at 90 deg: lever about the capitellum centre (mm)",
      lever(ligs["mcl_anterior_bundle_anterior_band"], 90, cap)[0], "36.8")
note("Sign: positive = the band's tension resists valgus (the sign of the AOL).")

# The most a 52.2 N/mm bundle can give on the largest PB lever, against solitro2021's slope.
k = 52.2e3
for r_mm, printed in ((18.0, "0.30"), (8.1, "0.06")):
    check(f"k r^2 with r = {r_mm} mm (N m/deg)", k * (r_mm / 1000) ** 2 * math.pi / 180, printed)
check("share of solitro2021's 1.26 N m/deg on an 18 mm lever (%)",
      100 * k * 0.018 ** 2 * math.pi / 180 / 1.26, "23")
check("PB tension to carry 5 N m on an 18 mm lever (N; failure 158.9 N, vantrigt2021)", 5 / 0.018, "278")

# The notch's yaw clearance at 90 degrees about a vertical (humeral) axis.
z0 = unit(hu["zero_direction"])
side = cross(lat, z0)
co, ctr, hw, clr = hu["profile_coefficients"], hu["profile_centre"], hu["profile_half_width"], hu["clearance"]
a_cor, a_ole = hu["notch_angles"][1], hu["notch_angles"][0]


def g_model(t, u):
    """The model's constructed incongruity (elbow-spec.toml [seated.incongruity]), metres."""
    return min(0.3 * ((t - 55) / 25) ** 2, 0.3 * ((t - 150) / 20) ** 2, 1.0) * 1e-3 * (1 + 1.45 * u * u)


check("model incongruity at the coronoid tip, middle of the width (mm)", 1000 * g_model(0, 0), "1.00")
check("model incongruity at the olecranon tip, middle (mm)", 1000 * g_model(180, 0), "0.68")
check("model incongruity at the coronoid tip, edge (mm)", 1000 * g_model(0, 1), "2.45")
note("eckstein1993 (full): under 0.3 mm at the front and back of the notch at 10 N.")
D = math.radians(90 - th0)
aol = ligs["mcl_anterior_bundle_anterior_band"]
Oa, Ia = aol["points"][0]["at"], flexed(aol["points"][1]["at"], 90)
valgus = 1 if norm(sub(Oa, rot(Ia, contact, prox, 0.01))) > norm(sub(Oa, Ia)) else -1


def yaw_clearance(gap, pivot):
    best = 1e9
    for i in range(0, 181, 3):
        t = float(i)
        a = a_cor - (t / 180) * (a_cor - a_ole)
        for j in range(-10, 11):
            u = j / 10
            s = ctr + u * hw
            d = add(mul(math.cos(a), z0), mul(math.sin(a), side))
            r = profile(co, ctr, hw, s)[0] + clr + gap(t, u)
            P = rot(add(add(C, mul(s, lat)), mul(r, d)), C, lat, D)
            n = sub(rot(add(C, d), C, lat, D), C)
            closing = -valgus * dot(cross(prox, sub(P, pivot)), n)
            if closing > 1e-9:
                best = min(best, (clr + gap(t, u)) / closing)
    return math.degrees(best)


check("yaw clearance, congruent notch, pivot at the contact (deg)", yaw_clearance(lambda t, u: 0.0, contact), "0.52")
check("yaw clearance, model incongruity, pivot at the contact (deg)", yaw_clearance(g_model, contact), "0.90")
check("yaw clearance, model incongruity, pivot at the trochlea's middle (deg)", yaw_clearance(g_model, mid), "1.60")

# Solitro's rig: series compliance of the humeral shaft in torsion (derived; lengths assumed).
k_v = (1.64 + 1.79) / 2  # verbruggen2007 (full): intact whole humeri, N m/deg
check("verbruggen2007 intact humerus torsional stiffness, mean of sides (N m/deg)", k_v, "1.715")
for L_v, L_s, printed in ((0.25, 0.10, "4.3"), (0.20, 0.08, "4.3"), (0.25, 0.07, "6.1")):
    check(f"humeral segment stiffness, whole free length {L_v} m -> rig {L_s} m (N m/deg)", k_v * L_v / L_s, printed)
for meas, ks, printed in ((1.52, 4.3, "2.4"), (1.26, 4.3, "1.8"), (1.52, 6.1, "2.0"), (1.26, 6.1, "1.6")):
    check(f"joint slope with {meas} measured and {ks} N m/deg in series (N m/deg)", 1 / (1 / meas - 1 / ks), printed)
# Second-order constraint of the rig on flexion (humerus pivoting about a medio-lateral axis
# above the elbow while the forearm stays at one height): the elbow rises L (1 - cos phi).
for L, phi, printed in ((0.15, 5, "0.57"), (0.15, 10, "2.28"), (0.20, 10, "3.04")):
    check(f"rise of the elbow, pivot {L} m above it, humerus swung {phi} deg (mm)",
          1000 * L * (1 - math.cos(math.radians(phi))), printed)
for m_kg, lc, printed in ((1.5, 0.05, "0.013"), (5.0, 0.15, "0.128")):
    check(f"pendulum stiffness of a {m_kg} kg humerus and pot, centre {lc} m below the pivot (N m/deg)",
          m_kg * 9.81 * lc * math.pi / 180, printed)
summary()
