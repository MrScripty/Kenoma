#!/usr/bin/env python3
"""Joint round 17, decision 1: the distal radio-ulnar joint's cartilage contact, from the model's bones (numpy).

    .tools/opensim-env/bin/python3 -I tools/research/jr17/druj_contact.py [--write] [--head-layer MM] [--relaxed-gap]

Writes `models/arm/elbow-druj.json` with `--write` (read by `crates/biomech_arm/src/druj_contact.rs`):

1. **The sigmoid notch** (constructed): the radius's surface samples (three 4-way splits of each atlas triangle)
   within 20 mm of its distal end that come within a reach of the ulna's surface at some rotation of the joint's
   range on the seated forearm axis and face it (`druj_frame.Druj`). The reach is set so that the patch's area is
   the notch's measured articular area, 75.2 mm^2 (n-weighted: `yi2026` 63.1, 11 cadavers; `malone2016` 80.75, 24); its
   dorsal-volar extent is printed against `yi2026`'s 17.47 +/- 1.67 mm.
2. **The ulnar head's seat** (constructed): the ulna's surface samples within the same reach of the notch at some
   rotation, facing it. A surface of revolution (`biomech::joint::contact::Revolution`: an axis and a radius
   quadratic in the position along it) is fitted to them by Gauss-Newton on the axis's point, its direction the forearm axis's, with the
   profile by linear least squares at each step. Its radius is printed against `li2026druj`'s 8.3 mm (6.45-11, 38
   living wrists, 4-D CT).
3. **The cartilage**: the notch's layer 0.64 mm (`miyamura2020`, 17 cadaver wrists, mean), the head's layer
   `--head-layer` (default the notch's: the seat's layer was not found measured; judgement), the elbow's material (`kahmann2023` 6 MPa, Poisson's ratio 0.4) and pressure
   law (large strain, `bei2004`), and the elbow's contact damping. The head's surface is its bone fit moved out by its
   layer; each notch point its bone sample moved out along the bone's normal by the notch's layer. The foundation's
   thickness is the two layers' sum.
4. **The clearance** (derived; joint round 18, reports/joint-round18.md section 1): the seat's contact surface is
   set back so that, unloaded and turned rigidly through the range, the two cartilage surfaces just meet where they
   come closest (the least bone space through the range equals the two layers). The joint fit with the seat against
   its cartilage (`../jr15/joint_fit.py --druj-seat`) could not seat the atlas bones there without moving the forearm
   axis volar of the head (matsuki2010 -4 SD) and the head off the CT heads' place (+3.6 SD), so the clearance stands
   for that shape mismatch. Joint round 17 set the bone space at neutral to `li2026druj`'s relaxed gap (1.3 mm),
   a distance read on coronal images from the head's most radial point to the notch (0-4.5 mm), not the space where
   the cartilage meets; `--relaxed-gap` keeps that rule for comparison.
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import druj_frame as DF  # noqa: E402
import geometry as G  # noqa: E402

# The notch's articular area, n-weighted: yi2026 63.1 +/- 8.6 mm^2 (11 cadavers, 3-D scan and MRI) and malone2016
# 80.75 mm^2 (52.4-99.5; 24 cadavers, laser scan of the cartilage's outline): 75.2 mm^2 (derived).
NOTCH_AREA_MM2 = (63.1 * 11 + 80.75 * 24) / 35
NOTCH_LENGTH_MM = (17.47, 1.67)  # yi2026: dorsovolar length
NOTCH_LAYER_MM = 0.64          # miyamura2020: sigmoid notch cartilage 0.64 +/- 0.13 mm
HEAD_LAYER_MM = 0.64           # the ulnar head's seat: not found measured; taken as the notch's (judgement)
# The relaxed living joint's bone gap at the distal notch, 1.3 mm (li2026druj, abstract: 38 wrists, static 4-D CT,
# coronal; 2.0 mm with a clenched fist): joint round 17's clearance rule, kept as `--relaxed-gap` (not like for like).
RELAXED_GAP_MM = 1.3
OUT = os.path.join(G.ROOT, "models", "arm", "elbow-druj.json")


def sweep(d):
    """For each notch sample (radius) and seat sample (ulna): the least, over the rotations of the range, of its
    signed space from the other bone less that rotation's least space (0 for the point of closest approach). The
    notch and the seat are the samples within a reach of the joint's closest approach at some rotation."""
    distal_r = (d.RP @ d.axis) < min(d.r @ d.axis) + 0.020
    distal_u = (d.UP @ d.axis) < min(d.u @ d.axis) + 0.025
    R_idx = np.where(distal_r)[0]
    U_idx = np.where(distal_u)[0]
    near_r = np.full(len(d.RP), np.inf)
    near_u = np.full(len(d.UP), np.inf)
    UP, UN = d.UP[U_idx], d.UN[U_idx]
    for angle in d.angles(5):
        Rz, sh = d.turn(angle)
        P = (Rz @ d.RP[R_idx].T).T + sh
        N = (Rz @ d.RN[R_idx].T).T
        g, _ = G.signed_gap(P, UP, UN)
        g2, _ = G.signed_gap(UP, P, N)
        least = min(g.min(), g2.min())
        near_r[R_idx] = np.minimum(near_r[R_idx], g - least)
        near_u[U_idx] = np.minimum(near_u[U_idx], g2 - least)
    return near_r, near_u


