"""R45a: how far the finger flexors' operating length sets the grip's fall with the wrist flexed.

Arithmetic only (no model run). Reads nothing; every input is written here with its source.
Run: python3 -I tools/research/r45a/r45a_grip_lengths.py

Labels: measured (a printed value), derived (arithmetic on them here), judged.
"""

import math

# --- The model's active force-length curve (De Groote et al. 2016, as crates/biomech/src/muscle/curves.rs)
ACTIVE = [
    [0.8150671134243542, 1.055033428970575, 0.162384573599574, 0.063303448465465],
    [0.433004984392647, 0.716775413397760, -0.029947116970696, 0.200356847296188],
    [0.1, 1.0, 0.353553390593274, 0.0],
]


def fl(l):
    v = 0.0
    for b1, b2, b3, b4 in ACTIVE:
        w = b3 + b4 * l
        u = (l - b2) / w
        v += b1 * math.exp(-0.5 * u * u)
    return v


# --- Model inputs (measured on the model by H2m, reports/hand-h2m.md section 1.1; braced lab grip)
L0 = {"FDS": 0.0845, "FDSr": 0.0845, "FDP": 0.0844}  # optimal fibre length, m (spec.toml, R26a pool)
L_NEUTRAL = {"FDS": 0.812, "FDSr": 0.848, "FDP": 0.849}  # fibres at wrist 0, grasp closed (61 deg), activation 0.96
L_FLEX40 = {"FDS": 0.723, "FDSr": 0.757, "FDP": 0.779}  # the same at 40 deg of wrist flexion
M_NEUTRAL = {"FDS": 3.354, "FDSr": 1.232, "FDP": 5.414}  # moments about the grasp, N m, wrist 0
M_OTHER = 2.323 - 0.023  # interossei (wrist-independent) and the extensors' resting pull, N m
KNUCKLE = {"FDS": 0.0124, "FDSr": 0.0124, "FDP": 0.0115}  # H1 knuckle levers, m (lee2015-finger)
CLOSURE = math.radians(61.0)  # H1's closure (hume1990)

# Derived: the model's effective wrist excursion per radian between 0 and 40 deg (fibre change x L0).
WRIST_ARM_MODEL = {m: (L_NEUTRAL[m] - L_FLEX40[m]) * L0[m] / math.radians(40.0) for m in L0}

# --- The measured grip posture on the 48 mm handle (shimawaki2019, 10 men, CT, interpolated by H2c:
# 0.76 of the way from the 10 mm to the 60 mm cylinder), index finger, degrees.
def interp(a10, a60):
    return a10 + 0.76 * (a60 - a10)


POSTURE = {"mcp": interp(65.6, 39.7), "pip": interp(105.5, 48.0), "dip": interp(48.2, 35.2)}
# Index finger levers in H2 (spec.toml [[hand.tendons]], franko2011 / lee2015-finger), m
ARMS = {
    "FDS": {"mcp": 0.0124, "pip": 0.00907, "dip": 0.0},
    "FDP": {"mcp": 0.0115, "pip": 0.01071, "dip": 0.00771},
}
ARMS["FDSr"] = ARMS["FDS"]


def excursion_full(m):
    """Tendon excursion from straight fingers to the measured grip posture, m (derived)."""
    return sum(ARMS[m][j] * math.radians(POSTURE[j]) for j in ("mcp", "pip", "dip"))


def excursion_h1(m):
    """H1's lumped excursion from straight fingers to its closure, m (derived)."""
    return KNUCKLE[m] * CLOSURE


# --- hauraix2018 (11 men, in vivo ultrasound, Table 1): FDS (index) optimal belly length 0.947 (0.017)
# of the resting belly length with wrist and MCP at 0 and the fingers straight; resting belly 27.3 (2.0)
# cm; tendon stretch at the maximum 1.4 (0.4) cm. Derived: at maximal effort in that posture the belly
# is (27.3 - 1.4) / 27.3 = 0.949 of rest, i.e. at its optimum (difference 0.002 of rest, 0.5 mm).
H_LOPT, H_LOPT_SD, H_LM, H_LM_SD, H_STRETCH = 0.947, 0.017, 0.273, 0.020, 0.014


