"""The olecranon's support function against flexion, and the circle that matches it (elbow round E4).

Usage: python -I support_fit.py <repo root>

On the model's ulna (local/e4/olecranon_slab.npy from olecranon_proto.py;
plane frame e1 anterior, e2 proximal, mm about the flexion axis, atlas pose
at the reference flexion of 12.0 deg): the convex outline from the
olecranon's tip to each head's insertion, and for each flexion angle the
outline's reach along the humerus's posterior direction as the ulna sees it
(its support function). A tendon running down the back of the humerus and
pressing on the olecranon has that reach, plus half its thickness, as its
lever (approximately: the tendon's tilt is ignored). Prints the reach, the
circle with the same support (least squares over 0-130 deg), and both
levers with half keener2010's 6.8 mm.
"""
import sys

import numpy as np
from scipy.spatial import ConvexHull

root = sys.argv[1]
S = np.load(f"{root}/local/e4/olecranon_slab.npy")[:, :2] * 1e3
H = S[ConvexHull(S).vertices]
tip = np.array([-14.0, 12.9])  # the built ulna's tip (19.0 mm from the axis)
heads = {"long": np.array([-25.3, -3.1]), "lateral": np.array([-23.0, -4.1]), "medial": np.array([-18.8, -1.7])}
ref = 12.0
half = 3.4


def stretch(a, b):
    n = len(H)
    ia = int(np.argmin(np.linalg.norm(H - a, axis=1)))
    ib = int(np.argmin(np.linalg.norm(H - b, axis=1)))
    # the way round from a to b that does not pass the front of the bone
    fw, k = [H[ia]], ia
    while k != ib:
        k = (k + 1) % n
        fw.append(H[k])
    bw, k = [H[ia]], ia
    while k != ib:
        k = (k - 1) % n
        bw.append(H[k])
    path = fw if len(fw) <= len(bw) else bw
    pts = [a] + path + [b]
    dense = []
    for p, q in zip(pts[:-1], pts[1:]):
        for t in np.linspace(0, 1, 40, endpoint=False):
            dense.append(p + (q - p) * t)
    dense.append(b)
    return np.array(dense)


angles = np.arange(0, 131, 1.0)
for name, ins in heads.items():
    st = stretch(tip, ins)
    dirs = []
    for th in angles:
        a = -np.radians(th - ref)
        dirs.append(np.array([-np.cos(a), -np.sin(a)]))  # posterior (-e1) turned back by the flexion
    dirs = np.array(dirs)
    h = (st @ dirs.T).max(0)
    A = np.c_[dirs, np.ones(len(dirs))]
    cx, cy, R = np.linalg.lstsq(A, h, rcond=None)[0]
    fit = A @ [cx, cy, R]
    print(f"{name}: circle centre ({cx:.1f}, {cy:.1f}) mm, {np.hypot(cx, cy):.1f} from the axis, bone radius {R:.1f}, "
          f"support misfit max {np.abs(fit - h).max():.2f} mm; insertion {np.linalg.norm(ins - [cx, cy]):.1f} mm from its centre")
    # through the insertion: R = |ins - c|, fitted to the reach plus half the tendon
    from scipy.optimize import least_squares

    res = least_squares(lambda c: dirs @ c + np.linalg.norm(ins - c) - (h + half), x0=[cx, cy])
    c2 = res.x
    R2 = np.linalg.norm(ins - c2)
    fit2 = dirs @ c2 + R2
    print(f"   through the insertion: centre ({c2[0]:.1f}, {c2[1]:.1f}), {np.linalg.norm(c2):.1f} from the axis, "
          f"radius {R2:.1f}, misfit max {np.abs(fit2 - h - half).max():.2f} mm")
    for th in (0, 15, 30, 45, 60, 75, 90, 105, 120, 130):
        k = int(th)
        print(f"   {th:3d} deg: outline reach {h[k]:5.1f}, lever {h[k] + half:5.1f} (circle {fit[k] + half:5.1f}; "
              f"through the insertion {fit2[k]:5.1f})")
