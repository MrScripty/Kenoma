"""ST7: the face of MULTIS's two ultrasound probes, read from MULTIS's own probe meshes.

    <python with numpy> -I tools/research/st7/probe_face.py <dir with 14L5.stl and 9L4.stl>

The meshes are MULTIS's registration meshes of the Siemens 14L5 and 9L4 transducers
(`multis-probe-stl`: https://simtk.org/svn/multis/app/Registration/Probe%20STLS/, named by the MULTIS
wiki's LayeredModelDevelopment pages as the probes placed in their indentation models). They are
third-party data the model does not read directly, so they stay in git-ignored `local/` (fetch with
`tools/research/st7/fetch_probe_stl.sh`, which checks their sha256); only this script's derived
profile is committed (`out/probe_face.csv`, `out/probe_face.txt`).

Each mesh lies with its handle along y, the face at y = min, the array along x and the elevation
(the probe's thin direction) along z. MULTIS held the array along the limb (the image plane along the
limb, R25b), so the face's profile across the limb is its profile in z. The script:

1. sections the mesh by planes x = const at the stations `STATIONS` (inside the array's middle 70 %)
   and keeps each section's front (the least y in each 0.1 mm bin of z);
2. takes off a tilt of the mesh (a plane y = a + b x + c z fitted to the face's middle, |z| <= 1 mm,
   over all stations) so that the face's apex is the probe's own axis;
3. averages the stations and the two sides (+z, -z) into one profile h(s): the height of the face
   above its apex at a distance s across the limb from the probe's centre line;
4. reports the lens's radius (a circle fitted to |s| <= 3 mm), the local radius of curvature along the
   profile, and the face's width in contact at depths 0.25-8 mm (the chord where h(s) = depth).

The meshes are untrusted downloads: parsed as binary STL, nothing executed.
"""
import os
import struct
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "out")
STATIONS = np.arange(-15.0, 15.01, 2.5)  # mm along the array (x)
BIN = 0.1  # mm across (z)
STEP = 0.25  # mm, the committed profile's spacing


def read(path):
    data = open(path, "rb").read()
    count = struct.unpack("<I", data[80:84])[0]
    rows = np.frombuffer(
        data[84 : 84 + 50 * count],
        dtype=np.dtype([("n", "<f4", 3), ("v", "<f4", (3, 3)), ("a", "<u2")]),
    )
    return rows["v"].astype(float)


def section(tris, axis, level):
    d = tris[:, :, axis] - level
    out = []
    for i, j in ((0, 1), (1, 2), (2, 0)):
        m = (d[:, i] * d[:, j]) < 0
        s = d[m, i] / (d[m, i] - d[m, j])
        out.append(tris[m, i] + (tris[m, j] - tris[m, i]) * s[:, None])
    return np.concatenate(out)


def front(points, lo, hi):
    """The least y in each z bin (the face), as (z, y) rows."""
    rows = []
    for a in np.arange(lo, hi, BIN):
        m = (points[:, 2] >= a) & (points[:, 2] < a + BIN)
        if m.any():
            rows.append((a + 0.5 * BIN, points[m, 1].min()))
    return np.array(rows)


def profile(path):
    tris = read(path)
    y0 = tris[:, :, 1].min()
    half_thick = 0.5 * np.ptp(tris[:, :, 2])
    fronts = []
    for x in STATIONS:
        p = section(tris, 0, x)
        p = p[p[:, 1] < y0 + 14.0]
        f = front(p, -half_thick, half_thick)
        fronts.append(np.column_stack([np.full(len(f), x), f]))
    allf = np.concatenate(fronts)
    # The tilt: y = a + b x + c z + d z^2 over the face's middle.
    mid = np.abs(allf[:, 1]) <= 1.0
    A = np.column_stack([np.ones(mid.sum()), allf[mid, 0], allf[mid, 1], allf[mid, 1] ** 2])
    coef, *_ = np.linalg.lstsq(A, allf[mid, 2], rcond=None)
    a, b, c, _ = coef
    # Heights above the apex plane, by |s|, the stations and sides averaged.
    s_grid = np.arange(0.0, half_thick - 0.5, STEP)
    per_station = []
    for f in fronts:
        x, z, y = f[:, 0], f[:, 1], f[:, 2]
        h = y - (a + b * x + c * z)
        # Each side interpolated onto |s|, then the two sides averaged.
        sides = []
        for sign in (1.0, -1.0):
            m = sign * z >= -BIN
            order = np.argsort(sign * z[m])
            sides.append(np.interp(s_grid, (sign * z[m])[order], h[m][order]))
        per_station.append(0.5 * (sides[0] + sides[1]))
    per_station = np.array(per_station)
    h = per_station.mean(axis=0)
    h -= h[0]
    spread = per_station.std(axis=0)
    asym = []
    return s_grid, h, spread, (b, c), np.ptp(tris[:, :, 0]), 2 * half_thick


def radius_fit(s, h, limit):
    m = s <= limit
    # h = s^2 / (2R) near the apex (least squares through the apex).
    k = np.sum(h[m] * s[m] ** 2) / np.sum(s[m] ** 4)
    return 1.0 / (2.0 * k)


