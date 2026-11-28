#!/usr/bin/env python3
"""Build the self-contained web page of the 2 kg tissue curl's stress.

Inputs:
  --export DIR     `curl.json` and `curl.bin` written by the exporter
                   `crates/biomech_arm/tests/curl_export.rs` (run without
                   CURL_STRESS, with CURL_RECORDING naming the recording):
                   muscle triangles and surface positions per frame, the
                   bones' surfaces and per-frame placements, the series.
  --stress FILE    the run's `.kenstress` (version 3: with the lattice).
  --recording FILE the run's `.kenrun`; its SHA-256 must be the one the
                   stress file names.
  --template FILE  the page template (`curl-stress.template.html`).
  --out FILE       the page written.
  --label TEXT     what the page says the recording is (HTML allowed).

Stress on the page, per muscle and frame, kept exactly as the stress file
quantises it (one byte per value, `value = low + n / 255 * (high - low)`):
  recovered  the file's surface channels (recovered on the lattice's nodes,
             interpolated trilinearly to each surface vertex);
  raw        the file's per-brick raw values; each surface vertex shows the
             value of the lattice brick it lies in, found in every frame by
             inverting the bricks' trilinear maps (as the desktop player's
             `replay::inside::Locator` does for cut faces).

Run with `python3 -I`. Standard library only.
"""

import argparse
import base64
import gzip
import hashlib
import json
import math
import struct
import sys

BONES = ("humerus", "ulna", "radius")


def read_stress(path):
    data = open(path, "rb").read()
    if data[:8] != b"KENSTRS\0":
        sys.exit("not a stress file")
    version, length = struct.unpack_from("<II", data, 8)
    if version != 3:
        sys.exit(f"stress file version {version}; version 3 (with the lattice) is needed")
    at = 16
    header = json.loads(data[at:at + length])
    at += length
    volume = header["volume"]
    lattices = []
    for size in volume["bodies"]:
        b = size["bricks"]
        bricks = struct.unpack_from(f"<{8 * b}I", data, at)
        at += 32 * b
        fill = struct.unpack_from(f"<{b}f", data, at)
        at += 4 * b
        lattices.append({"bricks": [bricks[8 * i:8 * i + 8] for i in range(b)], "fill": fill})
    channels = header["channels"]
    nvol = len(volume["channels"])
    frames = []
    for _ in range(header["frames"]):
        frame = []
        for body, size in zip(header["bodies"], volume["bodies"]):
            v = body["vertices"]
            surface = []
            for _c in channels:
                low, high = struct.unpack_from("<ff", data, at)
                at += 8
                surface.append((low, high, data[at:at + v]))
                at += v
            box = struct.unpack_from("<6f", data, at)
            at += 24
            n = size["nodes"]
            q = struct.unpack_from(f"<{3 * n}H", data, at)
            at += 6 * n
            nodes = [
                tuple(box[a] + q[3 * i + a] / 65535.0 * (box[3 + a] - box[a]) for a in range(3))
                for i in range(n)
            ]
            nodal = []
            for _c in range(nvol):
                low, high = struct.unpack_from("<ff", data, at)
                at += 8
                nodal.append((low, high, data[at:at + n]))
                at += n
            raw = []
            for _c in range(nvol):
                low, high = struct.unpack_from("<ff", data, at)
                at += 8
                raw.append((low, high, data[at:at + size["bricks"]]))
                at += size["bricks"]
            frame.append({"surface": surface, "nodes": nodes, "nodal": nodal, "raw": raw})
        frames.append(frame)
    if at != len(data):
        sys.exit(f"{len(data) - at} bytes after the stress file's last frame")
    return header, lattices, frames


# Trilinear map of a brick, corners numbered by the bits x, y, z.
def trilinear(u):
    out = []
    for c in range(8):
        w = 1.0
        for a in range(3):
            w *= u[a] if (c >> a) & 1 else 1.0 - u[a]
        out.append(w)
    return out


def gradients(u):
    out = []
    for c in range(8):
        along = [u[a] if (c >> a) & 1 else 1.0 - u[a] for a in range(3)]
        sign = [1.0 if (c >> a) & 1 else -1.0 for a in range(3)]
        out.append((sign[0] * along[1] * along[2], along[0] * sign[1] * along[2],
                    along[0] * along[1] * sign[2]))
    return out


def solve3(m, r):
    (a, b, c), (d, e, f), (g, h, i) = m
    det = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g)
    if not math.isfinite(det) or abs(det) < 1e-30:
        return None
    x = (r[0] * (e * i - f * h) - b * (r[1] * i - f * r[2]) + c * (r[1] * h - e * r[2])) / det
    y = (a * (r[1] * i - f * r[2]) - r[0] * (d * i - f * g) + c * (d * r[2] - r[1] * g)) / det
    z = (a * (e * r[2] - r[1] * h) - b * (d * r[2] - r[1] * g) + r[0] * (d * h - e * g)) / det
    return (x, y, z)


