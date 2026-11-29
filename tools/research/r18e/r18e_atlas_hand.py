#!/usr/bin/env python3
"""R18e: the hand in the committed BodyParts3D release 4.0 atlas.

Report: docs/plans/accurate-arm-baseline/reports/r18e-hand.md (section 2.1 and the volume
comparison in section 1.2).

For each intrinsic hand muscle surface and each hand bone surface the script computes the enclosed
volume (divergence theorem over the triangles, in cm^3), compares it with the volume printed in the
atlas file header, and for the bones the largest vertex-to-vertex distance (a length proxy, mm).
The muscle volumes are turned into masses with the density Mirakhorlo 2016 used (1.0567 g/cm^3)
and set beside the cadaver masses of Jacobson 1992 (via Wang 2014 Table 1) and Mirakhorlo 2016
Table 2.

Inputs: the committed meshes in models/atlas/bodyparts3d/original/release4.0_isa_obj99/ (CC BY 4.0;
sha256 checked against models/atlas/bodyparts3d/manifest.json by tools/research/r14/atlas_obj.py).

    python3 -I tools/research/r18e/r18e_atlas_hand.py

Prints each computed value beside the report's printed one and exits 1 on any mismatch.
"""
import math
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "r14"))
import arith  # noqa: E402
import atlas_obj  # noqa: E402

check, note = arith.check, arith.note
DENSITY = 1.0567  # g/cm^3, mirakhorlo2016 (after Borst 2011)


def volume_cm3(fid):
    V, F = atlas_obj.load(fid)
    s = 0.0
    for a, b, c in F:
        ax, ay, az = V[a]
        bx, by, bz = V[b]
        cx, cy, cz = V[c]
        s += ax * (by * cz - bz * cy) - ay * (bx * cz - bz * cx) + az * (bx * cy - by * cx)
    return abs(s) / 6.0 / 1000.0, V


def header_volume(fid):
    return float(atlas_obj.manifest()[fid]["atlas_header"]["Volume(cm3)"])


def max_extent(V):
    best = 0.0
    n = len(V)
    for i in range(n):
        xi, yi, zi = V[i]
        for j in range(i + 1, n):
            d = (xi - V[j][0]) ** 2 + (yi - V[j][1]) ** 2 + (zi - V[j][2]) ** 2
            if d > best:
                best = d
    return math.sqrt(best)


# ---------------------------------------------------------------- 1. intrinsic muscles
note("1. intrinsic hand muscle surfaces: enclosed volume (cm^3), header volume, mass at 1.0567 g/cm^3")
# (file id, label, report's printed volume cm^3, report's printed mass g)
MUSCLES = [
    ("FJ1483", "abductor pollicis brevis", "1.82", "1.9"),
    ("FJ1514", "flexor pollicis brevis, superficial head", "0.96", "1.0"),
    ("FJ1469", "flexor pollicis brevis, deep head (file labelled 'Left')", "0.85", "0.9"),
    ("FJ1501", "opponens pollicis", "2.02", "2.1"),
    ("FJ1481", "adductor pollicis, oblique head", "1.19", "1.3"),
    ("FJ1515", "adductor pollicis, transverse head", "3.04", "3.2"),
    ("FJ1466", "abductor digiti minimi", "1.78", "1.9"),
    ("FJ1470", "flexor digiti minimi brevis", "0.65", "0.7"),
    ("FJ1482", "opponens digiti minimi", "0.98", "1.0"),
    ("FJ1510", "lumbricals, all four (one file)", "2.31", "2.4"),
    ("FJ1509", "dorsal interossei, all four (one file)", "4.07", "4.3"),
    ("FJ1511", "palmar interossei, all (one file)", "0.85", "0.9"),
]
vols = {}
for fid, label, pv, pm in MUSCLES:
    v, _ = volume_cm3(fid)
    vols[fid] = v
    check(f"{fid} {label}: volume (cm^3)", v, pv)
    check(f"{fid}   header Volume(cm3) agrees within 1 %", abs(v - header_volume(fid)) / header_volume(fid), "0.00", tol=0.01)
    check(f"{fid}   mass at {DENSITY} g/cm^3 (g)", v * DENSITY, pm)

total = sum(vols.values())
check("all twelve intrinsic surfaces: total volume (cm^3)", total, "20.5")

# Cadaver masses for comparison (g). Jacobson 1992 via Wang 2014 Table 1 (secondary; n = 9 hands per
# muscle per Jacobson's abstract total of 180 muscles / 20 muscles): lumbricals L1-L4, DI1-DI4, PI2-PI4.
jac_lumb = [0.57, 0.39, 0.37, 0.23]
jac_di = [4.67, 2.65, 2.01, 1.90]
jac_pi = [1.56, 1.28, 1.19]
check("jacobson1992 (via wang2014): lumbricals summed (g)", sum(jac_lumb), "1.56")
check("jacobson1992 (via wang2014): dorsal interossei summed (g)", sum(jac_di), "11.23")
check("jacobson1992 (via wang2014): palmar interossei summed (g)", sum(jac_pi), "4.03")
check("atlas / jacobson: lumbricals", vols["FJ1510"] * DENSITY / sum(jac_lumb), "1.57")
check("atlas / jacobson: dorsal interossei", vols["FJ1509"] * DENSITY / sum(jac_di), "0.38")
check("atlas / jacobson: palmar interossei", vols["FJ1511"] * DENSITY / sum(jac_pi), "0.22")

