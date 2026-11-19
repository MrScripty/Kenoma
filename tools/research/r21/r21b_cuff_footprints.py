#!/usr/bin/env python3
"""R21b: the rotator cuff's attachment meshes of van Beesel 2025 (human specimen 36).

Report: docs/plans/accurate-arm-baseline/reports/r21b-cuff-meshes.md.

Inputs (not committed; fetched into the git-ignored local/ folder, CC BY 4.0):
- local/research-data/vanbeesel2025/MeshFiles.zip, Zenodo record 14063538
  (https://zenodo.org/api/records/14063538/files/MeshFiles.zip/content),
  183,660,743 bytes, md5 33d585f34d76ece5bd90cd36f7f2a237 (Zenodo's), sha256 below.
- local/research-data/vanbeesel2025/DataAndCode.zip, same record, 319,992 bytes,
  md5 50ad9dea0c54cc24c8da085c0f8c0bcb, sha256 below (its Muscle_data.xlsx is the paper's Table 2).
- models/arm/arm.json (committed builder output, sha256 below), for the model's cuff part insertions.

The archives are untrusted data: they are read in memory with zipfile, never extracted or executed.

    python3 -I tools/research/r21/r21b_cuff_footprints.py      # about 1 minute

Prints each computed value beside the report's printed one; exits 1 on any mismatch.
"""
import hashlib
import io
import json
import math
import os
import sys
import xml.etree.ElementTree as ET
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
from arith import check, note, summary  # noqa: E402

DATA = os.path.join(ROOT, "local", "research-data", "vanbeesel2025")
MESH_SHA = "1a48a1aa181694b2c42f85549c0e3323da867d3793fee3273a63215551cfc8b7"
CODE_SHA = "4456495073a8a19485e8e09857b04f1553a34d78725a17c3067afda887467d32"
ARM_SHA = "f07719f7d05dba9fc0adfad0f2e09defa787d092f5c624d5a64e33b68dcc2be6"
H = "36-Homo-sapiens/"


def read_checked(path, sha):
    if not os.path.exists(path):
        raise SystemExit(f"{path} is missing: fetch it from Zenodo record 14063538 (see the docstring)")
    with open(path, "rb") as fh:
        raw = fh.read()
    digest = hashlib.sha256(raw).hexdigest()
    if digest != sha:
        raise SystemExit(f"{path}: sha256 {digest}, expected {sha}")
    return raw


# ------------------------------------------------------------------ meshes
def load_obj(z, name):
    verts, tris = [], []
    for line in io.TextIOWrapper(io.BytesIO(z.read(name)), encoding="utf-8", errors="replace"):
        if line.startswith("v "):
            p = line.split()
            verts.append((float(p[1]), float(p[2]), float(p[3])))
        elif line.startswith("f "):
            idx = [int(t.split("/")[0]) - 1 for t in line.split()[1:]]
            for k in range(1, len(idx) - 1):
                tris.append((idx[0], idx[k], idx[k + 1]))
    return verts, tris


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def norm(a):
    return math.sqrt(dot(a, a))


def triangles(verts, tris):
    """(centroid, area) of each triangle."""
    out = []
    for a, b, c in tris:
        pa, pb, pc = verts[a], verts[b], verts[c]
        area = 0.5 * norm(cross(sub(pb, pa), sub(pc, pa)))
        out.append((((pa[0] + pb[0] + pc[0]) / 3, (pa[1] + pb[1] + pc[1]) / 3,
                     (pa[2] + pb[2] + pc[2]) / 3), area))
    return out


def topology(tris):
    edges = {}
    for a, b, c in tris:
        for e in ((a, b), (b, c), (c, a)):
            k = (min(e), max(e))
            edges[k] = edges.get(k, 0) + 1
    used = len({i for t in tris for i in t})
    boundary = sum(1 for v in edges.values() if v == 1)
    return used - len(edges) + len(tris), boundary