def inverse_trilinear(corners, target):
    u = [0.5, 0.5, 0.5]
    for _ in range(20):
        w = trilinear(u)
        place = [sum(corners[c][a] * w[c] for c in range(8)) for a in range(3)]
        g = gradients(u)
        jac = [[sum(corners[c][row] * g[c][col] for c in range(8)) for col in range(3)]
               for row in range(3)]
        step = solve3(jac, [target[a] - place[a] for a in range(3)])
        if step is None:
            return None
        u = [u[a] + step[a] for a in range(3)]
        if not all(math.isfinite(x) and abs(x) <= 10 for x in u):
            return None
        if max(abs(s) for s in step) < 1e-9:
            break
    return u


def locate(points, nodes, bricks, grid=0.008):
    """The brick holding each point (the least outside, as the desktop's
    `inside::Locator` finds it) and how far outside the unit cube it lay."""
    boxes = []
    cells = {}
    for b, brick in enumerate(bricks):
        cs = [nodes[n] for n in brick]
        lo = [min(c[a] for c in cs) for a in range(3)]
        hi = [max(c[a] for c in cs) for a in range(3)]
        boxes.append(cs)
        for i in range(math.floor(lo[0] / grid), math.floor(hi[0] / grid) + 1):
            for j in range(math.floor(lo[1] / grid), math.floor(hi[1] / grid) + 1):
                for k in range(math.floor(lo[2] / grid), math.floor(hi[2] / grid) + 1):
                    cells.setdefault((i, j, k), []).append(b)
    found = []
    worst = 0.0
    for p in points:
        key = tuple(math.floor(p[a] / grid) for a in range(3))
        candidates = cells.get(key, [])
        best = None
        for b in candidates:
            u = inverse_trilinear(boxes[b], p)
            if u is None:
                continue
            outside = max(0.0, max(max(-x, x - 1.0) for x in u))
            if best is None or outside < best[0]:
                best = (outside, b)
            if outside == 0.0:
                break
        if best is None:
            # No candidate box: the nearest brick centre.
            centre = lambda b: [sum(c[a] for c in boxes[b]) / 8 for a in range(3)]
            b = min(range(len(bricks)),
                    key=lambda b: sum((x - y) ** 2 for x, y in zip(centre(b), p)))
            best = (float("inf"), b)
        found.append(best[1])
        worst = max(worst, best[0])
    return found, worst


