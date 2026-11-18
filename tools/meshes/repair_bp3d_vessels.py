#!/usr/bin/env python3
"""Repairs the BodyParts3D 4.0 arm vessels into watertight interim surfaces (report
docs/plans/accurate-arm-baseline/reports/vessels-geometry-interim.md; repair list from R18b, sections 2.2 and 6).

    repair_bp3d_vessels.py [--input DIR]          write models/atlas/bodyparts3d/vessels_interim/
    repair_bp3d_vessels.py [--input DIR] --check  fail unless the committed files are exactly what this writes

Input: the release-4.0 vessel members fetched by tools/research/r18b/r18b_bp3d_vessel_fetch.py, by default from
local/research-data/bp3d-vessels/ under the repository root, or under $KENOMA_LOCAL/research-data/bp3d-vessels/
when KENOMA_LOCAL names another `local/` folder (for example the main checkout's, from a git worktree). Each file
used is checked against the sha256 pinned in VESSELS before it is read; the files are untrusted data and are only
parsed as text ("v" and "f" lines and the "# key : value" header).

What is done to each surface (each step is recorded per file in manifest.json and in the file's header):
1. vertices at exactly the same position are merged. R18b counted 10 pieces in the cephalic vein, 14 in the radial
   vein and open edges in 9 of these 15 files; all of them are seams where the atlas's polygon reduction wrote a
   vertex twice. After merging, every file is one closed tube and no vertex moves;
2. that is then required, not patched: one piece, every edge shared by exactly two faces in opposite directions,
   every vertex a single fan, Euler characteristic 2, positive enclosed volume and no two faces crossing. A file
   that fails stops the run;
3. only where measurements show the atlas is wrong is a size changed: the cephalic vein (CEPHALIC below) is
   scaled toward its centreline to the measured calibre.

For each surface a centreline is also extracted (rings of equal surface distance from one end) with the
cross-section area every STATION_MM along it (planar cuts perpendicular to the centreline). Those, the junctions
between vessels and the comparison with measured values are written to manifest.json and centrelines.json.

Units and axes are the atlas's: millimetres; x toward the subject's left, y toward the back, z up.
Only the standard library is used, and the output is the same on every run.
"""
import hashlib
import heapq
import json
import math
import os
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUTPUT = ROOT / "models" / "atlas" / "bodyparts3d" / "vessels_interim"
LANDMARKS = ROOT / "models" / "atlas" / "bodyparts3d" / "landmarks.json"
TOOL = "tools/meshes/repair_bp3d_vessels.py"
ATTRIBUTION = (
    "BodyParts3D, (c) The Database Center for Life Science licensed under CC Attribution 4.0 International"
)
ARCHIVE = "https://dbarchive.biosciencedbc.jp/data/bodyparts3d/20130619/isa_BP3D_4.0_obj_99.zip"

# (file id, short name, kind, sha256 of the release-4.0 member). The selection is R18b's section 6 step 1
# (brachial, radial, ulnar, deep brachial, axillary artery and vein, basilic, cephalic, median cubital, medial
# brachial vein) plus the other main trunks of its section 2.1 table (common and anterior interosseous arteries;
# radial, ulnar and median antebrachial veins). Hand and digital vessels and branches under 2 mm are left out
# (R18b section 4.3).
VESSELS = (
    ("FJ2268", "axillary_artery", "artery", "192c0b2607e669dc89a6eadd2c11f2fff904f010e4dca81822209865df7e5752"),
    ("FJ2271", "brachial_artery", "artery", "ce5b122fcc19c637684c1de1661697b03d487f3b013e8b4313fb095f81118813"),
    ("FJ2277", "deep_brachial_artery", "artery", "dd048b36f91cc5b0f16bc5a7bae5bca66aaaf0e3a95c1e2b5e55c397062c1647"),
    ("FJ2294", "radial_artery", "artery", "cca326b54b9f4e6ed4c4a8ccf258959a3a3c54aff996b894eacca20af05217d2"),
    ("FJ2310", "ulnar_artery", "artery", "6bef22a74e2e6ae2d3033c4982fdb75abbadc9b255e76770211d61b3dd4796c1"),
    ("FJ2275", "common_interosseous_artery", "artery",
     "96afb03f4aa0d1a62ccb95c8b1a7094da8104f9a9cb193e02ea2706707f473ce"),
    ("FJ2266", "anterior_interosseous_artery", "artery",
     "a8b244ec1ae503c6cd71562a8b80427a49459c111dfbd5e4837d1279c7fe07bd"),
    ("FJ2269", "axillary_vein", "vein", "24438422321aa6665de6394aa39e79fdeabdf2bc56427a3419da4dc630546464"),
    ("FJ2341", "medial_brachial_vein", "vein", "0468a157795c7346d964d1884627464d5cfe9c4c8bcc84661aefdb2bc2d18259"),
    ("FJ2270", "basilic_vein", "vein", "9340492869064c52e522a426c4c2bdb73f0ccfc8392dee56f01a8186f6187ba5"),
    ("FJ2272", "cephalic_vein", "vein", "b57bd07b9e940b76500243e88b2d0f32fac59fff6ddea84419b254c82a6256f8"),
    ("FJ2287", "median_cubital_vein", "vein", "82a121207952ed3f38b387186dbccef17f76fd6f2e90b080dc045796430a30f4"),
    ("FJ2296", "radial_vein", "vein", "056273377aef9446e304ea3fd8d5587017b48ddc356b9a981af52da8cd199530"),
    ("FJ2312", "ulnar_vein", "vein", "025b487bc69d73be64f065f36d60a86fac60ed1717fcc158e9eaab8c8cd8787b"),
    ("FJ2286", "median_antebrachial_vein", "vein", "d7f83f57d6c7d22577bf5b5fa8c9f93dab356539dc36c509cff80395ceca75a5"),
)