def jacobi_eigen(m):
    """Eigenvalues and eigenvectors (columns) of a symmetric 3x3 matrix, largest first."""
    a = [row[:] for row in m]
    v = [[1.0 if i == j else 0.0 for j in range(3)] for i in range(3)]
    for _ in range(100):
        off = max(abs(a[0][1]), abs(a[0][2]), abs(a[1][2]))
        if off < 1e-14:
            break
        for p, q in ((0, 1), (0, 2), (1, 2)):
            if abs(a[p][q]) < 1e-300:
                continue
            theta = (a[q][q] - a[p][p]) / (2 * a[p][q])
            t = math.copysign(1.0, theta) / (abs(theta) + math.sqrt(theta * theta + 1))
            c = 1 / math.sqrt(t * t + 1)
            s = t * c
            for k in range(3):
                akp, akq = a[k][p], a[k][q]
                a[k][p], a[k][q] = c * akp - s * akq, s * akp + c * akq
            for k in range(3):
                apk, aqk = a[p][k], a[q][k]
                a[p][k], a[q][k] = c * apk - s * aqk, s * apk + c * aqk
            for k in range(3):
                vkp, vkq = v[k][p], v[k][q]
                v[k][p], v[k][q] = c * vkp - s * vkq, s * vkp + c * vkq
    order = sorted(range(3), key=lambda i: -a[i][i])
    return [a[i][i] for i in order], [tuple(v[k][i] for k in range(3)) for i in order]


def spread(points, weights):
    total = sum(weights)
    c = tuple(sum(p[i] * w for p, w in zip(points, weights)) / total for i in range(3))
    m = [[0.0] * 3 for _ in range(3)]
    for p, w in zip(points, weights):
        r = sub(p, c)
        for i in range(3):
            for j in range(3):
                m[i][j] += w * r[i] * r[j]
    return c, m


