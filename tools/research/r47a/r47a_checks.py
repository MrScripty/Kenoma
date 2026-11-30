"""R47a: the derived numbers of `reports/r47a-skin-tension-fat-layers.md` (standard library only).

    python3 -I tools/research/r47a/r47a_checks.py      # exit 1 on a mismatch

A. Skin pre-tension: the model's law (R39a constants, ST3's pre-stretch convention) against the
   measured tension leads and the measured excision retraction; the stretch each implies.
B. The two fat layers on the volar forearm, derived from `yamada2024` Table 2 (the cephalic vein
   lies in the membranous layer, `abuhijleh2006`).
C. The elbow's bony fossae (`yang2024`, CT, 45 M / 35 F) against the pads (R25b M3) and ST2's build.
D. R25b's indentation trials as a like-for-like specification (per site, sexes weighted equally),
   and an order-of-magnitude estimate of the skin membrane's share of the probe's load.
"""
import csv
import math
import os
import statistics as st
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
TRIALS = os.path.join(HERE, "..", "r25b", "out", "r25b_indent_trials.csv")
failures = 0


def check(label, computed, printed, tol):
    global failures
    ok = abs(computed - printed) <= tol
    failures += 0 if ok else 1
    print(f"  {'ok ' if ok else 'BAD'} {label}: {computed:.4f} (printed {printed})")


# ---------------------------------------------------------------------------------------------
# The skin law: ST3's (tools/research/st3/st3_checks.py), incompressible GOH membrane, fibre (1, 0).
MU, K1, K2, KAP = 40e3, 30e3, 7.4, 0.14
H_BUILT = 1.41e-3  # MULTIS upper arm, men (the sleeve's built thickness at the upper arm)


def psi(c11, c12, c22, mu=MU, k1=K1, k2=K2, kap=KAP):
    d = c11 * c22 - c12 * c12
    i1 = c11 + c22 + 1 / d
    e = kap * i1 + (1 - 3 * kap) * c11 - 1
    f = k1 / (2 * k2) * (math.exp(k2 * e * e) - 1) if e > 0 else 0.0
    return mu / 2 * (i1 - 3) + f


def pk2(c, h=1e-7):
    """Second Piola-Kirchhoff stress (S11, S12, S22) from C = (c11, c12, c22)."""
    out = []
    for k in range(3):
        cp, cm = list(c), list(c)
        cp[k] += h
        cm[k] -= h
        g = (psi(*cp) - psi(*cm)) / (2 * h)
        out.append(2 * g if k != 1 else g)
    return out


def tensions(f, h_built=H_BUILT, lam0=(1.05, 1.08)):
    """Membrane tensions (N/m) along the fibres and across, for a 2x2 deformation gradient f
    from the stress-free state (fibre frame). The built thickness is the thickness at the
    pre-stretch lam0 (ST3's convention: reference thickness = built x lam_f x lam_x)."""
    (a, b), (c, d) = f
    cmat = (a * a + c * c, a * b + c * d, b * b + d * d)
    s11, s12, s22 = pk2(cmat)
    j = a * d - b * c
    t_ref = h_built * lam0[0] * lam0[1]
    t_now = t_ref / j
    # Cauchy (2-D part) = F S F^T for an incompressible sheet with lam3 = 1/J.
    sig11 = a * (s11 * a + s12 * b) + b * (s12 * a + s22 * b)
    sig22 = c * (s11 * c + s12 * d) + d * (s12 * c + s22 * d)
    sig12 = a * (s11 * c + s12 * d) + b * (s12 * c + s22 * d)
    return sig11 * t_now, sig22 * t_now, sig12 * t_now


def biaxial(lf, lx, **kw):
    return tensions(((lf, 0.0), (0.0, lx)), **kw)[:2]