# The one size correction. R18b (section 2.1) found the atlas cephalic vein about 1.5 times too thick (equivalent
# diameter 4.1 mm) with an 18 mm flare at its deltopectoral end. The measured calibre, all in healthy living adults:
#   cappelletti2022 (full, n = 30, supine, B-mode): cross-section 5.5 mm2, i.e. a circle of 2.65 mm;
#   mukai2020 (full, n = 20, at the elbow, seated): maximum diameter 2.7 +/- 1.4 mm.
# The target is the circle of cappelletti2022's area, the one measured as an area (veins are not round, so an
# area is the right quantity to match). Ultrasound sees the lumen; the cephalic's wall thickness was not found
# (R18b 3.2), so no wall is added: the surface is set to the lumen.
CEPHALIC = {
    "file": "FJ2272",
    "target_diameter_mm": 2 * math.sqrt(5.5 / math.pi),
    "sources": ["cappelletti2022", "mukai2020"],
}
# R18b also reported an 18 mm flare at the cephalic's deltopectoral end. That came from slicing in horizontal (z)
# slabs, which cut the vein lengthwise where it turns medially toward the axillary vein; cuts perpendicular to the
# centreline (profile() below) find no flare (largest station 5.0 mm before the correction), so none is removed.
STATION_MM = 5.0      # spacing of the cross-section stations along a centreline
BAND_MM = 2.0         # width of the equal-distance rings used to find the centreline
JOIN_MM = 3.0         # a centreline end this close to another vessel's tube is counted as joining it
DIGITS = 4            # decimals written for each coordinate


# ------------------------------------------------------------------ small vector helpers
def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def add(a, b):
    return (a[0] + b[0], a[1] + b[1], a[2] + b[2])


def mul(a, s):
    return (a[0] * s, a[1] * s, a[2] * s)


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def norm(a):
    return math.sqrt(dot(a, a))


def unit(a):
    n = norm(a)
    return mul(a, 1.0 / n) if n > 0 else (0.0, 0.0, 0.0)


def sha256(data):
    return hashlib.sha256(data).hexdigest()


# ------------------------------------------------------------------ reading
def input_dir(argv):
    if "--input" in argv:
        return pathlib.Path(argv[argv.index("--input") + 1])
    local = pathlib.Path(os.environ["KENOMA_LOCAL"]) if os.environ.get("KENOMA_LOCAL") else ROOT / "local"
    return local / "research-data" / "bp3d-vessels"


def read_obj(text):
    vertices, faces, header = [], [], {}
    for line in text.splitlines():
        if line.startswith("v "):
            vertices.append(tuple(float(x) for x in line.split()[1:4]))
        elif line.startswith("f "):
            faces.append(tuple(int(t.split("/")[0]) - 1 for t in line.split()[1:]))
        elif line.startswith("# ") and " : " in line:
            key, _, value = line[2:].partition(" : ")
            header[key.strip()] = value.strip()
        elif line.startswith("# Volume(cm3):"):
            header["Volume(cm3)"] = line.split(":", 1)[1].strip()
    return vertices, faces, header


# ------------------------------------------------------------------ topology repair
def weld(vertices, faces):
    """Merges vertices at the same position; drops faces that collapse or repeat. Returns the welded mesh and
    the counts of merged vertices, collapsed faces and repeated faces."""
    index, remap = {}, []
    for v in vertices:
        remap.append(index.setdefault(v, len(index)))
    welded = list(index)
    kept, seen, collapsed, repeated = [], set(), 0, 0
    for f in faces:
        f = tuple(remap[i] for i in f)
        if len(set(f)) != 3:
            collapsed += 1
            continue
        key = tuple(sorted(f))
        if key in seen:
            repeated += 1
            continue
        seen.add(key)
        kept.append(f)
    return welded, kept, len(vertices) - len(welded), collapsed, repeated


def pieces(n_vertices, faces):
    """Face lists of the connected pieces (sharing a vertex), largest first; ties keep first-face order."""
    parent = list(range(n_vertices))

    def root(i):
        while parent[i] != i:
            parent[i] = parent[parent[i]]
            i = parent[i]
        return i

    for f in faces:
        r = [root(i) for i in f]
        low = min(r)
        for x in r:
            parent[x] = low
    groups = {}
    for f in faces:
        groups.setdefault(root(f[0]), []).append(f)
    return sorted(groups.values(), key=lambda g: -len(g))


def area_of(vertices, faces):
    return sum(0.5 * norm(cross(sub(vertices[b], vertices[a]), sub(vertices[c], vertices[a]))) for a, b, c in faces)


def signed_volume(vertices, faces):
    return sum(dot(vertices[a], cross(vertices[b], vertices[c])) for a, b, c in faces) / 6.0


def edge_faces(faces):
    out = {}
    for fi, f in enumerate(faces):
        for k in range(3):
            a, b = f[k], f[(k + 1) % 3]
            out.setdefault((min(a, b), max(a, b)), []).append(fi)
    return out


