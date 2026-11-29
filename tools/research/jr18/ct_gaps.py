#!/usr/bin/env python3
"""Joint round 18, decision 1: what the CT wrists' distal radio-ulnar "space" measures (numpy).

    .tools/opensim-env/bin/python3 -I tools/research/jr18/ct_gaps.py [RAW_DIR]

The three Andreassen CT wrists (`andreassen2026data`, CC BY 4.0; the smoothed meshes under
`local/research-data/andreassen2026/extracted` (r19a_fetch.py), the raw meshes optionally from RAW_DIR, a directory holding the zip's
`Data/Participant_*_R/Geometries/Raw/` files, extracted from the git-ignored download). For three joints, the distal
radio-ulnar (radius-ulna), the radio-lunate and the radio-scaphoid, it reads the bone-to-bone space field over the
facing surfaces, not only its least value:

  - the space of every sample of the radius's surface (0.1-0.2 mm samples) from the other bone's surface, signed;
  - its least value (joint round 15's relation, carpus round 1's closest-surface rule; `ct_relations.json` reads the
    closest vertex distance), where on the facing patch that least value lies, and
  - the space below which a given area of the radius's facing surface lies (10, 25, 50, 75 mm^2): a mean joint
    space over an articular area reads near those quantiles, a closest-point space at 0 mm^2.

The radiocarpal rows are the bias test: their cartilage is measured (see the report's table), so a CT surface that
reads the joint space below the two layers' sum shows the CT's bone surfaces (threshold, smoothing) or the
closest-point definition read low, by an amount that can be carried to the distal radio-ulnar joint.
"""
import os
import struct
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(HERE, "..", "jr17"))
sys.path.insert(0, os.path.join(HERE, ".."))
import geometry as G  # noqa: E402
from local_root import research_data  # noqa: E402

# The smoothed meshes are not committed (owner, 2026-11-28); r19a_fetch.py extracts them here.
COMMITTED = os.path.join(research_data("andreassen2026"), "extracted")
NAME = {("3", "Trapezium"): "Trapezoid", ("3", "Trapezoid"): "Trapezium"}
PAIRS = [("Radius", "Ulna"), ("Radius", "Lunate"), ("Radius", "Scaphoid")]
AREAS = (10.0, 25.0, 50.0, 75.0)


def load_stl(path):
    with open(path, "rb") as fh:
        b = fh.read()
    if b[:5] == b"solid" and b"facet" in b[:400]:
        tris = []
        for line in b.decode("ascii", "replace").splitlines():
            t = line.split()
            if t and t[0] == "vertex":
                tris.append([float(x) for x in t[1:4]])
        T = np.array(tris).reshape(-1, 3, 3)
    else:
        n = struct.unpack("<I", b[80:84])[0]
        rec = np.frombuffer(b[84:84 + 50 * n], dtype=np.dtype([("n", "<3f4"), ("v", "<9f4"), ("a", "<u2")]))
        T = rec["v"].reshape(-1, 3, 3).astype(float)
    key = np.round(T.reshape(-1, 3), 5)
    V, inv = np.unique(key, axis=0, return_inverse=True)
    return V, inv.reshape(-1, 3)


def mesh(participant, bone, raw_dir=None):
    bone = NAME.get((participant, bone), bone)
    if raw_dir:
        p = os.path.join(raw_dir, f"Data/Participant_{participant}_R/Geometries/Raw/Participant_{participant}_R_{bone}_Ac.stl")
    else:
        p = os.path.join(COMMITTED, f"Data/Participant_{participant}_R/Geometries/Smoothed/"
                         f"Participant_{participant}_R_{bone}_Ac_Smooth.stl")
    if not os.path.exists(p):
        raise SystemExit(f"{p}: missing. The Andreassen 2026 meshes are not in git; fetch them once with: "
                         f"python3 -I tools/research/r19a/r19a_fetch.py local/research-data/andreassen2026")
    return load_stl(p)


