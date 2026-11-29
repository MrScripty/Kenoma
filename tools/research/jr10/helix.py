"""Joint round 10: the trochlear groove's helix on MULTIS CT.

Usage: python3 -I helix.py <d005_map.npz> [<d006_map.npz> ...]

Reads joint round 7's ray maps (tools/research/jr7/ct_notch_map.py: for each
1 mm section square to the fitted trochlear axis, the humeral bone's radius
in 1-degree bins, `hum_r`, and the ulna's nearest radius, `rmin`) and finds,
for each angle about the axis, where along the axis the groove is deepest:

- the humeral groove's floor: the vertex of a parabola fitted to the humeral
  radius across the sections where the ulna's notch faces the humerus within
  4 mm (the trochlea, not the capitellum);
- the notch's guiding ridge: the same for the ulna's nearest radius (`rmin`).

Results (2026-11-19): floor +0.02, +2.39, +0.54 mm per 100 deg (rms about
the line 1.04, 0.34, 0.97 mm); ridge -1.07, +0.66, +0.17 mm per 100 deg, for
donors 005, 006, 007.

A straight line fitted to position against angle gives the helix's pitch,
mm along the axis per 100 degrees of the arc (positive: towards the
lateral side, `lateral` in the map, as the angle grows towards anterior,
which is flexion's direction of the ulna's contact on the trochlea).
Angles with fewer than 5 sections of data are skipped. Computed here.
"""
import sys

import numpy as np


def floor_track(s, r, angles):
    out = []
    for a in angles:
        col = r[:, a]
        ok = np.isfinite(col)
        if ok.sum() < 5:
            continue
        ss, cc = s[ok], col[ok]
        # The groove's profile across the axis: a parabola fitted to every
        # facing section; its vertex is the floor (skipped if not concave up
        # or outside the sections).
        c2, c1, _ = np.polyfit(ss, cc, 2)
        if c2 <= 0:
            continue
        vertex = -c1 / (2 * c2)
        if ss.min() < vertex < ss.max():
            out.append((a - 180, vertex))
    return np.array(out)


def fit(track):
    if len(track) < 10:
        return np.nan, np.nan, len(track)
    a, s = track[:, 0], track[:, 1]
    p, res, *_ = np.polyfit(a, s, 1, full=True)
    rms = float(np.sqrt(res[0] / len(a))) if len(res) else 0.0
    return 100.0 * p[0], rms, len(a)


def main():
    for path in sys.argv[1:]:
        m = np.load(path)
        s, hum, ulna = m["s"], m["hum_r"].copy(), m["rmin"].copy()
        lateral = float(m["lateral"])
        s = s * lateral  # positive towards lateral
        order = np.argsort(s)
        s, hum, ulna = s[order], hum[order], ulna[order]
        # The trochlea: sections and angles where the ulna faces the humerus
        # within 4 mm of the humeral bone.
        facing = np.isfinite(ulna) & np.isfinite(hum) & (ulna - hum < 4.0)
        hum = np.where(facing, hum, np.nan)
        ulna = np.where(facing, ulna, np.nan)
        angles = [a for a in range(360) if facing[:, a].sum() >= 5]
        for name, r in (("humeral groove floor", hum), ("notch guiding ridge", ulna)):
            track = floor_track(s, r, angles)
            pitch, rms, n = fit(track)
            span = (track[:, 0].min(), track[:, 0].max()) if len(track) else (np.nan, np.nan)
            print(f"{path}: {name}: {pitch:+.2f} mm per 100 deg towards lateral (rms {rms:.2f} mm, "
                  f"{n} angles, {span[0]:.0f} to {span[1]:.0f} deg)")


if __name__ == "__main__":
    main()
