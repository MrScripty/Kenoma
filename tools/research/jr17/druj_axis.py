#!/usr/bin/env python3
"""Joint round 17: the forearm axis's distal point against the distal radio-ulnar joint's measured kinematics (numpy).

    .tools/opensim-env/bin/python3 -I tools/research/jr17/druj_axis.py [--grid] [--fit]

The forearm axis runs from the radial head's centre (`seating.forearm_point`) through the ulnar head, 1.9 mm dorsal
of the head's centre by the arm builder's sphere rule (`elbow-spec.toml` `[seated.forearm_axis]`, `matsuki2010`).
With the joint's contact built (`druj_contact.py`), the radius turned rigidly about that axis must stay on the ulnar
head's seat; this moves the axis's distal point by (dorsal, radial) mm square to it, the proximal end held, and reads
for each candidate, on the notch (the contact's patch, bone surface) against the fitted seat:

- the least bone space through the range (rigid turn) and its spread (largest less least);
- the seat's axis in the notch's frame (`druj_frame.Druj.head_in_notch`): the translation along the notch's dorsal
  direction from full supination to full pronation;
- the axis's offset from the head's centre by the builder's rule.

Residuals (each in measured SDs, constructed):
1. `matsuki2010` (abstract; 10 forearms of 5 men, 3-D CT): the axis 1.9 +/- 0.7 mm dorsal of the head's centroid.
2. The head's dorsal translation in the notch from supination to pronation: `matsuki2010` 3.9 +/- 1.5 mm.
3. The contact's spread through rotation: unresisted rotation loads the joint 2-10 N (`gordon2006jb`, abstract, 7
   cadavers, instrumented ulnar head); at the joint's measured stiffness across (`lamas2023` 17.7 N/mm) that is a
   spread of the bone space of (10 - 2) / 17.7 = 0.45 mm (derived), taken as one SD of a target 0.
Printed beside them: `li2026druj` (38 living wrists, 4-D CT: the head's centre on the notch -0.6 mm in supination,
-1.1 neutral, -2.8 pronation, volar +) and `olerud1988` (10 living wrists, MRI: the head 12.3 / 13.2 / 13.6 mm from
the notch's volar border in supination / neutral / pronation).
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import druj_frame as DF  # noqa: E402
import geometry as G  # noqa: E402

MATSUKI_OFFSET = (1.9, 0.7)
MATSUKI_TRANSLATION = (3.9, 1.5)
SPREAD_SD = (10.0 - 2.0) / 17.7  # mm


class Candidate:
    def __init__(self):
        with open(os.path.join(G.ROOT, "models", "arm", "elbow-druj.json")) as fh:
            self.contact = G.json.load(fh)
        self.d = DF.Druj(levels=1)
        notch = np.array(self.contact["notch"])
        layer = self.contact["layers_mm"]["notch"] * 1e-3
        self.N = notch[:, :3]
        # Back to the bone: the notch's points were moved out along the bone's normal; the seat's radius was moved
        # out by the head's layer.
        self.head = self.contact["head"]
        self.layer_head = self.contact["layers_mm"]["head"] * 1e-3
        self.layer_notch = layer
        self.mid = self.d.notch_mid

    def seat_gap(self, P):
        h = self.head
        p, a = np.array(h["point"]), np.array(h["axis"])
        q = P - p
        s = q @ a
        rho = np.linalg.norm(q - np.outer(s, a), axis=1)
        u = np.clip((s - h["profile_centre"]) / h["profile_half_width"], -1, 1)
        c = h["profile_coefficients"]
        r = c[0] + c[1] * u + c[2] * u * u
        # bone to bone: the cartilage surfaces' gap plus the two layers
        return rho - r + self.layer_notch + self.layer_head

    def evaluate(self, dorsal, radial):
        d = self.d
        distal_point = d.head_centre + d.dorsal * (d.offset()[0] * 1e-3) + d.radial * (d.offset()[1] * 1e-3)
        moved = distal_point + d.dorsal * (dorsal * 1e-3) + d.radial * (radial * 1e-3)
        axis = d.point - moved
        axis /= np.linalg.norm(axis)
        lo, hi = d.range
        spaces, along = [], []
        seat_point = np.array(self.head["point"])
        notch_dorsal = d.notch_dorsal
        for angle in d.angles(5):
            Rz = G.rodrigues(axis, np.radians(angle - d.reference))
            sh = d.point - Rz @ d.point
            P = (Rz @ self.N.T).T + sh
            spaces.append(1e3 * self.seat_gap(P).min())
            mid = Rz @ self.mid + sh
            q = seat_point - mid
            q -= axis * (q @ axis)
            along.append(1e3 * (q @ (Rz @ notch_dorsal)))
        off = d.head_centre - d.point
        foot = d.point + axis * (off @ axis)
        offset = foot - d.head_centre
        return {
            "least": min(spaces), "spread": max(spaces) - min(spaces), "spaces": spaces,
            # the head's dorsal travel from supination to pronation (the seat's axis against the notch's middle;
            # positive: dorsal in pronation, as measured)
            "translation": along[-1] - along[0],
            "along": along,
            "offset_dorsal": 1e3 * (offset @ d.dorsal), "offset_radial": 1e3 * (offset @ d.radial),
            "tilt_deg": np.degrees(np.arccos(np.clip(axis @ d.axis, -1, 1))),
        }

    def residuals(self, e):
        return np.array([(e["offset_dorsal"] - MATSUKI_OFFSET[0]) / MATSUKI_OFFSET[1],
                         (e["translation"] - MATSUKI_TRANSLATION[0]) / MATSUKI_TRANSLATION[1],
                         e["spread"] / SPREAD_SD])


def show(c, dorsal, radial):
    e = c.evaluate(dorsal, radial)
    z = c.residuals(e)
    print(f"move dorsal {dorsal:+.2f} radial {radial:+.2f} mm: axis {e['offset_dorsal']:+.2f} dorsal, "
          f"{e['offset_radial']:+.2f} radial of the head's centre; tilt {e['tilt_deg']:.2f} deg; least bone space "
          f"{e['least']:+.2f} mm, spread {e['spread']:.2f}; translation {e['translation']:+.2f} mm; residuals "
          f"{np.round(z, 2)}, misfit {float(z @ z):.2f}")
    return e, z


def main():
    c = Candidate()
    print("the model's axis:")
    e, _ = show(c, 0.0, 0.0)
    print("  rotation (deg) | bone space (mm) | the seat's axis along the notch's dorsal direction (mm)")
    for angle, s, a in zip(c.d.angles(5), e["spaces"], e["along"]):
        print(f"  {angle:+7.2f} | {s:+.2f} | {a:+.2f}")
    if "--grid" in sys.argv:
        for dr in np.arange(-3.0, 3.01, 1.0):
            for rr in np.arange(-3.0, 3.01, 1.0):
                show(c, dr, rr)
    if "--fit" in sys.argv:
        x = np.zeros(2)
        for _ in range(20):
            e = c.evaluate(*x)
            z = c.residuals(e)
            J = np.empty((3, 2))
            for k in range(2):
                dx = np.zeros(2)
                dx[k] = 0.05
                J[:, k] = (c.residuals(c.evaluate(*(x + dx))) - z) / 0.05
            step, *_ = np.linalg.lstsq(J, -z, rcond=None)
            x += np.clip(step, -1.0, 1.0)
            if np.abs(step).max() < 1e-3:
                break
        print("fitted:")
        e, z = show(c, *x)
        print("  rotation (deg) | bone space (mm) | the seat's axis along the notch's dorsal direction (mm)")
        for angle, s, a in zip(c.d.angles(5), e["spaces"], e["along"]):
            print(f"  {angle:+7.2f} | {s:+.2f} | {a:+.2f}")


if __name__ == "__main__":
    main()
