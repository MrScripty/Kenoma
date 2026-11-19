"""Small helpers for the jr6 CT measurements (numpy only; no scipy available).

PNG writing, 3-D connected-component labelling by label propagation, and
binary morphology by array shifts.
"""
import struct
import zlib

import numpy as np


def write_png(path, img):
    """Write a 2-D uint8 (grey) or (h, w, 3) uint8 array as PNG."""
    img = np.ascontiguousarray(img)
    if img.ndim == 2:
        colour, h, w = 0, img.shape[0], img.shape[1]
        rows = img
    else:
        colour, h, w = 2, img.shape[0], img.shape[1]
        rows = img.reshape(h, w * 3)
    raw = b"".join(b"\x00" + rows[i].tobytes() for i in range(h))

    def chunk(t, d):
        c = struct.pack(">I", len(d)) + t + d
        return c + struct.pack(">I", zlib.crc32(t + d) & 0xFFFFFFFF)

    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, colour, 0, 0, 0))
    png += chunk(b"IDAT", zlib.compress(raw, 6)) + chunk(b"IEND", b"")
    with open(path, "wb") as f:
        f.write(png)


def grey(a, lo, hi):
    return (np.clip((a.astype(np.float32) - lo) / (hi - lo), 0, 1) * 255).astype(np.uint8)


def _shifts(ndim):
    for ax in range(ndim):
        for s in (1, -1):
            yield ax, s


def shift(a, ax, s, fill):
    out = np.full_like(a, fill)
    src = [slice(None)] * a.ndim
    dst = [slice(None)] * a.ndim
    if s > 0:
        src[ax] = slice(0, -s)
        dst[ax] = slice(s, None)
    else:
        src[ax] = slice(-s, None)
        dst[ax] = slice(0, s)
    out[tuple(dst)] = a[tuple(src)]
    return out


def dilate(m, n=1):
    for _ in range(n):
        r = m.copy()
        for ax, s in _shifts(m.ndim):
            r |= shift(m, ax, s, False)
        m = r
    return m


def erode(m, n=1):
    for _ in range(n):
        r = m.copy()
        for ax, s in _shifts(m.ndim):
            r &= shift(m, ax, s, False)
        m = r
    return m


def label(mask, max_iter=100000):
    """6-connected labels by min-label propagation. Returns (labels, sizes dict)."""
    big = np.iinfo(np.int64).max
    lab = np.where(mask, np.arange(mask.size, dtype=np.int64).reshape(mask.shape), big)
    for _ in range(max_iter):
        new = lab.copy()
        for ax, s in _shifts(mask.ndim):
            np.minimum(new, shift(lab, ax, s, big), out=new)
        new[~mask] = big
        # pointer jumping speeds convergence
        flat = new.ravel()
        idx = np.nonzero(mask.ravel())[0]
        for _j in range(3):
            v = flat[idx]
            flat[idx] = np.minimum(v, flat[v])
        new = flat.reshape(mask.shape)
        if np.array_equal(new, lab):
            break
        lab = new
    lab[~mask] = -1
    u, inv, cnt = np.unique(lab[mask], return_inverse=True, return_counts=True)
    out = np.full(mask.shape, -1, dtype=np.int32)
    out[mask] = inv
    return out, cnt