def grip_loss(l_neutral, slope_arm, angle_deg):
    """Fractional loss of the lab's grip moment between wrist 0 and angle_deg of flexion.

    l_neutral: fibre length at wrist 0 in the grip, per muscle; slope_arm: wrist excursion per radian, m.
    Moments scale with the active curve (H2m: the model's moments follow f(l) to 0.01 N m; check 1).
    """
    total0 = M_OTHER + sum(M_NEUTRAL.values())
    total = M_OTHER
    for m in M_NEUTRAL:
        l1 = l_neutral[m] - slope_arm[m] * math.radians(angle_deg) / L0[m]
        total += M_NEUTRAL[m] * fl(l1) / fl(l_neutral[m])
    return 1.0 - total / total0, total0, total


def neutral_change(l_neutral):
    """Grip moment at wrist 0 relative to the model now (derived)."""
    total0 = M_OTHER + sum(M_NEUTRAL.values())
    total = M_OTHER + sum(M_NEUTRAL[m] * fl(l_neutral[m]) / fl(L_NEUTRAL[m]) for m in M_NEUTRAL)
    return total / total0 - 1.0


def main():
    checks = 0
    print("1. Active curve: f(l)")
    for l in (0.55, 0.6, 0.65, 0.7, 0.75, 0.8, 0.85, 0.9, 1.0):
        print(f"   l {l:.2f}: {fl(l):.3f}")
    # Check 1: the moments' ratio reproduces H2m's printed 40-degree moments within 0.01 N m.
    printed = {"FDS": 2.897, "FDSr": 1.093, "FDP": 4.961}
    for m in M_NEUTRAL:
        pred = M_NEUTRAL[m] * fl(L_FLEX40[m]) / fl(L_NEUTRAL[m])
        assert abs(pred - printed[m]) < 0.02, (m, pred)
    checks += 1
    print("   check 1: moments follow f(l) (H2m's 40-degree moments reproduced within 0.02 N m)")

    print("\n2. The model's effective wrist excursion, 0 to 40 deg (derived), mm/rad")
    for m, a in WRIST_ARM_MODEL.items():
        print(f"   {m}: {a * 1e3:.1f}")

    loss40, t0, t40 = grip_loss(L_NEUTRAL, WRIST_ARM_MODEL, 40.0)
    print(f"\n3. Reproduce H2m's braced 40-deg loss: {100 * loss40:.1f} % (moments {t0:.2f} -> {t40:.2f} N m;"
          f" H2m: grip 363.2 -> 331.6 N, 8.7 % from neutral)")
    assert abs(loss40 - (1 - 331.6 / 363.2)) < 0.01
    checks += 1

    print("\n4. Excursion from straight fingers to the grip (derived), mm")
    print(f"   measured posture on 48 mm (shimawaki2019 via H2c): MCP {POSTURE['mcp']:.1f}, PIP {POSTURE['pip']:.1f},"
          f" DIP {POSTURE['dip']:.1f} deg")
    for m in ("FDS", "FDP"):
        full, h1 = excursion_full(m), excursion_h1(m)
        print(f"   {m}: full fingers {full * 1e3:.1f}, H1 lumped {h1 * 1e3:.1f}, missing in H1 {1e3 * (full - h1):.1f}"
              f" ({(full - h1) / L0[m]:.3f} of L0)")

    print("\n5. hauraix2018's anchor (derived)")
    at_max = (H_LM - H_STRETCH) / H_LM
    print(f"   belly at maximal effort, wrist 0, fingers straight: {at_max:.3f} of rest; optimum {H_LOPT} ({H_LOPT_SD})")
    assert abs(at_max - H_LOPT) < 0.005
    checks += 1
    band_mm = H_LOPT_SD * H_LM * 1e3
    print(f"   1 SD of the optimum = {band_mm:.1f} mm of belly = {band_mm / 1e3 / L0['FDS']:.3f} of the model's FDS L0")
    h1_straight = {m: L_NEUTRAL[m] + excursion_h1(m) / L0[m] for m in L0}
    print("   the model now, fingers straight, wrist 0 (derived from H1's closure):",
          ", ".join(f"{m} {v:.3f}" for m, v in h1_straight.items()))

    print("\n6. Scenarios: grip loss with the wrist flexed (braced, finger flexors' force-length only)")
    scen = {}
    scen["A. H1 now"] = (dict(L_NEUTRAL), WRIST_ARM_MODEL)
    scen["B. H1 + the measured IP excursion, anchor unchanged"] = (
        {m: L_NEUTRAL[m] - (excursion_full(m) - excursion_h1(m)) / L0[m] for m in L0}, WRIST_ARM_MODEL)
    for shift, tag in ((0.0, "mean"), (-H_LOPT_SD * H_LM / L0["FDS"], "-1 SD"), (H_LOPT_SD * H_LM / L0["FDS"], "+1 SD")):
        lmap = {m: 1.0 + shift - excursion_full(m) / L0[m] for m in L0}
        scen[f"C. hauraix2018 anchor ({tag}), full fingers; FDP judged as FDS"] = (lmap, WRIST_ARM_MODEL)
    for name, (lmap, arms) in scen.items():
        l30, _, _ = grip_loss(lmap, arms, 30.0)
        l45, _, _ = grip_loss(lmap, arms, 45.0)
        print(f"   {name}:")
        print("      neutral l: " + ", ".join(f"{m} {v:.3f}" for m, v in lmap.items())
              + f"; neutral grip moment {100 * neutral_change(lmap):+.0f} % against the model now")
        print(f"      loss at 30 deg {100 * l30:.1f} % (bhardwaj2011 46.3, braced); at 45 deg {100 * l45:.1f} %"
              f" (mogk2003 43.6, held by the subject)")
        scen[name] = (lmap, arms, l30, l45)
    a = scen["A. H1 now"]
    assert abs(a[2] - 0.057) < 0.03  # H2p printed 5.7 % at 30 deg on the slightly different H2p model
    checks += 1

    print("\n7. Wrist lever sensitivity (scenario C mean): wrist excursion scaled")
    lmap = scen["C. hauraix2018 anchor (mean), full fingers; FDP judged as FDS"][0]
    for k in (0.75, 1.0, 1.25, 1.5):
        arms = {m: WRIST_ARM_MODEL[m] * k for m in WRIST_ARM_MODEL}
        l30, _, _ = grip_loss(lmap, arms, 30.0)
        l45, _, _ = grip_loss(lmap, arms, 45.0)
        print(f"   x{k:.2f} (FDS {arms['FDS'] * 1e3:.1f}, FDP {arms['FDP'] * 1e3:.1f} mm/rad): 30 deg {100 * l30:.1f} %,"
              f" 45 deg {100 * l45:.1f} %")
    print("\n8. Measured wrist levers in flexion (rolecki1978 Table 4.5: 4 unembalmed hands, 3 F and 1 M;")
    print("   radius fitted to tendon excursion from 0 to 40 deg of flexion, 1 kp on each tendon)")
    fds = {"F": [12.9, 17.4, 10.0], "M": [19.4]}
    fdp = {"F": [14.1, 15.9, 9.8], "M": [19.5]}

    def by_n(d):
        v = d["F"] + d["M"]
        return sum(v) / len(v)

    def sexes_equal(d):
        return 0.5 * (sum(d["F"]) / len(d["F"]) + sum(d["M"]) / len(d["M"]))

    assert abs(by_n(fds) - 14.925) < 1e-9 and abs(by_n(fdp) - 14.825) < 1e-9
    checks += 1
    for tag, fn in (("by n", by_n), ("sexes weighted equally", sexes_equal)):
        arms = {"FDS": fn(fds) * 1e-3, "FDSr": fn(fds) * 1e-3, "FDP": fn(fdp) * 1e-3}
        print(f"   {tag}: FDS {arms['FDS'] * 1e3:.1f}, FDP {arms['FDP'] * 1e3:.1f} mm"
              f" (model {WRIST_ARM_MODEL['FDS'] * 1e3:.1f}, {WRIST_ARM_MODEL['FDP'] * 1e3:.1f})")
        for name in ("A. H1 now", "B. H1 + the measured IP excursion, anchor unchanged",
                     "C. hauraix2018 anchor (mean), full fingers; FDP judged as FDS",
                     "C. hauraix2018 anchor (+1 SD), full fingers; FDP judged as FDS",
                     "C. hauraix2018 anchor (-1 SD), full fingers; FDP judged as FDS"):
            lmap = scen[name][0]
            l30, _, _ = grip_loss(lmap, arms, 30.0)
            l45, _, _ = grip_loss(lmap, arms, 45.0)
            print(f"      {name[:2]}{name[2:40]}...: 30 deg {100 * l30:.1f} %, 45 deg {100 * l45:.1f} %")
    print(f"\n{checks} of 5 checks passed")


if __name__ == "__main__":
    main()