class Blob:
    def __init__(self):
        self.bytes = bytearray()

    def add(self, kind, raw, count):
        while len(self.bytes) % 4:
            self.bytes.append(0)
        offset = len(self.bytes)
        self.bytes += raw
        return {"o": offset, "t": kind, "n": count}

    def f32(self, values):
        values = list(values)
        return self.add("f32", struct.pack(f"<{len(values)}f", *values), len(values))

    def u16(self, values):
        values = list(values)
        return self.add("u16", struct.pack(f"<{len(values)}H", *values), len(values))

    def u8(self, raw):
        return self.add("u8", bytes(raw), len(raw))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--export", required=True)
    ap.add_argument("--stress", required=True)
    ap.add_argument("--recording", required=True)
    ap.add_argument("--template", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--label", required=True)
    args = ap.parse_args()

    recording = open(args.recording, "rb").read()
    sha = hashlib.sha256(recording).hexdigest()
    header, lattices, sframes = read_stress(args.stress)
    named = (header.get("run") or {}).get("recording_sha256")
    if named != sha:
        sys.exit(f"the stress file names recording {named}, the recording is {sha}")

    desc = json.load(open(f"{args.export}/curl.json"))
    binary = open(f"{args.export}/curl.bin", "rb").read()

    def array(entry):
        fmt = {"f32": "f", "u16": "H", "u32": "I", "u8": "B"}[entry["type"]]
        return struct.unpack_from(f"<{entry['count']}{fmt}", binary, entry["offset"])

    frames = desc["frames"]["count"]
    if desc["frames"]["kept_every"] != 1 or frames != header["frames"]:
        sys.exit("the export must keep every recorded frame")
    names = [m["name"] for m in desc["muscles"]]
    if names != [b["name"] for b in header["bodies"]]:
        sys.exit("the stress file's bodies are not the export's muscles")
    times = array(desc["series"]["time"])
    if max(abs(a - b) for a, b in zip(times, header["times"])) > 1e-5:
        sys.exit("frame times differ")

    blob = Blob()
    origin = desc["muscle_positions"]["origin"]
    step = desc["muscle_positions"]["step"]
    channels = header["channels"]
    vol_keys = header["volume"]["channels"]
    meta_muscles = []
    worst_outside = 0.0
    moved = 0
    for m, muscle in enumerate(desc["muscles"]):
        v = muscle["vertex_count"]
        q = array(muscle["positions"])
        if v != header["bodies"][m]["vertices"]:
            sys.exit(f"{muscle['name']}: vertex counts differ")

        def points(f):
            base = 3 * v * f
            return [tuple(origin[a] + q[base + 3 * i + a] * step for a in range(3))
                    for i in range(v)]

        bricks = lattices[m]["bricks"]
        # Each vertex's brick in each frame: the previous frame's brick when
        # the vertex still lies in it (within a hundredth of a brick, as the
        # desktop's locator allows), otherwise searched for afresh.
        per_frame = []
        previous = None
        for f in range(frames):
            pts = points(f)
            nodes = sframes[f][m]["nodes"]
            if previous is None:
                found, outside = locate(pts, nodes, bricks)
                worst_outside = max(worst_outside, outside)
            else:
                found = list(previous)
                again = []
                for i, (p, b) in enumerate(zip(pts, previous)):
                    u = inverse_trilinear([nodes[n] for n in bricks[b]], p)
                    off = float("inf") if u is None else max(0.0, max(max(-x, x - 1.0) for x in u))
                    if off > 0.01:
                        again.append(i)
                if again:
                    fresh, outside = locate([pts[i] for i in again], nodes, bricks)
                    worst_outside = max(worst_outside, outside)
                    for i, b in zip(again, fresh):
                        if b != found[i]:
                            moved += 1
                        found[i] = b
            per_frame += found
            previous = found
        entry = {
            "name": muscle["name"],
            "v": v,
            "bricks": len(bricks),
            "indices": blob.u16(array(muscle["indices"])),
            "positions": blob.add("u16", binary[muscle["positions"]["offset"]:
                                               muscle["positions"]["offset"]
                                               + muscle["positions"]["bytes"]], 3 * v * frames),
            "brick": blob.u16(per_frame),
            "recovered": [],
            "raw": [],
        }
        for c, _channel in enumerate(channels):
            ranges = []
            values = bytearray()
            for f in range(frames):
                low, high, raw = sframes[f][m]["surface"][c]
                ranges += [low, high]
                values += raw
            entry["recovered"].append({"values": blob.u8(values), "ranges": blob.f32(ranges)})
        for c, _key in enumerate(vol_keys):
            ranges = []
            values = bytearray()
            for f in range(frames):
                low, high, raw = sframes[f][m]["raw"][c]
                ranges += [low, high]
                values += raw
            entry["raw"].append({"values": blob.u8(values), "ranges": blob.f32(ranges)})
        meta_muscles.append(entry)

    meta_bones = []
    for bone in desc["bones"]:
        if bone["name"] not in BONES:
            continue
        meta_bones.append({
            "name": bone["name"],
            "vertices": blob.f32(array(bone["vertices"])),
            "indices": blob.u16(array(bone["indices"])),
            "transforms": blob.f32(array(bone["transforms"])),
        })

    series = desc["series"]
    meta = {
        "label": args.label,
        "frames": frames,
        "interval": desc["frames"]["interval_s"],
        "origin": origin,
        "step": step,
        "weight_kg": desc["weight"]["mass_kg"],
        "description": header["description"],
        "recovery": header["recovery"],
        "raw_note": header["volume"]["raw"],
        "recording_sha256": sha,
        "channels": [{**c, "raw": vol_keys.index(c["key"]) if c["key"] in vol_keys else None}
                     for c in channels],
        "time": blob.f32(array(series["time"])),
        "elbow": blob.f32(array(series["elbow_angle"])),
        "target": blob.f32(array(series["elbow_target"])),
        "activation": blob.f32(array(series["activation"])),
        "weight_position": blob.f32(array(series["weight_position"])),
        "muscles": meta_muscles,
        "bones": meta_bones,
    }
    packed = gzip.compress(bytes(blob.bytes), compresslevel=9, mtime=0)
    encoded = base64.b64encode(packed).decode("ascii")
    template = open(args.template, encoding="utf-8").read()
    page = (template.replace("/*__META__*/null", json.dumps(meta, separators=(",", ":")))
            .replace("__DATA__", encoded)
            .replace("__LABEL__", args.label))
    with open(args.out, "w", encoding="utf-8") as out:
        out.write(page)
    print(f"blob {len(blob.bytes)} bytes, gzip {len(packed)}, page {len(page.encode())} bytes;"
          f" frames {frames}; worst place outside the brick found: {worst_outside:.3f} of a brick;"
          f" vertex-frames that changed brick: {moved}")


if __name__ == "__main__":
    main()