def section_a():
    print("== A. Skin pre-tension (R39a constants: mu 40 kPa, k1 30 kPa, k2 7.4, kappa 0.14; built 1.41 mm)")
    tf, tx = biaxial(1.05, 1.08)
    check("model at the judged 1.05 / 1.08: along the fibres (N/m)", tf, 22.27, 0.01)
    check("model at the judged 1.05 / 1.08: across the fibres (N/m)", tx, 22.24, 0.01)
    # The same law at a common equibiaxial stretch, and the stretch that gives each measured tension.
    def eq_stretch(target):
        lo, hi = 1.0, 1.3
        for _ in range(80):
            m = 0.5 * (lo + hi)
            if 0.5 * sum(biaxial(m, m, lam0=(m, m))) < target:
                lo = m
            else:
                hi = m
        return 0.5 * (lo + hi)
    for label, t, printed in (("flynn2011 posterior upper arm 5.6", 5.6, 1.0155),
                              ("flynn2011 mean 7.7", 7.7, 1.0213),
                              ("flynn2011 anterior upper forearm 11.4", 11.4, 1.0318),
                              ("diridollou2000 x MULTIS h, 18.3", 18.3, 1.0515)):
        check(f"equibiaxial stretch the model needs for {label} N/m", eq_stretch(t), printed, 0.0005)
    # Excision retraction: a free specimen shrinks by s, so the in-body stretch is 1 / (1 - s).
    print("   excision retraction s -> in-body stretch 1/(1-s), and the model's tension there (N/m):")
    rows = (("ridge1966 (as quoted, R14h) along / across Langer's lines", 0.09, 0.05, 1.0989, 1.0526),
            ("blascomorente2015 length / width, in vivo to 5 min (82-92 % of 17.0 / 9.5 %)", 0.170 * 0.818, 0.095 * 0.923, 1.1616, 1.0960),
            ("bagirov2024 length / width, immediately after excision (medians)", 0.17, 0.14, 1.2048, 1.1628),
            ("dauendorffer2009 length / width, in vivo to fixed (mean)", 0.16, 0.18, 1.1905, 1.2195))
    for label, sl, sw, pl, pw in rows:
        ll, lw = 1 / (1 - sl), 1 / (1 - sw)
        check(f"{label}: stretch along", ll, pl, 0.0005)
        check(f"{label}: stretch across", lw, pw, 0.0005)
        a, b = biaxial(ll, lw, lam0=(ll, lw))
        print(f"      model tension there, fibres along the length: {a:.0f} / {b:.0f} N/m")
    a, b = biaxial(1.0989, 1.0526, lam0=(1.0989, 1.0526))
    check("model at ridge1966's 1.099 / 1.053 (fibres along Langer's lines): along (N/m)", a, 35.4, 0.1)
    check("model at ridge1966's 1.099 / 1.053: across (N/m)", b, 21.0, 0.1)
    # R47a section 1.3's mid bracket: the split turned (the larger stretch along the fibres).
    a, b = biaxial(1.08, 1.05, lam0=(1.08, 1.05))
    check("mid bracket 1.08 along / 1.05 across: along (N/m)", a, 28.8, 0.05)
    check("mid bracket 1.08 along / 1.05 across: across (N/m)", b, 18.8, 0.05)
    # flynn2011b's pre-stresses over the MULTIS skin thickness (if the stress acts over the whole skin).
    for h, label in ((1.30e-3, "forearm 1.30 mm"), (1.41e-3, "upper arm 1.41 mm")):
        print(f"   flynn2011b 28-92 kPa x {label}: {28e3 * h:.1f}-{92e3 * h:.1f} N/m")
    check("flynn2011b low end x 1.30 mm (N/m)", 28e3 * 1.30e-3, 36.4, 0.05)
    check("flynn2011b high end x 1.41 mm (N/m)", 92e3 * 1.41e-3, 129.7, 0.05)
    # The model's in-plane tangent across the limb at the pre-stretch (fibres at 39.4 deg from the
    # limb's axis), with the along-limb stretch held: the strip modulus the probe's width sees.
    across_limb = biaxial_across
    t0 = across_limb(0.0)
    k_across = (across_limb(1e-4) - across_limb(-1e-4)) / 2e-4
    check("model tension across the limb at the pre-stretch (N/m)", t0, 22.25, 0.05)
    check("model strip stiffness across the limb, dT/d(strain) (N/m)", k_across, 217.9, 0.1)
    r25b = 4 / 3 * 0.13e6 * 1.30e-3  # a bonded plane-strain solid skin layer, E 0.13 MPa, 1.30 mm
    check("R25b's skin layer, plane-strain E h / (1 - nu^2) (N/m)", r25b, 225.3, 0.1)
    for eps in (0.02, 0.05, 0.10):
        print(f"   model tension across the limb after a further {eps:.0%} strain: {across_limb(eps):.0f} N/m")
    check("after a further 5 % (N/m)", across_limb(0.05), 32.7, 0.1)


