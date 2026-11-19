"""Cortical wall thickness along the humerus, ulna and radius of one MULTIS donor.

Usage: python3 -I walls.py <data dir> <donor> <out csv> [check png]

Standard library only. Reads what fetch_donor.py wrote (untrusted data,
parsed as numbers). Writes one row per bone section to <out csv> (appending
if it exists, with a header if new) and, if asked, a check image: the
coronal maximum-intensity projection with each tracked bone's sections
marked (humerus red, ulna green, radius blue).

Method (bone round 2 report, section 2):

1. Each axial slice is thresholded at SEGMENT_HU; 8-connected pieces are
   found and their holes filled. A *ring* is a piece with a hole (marrow)
   of at least HOLE_SHARE of its filled area: a shaft. The calibration
   phantom's rods are solid and are never rings.
2. The forearm is the longest run of slices with exactly two rings, the
   humerus the longest run with exactly one ring of humeral size on the
   far side of the elbow. Ulna and radius are told apart by size at the
   elbow end (the ulna is the larger there) and followed by overlap.
3. Each bone is then followed beyond its shaft run, slice by slice, by the
   largest overlap at END_HU, to find its two ends; a bone's fraction of
   length is measured from its proximal end. The humerus is potted
   proximally in this set, so its length is not measured: its sections are
   given in millimetres from its distal end.
4. The shaft's axis is fitted to the rings' centres (least squares on z),
   and every in-plane distance is corrected for the tilt: the slice is an
   oblique cut, stretched by 1/cos(tilt) along the tilt's direction.
5. From the filled section's centre, RAYS rays are cast in the corrected
   plane. Along each, HU is sampled bilinearly every RAY_STEP mm. The wall
   is the full width at half maximum of the cortical peak: outward to the
   level halfway between the peak and the soft tissue outside, inward to
   the level halfway between the peak and the marrow inside.
6. Per section: the wall thickness averaged over the outline's length (the
   perimeter-weighted mean, which is what `A_c = P t - pi t^2` needs), its
   10th and 90th percentiles round the section, the outline's area and
   perimeter, the cortical area, and the model-equivalent thickness t_eq
   that gives that cortical area on this outline by `A_c = P t - pi t^2`.
"""
import array
import json
import math
import os
import struct
import sys
import zlib

SEGMENT_HU = 300.0
END_HU = 300.0
HOLE_SHARE = 0.04
HUMERUS_HOLE_SHARE = 0.1
MIN_RING_MM2 = 25.0
RAYS = 72
RAY_STEP = 0.1  # mm
PEAK_MIN_HU = 500.0
MAX_JUMP_MM = 6.0
MAX_MISSES = 2
NX = [512]  # set from the volume in main()


def load(data_dir, donor):
    with open(os.path.join(data_dir, f"d{donor}_meta.json")) as f:
        meta = json.load(f)
    h = meta["header"]
    nx, ny = int(h["nx"]), int(h["ny"])
    count = len(meta["z"])
    vol = array.array("h")
    with open(os.path.join(data_dir, f"d{donor}_slices.i16"), "rb") as f:
        vol.frombytes(f.read())
    if len(vol) != count * nx * ny:
        raise SystemExit("slice file size does not match its metadata")
    if sys.byteorder != "little":
        vol.byteswap()
    slope = h["scl_slope"] if h["scl_slope"] not in (0.0, None) else 1.0
    inter = h["scl_inter"] or 0.0
    return meta, vol, nx, ny, count, slope, inter


def components(mask, nx, ny):
    """8-connected pieces of the set of pixel indices `mask`."""
    seen = set()
    pieces = []
    for start in mask:
        if start in seen:
            continue
        seen.add(start)
        stack = [start]
        piece = []
        while stack:
            p = stack.pop()
            piece.append(p)
            y, x = divmod(p, nx)
            for dy in (-1, 0, 1):
                yy = y + dy
                if yy < 0 or yy >= ny:
                    continue
                for dx in (-1, 0, 1):
                    xx = x + dx
                    if xx < 0 or xx >= nx:
                        continue
                    q = yy * nx + xx
                    if q in mask and q not in seen:
                        seen.add(q)
                        stack.append(q)
        pieces.append(piece)
    return pieces