def local_radius(s, h, i, span=2):
    lo, hi = max(i - span, 0), min(i + span + 1, len(s))
    if hi - lo < 3:
        return float("nan")
    p = np.polyfit(s[lo:hi], h[lo:hi], 2)
    d1 = 2 * p[0] * s[i] + p[1]
    d2 = 2 * p[0]
    return (1 + d1 * d1) ** 1.5 / abs(d2) if abs(d2) > 1e-9 else float("inf")


def shape(s, lens, s1, edge, flank):
    """The face's height at |s| for the model's profile: a lens circle of radius `lens` out to `s1`,
    an edge arc of radius `edge` tangent to it, turning until the face slopes at `flank` (radians),
    then a straight flank. Tangent-continuous; mm."""
    s = np.abs(np.asarray(s, dtype=float))
    a1 = np.arcsin(min(s1 / lens, 1.0))
    h1 = lens - np.sqrt(lens * lens - s1 * s1)
    cx, cy = s1 - edge * np.sin(a1), h1 + edge * np.cos(a1)
    s2, h2 = cx + edge * np.sin(flank), cy - edge * np.cos(flank)
    out = np.empty_like(s)
    m1 = s <= s1
    out[m1] = lens - np.sqrt(lens * lens - s[m1] ** 2)
    m2 = (s > s1) & (s <= s2)
    out[m2] = cy - np.sqrt(np.maximum(edge * edge - (s[m2] - cx) ** 2, 0.0))
    m3 = s > s2
    out[m3] = h2 + (s[m3] - s2) * np.tan(flank)
    return out


def fit_shape(s, h, depth):
    from scipy.optimize import least_squares

    m = h <= depth
    def residual(p):
        return shape(s[m], *p) - h[m]
    best = None
    for lens0 in (15.0, 25.0, 50.0):
        for edge0 in (1.0, 3.0, 6.0):
            for s10 in (2.5, 3.5, 4.5):
                r = least_squares(residual, [lens0, s10, edge0, np.radians(60.0)],
                                  bounds=([12.0, 0.5, 0.2, np.radians(20)], [500.0, 11.0, 20.0, np.radians(85)]))
                if best is None or r.cost < best.cost:
                    best = r
    rms = np.sqrt(np.mean(residual(best.x) ** 2))
    return best.x, rms, m.sum()


def main():
    root = sys.argv[1]
    os.makedirs(OUT, exist_ok=True)
    lines = []
    table = {}
    for name in ("14L5", "9L4"):
        s, h, spread, tilt, length, thick = profile(os.path.join(root, f"{name}.stl"))
        table[name] = (s, h, spread)
        lines.append(f"{name}: mesh {length:.1f} mm along the array, {thick:.1f} mm across; tilt taken off "
                     f"{np.degrees(np.arctan(tilt[0])):.2f} deg along, {np.degrees(np.arctan(tilt[1])):.2f} deg across")
        for limit in (2.0, 3.0, 4.0):
            lines.append(f"  lens radius (circle through the apex, |s| <= {limit:.0f} mm): {radius_fit(s, h, limit):.1f} mm")
        lines.append("  s (mm)   h (mm)   station SD   slope (deg)   local radius (mm)")
        slope = np.degrees(np.arctan(np.gradient(h, s)))
        for i in range(0, len(s), 2):
            lines.append(f"  {s[i]:6.2f}  {h[i]:7.3f}  {spread[i]:7.3f}  {slope[i]:9.1f}  {local_radius(s, h, i):10.1f}")
        for depth in (4.0, 8.0):
            (lens, s1, edge, flank), rms, n = fit_shape(s, h, depth)
            lines.append(f"  model profile fitted to h <= {depth:.0f} mm ({n} points): lens radius {lens:.1f} mm to "
                         f"|s| {s1:.2f} mm, edge radius {edge:.2f} mm, flank {np.degrees(flank):.1f} deg; rms {rms*1e3:.0f} um")
            table.setdefault(name + "_fit", []).append((depth, lens, s1, edge, np.degrees(flank), rms))
        lines.append("  half-width in contact (the face's chord) at depth d below its apex:")
        for d in (0.1, 0.25, 0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0):
            if d <= h.max():
                lines.append(f"    d {d:4.2f} mm: {np.interp(d, h, s):5.2f} mm")
    text = "\n".join(lines)
    print(text)
    open(os.path.join(OUT, "probe_face.txt"), "w").write(text + "\n")
    with open(os.path.join(OUT, "probe_face_fit.csv"), "w") as f:
        f.write("probe,fitted_to_depth_mm,lens_radius_mm,lens_half_width_mm,edge_radius_mm,flank_deg,rms_mm\n")
        for name in ("14L5", "9L4"):
            for row in table.pop(name + "_fit"):
                f.write(name + "," + ",".join(f"{v:.4f}" for v in row) + "\n")
    with open(os.path.join(OUT, "probe_face.csv"), "w") as f:
        f.write("probe,s_mm,h_mm,station_sd_mm\n")
        for name, (s, h, spread) in table.items():
            for si, hi, sd in zip(s, h, spread):
                f.write(f"{name},{si:.2f},{hi:.4f},{sd:.4f}\n")


if __name__ == "__main__":
    main()