def section_b():
    print("== B. The two fat layers over the volar forearm's cephalic vein (yamada2024 Table 2; 5 men, early 20s)")
    # Depth range of the vein (mm from the skin surface), bed height 0; slip fraction at its top / bottom.
    subj = {"S1": (22, 2.1, 4.7), "S2": (19, 2.2, 5.5), "S3": (17, 1.5, 4.4), "S4": (26, 3.6, 6.5), "S5": (22, 2.0, 5.4)}
    skin = 1.26  # MULTIS volar forearm median (ST3 section 4)
    lean = [k for k, v in subj.items() if v[0] < 25]
    sat = [subj[k][1] - skin for k in lean]
    check("superficial fat above the vein, four lean subjects, mean (mm)", st.mean(sat), 0.69, 0.005)
    print(f"   superficial fat above the vein, lean: {min(sat):.2f}-{max(sat):.2f} mm; S4 (BMI 26): {subj['S4'][1] - skin:.2f} mm")
    band = [subj[k][2] - subj[k][1] for k in subj]
    print(f"   vein band (the slip zone where the top moves with the skin and the bottom does not): {min(band):.1f}-{max(band):.1f} mm")
    fat = 5.31  # MULTIS volar forearm median fat (ST3 section 4)
    check("superficial share of a 5.31 mm fat, lean mean", st.mean(sat) / fat, 0.130, 0.001)
    check("vein bottom below the skin, lean mean (mm)", st.mean(subj[k][2] for k in lean), 5.0, 0.001)


def section_c():
    print("== C. The bony fossae (yang2024: 80 adults, 45 M / 35 F, 3-D CT) against the pads")
    ofv = {"M": 1759.0, "F": 1426.47}
    cfv = {"M": 429.16, "F": 336.05}
    o = 0.5 * (ofv["M"] + ofv["F"])
    c = 0.5 * (cfv["M"] + cfv["F"])
    check("olecranon fossa, sexes equal (cm3)", o / 1000, 1.5927, 0.0005)
    check("coronoid fossa, sexes equal (cm3)", c / 1000, 0.3826, 0.0005)
    check("both fossae, sexes equal (cm3)", (o + c) / 1000, 1.9753, 0.0005)
    print("   ST2's built pads 1.99 cm3; R25b's donors 3.23 +/- 0.65 (anterior 1.28-2.72, posterior 0.82-1.84)")
    check("built pads over the fossae' volume", 1.99 / ((o + c) / 1000), 1.007, 0.001)
    check("donors' pads over the fossae' volume (sexes equal, 3.236)", 3.236 / ((o + c) / 1000), 1.638, 0.001)


