"""R18h question 2: the model trochlea's profile at and beyond its crests.

Inputs: `models/arm/elbow-seated.json` (the fitted profile; the humerus is not moved by seating,
so it equals `elbow.json`'s) and the committed BodyParts3D release 4.0 humerus `FJ3368.obj`
(CC BY 4.0; sha256 checked by `tools/research/r14/atlas_obj.py` through r14m_lib's reader).
Printed literature radii are typed in beside their source ids.

It reports:
1. radius, slope and second derivative of the profile at both ends of its range, and where its
   lateral apex lies (the profile is the cartilage surface: bone plus 0.96 mm);
2. the atlas bone surface beyond each end, binned 1 mm along the axis (articular half only);
3. a curvature-continuous continuation (a "curvature ramp": the second derivative falls
   linearly to zero over a length l, then a straight line), and how much it moves the surface
   at P20's contact point u = 1.011;
4. the model's bone radii beside published sagittal radii.
Run: python3 -I tools/research/r18h/r18h_trochlea_profile.py
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
sys.path.insert(0, HERE)
from arith import check, note, summary  # noqa: E402
import atlas_obj  # noqa: E402,F401  (sha256 check of the mesh)
import r14m_lib  # noqa: E402
from r18h_lib import cross, dot, load, mul, norm, profile, sub, unit  # noqa: E402

E = load("models/arm/elbow-seated.json")
ARM = load("models/arm/arm.json")
hu = E["humeroulnar"]
C, A = hu["axis_point"], unit(hu["axis"])
co, ctr, hw = hu["profile_coefficients"], hu["profile_centre"], hu["profile_half_width"]
CART = 0.96e-3  # trochlea cartilage added to the bone fit (elbow-spec.toml, miyamura2019)

# 1. Ends of the profile.
rm, sm, km = profile(co, ctr, hw, ctr - hw)
rl, sl, kl = profile(co, ctr, hw, ctr + hw)
check("medial end: radius of the cartilage surface (mm)", 1000 * rm, "13.61")
check("medial end: slope dr/ds", sm, "-0.0555")
check("medial end: second derivative (1/m)", km, "-92")
check("lateral end: radius (mm)", 1000 * rl, "10.42")
check("lateral end: slope dr/ds", sl, "-0.0763")
check("lateral end: second derivative (1/m)", kl, "-376")
check("lateral end: curvature of the profile curve (1/m)", kl / (1 + sl * sl) ** 1.5, "-373")
# Where the lateral ridge's apex (dr/ds = 0) lies.
lo, hi = ctr, ctr + hw
for _ in range(60):
    m = 0.5 * (lo + hi)
    if profile(co, ctr, hw, m)[1] > 0:
        lo = m
    else:
        hi = m
check("lateral apex: u", (m - ctr) / hw, "0.978")
check("lateral apex: distance inside the range's end (mm)", 1000 * (ctr + hw - m), "0.21")
check("lateral apex: radius (mm)", 1000 * profile(co, ctr, hw, m)[0], "10.43")
check("groove minimum radius (mm)", 1000 * min(profile(co, ctr, hw, ctr + hw * (i / 500 - 1))[0]
                                                for i in range(1001)), "8.76")
note("The medial end is still rising medially (slope < 0 as s decreases); no apex within the range.")

# 2. Atlas bone beyond the ends (articular half: radial direction not pointing proximally).
V, _ = r14m_lib.atlas_obj(r14m_lib.repo_root(), "FJ3368")
lm = {l["name"]: l["at"] for l in ARM["landmarks"]}
prox = sub(lm["shoulder_centre"], lm["elbow_centre"])
prox = unit(sub(prox, mul(dot(prox, A), A)))
bins = {}
for v in V:
    w = sub(v, C)
    s = dot(w, A)
    f = sub(w, mul(s, A))
    r = norm(f)
    if r < 1e-6 or r > 0.016:
        continue
    if dot(mul(1 / r, f), prox) > 0.3:  # the fossae and shaft above the axis
        continue
    bins.setdefault(round(1000 * s), []).append(1000 * r)
rows = {}
for b in sorted(bins):
    rs = sorted(bins[b])
    rows[b] = (len(rs), rs[len(rs) // 2], rs[-1])
for b in list(range(-25, -17)) + list(range(0, 7)):
    if b in rows:
        n, med, mx = rows[b]
        u = (b / 1000 - ctr) / hw
        note(f"atlas bone at s = {b:+d} mm (u = {u:+.2f}): {n} vertices, median r {med:.1f} mm, max {mx:.1f} mm")
check("atlas: vertices within 1 mm of s = -22 mm (medial, 3.2 mm beyond the end)", rows[-22][0], "23", tol=0.5)
check("atlas: max bone radius at s = -21 mm (mm)", rows[-21][2], "13.0")
check("atlas: max bone radius at s = +2 mm (mm)", rows[2][2], "10.4")

# 3. Curvature ramp beyond each end: k(d) = k_end (1 - d/l) for d < l, then 0.
def ramp(r0, s0, k0, d, l):
    """Radius at distance d (>= 0) beyond the end, outward; s0 the outward slope."""
    if d <= l:
        return r0 + s0 * d + k0 * (d * d / 2 - d ** 3 / (6 * l))
    return ramp(r0, s0, k0, l, l) + (s0 + k0 * l / 2) * (d - l)


cone = lambda r0, s0, d: r0 + s0 * d  # noqa: E731
d_p20 = 0.011 * hw
for l_mm in (1.0, 2.0):
    l = l_mm / 1000
    check(f"lateral ramp l = {l_mm:.0f} mm: change at P20's u = 1.011 against the cone (um)",
          1e6 * (ramp(rl, sl, kl, d_p20, l) - cone(rl, sl, d_p20)), "-2.1" if l_mm == 1 else "-2.1")
    check(f"lateral ramp l = {l_mm:.0f} mm: final outward slope", sl + kl * l / 2,
          "-0.264" if l_mm == 1 else "-0.452")
    check(f"lateral ramp l = {l_mm:.0f} mm: radius 2 mm beyond the end (mm)",
          1000 * ramp(rl, sl, kl, 0.002, l), "9.96" if l_mm == 1 else "9.77")
    # medial: outward is -s, so the outward slope is -sm
    check(f"medial ramp l = {l_mm:.0f} mm: final outward slope", -sm + km * l / 2,
          "0.0095" if l_mm == 1 else "-0.0365")
check("lateral cone: radius 2 mm beyond the end (mm)", 1000 * cone(rl, sl, 0.002), "10.27")
check("medial cone: radius 2 mm beyond the end (mm)", 1000 * cone(rm, -sm, 0.002), "13.72")

# 4. Bone radii (profile minus cartilage) against published sagittal radii.
check("model bone radius, medial end (mm)", 1000 * (rm - CART), "12.65")
check("model bone radius, groove (mm)", 1000 * (min(profile(co, ctr, hw, ctr + hw * (i / 500 - 1))[0]
                                                     for i in range(1001)) - CART), "7.80")
check("model bone radius, lateral apex (mm)", 1000 * (profile(co, ctr, hw, m)[0] - CART), "9.47")
cap = E["humeroradial"]
check("capitellum bone radius (mm)", 1000 * cap["radius"] - 1.08, "10.34")
check("capitellum centre, along the axis from the lateral end (mm)",
      1000 * (dot(sub(cap["centre"], C), A) - (ctr + hw)), "14.31")
check("capitellum cartilage sphere: first s where its radius about the axis reaches the lateral end's 10.42 mm, beyond the end (mm)",
      1000 * (dot(sub(cap["centre"], C), A) - (ctr + hw)) - math.sqrt((1000 * cap["radius"]) ** 2 - (1000 * rl) ** 2), "9.65")
# yang2024 (full): diameters of fitted sagittal circles, 80 CT (Northern Chinese adults)
check("yang2024 medial trochlear rim radius (mm) = MTH/2", 23.87 / 2, "11.94")
check("yang2024 groove radius (mm) = TH/2", 16.63 / 2, "8.32")
check("yang2024 lateral trochlear radius (mm) = LTH/2", 18.79 / 2, "9.40")
check("yang2024 capitellum radius (mm) = CH/2", 21.10 / 2, "10.55")
summary()
