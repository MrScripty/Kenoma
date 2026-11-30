"""R50a: ECRB's elbow lever from a point origin, against ettema1998 and the model.

Reads no files; every input is printed in the report (docs/plans/accurate-arm-baseline/
reports/r50a-ecrb-elbow-lever.md). Run with `.tools/seg-env/bin/python -I tools/research/r50a/levers.py`.

A string from a point P on the humerus to a point far down the forearm, near the
forearm's line through the flexion axis, has the elbow lever
    r(theta) = h sin(theta) + a cos(theta)        (flexion positive)
where h is P's distance proximal of the axis and a its distance anterior of it, both
in the humerus's sagittal plane (tissue round 20, section 2.2). The far point's own
offset from the forearm's line and the medial offset are ignored (derived, rough).
"""

import math

import numpy as np

DEG = math.pi / 180.0

# ettema1998 Table 2, ECRB, read as flexion angles (the printed 120/95/70 are included
# angles; triceps' and brachioradialis' rows confirm it), flexion moment arm in mm.
ETTEMA = {
    "arm 1": [0.7, 1.3, 3.4],
    "arm 2": [13.9, 17.0, 15.8],
    "arm 3": [2.4, 11.3, 19.7],
}
ETTEMA_FLEXION = [60.0, 85.0, 110.0]

# The model's flexion axis relative to the lateral epicondyle EL (proximal, anterior),
# derived from tissue round 20's fit: h 11.0, a -7.7 mm is "6 mm above and 2 mm behind
# the lateral epicondyle", so the axis lies 5.0 mm distal and 5.7 mm anterior of EL.
AXIS_FROM_EL = (-5.0, 5.7)

# bernholt2020 Table 2 (10 M): ECRB footprint ends relative to EL (proximal, anterior).
BERNHOLT = {
    "proximal end": (0.1, 5.5),
    "midpoint (line model since stage 4b)": (-10.3, 11.85),
    "distal end (on the capsule)": (-20.7, 18.2),
}

# The line model's lever, forearm neutral, 0..130 deg in 10 deg steps (build report).
LINE_NEUTRAL = [4.9, 3.9, 2.8, 1.6, 0.3, -1.0, -2.2, -3.4, -4.4, -5.3, -6.1, -6.6, -6.9, -7.1]


def lever(h, a, flexion_deg):
    t = flexion_deg * DEG
    return h * math.sin(t) + a * math.cos(t)


def main():
    angles = np.array(ETTEMA_FLEXION) * DEG
    design = np.c_[np.sin(angles), np.cos(angles)]
    print("Point-origin fits to ettema1998 (h proximal, a anterior of the axis, mm):")
    rows = dict(ETTEMA)
    rows["mean of 3"] = list(np.mean(np.array(list(ETTEMA.values())), axis=0))
    for name, values in rows.items():
        (h, a), *_ = np.linalg.lstsq(design, np.array(values), rcond=None)
        residual = np.array(values) - design @ [h, a]
        el_p = h + AXIS_FROM_EL[0]
        el_a = a + AXIS_FROM_EL[1]
        print(
            f"  {name}: h {h:6.1f}  a {a:6.1f}  residuals {np.round(residual, 1)}"
            f"  -> EL + {el_p:.1f} proximal, {el_a:.1f} anterior"
        )
    print("\nLever of a point origin at bernholt2020's footprint (mm, flexion +):")
    show = [0, 30, 45, 60, 85, 90, 110, 120]
    print("  flexion      " + " ".join(f"{t:6.0f}" for t in show))
    for name, (p, an) in BERNHOLT.items():
        h = p - AXIS_FROM_EL[0]
        a = an - AXIS_FROM_EL[1]
        print(f"  {name}: " + " ".join(f"{lever(h, a, t):6.1f}" for t in show))
    print("\nMuscle-tendon length change from 0 to 90 deg (mm; + lengthens):")
    line = np.array(LINE_NEUTRAL[:10])
    print(f"  line model, neutral: {-np.trapezoid(line, dx=10 * DEG):.1f}")
    for name, (p, an) in BERNHOLT.items():
        h = p - AXIS_FROM_EL[0]
        a = an - AXIS_FROM_EL[1]
        # integral of h sin + a cos from 0 to pi/2 is h + a
        print(f"  point at {name}: {-(h + a):.1f}")
    for name, values in rows.items():
        mean_lever = float(np.mean(values))
        print(f"  ettema {name} mean lever held over 90 deg: {-mean_lever * 90 * DEG:.1f}")


if __name__ == "__main__":
    main()
