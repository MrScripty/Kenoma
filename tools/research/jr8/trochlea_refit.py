"""Joint round 8: refitting the trochlea's profile over its lateral extent.

The builder (crates/arm_builder/src/elbow.rs, fit_humerus) fits a degree-6
polynomial r(s) to the atlas humerus's vertices between the crest of the
medial flange and the crest of the lateral ridge (plus 1.5 mm), with points
taken only up to s = +3.0 mm of the hinge frame (elbow-spec.toml
trochlea_along_mm). Beyond the lateral crest the profile is a constructed
curvature ramp. This script asks, about the definition's fitted axis:

1. Where does the atlas's articular surface actually end laterally? Radius
   of the sampled surface (triangles 0.25 mm apart) against s, per angle
   sector, from the groove into the capitulotrochlear sulcus and the
   capitellum (2-D map, printed).
2. How well does a polynomial of degree 6-10 fit the vertices out to a given
   lateral end, and what radius does it give there, against the surface's
   own median (the fit's misfit per 1 mm band)?

Angles: about the axis from the humerus's anterior direction towards
proximal (0 anterior, -90 distal, +/-180 posterior); the fossa sector
40..140 is left out, as the builder does.

Run: python3 -I trochlea_refit.py <worktree root> [lateral end mm from groove ...]
numpy needed.
"""
import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from humerus_profile import load_obj, sample_surface  # noqa: E402
sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "ownmesh4"))
import variant_bones as VB  # noqa: E402

FOSSA = (40.0, 140.0)
WITHIN = 16.0e-3
TRIM = 1.0e-3


def frame(root):
    seated = json.loads(Path(VB.arm_path("elbow-seated.json")).read_text())
    h = seated["humeroulnar"]
    axis = np.array(h["axis"]) / np.linalg.norm(h["axis"])
    point = np.array(h["axis_point"])
    anterior = np.array(seated["joints"][0]["axis"])
    anterior = anterior - axis * (anterior @ axis)
    anterior /= np.linalg.norm(anterior)
    proximal = np.cross(axis, anterior)
    if proximal @ np.array(seated["joints"][1]["axis"]) < 0:
        proximal = -proximal
    return seated, axis, point, anterior, proximal


def cylindrical(p, axis, point, anterior, proximal):
    rel = p - point
    s = rel @ axis
    radial = rel - np.outer(s, axis)
    return s, np.linalg.norm(radial, axis=1), np.degrees(np.arctan2(radial @ proximal, radial @ anterior))


def model_profile(h, s):
    c, ce, hw = h["profile_coefficients"], h["profile_centre"], h["profile_half_width"]
    u = np.clip((s - ce) / hw, -1, 1)
    return sum(ck * u ** k for k, ck in enumerate(c))


def main():
    root = Path(sys.argv[1])
    ends = [float(v) for v in sys.argv[2:]] or [6.6, 8.0, 9.75, 11.7]
    seated, axis, point, anterior, proximal = frame(root)
    h = seated["humeroulnar"]
    base = root / "models/atlas/bodyparts3d/original/release4.0_isa_obj99"
    vs, fs = load_obj(VB.obj_path("FJ3368") or base / "FJ3368.obj", faces=True)
    s, r, th = cylindrical(vs, axis, point, anterior, proximal)
    near = (np.abs(s) < 0.04) & (r < 0.025)
    dense = sample_surface(vs, fs, near)
    ds_, dr, dth = cylindrical(dense, axis, point, anterior, proximal)
    groove = -6.0e-3  # the model's groove (least radius of the fitted profile), m
    # 1. Map: median radius (mm) per 1 mm of s and 20 degree sector.
    print("1. Atlas surface radius (mm), median per 1 mm section and 20 deg sector; s from the model's groove")
    sectors = list(range(-180, 180, 20))
    print("  s mm  " + " ".join(f"{a:+5d}" for a in sectors) + "   model bone r")
    for k in range(-2, 16):
        sc = groove + k * 1e-3
        row = []
        for a in sectors:
            m = (np.abs(ds_ - sc) <= 0.5e-3) & (dth >= a) & (dth < a + 20) & (dr < WITHIN)
            row.append(f"{1e3 * np.median(dr[m]):5.1f}" if m.sum() >= 5 else "    -")
        mr = 1e3 * model_profile(h, np.array([sc]))[0] - 0.96
        lo, hi = h["profile_centre"] - h["profile_half_width"], h["profile_centre"] + h["profile_half_width"]
        flag = "" if lo <= sc <= hi else " (ramp)"
        print(f"  {k:+4d}  " + " ".join(row) + f"   {mr:5.2f}{flag}")
    # 2. Fits of the vertices, as the builder takes them, out to each end.
    keep = near & (r < WITHIN) & ~((th >= FOSSA[0]) & (th <= FOSSA[1]))
    print("\n2. Polynomial fits to atlas vertices outside the fossa sector, medial crest - 1.5 mm to the lateral end + 1.5 mm")
    medial = h["profile_centre"] - h["profile_half_width"]
    for end_mm in ends:
        last = groove + end_mm * 1e-3
        for degree in (6, 8, 10):
            sel = keep & (s >= medial - 1.5e-3) & (s <= last + 1.5e-3)
            middle, half = 0.5 * (medial + last), 0.5 * (last - medial)
            uu = (s[sel] - middle) / half
            for _ in range(3):
                coef = np.polynomial.polynomial.polyfit(uu, r[sel], degree)
                err = r[sel] - np.polynomial.polynomial.polyval(uu, coef)
                ok = np.abs(err) < TRIM
                sel_idx = np.nonzero(sel)[0][ok]
                sel = np.zeros_like(sel)
                sel[sel_idx] = True
                uu = (s[sel] - middle) / half
            coef = np.polynomial.polynomial.polyfit(uu, r[sel], degree)
            err = r[sel] - np.polynomial.polynomial.polyval(uu, coef)
            bands = []
            for b in range(-14, int(end_mm) + 2, 2):
                m = np.abs(s[sel] - (groove + (b + 1) * 1e-3)) <= 1e-3
                bands.append(f"{1e3 * np.sqrt(np.mean(err[m] ** 2)):.2f}" if m.sum() >= 3 else "-")
            at_end = 1e3 * np.polynomial.polynomial.polyval(1.0, coef)
            grid = np.linspace(-1, 1, 2001)
            prof = np.polynomial.polynomial.polyval(grid, coef)
            gi = np.argmin(prof[(grid > -0.6) & (grid < 0.6)]) + np.argmax(grid > -0.6)
            print(f"  end +{end_mm:5.2f} mm, degree {degree:2d}: {sel.sum():3d} points, rms {1e3 * np.sqrt(np.mean(err ** 2)):.3f} mm; "
                  f"radius at the end {at_end:.2f} mm; groove {1e3 * prof[gi]:.2f} mm at {1e3 * (middle + grid[gi] * half):+.2f}; "
                  f"rms per 2 mm band from -14: {' '.join(bands)}")


if __name__ == "__main__":
    main()
