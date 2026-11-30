"""R48a: read frames of the MULTIS ultrasound cines (.IMA, JPEG-baseline multi-frame DICOM).

Run with the main checkout's seg-env Python (numpy, Pillow), isolated:
    PY -I tools/research/r48a/cine.py info  <file.IMA>
    PY -I tools/research/r48a/cine.py png   <file.IMA> <out dir> <frame> [<frame> ...]

`png` writes the image region of each frame as an 8-bit grey PNG for visual reading. Those PNGs
are scans: they stay in git-ignored local/ and are never committed.

As a module (loaded by path from the other r48a scripts):
    h = header(path); frames = fragments(path, h); img = decode(path, frames[k])  # 2-D uint8
    crop(h, img) -> the ultrasound region; mm_per_px(h).
Only the bytes actually downloaded are read; frames past a partial file's end are absent.
"""
import importlib.util
import io
import os
import struct
import sys

import numpy as np
from PIL import Image

_spec = importlib.util.spec_from_file_location("dicom_lite", os.path.join(os.path.dirname(os.path.abspath(__file__)), "dicom_lite.py"))
dicom_lite = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(dicom_lite)

S = dicom_lite.scalar


def header(path):
    h = dicom_lite.read_header(path)
    if S(h["transfer_syntax"]) != "1.2.840.10008.1.2.4.50":
        raise ValueError("expected JPEG baseline")
    return h


def fragments(path, h):
    """(offset, length) of each complete frame fragment present in the (possibly partial) file."""
    size = os.path.getsize(path)
    out = []
    with open(path, "rb") as f:
        pos = h["pixel_offset"]
        first = True
        while pos + 8 <= size:
            f.seek(pos)
            g, e, ln = struct.unpack("<HHI", f.read(8))
            if (g, e) == (0xFFFE, 0xE0DD):
                break
            if (g, e) != (0xFFFE, 0xE000):
                raise ValueError(f"unexpected tag at {pos}")
            if pos + 8 + ln > size:
                break
            if not first:
                out.append((pos + 8, ln))
            first = False  # the first item is the basic offset table
            pos += 8 + ln
    return out


def decode(path, frag):
    off, ln = frag
    with open(path, "rb") as f:
        f.seek(off)
        b = f.read(ln)
    if b[:2] != b"\xff\xd8":
        raise ValueError("fragment is not a JPEG stream")
    im = Image.open(io.BytesIO(b))
    im.draft("RGB", im.size)
    return np.asarray(im.convert("L"), dtype=np.uint8)


def region(h):
    return (int(S(h["region_x0"])), int(S(h["region_y0"])), int(S(h["region_x1"])), int(S(h["region_y1"])))


def crop(h, img):
    x0, y0, x1, y1 = region(h)
    return img[y0:y1 + 1, x0:x1 + 1]


def mm_per_px(h):
    dx, dy = float(S(h["delta_x_cm"])) * 10, float(S(h["delta_y_cm"])) * 10
    return dx, dy


if __name__ == "__main__":
    cmd, path = sys.argv[1], sys.argv[2]
    h = header(path)
    fr = fragments(path, h)
    if cmd == "info":
        dx, dy = mm_per_px(h)
        print(f"probe {S(h['transducer_data'])}, {S(h['frames'])} frames listed, {len(fr)} present, "
              f"{S(h['rows'])}x{S(h['cols'])}, region {region(h)}, {dx:.4f} x {dy:.4f} mm/px, "
              f"frame time {h.get('frame_time_ms', 'n/a')} ms, {S(h['transducer_frequency_khz'])} kHz")
    elif cmd == "png":
        out = sys.argv[3]
        os.makedirs(out, exist_ok=True)
        for k in map(int, sys.argv[4:]):
            a = crop(h, decode(path, fr[k]))
            name = os.path.basename(path).split(".")[0] + f"_f{k:03d}.png"
            Image.fromarray(a).save(os.path.join(out, name))
            print(os.path.join(out, name), a.shape)
    else:
        sys.exit(__doc__)