def frame(axis):
    helper = np.array([1.0, 0, 0]) if abs(axis[0]) < 0.9 else np.array([0, 1.0, 0])
    e1 = np.cross(axis, helper)
    e1 /= np.linalg.norm(e1)
    return e1, np.cross(axis, e1)


def profile_fit(P, point, axis):
    q = P - point
    s = q @ axis
    rho = np.linalg.norm(q - np.outer(s, axis), axis=1)
    centre, half = 0.5 * (s.max() + s.min()), 0.5 * (s.max() - s.min())
    u = (s - centre) / half
    A = np.c_[np.ones_like(u), u, u * u]
    c, *_ = np.linalg.lstsq(A, rho, rcond=None)
    return c, centre, half, rho - A @ c


def fit_revolution(P, point0, axis0):
    """Gauss-Newton on the axis's point square to it, the axis's direction held at `axis0` (the seat is a narrow
    band, 115 deg of arc and 8 mm high, which cannot fix a tilt: freed, the fit turns the axis 38 deg)."""
    e1, e2 = frame(axis0)

    def unpack(x):
        return point0 + x[0] * e1 + x[1] * e2, axis0

    x = np.zeros(2)
    for _ in range(40):
        p, a = unpack(x)
        r0 = profile_fit(P, p, a)[3]
        J = np.empty((len(P), 2))
        for k in range(2):
            dx = np.zeros(2)
            dx[k] = 1e-6
            J[:, k] = (profile_fit(P, *unpack(x + dx))[3] - r0) / 1e-6
        step, *_ = np.linalg.lstsq(J, -r0, rcond=None)
        x += step
        if np.abs(step).max() < 1e-10:
            break
    p, a = unpack(x)
    c, centre, half, res = profile_fit(P, p, a)
    return p, a, c, centre, half, np.sqrt((res ** 2).mean())


