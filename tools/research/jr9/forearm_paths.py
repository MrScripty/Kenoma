"""Joint round 9: where the forearm's axial load paths attach on the atlas bones.

Writes models/arm/elbow-forearm-paths.json from the atlas radius (FJ3349) and
ulna (FJ3391) of BodyParts3D 4.0, moved into the seated pose of
models/arm/elbow-seated.json (the ulna's rigid move, and for the radius also
the seating's radius slide), and prints what it measured.

- Bone length: the extent of each mesh along the seated forearm axis.
- Interosseous membrane, central band (R18d section 2): two rods, the
  proximal and the distal part of the band, at shiode2024's attachments as
  percentages of each bone's length from its distal end (proximal part:
  radius 64 %, ulna 44 %; distal part: radius 53 %, ulna 29 %). At each
  level the attachment is the bone's surface point nearest the other bone's
  shaft line (its interosseous border; constructed rule): the shaft line is
  the least-squares line through the centroids of 2 mm slices over 20-80 %
  of the bone's length.
- The ulnar head's centre (where the wrist's ulnar share enters, through the
  TFCC): the centroid of the ulna's surface within 12 mm of its distal end
  (constructed rule).

Run: python3 -I forearm_paths.py <worktree root> [--write]
numpy needed.
"""
import json
import sys
from pathlib import Path

import numpy as np

ATLAS = "models/atlas/bodyparts3d/original/release4.0_isa_obj99"

# shiode2024 (full, CC BY), Results: attachments as % of bone length from distal.
SHIODE = {
    "proximal": {"radius": 0.64, "ulna": 0.44},
    "distal": {"radius": 0.53, "ulna": 0.29},
}


def load_obj(path, spacing=0.5e-3):
    """The mesh's surface sampled about `spacing` apart over its triangles
    (the atlas mesh has about 500 vertices per bone, too coarse to slice).
    Own-mesh stage 4a: with `KENOMA_BONES` set (`../ownmesh4/variant_bones.py`) an atlas radius, ulna or humerus is
    read from the variant mean-bones' fit inputs instead."""
    if Path(path).parent.name == Path(ATLAS).name:
        sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "ownmesh4"))
        import variant_bones
        path = variant_bones.obj_path(Path(path).stem) or path
    vs, fs = [], []
    for line in Path(path).read_text().splitlines():
        p = line.split()
        if p and p[0] == "v":
            vs.append([float(t) for t in p[1:4]])
        elif p and p[0] == "f":
            fs.append([int(t.split("/")[0]) - 1 for t in p[1:4]])
    a = np.array(vs)
    # Atlas axes (mm) to world axes (m): (x, y, z) -> (-y, z, -x), as the builder.
    world = np.c_[-a[:, 1], a[:, 2], -a[:, 0]] * 1e-3
    out = [world]
    for f in fs:
        a, b, c = world[f]
        n = int(np.ceil(max(np.linalg.norm(b - a), np.linalg.norm(c - a), np.linalg.norm(c - b)) / spacing))
        i, j = np.meshgrid(np.arange(n + 1), np.arange(n + 1))
        keep = i + j <= n
        u, v = i[keep] / n, j[keep] / n
        out.append(a + np.outer(u, b - a) + np.outer(v, c - a))
    return np.concatenate(out)


def shaft_line(vs, axis, lo, hi):
    s = vs @ axis
    cs = []
    for level in np.arange(lo, hi, 2e-3):
        keep = np.abs(s - level) < 1e-3
        if keep.sum() >= 6:
            cs.append(vs[keep].mean(0))
    cs = np.array(cs)
    centre = cs.mean(0)
    _, _, vt = np.linalg.svd(cs - centre)
    d = vt[0] if vt[0] @ axis > 0 else -vt[0]
    return centre, d


def nearest_to_line(vs, axis, level, line):
    s = vs @ axis
    keep = np.abs(s - level) < 1.5e-3
    pts = vs[keep]
    c, d = line
    rel = pts - c
    dist = np.linalg.norm(rel - np.outer(rel @ d, d), axis=1)
    return pts[np.argmin(dist)], dist.min()


def main():
    root = Path(sys.argv[1])
    write = "--write" in sys.argv
    seated = json.loads((root / "models/arm/elbow-seated.json").read_text())
    seat = seated["seating"]
    rot, tr = np.array(seat["ulna"]["rotation"]), np.array(seat["ulna"]["translation"])
    slide = np.array(seat["radius_slide"])
    axis = np.array(seat["forearm_axis"])  # towards the elbow
    ulna = load_obj(root / ATLAS / "FJ3391.obj") @ rot.T + tr
    radius = load_obj(root / ATLAS / "FJ3349.obj") @ rot.T + tr + slide
    ends = {}
    for name, vs in (("radius", radius), ("ulna", ulna)):
        s = vs @ axis
        ends[name] = (s.min(), s.max())
        print(f"{name}: length along the forearm axis {1e3 * (s.max() - s.min()):.1f} mm")
    lines = {}
    for name, vs in (("radius", radius), ("ulna", ulna)):
        lo, hi = ends[name]
        lines[name] = shaft_line(vs, axis, lo + 0.2 * (hi - lo), lo + 0.8 * (hi - lo))
    rods = []
    for part, at in SHIODE.items():
        pts = {}
        for name, vs, other in (("radius", radius, "ulna"), ("ulna", ulna, "radius")):
            lo, hi = ends[name]
            level = lo + at[name] * (hi - lo)
            p, d = nearest_to_line(vs, axis, level, lines[other])
            pts[name] = p
            print(f"  {part} band on the {name} at {100 * at[name]:.0f} % from distal: "
                  f"{np.round(1e3 * p, 2)} mm, {1e3 * d:.1f} mm from the {other}'s shaft line")
        v = pts["radius"] - pts["ulna"]
        length = np.linalg.norm(v)
        angle = np.degrees(np.arccos(abs(v @ axis) / length))
        print(f"  {part} band: length {1e3 * length:.1f} mm, {angle:.1f} deg from the forearm axis; "
              f"radius end {1e3 * ((pts['radius'] - pts['ulna']) @ axis):+.1f} mm proximal of the ulna end")
        rods.append({
            "name": f"iom_central_{part}",
            "on_radius": list(pts["radius"]),
            "on_ulna": list(pts["ulna"]),
        })
    lo, hi = ends["ulna"]
    s = ulna @ axis
    head = ulna[s < lo + 12e-3].mean(0)
    print(f"ulnar head centre {np.round(1e3 * head, 2)} mm")
    out = {
        "schema": 1,
        "note": "Written by tools/research/jr9/forearm_paths.py (joint round 9); positions in the seated reference pose, metres.",
        "bone_length": {k: hi_ - lo_ for k, (lo_, hi_) in ends.items()},
        "membrane": rods,
        "ulnar_head": list(head),
    }
    if write:
        path = root / "models/arm/elbow-forearm-paths.json"
        path.write_text(json.dumps(out, indent=2) + "\n")
        print(f"wrote {path}")


if __name__ == "__main__":
    main()
