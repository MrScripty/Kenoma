"""R46a: the intrinsic muscles' share of a maximal power grip, and what it does to the grip's fall
with the wrist flexed.

Arithmetic only (no model run). Every input is written here with its source.
Run: python3 -I tools/research/r46a/r46a_intrinsics.py   (add --check to assert the quoted values)

Labels: measured (a printed value), derived (arithmetic on them here), judged.
"""

import sys

# --- Measured on the model (H2r's braced trace, re-printed by R46a:
# finger_flexors::diagnose_the_finger_flexors_lengths_and_wrist_levers (f), measure profile, 45 W).
# Each closing muscle at 0.96 with its tendon in balance; N of grip.
H1_BRACED = {
    0: {"FDS": 92.4, "FDSr": 33.2, "FDP": 131.7, "ED": 0.0, "IO": 96.9, "total": 354.2},
    30: {"FDS": 73.1, "FDSr": 27.0, "FDP": 88.9, "ED": 0.0, "IO": 96.9, "total": 285.4},
    45: {"FDS": 58.0, "FDSr": 21.7, "FDP": 61.8, "ED": -0.9, "IO": 96.9, "total": 237.3},
}
# H1's held grip (grasp::diagnose_the_held_grip_without_the_interossei, R46a), N.
H1_HELD = {-35: (342.4, 245.5), 0: (281.2, 184.3), 30: (226.6, 129.7), 45: (216.9, 119.9)}
# H2's largest grip (hand_h2_grip::diagnose_the_intrinsics_share_of_the_grip, R46a), N; every
# block (ulnar, median, both) leaves it unchanged.
H2_GRIP = {-35: 319.4, 0: 294.9, 30: 250.2, 45: 212.7}

# --- H1's lump and H2's interossei (models/arm/spec.toml).
H1_LEVER = 6.6  # mm, lee2015-finger Table 2, the index's radial (first dorsal) interosseus, all seven
# H2's seven interossei: PCSA cm2 (hand H2o/H2p) and MCP flexion lever mm (an1983 via valerocuevas1998)
H2_IO = {
    "first_dorsal": (2.36, 2.0),
    "first_palmar": (0.95, 4.0),
    "second_dorsal": (1.74, 2.0),
    "third_dorsal": (1.27, 2.0),
    "second_palmar": (0.84, 4.0),
    "fourth_dorsal": (1.23, 2.0),
    "third_palmar": (0.81, 4.0),
}
# lee2015-finger Table 2 (index, mean over MCP 0-90 deg): radial (dorsal) 6.6, ulnar (palmar) 2.0 mm.
LEE_DORSAL, LEE_PALMAR = 6.6, 2.0

# --- Measured targets.
BHARDWAJ_30 = 46.3  # % braced at 30 deg (bhardwaj2011; 60 M, 40 F, not split)
MOGK_45 = 43.6  # % held at 45 deg (mogk2003; 5 M, 5 F, sexes weighted equally by H2m)
# Nerve blocks at the wrist, grip loss % (abstracts; sex split not reported).
KOZIN = {"ulnar": 38.0, "median": 32.0, "both": 49.0, "n": 21}  # kozin1999
WACHTER = {"ulnar": 26.9, "n_ulnar": 25, "median": 13.4, "n_median": 21}  # wachter2018ulnar/-median

# goislard2012 Table 1 (11 men; 33 mm cylinder held freely; wrist 34.3 deg extended; MCP 77.6 deg):
# muscle tension over the finger's external force, and the finger's share of the resultant (%).
GOISLARD = {
    "index": {"FDP": 0.65, "FDS": 0.55, "RI": 0.67, "UI": 0.55, "FDQ": 0.0, "share": 25.5},
    "middle": {"FDP": 1.41, "FDS": 0.44, "RI": 0.00, "UI": 0.30, "FDQ": 0.0, "share": 22.4},
    "ring": {"FDP": 1.08, "FDS": 0.69, "RI": 0.15, "UI": 0.33, "FDQ": 0.0, "share": 17.8},
    "little": {"FDP": 1.52, "FDS": 0.67, "RI": 0.21, "UI": 0.80, "FDQ": 0.09, "share": 10.5},
}

out = {}


def line(key, text, value):
    out[key] = value
    print(f"{text}: {value:.1f}")


print("== 1. The models' intrinsic shares (measured on the model)")
for w in (0, 30, 45):
    r = H1_BRACED[w]
    line(f"h1_braced_share_{w}", f"H1 braced, wrist {w}: interossei % of the grip", 100 * r["IO"] / r["total"])
for w, (full, blocked) in H1_HELD.items():
    line(f"h1_held_block_{w}", f"H1 held, wrist {w}: grip lost without the interossei %", 100 * (1 - blocked / full))
print("H2: 0 % at every wrist angle (no block changes the largest grip)")