def closest_on_triangles(P, A, B, C):
    """For each point of P (n x 3) and each triangle (m x 3 each), the closest point on the triangle (n x m x 3);
    Ericson's region test, vectorised."""
    p = P[:, None, :]
    ab, ac, ap = B - A, C - A, p - A
    d1, d2 = (ab * ap).sum(-1), (ac * ap).sum(-1)
    bp = p - B
    d3, d4 = (ab * bp).sum(-1), (ac * bp).sum(-1)
    cp = p - C
    d5, d6 = (ab * cp).sum(-1), (ac * cp).sum(-1)
    va = d3 * d6 - d5 * d4
    vb = d5 * d2 - d1 * d6
    vc = d1 * d4 - d3 * d2
    denom = np.where(np.abs(va + vb + vc) > 1e-30, va + vb + vc, 1e-30)
    v = vb / denom
    w = vc / denom
    q = A + v[..., None] * ab + w[..., None] * ac  # interior
    # edges and vertices
    with np.errstate(divide="ignore", invalid="ignore"):
        t_ab = np.clip(d1 / (d1 - d3), 0, 1)
        t_ac = np.clip(d2 / (d2 - d6), 0, 1)
        t_bc = np.clip((d4 - d3) / ((d4 - d3) + (d5 - d6)), 0, 1)
    e_ab = A + np.nan_to_num(t_ab)[..., None] * ab
    e_ac = A + np.nan_to_num(t_ac)[..., None] * ac
    e_bc = B + np.nan_to_num(t_bc)[..., None] * (C - B)
    q = np.where(((vc <= 0) & (d1 >= 0) & (d3 <= 0))[..., None], e_ab, q)
    q = np.where(((vb <= 0) & (d2 >= 0) & (d6 <= 0))[..., None], e_ac, q)
    q = np.where(((va <= 0) & ((d4 - d3) >= 0) & ((d5 - d6) >= 0))[..., None], e_bc, q)
    q = np.where(((d1 <= 0) & (d2 <= 0))[..., None], np.broadcast_to(A, q.shape), q)
    q = np.where(((d3 >= 0) & (d4 <= d3))[..., None], np.broadcast_to(B, q.shape), q)
    q = np.where(((d6 >= 0) & (d5 <= d6))[..., None], np.broadcast_to(C, q.shape), q)
    return q


def vertex_normals_areas(V, F):
    sign = 1.0 if G.signed_volume(V, F) > 0 else -1.0
    a, b, c = V[F[:, 0]], V[F[:, 1]], V[F[:, 2]]
    n = np.cross(b - a, c - a) * sign
    area = np.linalg.norm(n, axis=1) / 2
    vn = np.zeros_like(V)
    va = np.zeros(len(V))
    for k in range(3):
        np.add.at(vn, F[:, k], n)
        np.add.at(va, F[:, k], area / 3)
    vn /= np.maximum(np.linalg.norm(vn, axis=1), 1e-12)[:, None]
    fn = n / np.maximum(np.linalg.norm(n, axis=1), 1e-12)[:, None]
    return vn, va, fn


def surface_gap(P, V, F, FN, reach=4.0, chunk=100):
    """Signed distance of each point of P from the triangle mesh (V, F; outward unit face normals FN): exact
    point-to-triangle distance over the triangles within `reach` of the point's region; negative behind the nearest
    triangle's face. Points further than `reach` read inf."""
    cen = V[F].mean(1)
    out = np.full(len(P), np.inf)
    for i in range(0, len(P), chunk):
        Q = P[i:i + chunk]
        lo, hi = Q.min(0) - reach - 2.0, Q.max(0) + reach + 2.0
        k = np.nonzero(np.all((cen > lo) & (cen < hi), axis=1))[0]
        if len(k) == 0:
            continue
        A, B, C = V[F[k, 0]], V[F[k, 1]], V[F[k, 2]]
        q = closest_on_triangles(Q, A, B, C)
        d = np.linalg.norm(Q[:, None, :] - q, axis=2)
        j = d.argmin(1)
        r = np.arange(len(Q))
        side = np.einsum("ij,ij->i", Q - q[r, j], FN[k[j]])
        dist = d[r, j]
        out[i:i + chunk] = np.where(side < 0, -dist, dist)
    return out