def main():
    head_layer = HEAD_LAYER_MM
    if "--head-layer" in sys.argv:
        head_layer = float(sys.argv[sys.argv.index("--head-layer") + 1])
    d = DF.Druj(levels=3)
    print(f"reference rotation {d.reference:.2f} deg, range {d.range[0]:.1f} to {d.range[1]:.1f}; "
          f"head centre (builder's sphere rule) {d.head_radius * 1e3:.2f} mm, rms {d.head_rms * 1e3:.2f}; "
          f"axis offset from it: dorsal {d.offset()[0]:+.2f}, radial {d.offset()[1]:+.2f} mm")
    # The reach that gives the notch its measured area.
    near_r, near_u = sweep(d)
    order = np.argsort(near_r)
    cumulative = np.cumsum(d.RA[order]) * 1e6
    count = int(np.searchsorted(cumulative, NOTCH_AREA_MM2)) + 1
    reach = near_r[order[count - 1]]
    notch = near_r <= reach
    seat = near_u <= reach
    area = 1e6 * d.RA[notch].sum()
    Pn = d.RP[notch]
    length = 1e3 * np.ptp(Pn @ d.notch_dorsal)
    print(f"notch: reach {reach * 1e3:.2f} mm, {notch.sum()} samples, area {area:.1f} mm^2 (yi2026 63.1 +/- 8.6, malone2016 80.75; n-weighted 75.2), "
          f"dorsal-volar extent {length:.1f} mm (yi2026 {NOTCH_LENGTH_MM[0]} +/- {NOTCH_LENGTH_MM[1]}), "
          f"along the axis {1e3 * np.ptp(Pn @ d.axis):.1f} mm")
    Ps = d.UP[seat]
    seat_area = 1e6 * d.UA[seat].sum()
    # The seat's arc about the head's centre square to the axis.
    v = Ps - d.head_centre
    v -= np.outer(v @ d.axis, d.axis)
    ang = np.degrees(np.arctan2(v @ d.radial, v @ d.dorsal))
    print(f"seat: {seat.sum()} samples, area {seat_area:.1f} mm^2, arc about the head's centre "
          f"{np.ptp(np.unwrap(np.radians(np.sort(ang)))) * 180 / np.pi:.0f} deg")
    p, a, c, centre, half, rms = fit_revolution(Ps, d.head_centre, d.axis)
    tilt = np.degrees(np.arccos(abs(a @ d.axis)))
    print(f"seat revolution: radius {1e3 * c[0]:.2f} mm at the middle ({1e3 * (c[0] + c[1] + c[2]):.2f} distal end "
          f"of its range... see coefficients), coefficients (mm) {np.round(1e3 * c, 3)}, half-width "
          f"{1e3 * half:.2f} mm, rms {1e3 * rms:.3f} mm; its axis {tilt:.1f} deg from the forearm axis; "
          f"li2026druj head radius of curvature 8.3 mm (6.45-11)")
    off = d.offset(p)
    print(f"the forearm axis from the seat's axis at the head: dorsal {off[0]:+.2f}, radial {off[1]:+.2f} mm")
    # The bone-to-bone space of the notch's samples from the fitted seat (rigid turn), the check.
    rows = []
    for angle in d.angles(5):
        Rz, sh = d.turn(angle)
        P = (Rz @ Pn.T).T + sh
        q = P - p
        s = q @ a
        rho = np.linalg.norm(q - np.outer(s, a), axis=1)
        u = np.clip((s - centre) / half, -1, 1)
        r = c[0] + c[1] * u + c[2] * u * u
        rows.append((angle, 1e3 * (rho - r).min()))
    print("rigid turn: rotation (deg) | least bone space, notch from the fitted seat (mm)")
    for angle, g in rows:
        print(f"  {angle:+7.2f} | {g:+.2f}")
    total = NOTCH_LAYER_MM + head_layer
    space0 = min(rows, key=lambda r: abs(r[0]))[1]
    least = min(g for _, g in rows)
    clearance = RELAXED_GAP_MM - space0 if "--relaxed-gap" in sys.argv else total - least
    rule = "li2026druj relaxed gap at neutral" if "--relaxed-gap" in sys.argv else "the layers meet at the closest"
    print(f"clearance {clearance:.2f} mm ({rule}); the "
          f"cartilage surfaces at their closest through the range stand {least + clearance - total:+.2f} mm apart "
          f"(bone space {least:+.2f} less the layers {total:.2f}), at neutral {space0 + clearance - total:+.2f}")
    if "--write" in sys.argv:
        points = Pn + d.RN[notch] * (NOTCH_LAYER_MM * 1e-3)
        out = {
            "schema": 1,
            "note": ("Written by tools/research/jr17/druj_contact.py (joint round 17); do not edit. The distal "
                     "radio-ulnar joint's cartilage contact in the seated elbow's reference pose (metres, the seated "
                     "world): the ulnar head's seat as a surface of revolution (its bone fitted, moved out by the "
                     "head's cartilage layer) on the ulna, and the sigmoid notch's cartilage surface as points with "
                     "areas on the radius (the atlas notch moved out along its normal by the notch's layer)."),
            "head": {
                "point": list(np.round(p, 10)),
                "axis": list(np.round(a, 10)),
                "profile_centre": round(float(centre), 10),
                "profile_half_width": round(float(half), 10),
                "profile_coefficients": [round(float(c[0] + head_layer * 1e-3), 10), round(float(c[1]), 10),
                                         round(float(c[2]), 10)],
            },
            "notch": [[round(float(x), 10) for x in pt] + [float("%.6e" % ar)]
                      for pt, ar in zip(points, d.RA[notch])],
            "layers_mm": {"notch": NOTCH_LAYER_MM, "head": head_layer},
            "clearance_mm": round(float(clearance), 4),
            "cartilage": {"youngs_modulus": 6.0e6, "poisson_ratio": 0.4, "thickness": round(total * 1e-3, 9),
                          "large_strain": True, "damping": 8.0e7, "damping_depth": 1.0e-4},
            "fit": {"reach_mm": round(reach * 1e3, 4), "notch_area_mm2": round(area, 2),
                    "notch_dorsal_volar_mm": round(length, 2), "seat_rms_mm": round(rms * 1e3, 4),
                    "seat_radius_mm": round(float(c[0]) * 1e3, 3)},
        }
        with open(OUT, "w") as fh:
            json.dump(out, fh, indent=1)
            fh.write("\n")
        print(f"wrote {os.path.relpath(OUT, G.ROOT)}: {len(out['notch'])} notch points, layers "
              f"{NOTCH_LAYER_MM} + {head_layer} mm")


if __name__ == "__main__":
    main()