print("\n== 2. The whole grip's loss if the intrinsics were constant, coupled, or absent (derived)")
lf = {w: H1_BRACED[w]["total"] - H1_BRACED[w]["IO"] for w in H1_BRACED}
for w in (30, 45):
    line(f"h1_long_loss_{w}", f"H1 braced, long flexors (with ED) alone, loss at {w} %", 100 * (1 - lf[w] / lf[0]))
    line(f"h1_whole_loss_{w}", f"H1 braced, whole grip (constant 96.9 N), loss at {w} %", 100 * (1 - H1_BRACED[w]["total"] / H1_BRACED[0]["total"]))
for w in (30, 45):
    line(f"h2_loss_{w}", f"H2 largest grip, loss at {w} %", 100 * (1 - H2_GRIP[w] / H2_GRIP[0]))

print("\nThe long flexors' loss the measurements need, for a constant intrinsic share s at neutral")
for s in (0.0, 0.10, 0.20, 0.274, 0.32, 0.38):
    need30 = BHARDWAJ_30 / (1 - s)
    need45 = MOGK_45 / (1 - s)
    out[f"need_{s:.3f}"] = (need30, need45)
    print(f"  s {100 * s:.1f} %: braced 30 deg {need30:.1f} %, held 45 deg {need45:.1f} %")

print("\n== 3. H1's lump on other levers (derived sensitivities; not proposals)")
pcsa = sum(p for p, _ in H2_IO.values())
h2_lever = sum(p * r for p, r in H2_IO.values()) / pcsa
dorsal = sum(p for k, (p, _) in H2_IO.items() if "dorsal" in k)
palmar = pcsa - dorsal
lee_lever = (dorsal * LEE_DORSAL + palmar * LEE_PALMAR) / pcsa
line("pcsa", "the seven interossei, PCSA cm2 (x10)", 10 * pcsa)
line("h2_lever", "H2's PCSA-weighted MCP flexion lever, mm (x10)", 10 * h2_lever)
line("lee_lever", "lee2015-finger's index pattern by PCSA (dorsal 6.6, palmar 2.0), mm (x10)", 10 * lee_lever)
for name, lever in (("H1 (6.6 mm)", H1_LEVER), ("H2's levers", h2_lever), ("lee2015 pattern", lee_lever)):
    io = 96.9 * lever / H1_LEVER
    share = 100 * io / (lf[0] + io)
    l30 = 100 * (1 - (lf[30] + io) / (lf[0] + io))
    l45 = 100 * (1 - (lf[45] + io) / (lf[0] + io))
    key = name.split()[0].lower()
    out[f"sens_{key}"] = (io, share, l30, l45)
    print(f"  {name}: interossei {io:.1f} N, {share:.1f} % of the neutral grip; braced loss 30 deg {l30:.1f} %, 45 deg {l45:.1f} %")

print("\n== 4. goislard2012: the interossei's share of the finger muscles' flexing tension (derived)")
io_sum = lf_sum = 0.0
for finger, r in GOISLARD.items():
    io_t = r["RI"] + r["UI"] + (r["FDQ"] if finger == "little" else 0.0)
    lf_t = r["FDP"] + r["FDS"]
    print(f"  {finger}: {100 * io_t / (io_t + lf_t):.0f} %")
    io_sum += r["share"] * io_t
    lf_sum += r["share"] * lf_t
line("goislard_share", "  all four fingers, weighted by each finger's share of the force, %", 100 * io_sum / (io_sum + lf_sum))

print("\n== 5. Nerve blocks at the wrist (derived)")
pooled = (KOZIN["n"] * KOZIN["ulnar"] + WACHTER["n_ulnar"] * WACHTER["ulnar"]) / (KOZIN["n"] + WACHTER["n_ulnar"])
line("ulnar_pooled", "ulnar block grip loss, the two studies pooled by subjects (sexes not reported) %", pooled)
line("kozin_net", "kozin1999 ulnar less median %", KOZIN["ulnar"] - KOZIN["median"])
line("wachter_net", "wachter2018 ulnar less median (two cohorts) %", WACHTER["ulnar"] - WACHTER["median"])

if "--check" in sys.argv:
    expect = {
        "h1_braced_share_0": 27.4,
        "h1_held_block_0": 34.5,
        "h1_long_loss_30": 26.7,
        "h1_long_loss_45": 45.4,
        "h2_loss_30": 15.2,
        "h2_loss_45": 27.9,
        "h2_lever": 25.7,
        "lee_lever": 53.0,
        "goislard_share": 31.4,
        "ulnar_pooled": 32.0,
    }
    bad = []
    for key, value in expect.items():
        if abs(out[key] - value) > 0.051 * max(1.0, abs(value) / 10):
            bad.append(f"{key}: {out[key]:.3f} against {value}")
    print("\ncheck:", "ok" if not bad else "; ".join(bad))
    sys.exit(1 if bad else 0)