def section_d():
    print("== D. R25b's indentation trials, like for like (in vivo, sexes weighted equally: the mean of the two sexes' medians)")
    rows = [r for r in csv.DictReader(open(TRIALS)) if r["cohort"] == "in vivo"]
    keys = ("skin0_mm", "fat0_mm", "muscle0_mm", "bulk0_mm", "F_peak_N", "P_peak_kPa", "ramp_s",
            "d_bulk_peak_mm", "d_fat_peak_mm", "rate_mm_per_s", "half_width_mm")
    spec = {}
    for site in ("UA_A", "UA_P", "LA_A", "LA_P"):
        out = {}
        for k in keys:
            meds = []
            for sex in ("Female", "Male"):
                v = [float(r[k]) for r in rows if r["site"] == site and r["sex"] == sex and r[k] not in ("", "nan")]
                meds.append(st.median(v))
            out[k] = 0.5 * sum(meds)
        spec[site] = out
        print(f"   {site}: skin {out['skin0_mm']:.2f}, fat {out['fat0_mm']:.2f}, muscle {out['muscle0_mm']:.2f}, bulk {out['bulk0_mm']:.1f} mm;"
              f" half-width {out['half_width_mm']:.1f} mm; peak {out['F_peak_N']:.2f} N, {out['P_peak_kPa']:.1f} kPa;"
              f" bulk thinning {out['d_bulk_peak_mm']:.2f} mm (fat {out['d_fat_peak_mm']:.2f}); ramp {out['ramp_s']:.2f} s, {out['rate_mm_per_s']:.1f} mm/s")
    check("UA_A bulk thinning at peak (mm)", spec["UA_A"]["d_bulk_peak_mm"], 8.50, 0.01)
    check("LA_A bulk thinning at peak (mm)", spec["LA_A"]["d_bulk_peak_mm"], 4.40, 0.01)
    check("LA_P bulk thinning at peak (mm)", spec["LA_P"]["d_bulk_peak_mm"], 4.14, 0.01)
    # Order of magnitude (judged geometry): the probe pushed d, the skin's slope over a run l equal to
    # the soft tissue's thickness beside the probe; the membrane's vertical force per probe length is
    # 2 T sin(theta), against the probe's p (2 a). T: the pre-tension alone, and with the extra strain
    # the path's lengthening (sqrt(l^2 + d^2) - l) spread over the strip's held width (ST3: 60 mm or
    # more, the probe's half from the symmetry plane) or over the slope alone.
    print("   membrane share of the probe's load (order of magnitude, judged slope run = soft-tissue thickness):")
    for site, s in spec.items():
        a = s["half_width_mm"] * 1e-3
        d = s["d_bulk_peak_mm"] * 1e-3
        l = (s["bulk0_mm"]) * 1e-3
        w = max(60e-3, 8 * a + 4 * l)
        theta = math.atan2(d, l)
        extra = math.hypot(l, d) - l
        load = s["P_peak_kPa"] * 1e3 * 2 * a
        shares = []
        for spread in (w - a, l):
            t = biaxial_across(extra / spread)
            shares.append(2 * t * math.sin(theta) / load)
        t_pre = 2 * 22.25 * math.sin(theta) / load
        print(f"     {site}: slope {math.degrees(theta):.0f} deg; pre-tension alone {t_pre:.2f}; with the stretch spread over the"
              f" held width {shares[0]:.2f}, over the slope only {shares[1]:.2f} of the load")
        spec[site]["share"] = (t_pre, shares[0], shares[1])
    check("LA_P membrane share, pre-tension alone", spec["LA_P"]["share"][0], 0.068, 0.001)


def biaxial_across(eps):
    """Tension across the limb (N/m) after a further strain eps across the limb, the along-limb
    stretch held (plane strain), fibres at 39.4 deg from the limb's axis, pre-stretch 1.05 / 1.08."""
    th = math.radians(90 - 39.4)
    u = (math.cos(th), math.sin(th))
    g = ((1 + eps * u[0] * u[0], eps * u[0] * u[1]), (eps * u[0] * u[1], 1 + eps * u[1] * u[1]))
    f = ((g[0][0] * 1.05, g[0][1] * 1.08), (g[1][0] * 1.05, g[1][1] * 1.08))
    t11, t22, t12 = tensions(f)
    return t11 * u[0] ** 2 + 2 * t12 * u[0] * u[1] + t22 * u[1] ** 2


def main():
    section_a()
    section_b()
    section_c()
    section_d()
    print(f"{failures} mismatches")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
