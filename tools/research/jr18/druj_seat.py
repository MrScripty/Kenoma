"""Joint round 18, decision 1: the distal radio-ulnar joint's seat against its cartilage, as relations of the joint fit
(`../jr15/joint_fit.py --druj-seat`; numpy).

The lead's decision (2026-11-28): put the ulnar head's seat and its cartilage into the joint fit as one weighted fit,
with `matsuki2010`'s offset as a relation, so that the contact needs no separate clearance (joint round 17's 2.22 mm).

Frame. The joint fit works in atlas millimetres. The seated elbow carries the ulna (and the radius and hand on it) by
`seating.ulna` and slides the radius by `seating.radius_slide`; undoing the ulna's carriage leaves the model's ulna at
the atlas ulna plus the fit's correction `u` (`joint_fit.Model.u`) and the radius at the atlas radius plus the slide
(`joint_fit.Model.slide`). Everything here is in that frame, read from the built model (`models/arm/bones/ulna.obj`,
`elbow-seated.json`, through `../jr17/druj_frame.py`) and moved by the change of `u` from the built fit's.

Unknowns (besides the fit's c, dr, dv, which move the head, and with it the axis's distal point, which the arm builder
places from the head's fitted centre, `elbow-spec.toml` `[seated.forearm_axis]`):
  ad, ar  the axis's distal point moved square to the axis, dorsally and radially, mm, from where the built model
          has it (joint round 17's `druj_axis.py` rule); the proximal end held at the radial head's centre.

Relations (each (model - measured mean) / measured SD):
  1. `matsuki2010`'s offset of the axis from the head's centre, 1.9 +/- 0.7 mm dorsal (abstract; 10 forearms of 5
     men, 3-D CT), read as `druj_frame.Druj.offset` reads it (the foot of the head's sphere-rule centre on the axis);
  2. `matsuki2010`'s dorsal translation of the head in the notch from full supination to full pronation, 3.9 +/- 1.5
     mm (the head's centre against the notch's middle along the notch's dorsal direction, as `druj_frame`);
  3. the spread of the least bone space through the range against 0, 0.45 mm per SD (joint round 17, derived:
     `gordon2006jb`'s 2-10 N in unresisted rotation over `lamas2023`'s 17.7 N/mm across the joint);
  4. the seat: the least bone space through the range against the cartilage the joint carries, the sigmoid notch's
     0.64 +/- 0.13 mm (`miyamura2020`) plus the head's (judged equal to the notch's: not found measured), 1.28 mm,
     SD 0.18 (the two SDs combined; derived). Where the cartilage surfaces just meet, unloaded, the bones stand that
     far apart; so the contact built on these bones needs no clearance.

The bone space at a rotation is the soft minimum (tau 0.03 mm, as the joint fit's) of the signed distances between
the notch's samples (the radius's surface within 20 mm of its distal end that comes within 2.5 mm of the ulna at some
rotation, `druj_frame`) and the ulna's distal 25 mm, signed by the nearer sample's outward normal.
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "jr17"))
import druj_frame as DF  # noqa: E402
import geometry as G  # noqa: E402

TAU = 0.03
MATSUKI_OFFSET = (1.9, 0.7, "matsuki2010 (abstract): 10 forearms of 5 men, 3-D CT")
MATSUKI_TRANSLATION = (3.9, 1.5, "matsuki2010 (abstract): supination to pronation")
SPREAD_SD = (10.0 - 2.0) / 17.7
NOTCH_LAYER = (0.64, 0.13, "miyamura2020 (abstract): 17 cadaver wrists")
# The ulnar head's seat's layer: not found measured (joint rounds 16-18; Buck 2010's MRI arthrography is closed and
# listed in data-requests); taken as the notch's (judged), with the notch's SD.
HEAD_LAYER = (0.64, 0.13, "judged equal to the notch's (not found measured)")
CARTILAGE = (NOTCH_LAYER[0] + HEAD_LAYER[0], float(np.hypot(NOTCH_LAYER[1], HEAD_LAYER[1])))
ANGLE_STEP = 10


def to_atlas(R, t, X):
    """Seated-world metres (ulna's carriage R, t) to the atlas frame, mm."""
    return 1e3 * ((X - t) @ R) @ G.W


def vec_to_atlas(R, v):
    return (v @ R) @ G.W


class DrujSeat:
    def __init__(self, u_built):
        d = DF.Druj(levels=2)
        s = G.seating()
        R, t = np.array(s["ulna"]["rotation"]), np.array(s["ulna"]["translation"])
        slide = np.array(s["radius_slide"])
        self.u_built = np.asarray(u_built, float)
        self.reference = d.reference
        lo, hi = d.range
        self.angles = sorted(set([lo, hi] + [a for a in range(-80, 80, ANGLE_STEP) if lo < a < hi]))
        # the radius in the seated world is slid; in the ulna's atlas frame it is the atlas radius plus the slide
        self.fp = to_atlas(R, t, d.point)
        self.axis0 = vec_to_atlas(R, d.axis)
        self.H = to_atlas(R, t, d.head_centre)
        q = self.H - self.fp
        self.foot0 = self.fp + self.axis0 * (q @ self.axis0)
        self.dorsal = vec_to_atlas(R, d.dorsal)
        self.radial = vec_to_atlas(R, d.radial)
        self.notch_mid = to_atlas(R, t, d.notch_mid)
        self.notch_dorsal = vec_to_atlas(R, d.notch_dorsal)
        m = d.notch_mask
        self.NP = to_atlas(R, t, d.RP[m])
        self.NN = vec_to_atlas(R, d.RN[m])
        distal = (d.UP @ d.axis) < min(d.u @ d.axis) + 0.025
        self.UP = to_atlas(R, t, d.UP[distal])
        self.UN = vec_to_atlas(R, d.UN[distal])
        self.slide_check = 1e3 * float(np.linalg.norm(slide))

    def evaluate(self, u, ad, ar):
        du = np.asarray(u, float) - self.u_built
        H = self.H + du
        Pd = self.foot0 + du + ad * self.dorsal + ar * self.radial
        e = self.fp - Pd
        e /= np.linalg.norm(e)
        U, UN = self.UP + du, self.UN
        spaces, along = [], []
        for angle in self.angles:
            Rz = G.rodrigues(e, np.radians(angle - self.reference))
            P = (self.NP - self.fp) @ Rz.T + self.fp
            N = self.NN @ Rz.T
            g1, _ = G.signed_gap(P, U, UN)
            g2, _ = G.signed_gap(U, P, N)
            vals = np.concatenate([g1, g2])
            m = vals.min()
            spaces.append(float(m - TAU * np.log(np.exp(-(vals - m) / TAU).sum())))
            mid = Rz @ (self.notch_mid - self.fp) + self.fp
            q = H - mid
            q -= e * (q @ e)
            along.append(float(q @ (Rz @ self.notch_dorsal)))
        q = H - self.fp
        foot = self.fp + e * (q @ e)
        off = foot - H
        sp = np.array(spaces)
        least = float(sp.min() - TAU * np.log(np.exp(-(sp - sp.min()) / TAU).sum()))
        return {"spaces": spaces, "least": least, "spread": float(sp.max() - sp.min()),
                "translation": along[-1] - along[0], "offset_dorsal": float(off @ self.dorsal),
                "offset_radial": float(off @ self.radial)}

    @staticmethod
    def relations():
        """(name, kind, mean, sd) rows for the joint fit: those named by `--druj-relations K,...` (of offset,
        translation, spread, seat; all four by default). For a rigid turn the translation is the head centre's
        offset from the axis carried through the arc (about 2 x offset x sin(81 deg)), so offset and translation
        weigh one measurement twice; the report's adopted run weighs the offset and the seat."""
        kinds = (sys.argv[sys.argv.index("--druj-relations") + 1].split(",") if "--druj-relations" in sys.argv
                 else ["offset", "translation", "spread", "seat"])
        return [r for r in DrujSeat._all() if r[1][len("druj_"):] in kinds]

    @staticmethod
    def _all():
        return [
            ("axis offset dorsal of the ulnar head's centre (matsuki2010)", "druj_offset", MATSUKI_OFFSET[0],
             MATSUKI_OFFSET[1]),
            ("ulnar head's dorsal translation in the notch, supination to pronation (matsuki2010)",
             "druj_translation", MATSUKI_TRANSLATION[0], MATSUKI_TRANSLATION[1]),
            ("spread of the DRUJ bone space through the range", "druj_spread", 0.0, SPREAD_SD),
            ("least DRUJ bone space through the range against the cartilage (miyamura2020 + judged head layer)",
             "druj_seat", CARTILAGE[0], CARTILAGE[1]),
        ]

    @staticmethod
    def value(kind, e):
        return {"druj_offset": e["offset_dorsal"], "druj_translation": e["translation"],
                "druj_spread": e["spread"], "druj_seat": e["least"]}[kind]


def main():
    """Print the built model's readings (a check of the frames)."""
    with open(os.path.join(HERE, "..", "jr15", "out_joint_fit.json")) as fh:
        fit = json.load(fh)
    print("built fit:", fit["scalars_mm"])
    seat = DrujSeat(np.zeros(3))
    e = seat.evaluate(np.zeros(3), 0.0, 0.0)
    print(f"least bone space {e['least']:+.2f} mm, spread {e['spread']:.2f}, translation {e['translation']:+.2f}, "
          f"offset {e['offset_dorsal']:+.2f} dorsal / {e['offset_radial']:+.2f} radial; angles {seat.angles}")
    print("spaces", np.round(e["spaces"], 2))
    print(f"slide {seat.slide_check:.2f} mm; target cartilage {CARTILAGE[0]:.2f} +/- {CARTILAGE[1]:.2f}")


if __name__ == "__main__":
    main()