def check_closed(vertices, faces):
    """Raises unless the surface is one closed, oriented 2-manifold of genus 0 with positive volume."""
    directed = {}
    for f in faces:
        for k in range(3):
            e = (f[k], f[(k + 1) % 3])
            directed[e] = directed.get(e, 0) + 1
    for (a, b), c in directed.items():
        if c != 1 or directed.get((b, a)) != 1:
            raise ValueError(f"edge {a}-{b} is not shared by exactly two oppositely oriented faces")
    fan = {}
    for f in faces:
        for k in range(3):
            fan.setdefault(f[k], {})[f[(k + 1) % 3]] = f[(k + 2) % 3]
    for v, ring in fan.items():
        start = next(iter(ring))
        x, steps = ring[start], 1
        while x != start:
            x = ring[x]
            steps += 1
        if steps != len(ring):
            raise ValueError(f"vertex {v} is not a single fan (non-manifold vertex)")
    used = {i for f in faces for i in f}
    euler = len(used) - len(directed) // 2 + len(faces)
    if euler != 2:
        raise ValueError(f"Euler characteristic {euler}, not 2")
    if len(pieces(len(vertices), faces)) != 1:
        raise ValueError("more than one piece")
    if signed_volume(vertices, faces) <= 0:
        raise ValueError("enclosed volume is not positive")
    return euler


def tri_crossings(vertices, faces):
    """Number of pairs of faces sharing no vertex in which an edge of one passes through the other."""
    def seg_tri(p, q, a, b, c):
        e1, e2 = sub(b, a), sub(c, a)
        d = sub(q, p)
        h = cross(d, e2)
        det = dot(e1, h)
        if abs(det) < 1e-14:
            return False
        s = sub(p, a)
        u = dot(s, h) / det
        if u < 0 or u > 1:
            return False
        qv = cross(s, e1)
        v = dot(d, qv) / det
        if v < 0 or u + v > 1:
            return False
        t = dot(e2, qv) / det
        return 0 < t < 1

    boxes = []
    for f in faces:
        P = [vertices[i] for i in f]
        boxes.append(([min(p[k] for p in P) for k in range(3)], [max(p[k] for p in P) for k in range(3)]))
    cell = 2.0
    grid = {}
    for fi, (lo, hi) in enumerate(boxes):
        r = [range(int(math.floor(lo[k] / cell)), int(math.floor(hi[k] / cell)) + 1) for k in range(3)]
        for i in r[0]:
            for j in r[1]:
                for k in r[2]:
                    grid.setdefault((i, j, k), []).append(fi)
    tested, count = set(), 0
    for members in grid.values():
        for x in range(len(members)):
            for y in range(x + 1, len(members)):
                fi, gj = members[x], members[y]
                key = (fi, gj) if fi < gj else (gj, fi)
                if key in tested:
                    continue
                tested.add(key)
                f, g = faces[fi], faces[gj]
                if set(f) & set(g):
                    continue
                (alo, ahi), (blo, bhi) = boxes[fi], boxes[gj]
                if any(ahi[k] < blo[k] or bhi[k] < alo[k] for k in range(3)):
                    continue
                A = [vertices[i] for i in f]
                B = [vertices[i] for i in g]
                if any(seg_tri(A[k], A[(k + 1) % 3], *B) for k in range(3)) or any(
                        seg_tri(B[k], B[(k + 1) % 3], *A) for k in range(3)):
                    count += 1
    return count


# ------------------------------------------------------------------ centreline and cross-sections
def dijkstra(adj, source):
    dist = [math.inf] * len(adj)
    dist[source] = 0.0
    heap = [(0.0, source)]
    while heap:
        d, v = heapq.heappop(heap)
        if d > dist[v]:
            continue
        for w, l in adj[v]:
            nd = d + l
            if nd < dist[w]:
                dist[w] = nd
                heapq.heappush(heap, (nd, w))
    return dist