def fill(piece, nx):
    """The piece with its holes filled (pixel index set) and the hole count."""
    own = set(piece)
    ys = [p // nx for p in piece]
    xs = [p % nx for p in piece]
    y0, y1, x0, x1 = min(ys) - 1, max(ys) + 1, min(xs) - 1, max(xs) + 1
    outside = set()
    stack = [(y0, x0)]
    outside.add((y0, x0))
    while stack:
        y, x = stack.pop()
        for yy, xx in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
            if y0 <= yy <= y1 and x0 <= xx <= x1 and (yy, xx) not in outside \
                    and (yy * nx + xx) not in own:
                outside.add((yy, xx))
                stack.append((yy, xx))
    filled = set()
    for y in range(y0 + 1, y1):
        for x in range(x0 + 1, x1):
            if (y, x) not in outside:
                filled.add(y * nx + x)
    return filled, len(filled) - len(own)


def slice_pieces(vol, index, nx, ny, slope, inter, threshold, px_area):
    base = index * nx * ny
    raw_threshold = (threshold - inter) / slope
    mask = {i for i in range(nx * ny) if vol[base + i] > raw_threshold}
    out = []
    for piece in components(mask, nx, ny):
        if len(piece) * px_area < 2.0:
            continue
        filled, holes = fill(piece, nx)
        cx = sum(p % nx for p in filled) / len(filled)
        cy = sum(p // nx for p in filled) / len(filled)
        out.append({
            "pixels": set(piece),
            "filled": filled,
            "area": len(filled) * px_area,
            "hole_share": holes / len(filled),
            "cx": cx,
            "cy": cy,
        })
    return out


def is_ring(piece):
    return piece["hole_share"] >= HOLE_SHARE and piece["area"] >= MIN_RING_MM2


def longest_run(flags):
    best, start = (0, -1, -1), None
    for i, flag in enumerate(flags + [False]):
        if flag and start is None:
            start = i
        if not flag and start is not None:
            if i - start > best[0]:
                best = (i - start, start, i - 1)
            start = None
    return best[1], best[2]


def overlap(a, b):
    return len(a & b)


def follow(pieces_by_slice, starts, direction, count, claimed=None):
    """Follow bones from their start slices outward, together, slice by slice.

    `starts` maps a bone to (start slice, filled pixel set). Each bone takes
    the piece of the next slice it overlaps most. A bone stops (its end is
    the last slice it was in) when nothing overlaps it by 5 % of its area,
    when two bones would take the same piece (they touch at a joint), when
    the piece is one `claimed` already holds for another bone at that slice,
    or when the piece is more than three times the bone's last section (a
    neighbour joined it). Returns {bone: last slice} and the pieces taken,
    {slice: [filled sets]}.
    """
    current = {bone: filled for bone, (_, filled) in starts.items()}
    at = {bone: index for bone, (index, _) in starts.items()}
    last = dict(at)
    active = set(starts)
    taken = {}
    while active:
        choice = {}
        for bone in sorted(active):
            i = at[bone] + direction
            if not 0 <= i < count:
                active.discard(bone)
                continue
            best, best_overlap = None, 0
            for piece in pieces_by_slice(i):
                o = overlap(piece["filled"], current[bone])
                if o > best_overlap:
                    best, best_overlap = {"filled": piece["filled"], "ids": {id(piece)}}, o
            if best is None or best_overlap < 0.05 * len(current[bone]) \
                    or len(best["filled"]) > 3.0 * len(current[bone]):
                if os.environ.get("BONE2_DEBUG"):
                    print("stop", bone, i, best_overlap, len(current[bone]),
                          best and len(best["filled"]))
                active.discard(bone)
                continue
            if claimed and any(len(best["filled"] & other) > 0.5 * len(other)
                               for other in claimed.get(i, [])):
                active.discard(bone)
                continue
            choice[bone] = (i, best)
        shared = set()
        for a in choice:
            for b in choice:
                if a < b and choice[a][0] == choice[b][0] and choice[a][1]["ids"] & choice[b][1]["ids"]:
                    shared |= {a, b}
        for bone, (i, piece) in choice.items():
            if bone in shared:
                active.discard(bone)
                continue
            current[bone] = piece["filled"]
            at[bone] = i
            last[bone] = i
            taken.setdefault(i, []).append(piece["filled"])
    return last, taken


def bilinear(vol, base, nx, ny, x, y):
    x0, y0 = int(math.floor(x)), int(math.floor(y))
    if x0 < 0 or y0 < 0 or x0 + 1 >= nx or y0 + 1 >= ny:
        return None
    fx, fy = x - x0, y - y0
    i = base + y0 * nx + x0
    return ((1 - fx) * (1 - fy) * vol[i] + fx * (1 - fy) * vol[i + 1]
            + (1 - fx) * fy * vol[i + nx] + fx * fy * vol[i + nx + 1])


def measure(vol, index, nx, ny, slope, inter, piece, px, tilt):
    """FWHM wall along RAYS rays from the filled section's centre.

    `tilt` = (ux, uy, cos): unit in-plane direction of the axis' tilt and the
    cosine of the tilt. A true-plane offset (a, b) along (u, u_perp) is at
    (a / cos, b) in the slice.
    """
    base = index * nx * ny
    ux, uy, cos_t = tilt
    vx, vy = -uy, ux
    filled = piece["filled"]
    # Centre in the corrected plane is the slice centre (an affine map keeps it).
    cx, cy = piece["cx"], piece["cy"]
    reach = 0.0
    for p in filled:
        dx, dy = (p % nx - cx) * px, (p // nx - cy) * px
        a, b = (dx * ux + dy * uy) * cos_t, dx * vx + dy * vy
        reach = max(reach, math.hypot(a, b))
    walls, outer, inner = [], [], []
    for k in range(RAYS):
        phi = 2 * math.pi * k / RAYS
        ca, sb = math.cos(phi), math.sin(phi)
        profile = []
        r = 0.0
        while r <= reach + 3.0:
            a, b = r * ca / cos_t, r * sb
            dx, dy = a * ux + b * vx, a * uy + b * vy
            value = bilinear(vol, base, nx, ny, cx + dx / px, cy + dy / px)
            if value is None:
                break
            profile.append(value * slope + inter)
            r += RAY_STEP
        if len(profile) < 10:
            walls.append(None)
            outer.append(None)
            inner.append(None)
            continue
        # Outer edge of the bone along the ray: the last sample in the filled set.
        edge = 0
        for j in range(len(profile)):
            a, b = j * RAY_STEP * ca / cos_t, j * RAY_STEP * sb
            dx, dy = a * ux + b * vx, a * uy + b * vy
            q = int(round(cy + dy / px)) * nx + int(round(cx + dx / px))
            if q in filled:
                edge = j
        lo = max(0, edge - int(8.0 / RAY_STEP))
        window = profile[lo:edge + 1]
        if not window:
            walls.append(None)
            outer.append(None)
            inner.append(None)
            continue
        peak_value = max(window)
        peak = lo + window.index(peak_value)
        tail = profile[edge + int(1.5 / RAY_STEP):edge + int(3.0 / RAY_STEP)] or profile[-5:]
        out_level = sorted(tail)[len(tail) // 2]
        core = profile[:max(1, peak - int(1.0 / RAY_STEP))]
        in_level = sorted(core)[len(core) // 2] if core else out_level
        if peak_value < PEAK_MIN_HU:
            walls.append(None)
            outer.append(None)
            inner.append(None)
            continue
        half_out = 0.5 * (peak_value + out_level)
        half_in = 0.5 * (peak_value + min(in_level, peak_value))
        j = peak
        while j + 1 < len(profile) and profile[j + 1] >= half_out:
            j += 1
        if j + 1 >= len(profile):
            walls.append(None)
            outer.append(None)
            inner.append(None)
            continue
        r_out = (j + (profile[j] - half_out) / (profile[j] - profile[j + 1])) * RAY_STEP
        i = peak
        while i - 1 >= 0 and profile[i - 1] >= half_in:
            i -= 1
        if i - 1 < 0:
            r_in = 0.0
        else:
            r_in = (i - (profile[i] - half_in) / (profile[i] - profile[i - 1])) * RAY_STEP
        walls.append(r_out - r_in)
        outer.append(r_out)
        inner.append(r_in)
    good = [k for k in range(RAYS) if walls[k] is not None]
    if len(good) < 0.8 * RAYS:
        return None
    # Fill a missing ray from its neighbours' mean.
    for k in range(RAYS):
        if walls[k] is None:
            near = [walls[(k + d) % RAYS] for d in (-2, -1, 1, 2) if walls[(k + d) % RAYS] is not None]
            o = [outer[(k + d) % RAYS] for d in (-2, -1, 1, 2) if outer[(k + d) % RAYS] is not None]
            n = [inner[(k + d) % RAYS] for d in (-2, -1, 1, 2) if inner[(k + d) % RAYS] is not None]
            if not near:
                return None
            walls[k], outer[k], inner[k] = sum(near) / len(near), sum(o) / len(o), sum(n) / len(n)
    dphi = 2 * math.pi / RAYS
    area = sum(0.5 * r * r for r in outer) * dphi
    hollow = sum(0.5 * r * r for r in inner) * dphi
    perimeter = 0.0
    weighted = 0.0
    for k in range(RAYS):
        r0, r1 = outer[k], outer[(k + 1) % RAYS]
        ds = math.sqrt(r0 * r1 * dphi * dphi + (r1 - r0) ** 2)
        perimeter += ds
        weighted += 0.5 * (walls[k] + walls[(k + 1) % RAYS]) * ds
    cortical = area - hollow
    # t_eq from P t - pi t^2 = A_c (the smaller root).
    disc = perimeter * perimeter - 4 * math.pi * cortical
    t_eq = (perimeter - math.sqrt(disc)) / (2 * math.pi) if disc >= 0 else perimeter / (2 * math.pi)
    ordered = sorted(walls)
    return {
        "wall_mean": weighted / perimeter,
        "wall_p10": ordered[int(0.1 * RAYS)],
        "wall_p90": ordered[int(0.9 * RAYS)],
        "wall_min": ordered[0],
        "area": area,
        "perimeter": perimeter,
        "cortical_area": cortical,
        "t_eq": t_eq,
    }


def fit_axis(points):
    """Least-squares line (x, y) = a + b z through (z, x, y) points."""
    n = len(points)
    mz = sum(p[0] for p in points) / n
    mx = sum(p[1] for p in points) / n
    my = sum(p[2] for p in points) / n
    szz = sum((p[0] - mz) ** 2 for p in points)
    bx = sum((p[0] - mz) * (p[1] - mx) for p in points) / szz
    by = sum((p[0] - mz) * (p[2] - my) for p in points) / szz
    return bx, by


def write_png(path, rows):
    h, w = len(rows), len(rows[0]) // 3
    raw = b"".join(b"\x00" + bytes(r) for r in rows)

    def chunk(t, d):
        c = struct.pack(">I", len(d)) + t + d
        return c + struct.pack(">I", zlib.crc32(t + d) & 0xFFFFFFFF)

    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
                + chunk(b"IDAT", zlib.compress(raw, 6)) + chunk(b"IEND", b""))


def main():
    data_dir, donor, out_csv = sys.argv[1], sys.argv[2], sys.argv[3]
    png = sys.argv[4] if len(sys.argv) > 4 and sys.argv[4] != "-" else None
    # Ends picked by eye on strip.py's images override the automatic ones:
    # "ulna=83:32,radius=79:31,humerus=82" (slice positions in the fetched
    # set: proximal:distal; the humerus has its distal end only).
    picked = {}
    if len(sys.argv) > 5 and sys.argv[5] != "-":
        for item in sys.argv[5].split(","):
            bone, value = item.split("=")
            parts = [int(v) for v in value.split(":")]
            picked[bone] = (parts[0], parts[1]) if len(parts) == 2 else (None, parts[0])
    meta, vol, nx, ny, count, slope, inter = load(data_dir, donor)
    NX[0] = nx
    h = meta["header"]
    px = float(h["dx"])
    if abs(float(h["dy"]) - px) > 1e-6:
        raise SystemExit("non-square pixels are not handled")
    dz = float(h["dz"]) * meta["step"]
    px_area = px * px
    seg = [slice_pieces(vol, i, nx, ny, slope, inter, SEGMENT_HU, px_area) for i in range(count)]
    end_cache = {}

    def end_pieces(i):
        if i not in end_cache:
            end_cache[i] = slice_pieces(vol, i, nx, ny, slope, inter, END_HU, px_area)
        return end_cache[i]

    rings = [[p for p in pieces if is_ring(p)] for pieces in seg]
    if os.environ.get("BONE2_DEBUG"):
        for i, r in enumerate(rings):
            print(i, [(round(p["area"]), round(p["hole_share"], 2), round(p["cx"]), round(p["cy"]))
                      for p in r])
    # The humerus: the longest run of slices with one big ring with marrow.
    def one_big(i):
        big = [p for p in rings[i] if p["area"] >= 150.0 and p["hole_share"] >= HUMERUS_HOLE_SHARE]
        return len(big) == 1
    h0, h1 = longest_run([one_big(i) for i in range(count)])
    if h0 < 0:
        raise SystemExit("no humerus found")
    # The hand lies on the side with more slices of two or more rings.
    def several(i):
        return len([p for p in rings[i] if p["area"] >= 40.0]) >= 2
    toward_shoulder = +1 if sum(several(i) for i in range(0, h0)) >= \
        sum(several(i) for i in range(h1 + 1, count)) else -1
    step = -toward_shoulder  # from the elbow towards the hand
    # The forearm: seeded in the middle of the longest run of slices with
    # exactly two rings of 40 mm2 or more on the hand's side of the humerus;
    # from there each bone takes, slice by slice in both directions, the ring
    # nearest its last centre (within MAX_JUMP_MM). A bone may be missing for
    # MAX_MISSES slices; after that its run ends.
    side = range(0, h0) if toward_shoulder > 0 else range(h1 + 1, count)
    two = [len([p for p in rings[i] if p["area"] >= 40.0]) == 2 for i in side]
    r0, r1 = longest_run(two)
    if r0 < 0:
        raise SystemExit("no forearm found")
    seed = side[(r0 + r1) // 2]
    pair = [p for p in rings[seed] if p["area"] >= 40.0]
    tracks = {"a": {seed: pair[0]}, "b": {seed: pair[1]}}
    jump = MAX_JUMP_MM / px
    for direction in (+1, -1):
        last_seen = {"a": seed, "b": seed}
        i = seed + direction
        while 0 <= i < count and not (h0 <= i <= h1):
            if any(abs(i - last_seen[k]) > MAX_MISSES for k in last_seen):
                break
            # Any piece, ring or not: a thick-walled shaft can have a canal
            # too narrow to count as a ring at this resolution.
            options = [p for p in seg[i] if p["area"] >= MIN_RING_MM2]
            prev = {k: tracks[k][last_seen[k]] for k in last_seen}
            best = None
            for u in [None] + options:
                for r in [None] + options:
                    if u is not None and u is r:
                        continue
                    cost, ok = 0.0, True
                    for k, pick in (("a", u), ("b", r)):
                        if pick is None:
                            cost += jump
                            continue
                        d = math.hypot(pick["cx"] - prev[k]["cx"], pick["cy"] - prev[k]["cy"])
                        if d > jump:
                            ok = False
                        cost += d
                    if ok and (best is None or cost < best[0]):
                        best = (cost, u, r)
            _, u, r = best
            for k, pick in (("a", u), ("b", r)):
                if pick is not None:
                    tracks[k][i] = pick
                    last_seen[k] = i
            i += direction
    both = sorted(set(tracks["a"]) & set(tracks["b"]))
    f0, f1 = both[0], both[-1]
    elbow_slice = f1 if toward_shoulder > 0 else f0
    wrist_slice = f0 if toward_shoulder > 0 else f1
    # The ulna is the larger of the two at the elbow end of the run.
    if tracks["a"][elbow_slice]["area"] >= tracks["b"][elbow_slice]["area"]:
        names = {"a": "ulna", "b": "radius"}
    else:
        names = {"a": "radius", "b": "ulna"}
    tracks = {names[k]: {i: v for i, v in t.items() if f0 <= i <= f1} for k, t in tracks.items()}
    tracks["humerus"] = {
        k: max(rings[k], key=lambda p: (p["hole_share"] >= HUMERUS_HOLE_SHARE, p["area"]))
        for k in range(h0, h1 + 1)
    }
    # Ends.
    # The humerus first, from its shaft towards the elbow, but not into the
    # forearm's run; then the ulna and radius together from the elbow end of
    # their run, refusing pieces the humerus holds, and from the wrist end.
    distal_slice = h0 if toward_shoulder > 0 else h1
    last, humerus_pieces = follow(
        lambda i: end_pieces(i) if (i - elbow_slice) * toward_shoulder > 0 else [],
        {"humerus": (distal_slice, tracks["humerus"][distal_slice]["filled"])},
        -toward_shoulder, count)
    ends = {"humerus": (None, last["humerus"])}
    at_elbow, _ = follow(end_pieces, {bone: (elbow_slice, tracks[bone][elbow_slice]["filled"])
                                      for bone in ("ulna", "radius")},
                         toward_shoulder, count, claimed=humerus_pieces)
    at_wrist, _ = follow(end_pieces, {bone: (wrist_slice, tracks[bone][wrist_slice]["filled"])
                                      for bone in ("ulna", "radius")},
                         -toward_shoulder, count)
    for bone in ("ulna", "radius"):
        ends[bone] = (at_elbow[bone], at_wrist[bone])
    automatic = dict(ends)
    ends.update(picked)
    people = meta["demographics"]
    rows = []
    for bone in ("humerus", "ulna", "radius"):
        t = tracks[bone]
        prox, dist = ends[bone]
        # The axis is fitted to the shaft: the middle 60 % of a forearm bone
        # between its ends, or the humerus's run from 40 mm above its end.
        if bone == "humerus":
            shaft = [i for i in t if (i - dist) * toward_shoulder * dz >= 40.0]
        else:
            n = (dist - prox) * step
            shaft = [i for i in t if 0.2 * n <= (i - prox) * step <= 0.8 * n]
        pts = [(i * dz, t[i]["cx"] * px, t[i]["cy"] * px) for i in sorted(shaft)]
        bx, by = fit_axis(pts) if len(pts) >= 3 else (0.0, 0.0)
        slope_norm = math.hypot(bx, by)
        cos_t = 1.0 / math.sqrt(1.0 + slope_norm * slope_norm)
        ux, uy = (bx / slope_norm, by / slope_norm) if slope_norm > 1e-9 else (1.0, 0.0)
        if bone == "humerus":
            length = None
        else:
            # Each end lies half a slice step beyond the last slice holding it.
            length = (abs(prox - dist) * dz + dz) / cos_t
        for i, piece in sorted(t.items()):
            # Only sections inside the bone's ends (a track can run on into a
            # neighbour past an end).
            if bone == "humerus":
                if (i - dist) * toward_shoulder < 0:
                    continue
                from_distal = ((i - dist) * toward_shoulder * dz + 0.5 * dz) / cos_t
                fraction = None
            else:
                if not 0 <= (i - prox) * step <= (dist - prox) * step:
                    continue
                from_prox = ((i - prox) * step * dz + 0.5 * dz) / cos_t
                fraction = from_prox / length
                from_distal = length - from_prox
            m = measure(vol, i, nx, ny, slope, inter, piece, px, (ux, uy, cos_t))
            if m is None:
                continue
            rows.append({
                "donor": donor,
                "sex": people.get("sex"),
                "age_years": people.get("age_years"),
                "height_cm": people.get("height_cm"),
                "mass_kg": people.get("mass_kg"),
                "bone": bone,
                "slice": meta["z"][i],
                "length_mm": f"{length:.1f}" if length else "",
                "fraction": f"{fraction:.4f}" if fraction is not None else "",
                "from_distal_mm": f"{from_distal:.1f}",
                "tilt_deg": f"{math.degrees(math.acos(cos_t)):.2f}",
                "wall_mm": f"{m['wall_mean']:.3f}",
                "wall_p10_mm": f"{m['wall_p10']:.3f}",
                "wall_p90_mm": f"{m['wall_p90']:.3f}",
                "wall_min_mm": f"{m['wall_min']:.3f}",
                "t_eq_mm": f"{m['t_eq']:.3f}",
                "area_mm2": f"{m['area']:.1f}",
                "perimeter_mm": f"{m['perimeter']:.2f}",
                "cortical_area_mm2": f"{m['cortical_area']:.1f}",
                "cortical_share": f"{m['cortical_area'] / m['area']:.4f}",
            })
    columns = list(rows[0].keys()) if rows else []
    new = not os.path.exists(out_csv)
    with open(out_csv, "a") as f:
        if new:
            f.write(",".join(columns) + "\n")
        for row in rows:
            f.write(",".join(str(row[c]) for c in columns) + "\n")
    print(f"donor {donor}: forearm run slices {f0}-{f1}, humerus run {h0}-{h1}, "
          f"ends {ends} (automatic {automatic}), rows {len(rows)}")
    for bone in ("ulna", "radius"):
        r = [x for x in rows if x["bone"] == bone]
        if r:
            print(f"  {bone}: length {r[0]['length_mm']} mm, tilt {r[0]['tilt_deg']} deg")
    for bone, t in tracks.items():
        k0, k1 = min(t), max(t)
        print(f"  {bone} centre at slice {k0}: ({t[k0]['cx']:.0f}, {t[k0]['cy']:.0f}); "
              f"at slice {k1}: ({t[k1]['cx']:.0f}, {t[k1]['cy']:.0f}) px")
    if png:
        # Coronal MIP (max over y), z down, x across; tracked sections coloured.
        rows_img = []
        colours = {"humerus": (255, 60, 60), "ulna": (60, 255, 60), "radius": (80, 80, 255)}
        rep = max(1, int(round(dz / (2 * px))))
        for i in range(count):
            base = i * nx * ny
            line = []
            for x in range(0, nx, 2):
                m = max(vol[base + y * nx + x] for y in range(0, ny, 2)) * slope + inter
                g = max(0, min(255, int((m + 200) * 255 / 1700)))
                line.append([g, g, g])
            for bone, t in tracks.items():
                if i in t:
                    xs = [p % nx for p in t[i]["filled"]]
                    for x in range(min(xs) // 2, max(xs) // 2 + 1):
                        line[x] = list(colours[bone])
            for bone, (prox, dist) in ends.items():
                for e in (prox, dist):
                    if e == i:
                        for x in range(0, len(line), 4):
                            line[x] = list(colours[bone])
            flat = [c for px_ in line for c in px_]
            rows_img.extend([flat] * rep)
        write_png(png, rows_img)


if __name__ == "__main__":
    main()