# Mirakhorlo 2016 Table 2 (full; one female donor, 87 y): masses (g) as printed.
mir = {
    "FJ1483": 2.3,           # abductor pollicis brevis
    "FJ1501": 3.7,           # opponens pollicis
    "adductor": 4.2 + 2.3,   # oblique + transverse
    "fpb": 1.1 + 0.4,        # superficial + deep
    "FJ1466": 3.6,           # abductor digiti minimi
    "FJ1470": 0.4,           # flexor digiti minimi
    "FJ1482": 2.3,           # opponens digiti minimi
    "lumb": 0.6 + 1.0 + 0.8 + 0.5,
    "di": 2.6 + 2.3 + 2.6 + 2.0 + 2.2,  # DI1 (two heads) + DI2 + DI3 + DI4
    "pi": 1.4 + 1.3 + 1.2,
}
check("mirakhorlo2016: dorsal interossei summed (g)", mir["di"], "11.7")
check("mirakhorlo2016: lumbricals summed (g)", mir["lumb"], "2.9")
check("mirakhorlo2016: palmar interossei summed (g)", mir["pi"], "3.9")
check("atlas / mirakhorlo: abductor pollicis brevis", vols["FJ1483"] * DENSITY / mir["FJ1483"], "0.84")
check("atlas / mirakhorlo: opponens pollicis", vols["FJ1501"] * DENSITY / mir["FJ1501"], "0.58")
check("atlas / mirakhorlo: adductor pollicis (both heads)", (vols["FJ1481"] + vols["FJ1515"]) * DENSITY / mir["adductor"], "0.69")
check("atlas / mirakhorlo: flexor pollicis brevis (both heads)", (vols["FJ1514"] + vols["FJ1469"]) * DENSITY / mir["fpb"], "1.27")
check("atlas / mirakhorlo: abductor digiti minimi", vols["FJ1466"] * DENSITY / mir["FJ1466"], "0.52")
check("atlas / mirakhorlo: opponens digiti minimi", vols["FJ1482"] * DENSITY / mir["FJ1482"], "0.45")
check("atlas / mirakhorlo: dorsal interossei", vols["FJ1509"] * DENSITY / mir["di"], "0.37")

# Kerkhof 2017 thesis chapter Table 3 (full; one male donor, 60 y): MRI 3-D model volumes (mm^3).
check("atlas / kerkhof MRI: adductor pollicis (15 745 mm^3)", (vols["FJ1481"] + vols["FJ1515"]) * 1000 / 15745, "0.27")
check("atlas / kerkhof MRI: abductor digiti minimi (8 979 mm^3)", vols["FJ1466"] * 1000 / 8979, "0.20")
check("atlas / kerkhof MRI: opponens pollicis (4 292 mm^3)", vols["FJ1501"] * 1000 / 4292, "0.47")
check("atlas / kerkhof MRI: lumbricals 1-4 (4 100 mm^3)", vols["FJ1510"] * 1000 / 4100, "0.56")
check("atlas / kerkhof MRI: FPB + APB (13 484 mm^3)", (vols["FJ1514"] + vols["FJ1469"] + vols["FJ1483"]) * 1000 / 13484, "0.27")

# ---------------------------------------------------------------- 2. hand bones
note("2. hand bones: volume (cm^3) and largest vertex-to-vertex distance (mm)")
BONES = [
    ("FJ3350", "metacarpal 1", "47.9"),
    ("FJ3352", "metacarpal 2", "71.4"),
    ("FJ3354", "metacarpal 3", "68.8"),
    ("FJ3356", "metacarpal 4", "61.2"),
    ("FJ3358", "metacarpal 5", "56.8"),
    ("FJ3327", "proximal phalanx, thumb", "32.8"),
    ("FJ3322", "proximal phalanx, index", "41.4"),
    ("FJ3325", "proximal phalanx, middle", "45.6"),
    ("FJ3326", "proximal phalanx, ring", "42.5"),
    ("FJ3323", "proximal phalanx, little", "35.3"),
    ("FJ3303", "middle phalanx, index", "25.9"),
    ("FJ3306", "middle phalanx, middle", "31.0"),
    ("FJ3292", "middle phalanx, ring", "30.5"),
    ("FJ3304", "middle phalanx, little", "23.0"),
    ("FJ3198", "distal phalanx, thumb", "25.1"),
    ("FJ3193", "distal phalanx, index", "19.3"),
    ("FJ3196", "distal phalanx, middle", "18.8"),
    ("FJ3197", "distal phalanx, ring", "16.3"),
    ("FJ3194", "distal phalanx, little", "16.3"),
]
bone_vol = 0.0
for fid, label, plen in BONES:
    v, V = volume_cm3(fid)
    bone_vol += v
    check(f"{fid} {label}: largest extent (mm)", max_extent(V), plen)
CARPALS = ["FJ3383", "FJ3374", "FJ3390", "FJ3382", "FJ3388", "FJ3389", "FJ3361", "FJ3367"]
carp = sum(volume_cm3(f)[0] for f in CARPALS)
check("eight carpals: total volume (cm^3)", carp, "10.9")
check("metacarpals and phalanges: total volume (cm^3)", bone_vol, "39.6")
check("all 27 hand bones: total volume (cm^3)", carp + bone_vol, "50.5")
# Kerkhof thesis Table 4 (one male, 60 y, CT): MC3 9248 mm^3, MC1 3606 mm^3.
check("atlas MC3 volume / kerkhof MC3 (9 248 mm^3)", volume_cm3("FJ3354")[0] * 1000 / 9248, "0.61")

arith.summary()