def centreline(vertices, faces):
    """A smoothed centreline polyline (points every ~1 mm) found from rings of equal surface distance from one
    end, and the number of rings that split into more than one loop (a sign of a branch)."""
    adj = [[] for _ in vertices]
    for (a, b) in edge_faces(faces):
        l = norm(sub(vertices[a], vertices[b]))
        adj[a].append((b, l))
        adj[b].append((a, l))
    used = sorted({i for f in faces for i in f})
    d0 = dijkstra(adj, used[0])
    end_a = max(used, key=lambda i: (d0[i], -i))
    da = dijkstra(adj, end_a)
    # vertex areas (a third of each face round it) weight the ring centroids
    va = [0.0] * len(vertices)
    for a, b, c in faces:
        s = 0.5 * norm(cross(sub(vertices[b], vertices[a]), sub(vertices[c], vertices[a]))) / 3.0
        va[a] += s
        va[b] += s
        va[c] += s
    bands = {}
    for i in used:
        bands.setdefault(int(da[i] // BAND_MM), []).append(i)
    pts, split = [], 0
    for k in sorted(bands):
        members = bands[k]
        w = sum(va[i] for i in members)
        if w <= 0:
            continue
        pts.append(mul(
            (sum(vertices[i][0] * va[i] for i in members), sum(vertices[i][1] * va[i] for i in members),
             sum(vertices[i][2] * va[i] for i in members)), 1.0 / w))
        inband = set(members)
        parent = {i: i for i in members}

        def root(i):
            while parent[i] != i:
                parent[i] = parent[parent[i]]
                i = parent[i]
            return i

        for i in members:
            for j, _ in adj[i]:
                if j in inband:
                    parent[root(i)] = root(j)
        groups = {}
        for i in members:
            groups[root(i)] = groups.get(root(i), 0.0) + va[i]
        big = [g for g in groups.values() if g > 0.1 * w]
        if len(big) > 1:
            split += 1
    # moving-average smoothing (window 5), ends kept, then resample every 1 mm
    sm = []
    for i in range(len(pts)):
        lo, hi = max(0, i - 2), min(len(pts), i + 3)
        if i in (0, len(pts) - 1):
            sm.append(pts[i])
            continue
        n = hi - lo
        sm.append(mul((sum(p[0] for p in pts[lo:hi]), sum(p[1] for p in pts[lo:hi]), sum(p[2] for p in pts[lo:hi])),
                      1.0 / n))
    return resample(sm, 1.0), split


def polyline_length(pts):
    return sum(norm(sub(pts[i + 1], pts[i])) for i in range(len(pts) - 1))


def resample(pts, step):
    out, carry = [pts[0]], 0.0
    for i in range(len(pts) - 1):
        a, b = pts[i], pts[i + 1]
        seg = norm(sub(b, a))
        t = step - carry
        while t <= seg:
            out.append(add(a, mul(sub(b, a), t / seg)))
            t += step
        carry = seg - (t - step)
    if norm(sub(out[-1], pts[-1])) > 1e-9:
        out.append(pts[-1])
    return out


def at_arclength(pts, s):
    """Point and unit tangent at arc length s along a polyline."""
    acc = 0.0
    for i in range(len(pts) - 1):
        seg = norm(sub(pts[i + 1], pts[i]))
        if acc + seg >= s or i == len(pts) - 2:
            t = min(1.0, max(0.0, (s - acc) / seg)) if seg > 0 else 0.0
            lo, hi = max(0, i - 2), min(len(pts) - 1, i + 3)
            return add(pts[i], mul(sub(pts[i + 1], pts[i]), t)), unit(sub(pts[hi], pts[lo]))
        acc += seg
    return pts[-1], unit(sub(pts[-1], pts[-2]))


def section_area(vertices, faces, p, n):
    """Area of the cut of the surface by the plane through p with normal n, taking the loop nearest p."""
    sd = [dot(sub(v, p), n) for v in vertices]
    segs = []
    for f in faces:
        cuts = []
        for k in range(3):
            a, b = f[k], f[(k + 1) % 3]
            if (sd[a] >= 0) != (sd[b] >= 0):
                t = sd[a] / (sd[a] - sd[b])
                cuts.append(((min(a, b), max(a, b)), add(vertices[a], mul(sub(vertices[b], vertices[a]), t))))
        if len(cuts) == 2:
            segs.append(cuts)
    if not segs:
        return None
    link = {}
    for s in segs:
        (ka, pa), (kb, pb) = s
        link.setdefault(ka, []).append((kb, pa, pb))
        link.setdefault(kb, []).append((ka, pb, pa))
    u = unit(cross(n, (1.0, 0.0, 0.0) if abs(n[0]) < 0.9 else (0.0, 1.0, 0.0)))
    w = cross(n, u)
    seen, best = set(), None
    for start in link:
        if start in seen:
            continue
        loop, key, prev = [], start, None
        while key not in seen:
            seen.add(key)
            options = [o for o in link[key] if o[0] != prev] or link[key]
            nk, pk, _ = options[0]
            loop.append(pk)
            prev, key = key, nk
        if len(loop) < 3:
            continue
        q = [(dot(sub(x, p), u), dot(sub(x, p), w)) for x in loop]
        area = 0.5 * abs(sum(q[i][0] * q[(i + 1) % len(q)][1] - q[(i + 1) % len(q)][0] * q[i][1]
                             for i in range(len(q))))
        cx = sum(x[0] for x in q) / len(q)
        cy = sum(x[1] for x in q) / len(q)
        dist = math.hypot(cx, cy)
        if best is None or dist < best[0]:
            best = (dist, area)
    return best[1] if best else None


def profile(vertices, faces, line):
    """Cross-section stations every STATION_MM along the centreline, skipping one diameter-ish (4 mm) at each
    end where a cut would meet the cap: (arc length, point, equivalent diameter sqrt(4A/pi))."""
    length = polyline_length(line)
    out, s = [], 4.0
    while s <= length - 4.0:
        p, t = at_arclength(line, s)
        a = section_area(vertices, faces, p, t)
        if a:
            out.append((s, p, 2.0 * math.sqrt(a / math.pi)))
        s += STATION_MM
    return out


def nearest_on_polyline(line, x):
    best = (math.inf, line[0], 0.0)
    acc = 0.0
    for i in range(len(line) - 1):
        a, b = line[i], line[i + 1]
        ab = sub(b, a)
        l2 = dot(ab, ab)
        t = 0.0 if l2 == 0 else min(1.0, max(0.0, dot(sub(x, a), ab) / l2))
        q = add(a, mul(ab, t))
        d = norm(sub(x, q))
        if d < best[0]:
            best = (d, q, acc + t * math.sqrt(l2))
        acc += math.sqrt(l2)
    return best


# ------------------------------------------------------------------ the size correction
def rescale_cephalic(vertices, faces, line):
    """Scales the surface toward its centreline (each vertex toward its nearest centreline point) by the one
    factor that makes the median cross-section the target circle. Returns new vertices, a description and the
    numbers. The atlas's taper along the vein and its course are kept."""
    prof = profile(vertices, faces, line)
    ds = sorted(d for _, _, d in prof)
    median = ds[len(ds) // 2] if len(ds) % 2 else 0.5 * (ds[len(ds) // 2 - 1] + ds[len(ds) // 2])
    target = CEPHALIC["target_diameter_mm"]
    k = target / median
    out = []
    for v in vertices:
        _, q, _ = nearest_on_polyline(line, v)
        out.append(add(q, mul(sub(v, q), k)))
    desc = (f"scaled toward its centreline by {k:.3f}: median cross-section diameter {median:.2f} mm (largest "
            f"{ds[-1]:.2f} mm) to {target:.2f} mm, the circle of the measured 5.5 mm2 (cappelletti2022; mukai2020 "
            "2.7 +/- 1.4 mm at the elbow); taper and course kept")
    return out, desc, {"scale": k, "median_before_mm": median, "largest_before_mm": ds[-1], "target_mm": target}


# ------------------------------------------------------------------ one vessel
def fmt(x):
    s = f"{x:.{DIGITS}f}"
    return "0.0000" if s == "-0.0000" else s


def repair(fid, slug, kind, data):
    text = data.decode("utf-8", errors="replace")
    V0, F0, header = read_obj(text)
    steps = []
    src_pieces = len(pieces(len(V0), F0))
    V, F, merged, collapsed, repeated = weld(V0, F0)
    steps.append(f"{merged} vertices at the same position merged; {collapsed} collapsed and {repeated} repeated "
                 f"faces dropped")
    if collapsed or repeated:
        raise ValueError(f"{fid}: faces collapse or repeat after merging; the repair does not handle that")
    # The atlas files' open edges and extra "pieces" are seams where the polygon reduction duplicated vertices.
    # Merging those vertices must leave one closed, consistently oriented tube; anything else stops the run
    # rather than being patched over (no hole filling or sliver dropping was needed for these inputs).
    euler = check_closed(V, F)
    if src_pieces > 1 or merged:
        steps.append(f"the {src_pieces} pieces and the open edges of the source were seams of duplicated vertices; "
                     f"after merging the surface is one closed tube (Euler characteristic {euler}), "
                     "every vertex kept in place")
    line, split = centreline(V, F)
    correction = None
    if fid == CEPHALIC["file"]:
        V, desc, correction = rescale_cephalic(V, F, line)
        steps.append(desc)
    else:
        steps.append("size unchanged (no measurement shows it wrong; see comparison_with_measurements)")
    # write, then re-read the written text so every check below is on exactly the committed geometry
    lines = [
        f"# {header.get('English name', fid)}: BodyParts3D 4.0 element {fid} ({header.get('Concept ID', '')}), "
        f"repaired by {TOOL}:",
    ]
    lines += [f"# - {s}." for s in steps]
    lines += [
        f"# {ATTRIBUTION}.",
        "# https://creativecommons.org/licenses/by/4.0/ ; this file is an adaptation and stays under CC BY 4.0.",
        f"# Source: {ARCHIVE} member {fid}.obj, SHA-256 {sha256(data)}",
        "# Not covered by the repository's Apache-2.0 licence; provided without warranty. Record: "
        "models/atlas/bodyparts3d/LICENSE-AND-ATTRIBUTION.md.",
        "# Interim geometry: to be replaced by the project's own segmentation of open imaging.",
        "# Units and axes as in the atlas: millimetres; x toward the left, y toward the back, z up.",
    ]
    lines += ["v " + " ".join(fmt(c) for c in v) for v in V]
    lines += ["f " + " ".join(str(i + 1) for i in f) for f in F]
    out = ("\n".join(lines) + "\n").encode("utf-8")
    V, F, _ = read_obj(out.decode("utf-8"))
    euler = check_closed(V, F)
    crossings = tri_crossings(V, F)
    if crossings:
        raise ValueError(f"{fid}: {crossings} face pairs cross after repair")
    line, split = centreline(V, F)
    prof = profile(V, F, line)
    area = area_of(V, F)
    vol = signed_volume(V, F)
    facts = {
        "file": f"{fid}_{slug}.obj",
        "atlas_file_id": fid,
        "concept_id": header.get("Concept ID", ""),
        "english_name": header.get("English name", ""),
        "kind": kind,
        "source_sha256": sha256(data),
        "sha256": sha256(out),
        "source": {"vertices": len(V0), "faces": len(F0), "pieces": src_pieces,
                   "header_volume_cm3": float(header.get("Volume(cm3)", "nan"))},
        "repairs": steps,
        "result": {
            "vertices": len(V), "faces": len(F), "pieces": 1, "closed": True, "euler_characteristic": euler,
            "crossing_face_pairs": crossings, "volume_cm3": round(vol / 1000.0, 4), "area_mm2": round(area, 2),
            "equivalent_diameter_mm": round(4 * vol / area, 3),
            "equivalent_length_mm": round(area * area / (4 * math.pi * vol), 1),
            "centreline_length_mm": round(polyline_length(line), 1),
            "centreline_split_rings": split,
        },
    }
    if correction:
        facts["size_correction"] = {k: (round(v, 4) if isinstance(v, float) else v) for k, v in correction.items()}
        facts["size_correction"]["sources"] = CEPHALIC["sources"]
    cl = {
        "points_mm": [[round(c, 2) for c in p] for p in line[::2] + ([line[-1]] if (len(line) - 1) % 2 else [])],
        "stations": [{"s_mm": round(s, 1), "point_mm": [round(c, 2) for c in p], "diameter_mm": round(d, 3)}
                     for s, p, d in prof],
    }
    return out, facts, cl, (V, F, line, prof)


# ------------------------------------------------------------------ comparison with measurements
def landmarks():
    lm = json.loads(LANDMARKS.read_text())
    return {(x["bone"], x["landmark"]): tuple(1000.0 * c for c in x["release4_mesh_m"]) for x in lm["landmarks"]}


def comparisons(geo):
    """Diameters, branching levels and lengths against R18b's cited values. Each row: what, model value,
    measured value, source and read depth, verdict."""
    L = landmarks()
    epi = mul(add(L[("humerus", "medial_epicondyle")], L[("humerus", "lateral_epicondyle")]), 0.5)
    sty_z = 0.5 * (L[("radius", "radial_styloid_tip")][2] + L[("ulna", "ulnar_styloid_tip")][2])
    med_epi_z = L[("humerus", "medial_epicondyle")][2]

    def stations(fid):
        return geo[fid][3]

    def d_near_z(fid, z, half=5.0):
        ds = [d for _, p, d in stations(fid) if abs(p[2] - z) <= half]
        return (sum(ds) / len(ds), len(ds)) if ds else (None, 0)

    def d_first(fid, mm=20.0, from_top=True):
        st = stations(fid)
        top_first = st[0][1][2] > st[-1][1][2]
        seq = st if top_first == from_top else st[::-1]
        s0 = seq[0][0]
        ds = [d for s, _, d in seq if abs(s - s0) <= mm]
        return sum(ds) / len(ds)

    def interior(fid):
        ds = sorted(d for _, _, d in stations(fid))
        return ds[len(ds) // 2], ds[0], ds[-1]

    def low_end(fid):
        line = geo[fid][2]
        return min(line[0], line[-1], key=lambda p: p[2])

    def high_end(fid):
        line = geo[fid][2]
        return max(line[0], line[-1], key=lambda p: p[2])

    rows = []

    def row(group, what, model, measured, source, verdict):
        rows.append({"group": group, "what": what, "model": model, "measured": measured, "source": source,
                     "verdict": verdict})

    def within(x, lo, hi):
        return "within" if lo <= x <= hi else ("above" if x > hi else "below")

    # --- diameters (atlas arteries are drawn at the outer wall: lumen + 2 x wall)
    bp = d_first("FJ2271", 20.0, True)
    row("diameter", "brachial artery, first 20 mm below its top (outer)", f"{bp:.2f} mm",
        "5.5 mm lumen proximal, young; + 2 x 0.40 mm wall = 6.3 mm", "bjarnegard2010 (abstract)",
        f"{within(bp, 6.3 - 0.8, 6.3 + 0.8)} 6.3 +/- 0.8 mm (judgement band; abstract only)")
    bif = low_end("FJ2271")
    bd, n = d_near_z("FJ2271", bif[2] + 10.0)
    row("diameter", "brachial artery 10 mm above its lower end (outer)", f"{bd:.2f} mm",
        "lumen 3.6 +/- 0.6 mm 1 cm above the bifurcation (n 304, 41.7 y); + 2 x 0.40 mm wall = 4.4 +/- 0.6 mm; "
        "male 20 y 50th percentile lumen 3.80 mm (+ wall 4.6 mm)",
        "zhang2025 (full); holder2021 (full); wall from bjarnegard2010 (abstract)",
        f"{within(bd, 3.8, 5.0)} 4.4 +/- 0.6 mm")
    for fid, name, meas, lum, sd in (("FJ2294", "radial", "2.8 +/- 0.6", 2.8, 0.6),
                                     ("FJ2310", "ulnar", "2.7 +/- 0.5", 2.7, 0.5)):
        d, n = d_near_z(fid, sty_z + 20.0)
        outer = lum + 2 * 0.28
        row("diameter", f"{name} artery 2 cm above the styloids (outer)", f"{d:.2f} mm",
            f"lumen {meas} mm 2 cm above the wrist (n 304); + 2 x 0.28 mm wall = {outer:.2f} mm",
            "zhang2025 (full); radial wall laurent1994 (abstract)", f"{within(d, outer - sd, outer + sd)} "
            f"{outer:.2f} +/- {sd} mm")
    dbp = d_first("FJ2277", 10.0, True)
    row("diameter", "deep brachial artery, first 10 mm (outer)", f"{dbp:.2f} mm",
        "proximal 2.3 +/- 0.5 mm (n 28, living, ultrasound); + 2 x 0.28 mm wall (radial's, judgement) = "
        "2.86 +/- 0.5 mm; origin 2.86 mm (1.74-4.22), cadaver",
        "vandepol2016 (full); przybycien2025 (abstract)", f"{within(dbp, 2.36, 3.36)} 2.86 +/- 0.5 mm; "
        f"{within(dbp, 1.74, 4.22)} the cadaver range")
    am, alo, ahi = interior("FJ2266")
    row("diameter", "anterior interosseous artery, median (range) of stations", f"{am:.2f} ({alo:.2f}-{ahi:.2f}) mm",
        "1.59 +/- 0.05 mm proximal, 1.30 +/- 0.07 mm distal (CT angiography)", "kodaira2026 (abstract)",
        f"{within(am, 1.30, 1.59 + 0.5)} 1.3-1.6 mm plus a wall (lead only)")
    avp = d_first("FJ2269", 20.0, True)
    row("diameter", "axillary vein, 20 mm at its upper (proximal) end", f"{avp:.2f} mm",
        "proximal 10.4 +/- 2.1 mm, cadaver", "ibis2026 (abstract)",
        f"{within(avp, 8.3, 12.5)} 10.4 +/- 2.1 mm; not corrected: one cadaver abstract is a lead, not a model "
        "input (R18b conventions)")
    bz = med_epi_z + 30.0
    bb, n = d_near_z("FJ2270", bz, 10.0)
    row("diameter", "basilic vein 2-4 cm above the medial epicondyle", f"{bb:.2f} mm",
        "5.1 +/- 1.3 mm at rest (n 96 veins); CSA 16.9 mm2 = 4.6 mm (n 30)", "mahler2011 (full); cappelletti2022 (full)",
        f"{within(bb, 3.8, 6.4)} 5.1 +/- 1.3 mm")
    cm, clo, chi = interior("FJ2272")
    ce, n = d_near_z("FJ2272", epi[2], 10.0)
    row("diameter", "cephalic vein, median of stations (after correction)", f"{cm:.2f} mm (range {clo:.2f}-{chi:.2f})",
        "CSA 5.5 mm2 = 2.65 mm (n 30, supine); upper arm 3.1 mm (n 12, conference abstract); cadaver lumen 1.8 mm",
        "cappelletti2022 (full); araujo2009 (conf-abs); kiray2013 (full)", "set to 2.65 mm (the correction)")
    row("diameter", "cephalic vein at the epicondyle level (after correction)", f"{ce:.2f} mm",
        "maximum diameter 2.7 +/- 1.4 mm at the elbow (n 20, seated)", "mukai2020 (full)",
        f"{within(ce, 1.3, 4.1)} 2.7 +/- 1.4 mm")
    mc, mlo, mhi = interior("FJ2287")
    row("diameter", "median cubital vein, median of stations", f"{mc:.2f} mm (range {mlo:.2f}-{mhi:.2f})",
        "maximum diameter 4.4 +/- 1.1 mm at the elbow (n 20; veins flattened, so the area-equivalent is smaller)",
        "mukai2020 (full)", f"{within(mc, 3.3, 5.5)} 4.4 +/- 1.1 mm; not corrected")
    vm, vlo, vhi = interior("FJ2341")
    pair = 2.8 * math.sqrt(2)
    row("diameter", "medial brachial vein (one tube for a pair), median of stations",
        f"{vm:.2f} mm (range {vlo:.2f}-{vhi:.2f})",
        f"about 2.8 mm each (preprint lead); a pair's area as one circle = {pair:.2f} mm",
        "R14f lead (preprint)", f"{'above' if vm > pair else 'within'} the pair-equivalent {pair:.2f} mm; "
        "not corrected (no measurement that can be used as model input)")
    for fid, nm in (("FJ2296", "radial vein"), ("FJ2312", "ulnar vein"), ("FJ2286", "median antebrachial vein"),
                    ("FJ2275", "common interosseous artery"), ("FJ2268", "axillary artery")):
        m, lo, hi = interior(fid)
        row("diameter", f"{nm}, median of stations", f"{m:.2f} mm (range {lo:.2f}-{hi:.2f})", "not found",
            "R18b section 1", "no measurement to compare")

    # --- branching levels (mm below the epicondyle midpoint, along z; the atlas arm hangs extended)
    rad_top = high_end("FJ2294")
    uln_top = high_end("FJ2310")
    row("level", "brachial artery lower end below the epicondyle midpoint", f"{epi[2] - bif[2]:.1f} mm",
        "radial origin 35.2 +/- 9.4 mm below the intercondylar line (120 limbs)", "haladaj2018 (full)",
        f"{within(epi[2] - bif[2], 25.8, 44.6)} 35.2 +/- 9.4 mm")
    row("level", "radial artery upper end below the epicondyle midpoint", f"{epi[2] - rad_top[2]:.1f} mm",
        "35.2 +/- 9.4 mm", "haladaj2018 (full)", f"{within(epi[2] - rad_top[2], 25.8, 44.6)} 35.2 +/- 9.4 mm")
    rh = L[("radius", "radial_head_centre")]
    ci_top = high_end("FJ2275")
    row("level", "common interosseous artery origin below the radial head centre", f"{rh[2] - ci_top[2]:.1f} mm",
        "just below the radial tuberosity (textbook; not measured)", "R18b 1.1", "no measurement to compare")
    dbt = high_end("FJ2277")
    row("level", "deep brachial artery origin below the humeral head centre",
        f"{L[('humerus', 'humeral_head_centre')][2] - dbt[2]:.1f} mm", "not found", "R18b 1.1",
        "no measurement to compare")
    row("level", "posterior interosseous artery emergence", "absent from the atlas",
        "6.6 +/- 1.0 cm below the lateral epicondyle", "ai2025 (full)", "missing structure")

    # --- lengths
    dl = polyline_length(geo["FJ2277"][2])
    row("length", "deep brachial artery centreline", f"{dl:.1f} mm", "median 57.6 mm (25 cadavers)",
        "przybycien2025 (abstract)", f"{'longer' if dl > 57.6 else 'shorter'} by {abs(dl - 57.6):.0f} mm "
        "(range not given; abstract only)")
    cl_ = polyline_length(geo["FJ2275"][2])
    row("length", "common interosseous artery centreline", f"{cl_:.1f} mm", "about 1 cm (textbook only)", "R18b 1.1",
        "no measurement to compare")
    for fid, nm in (("FJ2268", "axillary artery"), ("FJ2271", "brachial artery"), ("FJ2294", "radial artery"),
                    ("FJ2310", "ulnar artery")):
        row("length", f"{nm} centreline", f"{polyline_length(geo[fid][2]):.1f} mm", "not found", "R18b 1.1",
            "no measurement to compare")
    return rows


def tube_gap(g, x):
    """Distance from x to the tube (centreline plus local station radius) of vessel g; negative inside."""
    _, _, gline, gprof = g
    d, _, s = nearest_on_polyline(gline, x)
    near = min(gprof, key=lambda t: abs(t[0] - s))
    return d - near[2] / 2


def junctions(geo, names, kinds):
    """Each centreline end and the nearest vessel of the same kind (arteries branch from arteries, veins drain
    into veins): the gap from the end to that vessel's tube, negative when the end lies inside it. An end more
    than JOIN_MM from every same-kind vessel is a free end (it continues into a vessel not included here)."""
    out = []
    for fid, g in geo.items():
        line = g[2]
        for end in (line[0], line[-1]):
            best = min((tube_gap(h, end), gid) for gid, h in geo.items() if gid != fid and kinds[gid] == kinds[fid])
            row = {"vessel": names[fid], "end_mm": [round(c, 1) for c in end]}
            if best[0] <= JOIN_MM:
                row.update(joins=names[best[1]], gap_mm=round(best[0], 2))
            else:
                row.update(joins=None, nearest=names[best[1]], gap_mm=round(best[0], 2))
            out.append(row)
    return out


def overlaps(geo, names):
    """Pairs of surfaces that interpenetrate: the share of one surface's vertices lying inside the other's tube.
    The atlas overlaps vessels at every junction; elsewhere an overlap is a conflict a volume labelling must
    resolve (roadmap step 10)."""
    boxes = {fid: ([min(v[k] for v in g[0]) for k in range(3)], [max(v[k] for v in g[0]) for k in range(3)])
             for fid, g in geo.items()}
    out = []
    for fid, g in geo.items():
        for gid, h in geo.items():
            if gid == fid:
                continue
            (alo, ahi), (blo, bhi) = boxes[fid], boxes[gid]
            if any(ahi[k] < blo[k] - 5 or bhi[k] < alo[k] - 5 for k in range(3)):
                continue
            V = g[0]
            inside = [v for v in V[::4] if all(blo[k] - 5 <= v[k] <= bhi[k] + 5 for k in range(3))
                      and tube_gap(h, v) < -0.05]
            if inside:
                zs = [v[2] for v in inside]
                out.append({"vessel": names[fid], "inside": names[gid],
                            "share_of_vertices_pct": round(100.0 * len(inside) / len(V[::4]), 2),
                            "z_range_mm": [round(min(zs), 1), round(max(zs), 1)]})
    return out


# ------------------------------------------------------------------ main
def build(src_dir):
    files, facts, cls, geo, names = {}, [], {}, {}, {}
    for fid, slug, kind, pinned in VESSELS:
        data = (src_dir / f"{fid}.obj").read_bytes()
        got = sha256(data)
        if got != pinned:
            sys.exit(f"{fid}.obj: sha256 {got} differs from the pinned {pinned}; refetch with "
                     "tools/research/r18b/r18b_bp3d_vessel_fetch.py")
        out, fact, cl, g = repair(fid, slug, kind, data)
        files[fact["file"]] = out
        facts.append(fact)
        cls[fact["file"]] = cl
        geo[fid] = g
        names[fid] = slug
        print(f"{fid} {slug:28} {fact['source']['pieces']:3d} pieces -> 1; faces {fact['source']['faces']:6d} -> "
              f"{fact['result']['faces']:6d}; V {fact['result']['volume_cm3']:.3f} cm3 (header "
              f"{fact['source']['header_volume_cm3']:.3f}); d_eq {fact['result']['equivalent_diameter_mm']:.2f} mm; "
              f"centreline {fact['result']['centreline_length_mm']:.0f} mm", flush=True)
        for step in fact["repairs"]:
            print(f"    - {step}")
    rows = comparisons(geo)
    kinds = {fid: kind for fid, _, kind, _ in VESSELS}
    joins = junctions(geo, names, kinds)
    crossings = overlaps(geo, names)
    print()
    for j in joins:
        print(f"[end] {j['vessel']} at z {j['end_mm'][2]:.0f}: "
              + (f"joins {j['joins']}" if j["joins"] else f"free end (nearest {j['nearest']})")
              + f", gap {j['gap_mm']:+.2f} mm")
    for o in crossings:
        print(f"[overlap] {o['share_of_vertices_pct']:5.2f} % of {o['vessel']} lies inside {o['inside']} "
              f"(z {o['z_range_mm'][0]:.0f}-{o['z_range_mm'][1]:.0f})")
    manifest = {
        "schema_version": "1.0",
        "description": "Interim arm vessel surfaces repaired from BodyParts3D release 4.0 (watertight, one piece "
                       "each; cephalic vein resized to measured calibre). Not yet used by the arm volume or the "
                       "solver (roadmap step 10).",
        "generated_by": TOOL,
        "report": "docs/plans/accurate-arm-baseline/reports/vessels-geometry-interim.md",
        "licence": "CC-BY-4.0 (adaptation of BodyParts3D release 4.0; see ../LICENSE-AND-ATTRIBUTION.md)",
        "attribution": ATTRIBUTION,
        "changes_notice": "Modified from the original: see `repairs` per file.",
        "source_archive": ARCHIVE,
        "source_subject": {
            "framework": "TARO Japanese adult male voxel model (nagaoka2002), hand-modelled vessels "
                         "(bodyparts3d-2009; release note: 'the data may still contain many ERRORS')",
            "sex": "male", "age_y": 22, "height_cm": 172.8, "mass_kg": 65,
        },
        "units": "mm; x toward the subject's left, y toward the back, z up (atlas axes)",
        "files": facts,
        "junctions": joins,
        "overlaps": crossings,
        "comparison_with_measurements": rows,
    }
    files["manifest.json"] = (json.dumps(manifest, indent=1, ensure_ascii=False) + "\n").encode("utf-8")
    files["centrelines.json"] = (json.dumps({
        "description": "Centrelines (points every ~2 mm) and cross-section stations (every 5 mm; equivalent "
                       "diameter sqrt(4A/pi) of the planar cut perpendicular to the centreline) of each surface",
        "generated_by": TOOL, "units": "mm", "files": cls}, indent=None, separators=(",", ":")) + "\n").encode()
    return files, rows


def main():
    argv = sys.argv[1:]
    src = input_dir(argv)
    files, rows = build(src)
    print()
    for r in rows:
        print(f"[{r['group']}] {r['what']}: model {r['model']} | measured {r['measured']} ({r['source']}) -> "
              f"{r['verdict']}")
    if "--check" in argv:
        bad = []
        for name, data in files.items():
            p = OUTPUT / name
            if not p.exists() or p.read_bytes() != data:
                bad.append(name)
        extra = sorted(p.name for p in OUTPUT.iterdir() if p.name not in files) if OUTPUT.exists() else []
        if bad or extra:
            sys.exit(f"--check: differs: {bad}; not produced by this script: {extra}")
        print(f"\n--check: all {len(files)} committed files match")
        return
    OUTPUT.mkdir(parents=True, exist_ok=True)
    for name, data in files.items():
        (OUTPUT / name).write_bytes(data)
    print(f"\nwrote {len(files)} files to {OUTPUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