def nearest_distances(cloud, queries, cell=2.0):
    """Distance from each query point to the nearest cloud vertex (grid hash)."""
    grid = {}
    for p in cloud:
        grid.setdefault((int(p[0] // cell), int(p[1] // cell), int(p[2] // cell)), []).append(p)
    out = []
    for q in queries:
        key = (int(q[0] // cell), int(q[1] // cell), int(q[2] // cell))
        best = float("inf")
        for ring in range(1, 6):
            for dx in range(-ring, ring + 1):
                for dy in range(-ring, ring + 1):
                    for dz in range(-ring, ring + 1):
                        for p in grid.get((key[0] + dx, key[1] + dy, key[2] + dz), ()):
                            best = min(best, norm(sub(p, q)))
            if best <= ring * cell:
                break
        out.append(best)
    return out


def bands(tri, axis, n):
    """Cut a patch into n bands of equal area along axis, highest first; band centroids."""
    tri = sorted(tri, key=lambda t: -dot(t[0], axis))
    total = sum(a for _, a in tri)
    out, acc, cur = [], 0.0, []
    for c, a in tri:
        cur.append((c, a))
        acc += a
        if acc >= total * (len(out) + 1) / n - 1e-12 and len(out) < n - 1:
            out.append(cur)
            cur = []
    out.append(cur)
    cents = []
    for b in out:
        w = sum(a for _, a in b)
        cents.append(tuple(sum(c[i] * a for c, a in b) / w for i in range(3)))
    return cents


def xlsx_rows(raw):
    z = zipfile.ZipFile(io.BytesIO(raw))
    x = zipfile.ZipFile(io.BytesIO(z.read("DataAndCode/Muscle_data.xlsx")))
    ns = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
    shared = ["".join(t.text or "" for t in si.iter(ns + "t"))
              for si in ET.fromstring(x.read("xl/sharedStrings.xml")).findall(ns + "si")]
    rows = []
    for row in ET.fromstring(x.read("xl/worksheets/sheet1.xml")).iter(ns + "row"):
        vals = []
        for c in row.findall(ns + "c"):
            v = c.find(ns + "v")
            val = None if v is None else v.text
            if c.get("t") == "s" and val is not None:
                val = shared[int(val)]
            vals.append(val)
        rows.append(vals)
    return rows


def main():
    mesh_raw = read_checked(os.path.join(DATA, "MeshFiles.zip"), MESH_SHA)
    code_raw = read_checked(os.path.join(DATA, "DataAndCode.zip"), CODE_SHA)
    z = zipfile.ZipFile(io.BytesIO(mesh_raw))
    human = sorted(n for n in z.namelist() if n.startswith(H) and n.endswith(".obj"))
    check("human .obj files in MeshFiles.zip", len(human), "19")
    check("files in MeshFiles.zip (all specimens, folders included)", len(z.namelist()), "155")

    # ---- 1. scapular origin areas against the paper's Table 2 (Muscle_data.xlsx)
    table = {r[2]: float(r[3]) for r in xlsx_rows(code_raw)[1:] if r[0] == "36"}
    origin = {"Supraspinatus": "Supraspin_Scapula", "Infraspinatus": "Infraspin_Scapula",
              "Subscapularis": "Subscapularis_scapula", "Teres Minor": "TerMin_Scapula",
              "Teres Major": "TeresMajor_Scapula"}
    print("1. Scapular origin areas, mesh against Muscle_data.xlsx (cm^2)")
    for muscle, mesh in origin.items():
        v, t = load_obj(z, H + mesh + ".obj")
        area = sum(a for _, a in triangles(v, t)) / 100
        check(f"{muscle} origin area from the mesh (cm^2)", area, f"{table[muscle]:.2f}")

    # ---- 2. humeral footprints
    print("2. Humeral footprints (mm, mm^2), each with the humerus file it is aligned to")
    feet = [("supraspinatus", "Supraspin_Humerus", "Humerus_SupraInfraTerMin"),
            ("infraspinatus", "Infraspin_Humerus", "Humerus_SupraInfraTerMin"),
            ("teres minor", "TeresMin_Humerus", "Humerus_SupraInfraTerMin"),
            ("subscapularis", "Subscapularis_humerus", "Humerus_subscap"),
            ("teres major", "TeresMajor_Humerus", "Humerus_TerMaj")]
    printed = {
        "supraspinatus": ("425", "33.9", "14.4", "11.3", "0.7", "1.8"),
        "infraspinatus": ("218", "18.4", "15.3", "16.3", "0.7", "1.6"),
        "teres minor": ("318", "23.1", "17.7", "22.5", "1.0", "2.5"),
        "subscapularis": ("551", "48.9", "16.6", "43.8", "0.0", "0.0"),
        "teres major": ("280", "41.2", "7.9", "41.1", "0.0", "0.0"),
    }
    humeri = {}
    centres = {}
    for muscle, mesh, hum in feet:
        if hum not in humeri:
            hv, _ = load_obj(z, H + hum + ".obj")
            c, m = spread(hv, [1.0] * len(hv))
            _, vecs = jacobi_eigen(m)
            humeri[hum] = (hv, c, vecs[0])
        hv, hc, axis = humeri[hum]
        v, t = load_obj(z, H + mesh + ".obj")
        chi, boundary = topology(t)
        tri = triangles(v, t)
        pts, w = [p for p, _ in tri], [a for _, a in tri]
        fc, fm = spread(pts, w)
        if dot(sub(fc, hc), axis) < 0:  # point the humerus's long axis to the head end
            axis = tuple(-a for a in axis)
            humeri[hum] = (hv, hc, axis)
        _, fvecs = jacobi_eigen(fm)
        p1 = [dot(p, fvecs[0]) for p in v]
        p2 = [dot(p, fvecs[1]) for p in v]
        pa = [dot(p, axis) for p in v]
        d = sorted(nearest_distances(hv, v[::7]))
        a = printed[muscle]
        note(f"{muscle}: {mesh}.obj, {len(v)} vertices, {len(t)} triangles, Euler characteristic "
             f"{chi}, {boundary} boundary edges (an open patch)")
        check(f"{muscle} footprint area (mm^2)", sum(w), a[0])
        check(f"{muscle} footprint length, first principal direction (mm)", max(p1) - min(p1), a[1])
        check(f"{muscle} footprint width, second principal direction (mm)", max(p2) - min(p2), a[2])
        check(f"{muscle} footprint extent along the humerus's long axis (mm)", max(pa) - min(pa), a[3])
        check(f"{muscle} median distance of footprint vertices to the humerus mesh (mm)",
              d[len(d) // 2], a[4])
        check(f"{muscle} 95th-percentile distance to the humerus mesh (mm)",
              d[int(0.95 * (len(d) - 1))], a[5])
        centres[muscle] = (tri, axis, fc, hum, sum(w), max(p2) - min(p2), max(pa) - min(pa))

    # ---- 2b. against registered cadaver series (z = (this donor - mean) / SD)
    print("2b. Against registered footprint series")
    infra, subsc = centres["infraspinatus"], centres["subscapularis"]
    supra = centres["supraspinatus"]
    check("infraspinatus area vs dugas2002 (1.76 +/- 0.40 cm^2): z", (infra[4] / 100 - 1.76) / 0.40, "1.0")
    check("supraspinatus area vs dugas2002 (1.55 +/- 0.66 cm^2): z", (supra[4] / 100 - 1.55) / 0.66, "4.1")
    check("subscapularis extent along the humerus vs gabardo2024 craniocaudal (37.3 +/- 4.6 mm): z",
          (subsc[6] - 37.3) / 4.6, "1.4")
    check("subscapularis width vs gabardo2024 maximum width (16 +/- 2.2 mm): z", (subsc[5] - 16) / 2.2, "0.3")

    # ---- 3. equal-area bands, along the humerus's long axis (a proxy for the model's 'up') and
    #         along the footprint's own length (its first principal direction)
    print("3. Band centres of equal area (mm)")
    want = {("infraspinatus", "axis"): ("7.6",), ("infraspinatus", "length"): ("7.6",),
            ("subscapularis", "axis"): ("14.6", "16.7", "30.5"),
            ("subscapularis", "length"): ("14.7", "16.8", "30.7")}
    for muscle, n in (("infraspinatus", 2), ("subscapularis", 3)):
        tri, axis = centres[muscle][:2]
        _, fvecs = jacobi_eigen(spread([c for c, _ in tri], [a for _, a in tri])[1])
        for how, direction in (("axis", axis), ("length", fvecs[0])):
            c = bands(tri, direction, n)
            gaps = [norm(sub(c[k + 1], c[k])) for k in range(n - 1)]
            if n == 3:
                gaps.append(norm(sub(c[2], c[0])))
            for k, (g, p) in enumerate(zip(gaps, want[(muscle, how)])):
                label = "first to last" if (n == 3 and k == 2) else f"band {k + 1} to {k + 2}"
                check(f"{muscle}, {n} bands along the {'humerus axis' if how == 'axis' else 'footprint length'}, "
                      f"centre spacing {label}", g, p)

    # ---- 4. the model's part insertions
    print("4. The model's cuff part insertions (arm.json; mm between part insertion points)")
    arm = json.loads(read_checked(os.path.join(ROOT, "models", "arm", "arm.json"), ARM_SHA))
    ins = {m["name"]: m["points"][-1]["at"] for m in arm["muscles"]
           if m["name"].startswith(("infraspinatus_", "subscapularis_"))}

    def gap(a, b):
        return 1e3 * norm(sub(ins[a], ins[b]))
    check("model infraspinatus superior to inferior", gap("infraspinatus_superior", "infraspinatus_inferior"), "7.9")
    check("model subscapularis superior to middle", gap("subscapularis_superior", "subscapularis_middle"), "7.5")
    check("model subscapularis middle to inferior", gap("subscapularis_middle", "subscapularis_inferior"), "8.0")
    check("model subscapularis superior to inferior", gap("subscapularis_superior", "subscapularis_inferior"), "15.3")
    summary()


if __name__ == "__main__":
    main()
