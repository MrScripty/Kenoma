"""A strip of axial slices, to pick a bone's end by eye.

Usage: python3 -I strip.py <data dir> <donor> <first> <last> <cx> <cy> <half> <out png>

Standard library only. Renders the fetched slices <first>..<last> (positions
in the fetched set, as walls.py numbers them) side by side, each cropped to
the square of half-width <half> pixels round (<cx>, <cy>), window -300 to
1800 HU, in order from left to right. walls.py prints the forearm's and
humerus's runs and its automatic ends; the strips round them are what the
picked ends in run.sh were read from.
"""
import array
import json
import os
import struct
import sys
import zlib


def main():
    data_dir, donor = sys.argv[1], sys.argv[2]
    first, last, cx, cy, half = (int(v) for v in sys.argv[3:8])
    out = sys.argv[8]
    with open(os.path.join(data_dir, f"d{donor}_meta.json")) as f:
        meta = json.load(f)
    nx, ny = int(meta["header"]["nx"]), int(meta["header"]["ny"])
    slope = meta["header"]["scl_slope"] or 1.0
    inter = meta["header"]["scl_inter"] or 0.0
    vol = array.array("h")
    with open(os.path.join(data_dir, f"d{donor}_slices.i16"), "rb") as f:
        vol.frombytes(f.read())
    if sys.byteorder != "little":
        vol.byteswap()
    lo, hi = -300.0, 1800.0
    size = 2 * half
    tiles = list(range(first, last + 1))
    rows = []
    for y in range(cy - half, cy + half):
        row = []
        for i in tiles:
            base = i * nx * ny
            for x in range(cx - half, cx + half):
                if 0 <= x < nx and 0 <= y < ny:
                    v = vol[base + y * nx + x] * slope + inter
                    row.append(max(0, min(255, int((v - lo) * 255 / (hi - lo)))))
                else:
                    row.append(0)
            row += [255, 255]
        rows.append(row)
    w, h = len(rows[0]), len(rows)
    raw = b"".join(b"\x00" + bytes(r) for r in rows)

    def chunk(t, d):
        c = struct.pack(">I", len(d)) + t + d
        return c + struct.pack(">I", zlib.crc32(t + d) & 0xFFFFFFFF)

    with open(out, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 0, 0, 0, 0))
                + chunk(b"IDAT", zlib.compress(raw, 6)) + chunk(b"IEND", b""))


if __name__ == "__main__":
    main()
