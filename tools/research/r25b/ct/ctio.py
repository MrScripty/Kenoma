"""R25b CT helpers: loaders for the MULTIS in vitro CT on disk, PNG writing, shared HU windows.

Imported by the R25b `ct/` scripts (run with `MAIN/.tools/seg-env/bin/python -I`). Data: MULTIS in vitro CT
(CC BY 4.0; `multis-simtk`, `schimmoeller2020`; credit "MULTIS on SimTK, A. Erdemir and colleagues"), read only as
numbers from the main checkout's git-ignored `local/research-data/`:
  bone2-ct/d0NN_meta.json + d0NN_slices.i16   every 8th axial slice of the whole-arm CT (int16 HU, little-endian,
                                               shape (count, ny, nx); slice indices in the json's `z`)
  multis-ct/d00N_elbow.npy (005-007), multis-ct-r24b-d0NN/d0NN_elbow.npy (004, 008-012)
                                               200 contiguous 0.6 mm slices round the elbow, int16 HU, (200, 512, 512),
                                               with `<file>.z.npy` the slice indices in the whole-arm CT
"""
import json
import os
import struct
import zlib

import numpy as np

DONORS = ["004", "005", "006", "007", "008", "009", "010", "011", "012"]
DZ = 0.6
# HU windows (stated; fat after the usual CT adipose window, e.g. Yoshizumi 1999 / Kvist 1988: -190 to -30)
FAT = (-190.0, -30.0)
MUSCLE = (0.0, 100.0)   # soft tissue counted as muscle (task brief; roughly 0-100 HU)
BONE = 200.0            # bone (cortex) above this; marrow is filled in by hole filling of the bone mask
AIR = -500.0            # outside the body below this


def data_root(main):
    return os.path.join(main, "local", "research-data")


def meta(main, donor):
    with open(os.path.join(data_root(main), "bone2-ct", f"d{donor}_meta.json")) as f:
        return json.load(f)


def whole_arm(main, donor):
    """(meta, slices (count, ny, nx) int16, z indices)."""
    m = meta(main, donor)
    h = m["header"]
    nx, ny = int(h["nx"]), int(h["ny"])
    a = np.fromfile(os.path.join(data_root(main), "bone2-ct", f"d{donor}_slices.i16"), dtype="<i2")
    a = a.reshape(len(m["z"]), ny, nx)
    slope = h["scl_slope"] if h["scl_slope"] not in (0.0, None) else 1.0
    inter = h["scl_inter"] or 0.0
    if slope != 1.0 or inter != 0.0:
        a = (a * slope + inter).astype(np.float32)
    return m, a, np.array(m["z"])


def elbow_path(main, donor):
    r = data_root(main)
    p = os.path.join(r, "multis-ct", f"d{donor}_elbow.npy")
    if os.path.exists(p):
        return p
    return os.path.join(r, f"multis-ct-r24b-d{donor}", f"d{donor}_elbow.npy")


def elbow(main, donor):
    p = elbow_path(main, donor)
    v = np.load(p, allow_pickle=False, mmap_mode="r")
    z = np.load(p + ".z.npy", allow_pickle=False)
    return v, z


def demographics(main, donor):
    d = meta(main, donor)["demographics"]
    bmi = d["mass_kg"] / (d["height_cm"] / 100.0) ** 2
    return dict(sex=d["sex"][0], age=d["age_years"], height_cm=d["height_cm"], mass_kg=d["mass_kg"], bmi=bmi)


def grey(a, lo, hi):
    return (np.clip((np.asarray(a, float) - lo) / (hi - lo), 0, 1) * 255).astype(np.uint8)


def write_png(path, img):
    """img: (h, w) uint8 or (h, w, 3) uint8."""
    img = np.ascontiguousarray(img)
    if img.ndim == 2:
        img = np.stack([img] * 3, -1)
    h, w, _ = img.shape
    raw = b"".join(b"\x00" + img[y].tobytes() for y in range(h))

    def chunk(t, d):
        c = struct.pack(">I", len(d)) + t + d
        return c + struct.pack(">I", zlib.crc32(t + d) & 0xFFFFFFFF)

    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
                + chunk(b"IDAT", zlib.compress(raw, 6)) + chunk(b"IEND", b""))