def field(A, B, reach=4.0):
    """The radius's (A's) vertices near B: their signed space from B's surface, areas, normals and facing; and the
    least signed space of B's vertices from A's surface."""
    (Va, Fa), (Vb, Fb) = A, B
    na, aa, fna = vertex_normals_areas(Va, Fa)
    nb, ab, fnb = vertex_normals_areas(Vb, Fb)
    lo, hi = Vb.min(0) - reach, Vb.max(0) + reach
    ia = np.nonzero(np.all((Va > lo) & (Va < hi), axis=1))[0]
    lo, hi = Va.min(0) - reach, Va.max(0) + reach
    ib = np.nonzero(np.all((Vb > lo) & (Vb < hi), axis=1))[0]
    da = surface_gap(Va[ia], Vb, Fb, fnb, reach)
    db = surface_gap(Vb[ib], Va, Fa, fna, reach)
    keep = np.isfinite(da)
    Pa, Aa, Na, da = Va[ia][keep], aa[ia][keep], na[ia][keep], da[keep]
    # facing: the vertex normal points towards B (B's nearest vertex lies in front)
    j, _ = G.nearest(Pa, Vb[ib])
    facing = np.einsum("ij,ij->i", Na, Vb[ib][j] - Pa) > 0
    return Pa, Aa, da, facing, db[np.isfinite(db)]


def summary(Pa, Aa, da, facing, db):
    least_a = float(np.where(facing, da, np.inf).min())
    # B's vertices from A read the same least space to within the meshes' edge sagitta; a B vertex reading far
    # below A's least is a mis-signed vertex of an open or folded raw mesh (seen on P1's raw scaphoid), not a space
    least = min(least_a, float(db.min())) if db.min() > least_a - 0.3 else least_a
    sel = facing & (da < 4.0)
    order = np.argsort(da[sel])
    cum = np.cumsum(Aa[sel][order])
    q = [float(da[sel][order][min(np.searchsorted(cum, a), len(order) - 1)]) for a in AREAS]
    # the closest point's place on the patch within 1.5 mm: its distance from the patch's centroid along the patch's
    # long axis, as a fraction of the patch's half-length (1 = the edge)
    patch = Pa[facing & (da < 1.5 + least_a)]
    c = patch.mean(0)
    u, s, vt = np.linalg.svd(patch - c, full_matrices=False)
    i0 = np.argmin(np.where(facing, da, np.inf))
    rel = (Pa[i0] - c) @ vt[0]
    half = 0.5 * np.ptp((patch - c) @ vt[0])
    rel2 = (Pa[i0] - c) @ vt[1]
    half2 = 0.5 * np.ptp((patch - c) @ vt[1])
    mean_patch = float((da[sel][order][:np.searchsorted(cum, 50.0)] * Aa[sel][order][:np.searchsorted(cum, 50.0)]).sum()
                       / max(Aa[sel][order][:np.searchsorted(cum, 50.0)].sum(), 1e-9))
    return least, q, (rel / half, rel2 / half2), mean_patch


def main():
    raw = sys.argv[1] if len(sys.argv) > 1 else None
    sets = [("smoothed", None)] + ([("raw", raw)] if raw else [])
    print("Space field of the radius's facing surface from the other bone (mm). least: the closest-surface space; "
          "q10..q75: the space below which 10, 25, 50, 75 mm^2 of the radius's facing surface lie; mean50: the mean "
          "space over the nearest 50 mm^2; place: the closest point on the 1.5 mm patch, long and short axis "
          "(fraction of the half-length; +-1 is the edge)")
    rows = {}
    for label, d in sets:
        for p in "123":
            bones = {b: mesh(p, b, d) for b in ("Radius", "Ulna", "Lunate", "Scaphoid")}
            for a, b in PAIRS:
                least, q, place, mean50 = summary(*field(bones[a], bones[b]))
                rows.setdefault((a, b, label), []).append((least, q, mean50))
                print(f"{label:8s} P{p} {a}-{b:8s} least {least:+.2f} | q10 {q[0]:.2f} q25 {q[1]:.2f} q50 {q[2]:.2f} "
                      f"q75 {q[3]:.2f} | mean50 {mean50:.2f} | place {place[0]:+.2f}, {place[1]:+.2f}", flush=True)
    print("\nMeans over the three wrists (SD):")
    for (a, b, label), r in rows.items():
        least = np.array([x[0] for x in r])
        q = np.array([x[1] for x in r])
        m50 = np.array([x[2] for x in r])
        print(f"{label:8s} {a}-{b:8s} least {least.mean():.2f} ({least.std(ddof=1):.2f}) | "
              + " ".join(f"q{int(A)} {q[:, k].mean():.2f} ({q[:, k].std(ddof=1):.2f})" for k, A in enumerate(AREAS))
              + f" | mean50 {m50.mean():.2f} ({m50.std(ddof=1):.2f})")


if __name__ == "__main__":
    main()
