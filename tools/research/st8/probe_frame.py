"""ST8: the axes of MULTIS's probe meshes, as placed in MULTIS's own models (standard library only).

    python3 -I tools/research/st8/probe_frame.py <main checkout>/local/research-data/multis-probe-stl-st7

MULTIS's registration folder holds each probe's mesh twice: `14L5.stl` and `14L5.transformed.stl` (and the
9L4's), `multis-probe-stl`. For each, prints the bounding box and the extent of the face (the vertices within
1 mm of the lowest point along each axis), so that the frame the transformed copy is in can be read: which axis
is normal to the face, which runs along the array (45 mm) and which across it (8 or 15 mm). The meshes are
third-party data kept in git-ignored local/; nothing of them is written.
"""
import os
import struct
import sys


def vertices(path):
    with open(path, "rb") as fh:
        fh.read(80)
        (count,) = struct.unpack("<I", fh.read(4))
        out = []
        for _ in range(count):
            rec = fh.read(50)
            v = struct.unpack("<12fH", rec)
            out.extend([v[3:6], v[6:9], v[9:12]])
        return out


def main():
    root = sys.argv[1]
    for name in ("14L5.stl", "14L5.transformed.stl", "9L4.stl", "9L4.transformed.stl"):
        pts = vertices(os.path.join(root, name))
        lo = [min(p[i] for p in pts) for i in range(3)]
        hi = [max(p[i] for p in pts) for i in range(3)]
        print(f"{name}: x {lo[0]:.1f} to {hi[0]:.1f}, y {lo[1]:.1f} to {hi[1]:.1f}, z {lo[2]:.1f} to {hi[2]:.1f} "
              f"(extent {hi[0] - lo[0]:.1f} x {hi[1] - lo[1]:.1f} x {hi[2] - lo[2]:.1f})")
        for axis in range(3):
            for end, sign in ((lo[axis], 1.0), (hi[axis], -1.0)):
                near = [p for p in pts if sign * (p[axis] - end) < 1.0]
                spans = [max(p[i] for p in near) - min(p[i] for p in near) for i in range(3)]
                print(f"   within 1 mm of {'xyz'[axis]} = {end:.1f}: {len(near)} vertices, spans "
                      f"x {spans[0]:.1f}, y {spans[1]:.1f}, z {spans[2]:.1f}")


if __name__ == "__main__":
    main()
