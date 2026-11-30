"""R48a: a minimal, read-only DICOM reader for the MULTIS ultrasound cine files (.IMA).

Standard library only (no pydicom in the project's environments). It parses the data set as data:
nothing in the file is executed. It handles explicit-VR little endian (the files' transfer syntax),
sequences of defined or undefined length, and native (uncompressed) multi-frame pixel data.

Usage:
    python3 -I tools/research/r48a/dicom_lite.py <file.IMA>      # prints the header tags used here

As a module (from the other r48a scripts, loaded by path): `read_header(path)` returns a dict of
the tags below plus `pixel_offset` (byte offset of the first frame); `frame(path, h, k)` returns
frame k as a list of rows of 8-bit grey values (luminance for RGB).
"""
import struct
import sys

VR_LONG = {b"OB", b"OW", b"OF", b"SQ", b"UT", b"UN", b"OD", b"OL", b"UC", b"UR", b"OV", b"SV", b"UV"}
WANT = {
    (0x0002, 0x0010): "transfer_syntax",
    (0x0008, 0x0060): "modality",
    (0x0008, 0x0070): "manufacturer",
    (0x0008, 0x1090): "model",
    (0x0018, 0x5010): "transducer_data",
    (0x0018, 0x1063): "frame_time_ms",
    (0x0018, 0x6031): "transducer_type",
    (0x0028, 0x0002): "samples_per_pixel",
    (0x0028, 0x0004): "photometric",
    (0x0028, 0x0006): "planar_configuration",
    (0x0028, 0x0008): "frames",
    (0x0028, 0x0010): "rows",
    (0x0028, 0x0011): "cols",
    (0x0028, 0x0100): "bits_allocated",
    (0x0018, 0x6018): "region_x0",
    (0x0018, 0x601A): "region_y0",
    (0x0018, 0x601C): "region_x1",
    (0x0018, 0x601E): "region_y1",
    (0x0018, 0x6024): "unit_x",
    (0x0018, 0x6026): "unit_y",
    (0x0018, 0x602C): "delta_x_cm",
    (0x0018, 0x602E): "delta_y_cm",
    (0x0018, 0x6030): "transducer_frequency_khz",
    (0x0018, 0x6012): "region_spatial_format",
    (0x0018, 0x6014): "region_data_type",
}


def _value(vr, raw):
    if vr in (b"US",):
        return [struct.unpack_from("<H", raw, i)[0] for i in range(0, len(raw) - 1, 2)]
    if vr in (b"UL",):
        return [struct.unpack_from("<I", raw, i)[0] for i in range(0, len(raw) - 3, 4)]
    if vr in (b"SS",):
        return [struct.unpack_from("<h", raw, i)[0] for i in range(0, len(raw) - 1, 2)]
    if vr in (b"SL",):
        return [struct.unpack_from("<i", raw, i)[0] for i in range(0, len(raw) - 3, 4)]
    if vr == b"FD":
        return [struct.unpack_from("<d", raw, i)[0] for i in range(0, len(raw) - 7, 8)]
    if vr == b"FL":
        return [struct.unpack_from("<f", raw, i)[0] for i in range(0, len(raw) - 3, 4)]
    return raw.decode("latin-1").strip("\x00 ")


def _walk(buf, pos, end, out, depth):
    """Walk explicit-VR little-endian elements in buf[pos:end]; record WANT tags (all regions)."""
    while pos + 8 <= end:
        g, e = struct.unpack_from("<HH", buf, pos)
        if (g, e) == (0xFFFE, 0xE00D) or (g, e) == (0xFFFE, 0xE0DD):
            return pos + 8
        if g == 0xFFFE:  # item start
            ln = struct.unpack_from("<I", buf, pos + 4)[0]
            pos += 8
            if ln == 0xFFFFFFFF:
                pos = _walk(buf, pos, end, out, depth + 1)
            else:
                _walk(buf, pos, pos + ln, out, depth + 1)
                pos += ln
            continue
        vr = buf[pos + 4:pos + 6]
        if vr in VR_LONG:
            ln = struct.unpack_from("<I", buf, pos + 8)[0]
            hdr = 12
        else:
            ln = struct.unpack_from("<H", buf, pos + 6)[0]
            hdr = 8
        if (g, e) == (0x7FE0, 0x0010):
            out["pixel_offset"] = pos + hdr
            out["pixel_length"] = ln
            return end
        pos += hdr
        if vr == b"SQ":
            if ln == 0xFFFFFFFF:
                pos = _walk(buf, pos, end, out, depth + 1)
            else:
                _walk(buf, pos, pos + ln, out, depth + 1)
                pos += ln
            continue
        if ln == 0xFFFFFFFF:
            raise ValueError("undefined length outside a sequence (encapsulated data are not handled)")
        if (g, e) in WANT:
            out.setdefault(WANT[(g, e)], []).append(_value(vr, buf[pos:pos + ln]))
        pos += ln
    return pos


def read_header(path, nbytes=1 << 20):
    with open(path, "rb") as f:
        buf = f.read(nbytes)
    if buf[128:132] != b"DICM":
        raise ValueError("not a DICOM part-10 file")
    out = {}
    _walk(buf, 132, len(buf), out, 0)
    flat = {}
    for k, v in out.items():
        if isinstance(v, list) and k not in ("pixel_offset", "pixel_length"):
            flat[k] = v if len(v) > 1 else v[0]
        else:
            flat[k] = v
    return flat


def scalar(v):
    while isinstance(v, list):
        v = v[0]
    return v


def frame(path, h, k):
    rows, cols = int(scalar(h["rows"])), int(scalar(h["cols"]))
    spp = int(scalar(h.get("samples_per_pixel", 1)))
    planar = int(scalar(h.get("planar_configuration", 0))) if spp > 1 else 0
    size = rows * cols * spp
    with open(path, "rb") as f:
        f.seek(h["pixel_offset"] + k * size)
        b = f.read(size)
    if len(b) < size:
        raise ValueError("frame past the end of the file")
    if spp == 1:
        return [list(b[r * cols:(r + 1) * cols]) for r in range(rows)]
    img = []
    for r in range(rows):
        row = []
        for c in range(cols):
            if planar:
                p = r * cols + c
                R, G, B = b[p], b[p + rows * cols], b[p + 2 * rows * cols]
            else:
                p = (r * cols + c) * 3
                R, G, B = b[p], b[p + 1], b[p + 2]
            row.append((299 * R + 587 * G + 114 * B) // 1000)
        img.append(row)
    return img


if __name__ == "__main__":
    h = read_header(sys.argv[1])
    for k in sorted(h):
        print(f"{k}: {h[k]}")
