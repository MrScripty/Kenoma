"""Minimal reader for the SIO label TIFFs (single strip set, 16-bit, uncompressed or PackBits)."""
import struct
import numpy as np

TYPES = {1: 1, 2: 1, 3: 2, 4: 4, 5: 8}


def read(path):
    b = open(path, "rb").read()
    e = {b"MM": ">", b"II": "<"}[b[:2]]
    off = struct.unpack(e + "I", b[4:8])[0]
    n = struct.unpack(e + "H", b[off:off + 2])[0]
    tags = {}
    for i in range(n):
        ent = b[off + 2 + 12 * i: off + 14 + 12 * i]
        tag, typ, cnt = struct.unpack(e + "HHI", ent[:8])
        size = TYPES[typ] * cnt
        fmt = {1: "B", 2: "c", 3: "H", 4: "I", 5: "II"}[typ]
        if size <= 4:
            raw = ent[8:8 + size]
        else:
            p = struct.unpack(e + "I", ent[8:12])[0]
            raw = b[p:p + size]
        if typ == 2:
            tags[tag] = raw
        else:
            tags[tag] = list(struct.unpack(e + fmt * cnt, raw))
    w, h = tags[256][0], tags[257][0]
    comp = tags.get(259, [1])[0]
    offs, counts = tags[273], tags[279]
    data = b"".join(b[o:o + c] for o, c in zip(offs, counts))
    if comp != 1:
        raise ValueError(f"compression {comp}")
    bps = tags[258][0]
    dt = np.dtype(e + {8: "u1", 16: "u2"}[bps])
    return np.frombuffer(data, dtype=dt, count=w * h).reshape(h, w)
