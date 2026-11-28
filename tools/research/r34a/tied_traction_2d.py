#!/usr/bin/env python3
"""R34a: why tied outer nodes stop the recovered wall traction converging, in 2-D.

A plane-strain analogue of `crates/biomech/tests/tissue_channel_walls.rs`
(neurovascular round 2, section 2.2). A thick tube (channel radius a, outside
radius b = 12/3.5 a), its outside pressed by P and the channel's wall free, is
laid over a regular lattice of squares as the arm's bodies are:

- bilinear squares (Q1), 2x2 Gauss points, each point weighted by the tissue in
  its quarter of the square (the "point shares");
- the volume law per square through its mean dilatation (Q1/P0, as
  `biomech::tissue::element`), bulk over shear modulus 1e8/5230 (the muscles'
  ground substance, `eby2015`, `tissue-spec.toml`);
- optionally the outer nodes tied as `biomech::tissue::extension::Aggregation`
  ties them (roots are whole squares, two face steps, each outer node follows
  the bilinear map of the nearest root, extrapolated);
- the nodal stress recovered as `biomech::tissue::stress::Recovery::new` does
  (linear patch fit of the Gauss points for the deviator, the pressure averaged
  at interior nodes and fitted linearly to an inward-extended patch at
  boundary nodes);
- the normal traction on the free channel wall read from the nodal stress and
  compared with Lame's solution (nil), split into its pressure and deviator
  parts, as the test does. The hoop stress there is compared too.

Variants (the fixes of the R34a report):

- `tied`: as the arm builds its bodies.
- `tied + aggregate p (recovery)`: the cut squares' pressures replaced by the
  tissue-weighted mean pressure of their aggregate before recovery.
- `tied + whole squares' p fit (recovery)`: at boundary nodes the pressure
  is fitted to the whole squares within two rings only (the "fit the whole
  cubes only" candidate of the neurovascular report).
- `tied + aggregate volume law (solve)`: one mean dilatation per aggregate in
  the solve (Badia, Martin & Verdugo 2018's mixed aggregated method with a
  piecewise-constant pressure).
- `free`: the outer nodes are unknowns (the reference).

Pure numpy, a block-tridiagonal Cholesky for the banded system; about a
second per lattice. Run: python3 tools/research/r34a/tied_traction_2d.py [h/a ...] [--bulk=K/mu]
[--only=0,4] (numpy needed; the main checkout's .tools/seg-env has it). The
printed output of the default run is out_tied_traction_2d.txt; of
`--bulk=2.1667 --only=0,4` (Poisson's ratio 0.3, a control),
out_control_compressible.txt.
"""

import sys
import time

import numpy as np

A_IN = 1.0
B_OUT = 12.0 / 3.5
SHEAR = 1.0
BULK = 1.0e8 / 5230.0
P = 1.0
SUB = 8            # sub-samples per side of a quarter square, for the shares
MIN_FILL = 0.02    # the solver's smallest element weight
FLOOR = 0.02       # recovery floor (DEFAULT_TISSUE_FLOOR)
STEPS = 2          # MAX_AGGREGATION_STEPS
G = 1.0 / np.sqrt(3.0)
GAUSS = [(-G, -G), (G, -G), (-G, G), (G, G)]  # quarter q holds Gauss point q
CORNERS = [(0, 0), (1, 0), (0, 1), (1, 1)]    # local corner order, bits (x, y)


def inside(x, y):
    r = np.hypot(x, y)
    return (r >= A_IN) & (r <= B_OUT)


def shape(xi, eta):
    """Bilinear shape functions and their derivatives in (xi, eta) on [-1, 1]^2."""
    n = np.array([(1 + sx * xi) * (1 + sy * eta) / 4 for sx, sy in [(-1, -1), (1, -1), (-1, 1), (1, 1)]])
    dxi = np.array([sx * (1 + sy * eta) / 4 for sx, sy in [(-1, -1), (1, -1), (-1, 1), (1, 1)]])
    deta = np.array([sy * (1 + sx * xi) / 4 for sx, sy in [(-1, -1), (1, -1), (-1, 1), (1, 1)]])
    return n, dxi, deta


def build(h):
    n_side = int(np.ceil(B_OUT / h)) + 1
    nx = n_side + 1
    # cells with tissue; quarter fills by sub-sampling
    s = (np.arange(SUB) + 0.5) / SUB * 0.5
    cells, fills, quarter = [], [], []
    for j in range(n_side):
        for i in range(n_side):
            q = []
            for (qx, qy) in CORNERS:
                xs = (i + qx * 0.5 + s) * h
                ys = (j + qy * 0.5 + s) * h
                X, Y = np.meshgrid(xs, ys)
                q.append(inside(X, Y).mean())
            q = np.array(q)
            if q.sum() > 0:
                cells.append((i, j))
                quarter.append(q)
                fills.append(q.mean())
    cells = np.array(cells)
    quarter = np.array(quarter)
    fills = np.array(fills)
    node_id = {}
    conn = []
    for (i, j) in cells:
        c = []
        for (dx, dy) in CORNERS:
            key = (i + dx, j + dy)
            if key not in node_id:
                node_id[key] = len(node_id)
            c.append(node_id[key])
        conn.append(c)
    conn = np.array(conn)
    xy = np.zeros((len(node_id), 2))
    for (i, j), k in node_id.items():
        xy[k] = (i * h, j * h)
    # renumber nodes row-major so the band is narrow
    order = np.lexsort((xy[:, 0], xy[:, 1]))
    new = np.empty_like(order)
    new[order] = np.arange(len(order))
    conn = new[conn]
    xy = xy[order]
    return dict(h=h, cells=cells, quarter=quarter, fills=fills, conn=conn, xy=xy,
                cell_at={tuple(c): k for k, c in enumerate(cells)})


def aggregate(m, tie):
    """Roots, aggregates and the extension rows (node -> [(master, weight)])."""
    cells, fills, conn, xy, h = m["cells"], m["fills"], m["conn"], m["xy"], m["h"]
    nn = len(xy)
    root = np.where(fills >= 1 - 1e-9, np.arange(len(cells)), -1)
    centre = (cells + 0.5) * h
    for _ in range(STEPS):
        before = root.copy()
        for k, (i, j) in enumerate(cells):
            if before[k] >= 0:
                continue
            best = None
            for di, dj in [(-1, 0), (1, 0), (0, -1), (0, 1)]:
                nb = m["cell_at"].get((i + di, j + dj))
                if nb is None or before[nb] < 0:
                    continue
                r = before[nb]
                d = np.sum((centre[k] - centre[r]) ** 2)
                if best is None or d < best[0] or (d == best[0] and r < best[1]):
                    best = (d, r)
            if best is not None:
                root[k] = best[1]
    interior_node = np.zeros(nn, bool)
    for k in range(len(cells)):
        if root[k] == k:
            interior_node[conn[k]] = True
    held = np.zeros((nn, 2), bool)
    held[np.abs(xy[:, 0]) < 1e-12, 0] = True
    held[np.abs(xy[:, 1]) < 1e-12, 1] = True
    independent = held.any(axis=1)
    rows = {n: [(n, 1.0)] for n in range(nn)}
    tied = np.zeros(nn, bool)
    if tie:
        cells_of = [[] for _ in range(nn)]
        for k in range(len(cells)):
            for n in conn[k]:
                cells_of[n].append(k)
        for n in range(nn):
            if interior_node[n] or independent[n]:
                continue
            best = None
            for k in cells_of[n]:
                r = root[k]
                if r < 0:
                    continue
                d = np.sum((xy[n] - centre[r]) ** 2)
                if best is None or d < best[0] or (d == best[0] and r < best[1]):
                    best = (d, r)
            if best is None:
                continue
            r = best[1]
            loc = (xy[n] - cells[r] * h) / h  # in [0,1] coordinates, outside the root
            w = [(1 - loc[0]) * (1 - loc[1]), loc[0] * (1 - loc[1]), (1 - loc[0]) * loc[1], loc[0] * loc[1]]
            rows[n] = list(zip(conn[r], w))
            tied[n] = True
    return root, rows, tied, held


def element_parts(m):
    """Per cell: Gauss-point B matrices (3x8, Voigt exx, eyy, gxy), weights, places."""
    h = m["h"]
    out = []
    for k, (i, j) in enumerate(m["cells"]):
        bs, ws, ps = [], [], []
        for g, (xi, eta) in enumerate(GAUSS):
            n, dxi, deta = shape(xi, eta)
            dx, dy = dxi * 2 / h, deta * 2 / h
            B = np.zeros((3, 8))
            B[0, 0::2] = dx
            B[1, 1::2] = dy
            B[2, 0::2] = dy
            B[2, 1::2] = dx
            share = m["quarter"][k][g]
            weight = (h * h / 4) * max(m["fills"][k], MIN_FILL) * (share / max(m["fills"][k], 1e-300))
            bs.append(B)
            ws.append(weight)
            ps.append(((i + (xi + 1) / 2) * h, (j + (eta + 1) / 2) * h))
        out.append((np.array(bs), np.array(ws), np.array(ps)))
    return out


DDEV = SHEAR * np.array([[4 / 3, -2 / 3, 0], [-2 / 3, 4 / 3, 0], [0, 0, 1.0]])
MVOL = np.array([1.0, 1.0, 0.0])


def solve(m, tie, aggregate_volume):
    root, rows, tied, held = aggregate(m, tie)
    parts = element_parts(m)
    conn, xy = m["conn"], m["xy"]
    nn = len(xy)
    # unknowns: untied nodes' unheld components
    dof = -np.ones((nn, 2), int)
    count = 0
    for n in range(nn):
        if tied[n]:
            continue
        for c in range(2):
            if not held[n, c]:
                dof[n, c] = count
                count += 1

    def expand(n, c):
        return [(dof[mm, c], w) for mm, w in rows[n] if dof[mm, c] >= 0]

    # volume groups: per cell, or per aggregate
    group = np.arange(len(conn))
    if aggregate_volume and tie:
        group = np.where(root >= 0, root, np.arange(len(conn)))
    trip_r, trip_c, trip_v = [], [], []

    def add(local_k, local_map):
        # local_map: list over 8 local dofs of [(global, weight)]
        gi = []
        gw = []
        for a, lst in enumerate(local_map):
            for gdof, w in lst:
                gi.append((a, gdof, w))
        if not gi:
            return
        a_idx = np.array([t[0] for t in gi])
        g_idx = np.array([t[1] for t in gi])
        w_v = np.array([t[2] for t in gi])
        block = local_k[np.ix_(a_idx, a_idx)] * np.outer(w_v, w_v)
        R, C = np.meshgrid(g_idx, g_idx, indexing="ij")
        trip_r.append(R.ravel())
        trip_c.append(C.ravel())
        trip_v.append(block.ravel())

    local_maps = []
    for k in range(len(conn)):
        lm = []
        for n in conn[k]:
            for c in range(2):
                lm.append(expand(n, c))
        local_maps.append(lm)
    # deviatoric part per cell
    vol_b = {}
    vol_v = {}
    for k in range(len(conn)):
        bs, ws, _ = parts[k]
        kd = sum(w * B.T @ DDEV @ B for B, w in zip(bs, ws))
        add(kd, local_maps[k])
        # volumetric: accumulate b-bar per group (in reduced dofs)
        bvec = sum(w * (MVOL @ B) for B, w in zip(bs, ws))  # 8-vector, integral of div
        gk = group[k]
        acc = vol_b.setdefault(gk, {})
        for a, lst in enumerate(local_maps[k]):
            for gdof, wt in lst:
                acc[gdof] = acc.get(gdof, 0.0) + bvec[a] * wt
        vol_v[gk] = vol_v.get(gk, 0.0) + ws.sum()
    for gk, acc in vol_b.items():
        idx = np.array(list(acc.keys()), int)
        val = np.array(list(acc.values()))
        V = vol_v[gk]
        block = BULK / V * np.outer(val, val)
        R, C = np.meshgrid(idx, idx, indexing="ij")
        trip_r.append(R.ravel())
        trip_c.append(C.ravel())
        trip_v.append(block.ravel())
    r = np.concatenate(trip_r)
    c = np.concatenate(trip_c)
    v = np.concatenate(trip_v)
    # load: -P n on the outside arc, through the containing cells' shape functions
    f = np.zeros(count)
    full_f = np.zeros((nn, 2))
    t = np.linspace(0, np.pi / 2, 4001)
    tm = 0.5 * (t[1:] + t[:-1])
    ds = B_OUT * (t[1] - t[0])
    h = m["h"]
    for th in tm:
        x, y = B_OUT * np.cos(th), B_OUT * np.sin(th)
        i, j = int(x // h), int(y // h)
        k = m["cell_at"].get((i, j))
        if k is None:
            continue
        xi, eta = 2 * (x / h - i) - 1, 2 * (y / h - j) - 1
        nsh, _, _ = shape(xi, eta)
        force = -P * np.array([np.cos(th), np.sin(th)]) * ds
        for a, n in enumerate(conn[k]):
            full_f[n] += nsh[a] * force
    for n in range(nn):
        for cc in range(2):
            for gdof, w in expand(n, cc):
                f[gdof] += w * full_f[n, cc]
    u_red = banded_solve(r, c, v, f, count)
    u = np.zeros((nn, 2))
    for n in range(nn):
        for cc in range(2):
            u[n, cc] = sum(w * u_red[gdof] for gdof, w in expand(n, cc))
    return dict(u=u, root=root, tied=tied, group=group, parts=parts, full_f=full_f, rows=rows)


def banded_solve(r, c, v, f, n):
    """Symmetric positive definite solve, block-tridiagonal Cholesky."""
    bw = int(np.max(np.abs(r - c))) + 1
    mb = max(bw, 1)
    nb = (n + mb - 1) // mb
    D = np.zeros((nb, mb, mb))
    S = np.zeros((nb, mb, mb))  # S[i] = block (i+1, i)
    bi, bj = r // mb, c // mb
    same = bi == bj
    np.add.at(D, (bi[same], r[same] % mb, c[same] % mb), v[same])
    low = bi == bj + 1
    np.add.at(S, (bj[low], r[low] % mb, c[low] % mb), v[low])
    pad = nb * mb - n
    for i in range(pad):  # identity on the padding
        D[nb - 1, mb - pad + i, mb - pad + i] = 1.0
    F = np.zeros(nb * mb)
    F[:n] = f
    L = np.zeros_like(D)
    M = np.zeros_like(S)
    y = np.zeros(nb * mb)
    for i in range(nb):
        A = D[i].copy()
        if i > 0:
            A -= M[i - 1] @ M[i - 1].T
        L[i] = np.linalg.cholesky(A)
        rhs = F[i * mb:(i + 1) * mb].copy()
        if i > 0:
            rhs -= M[i - 1] @ y[(i - 1) * mb:i * mb]
        y[i * mb:(i + 1) * mb] = np.linalg.solve(L[i], rhs)
        if i < nb - 1:
            M[i] = np.linalg.solve(L[i], S[i].T).T  # S L^-T
    x = np.zeros(nb * mb)
    for i in reversed(range(nb)):
        rhs = y[i * mb:(i + 1) * mb].copy()
        if i < nb - 1:
            rhs -= M[i].T @ x[(i + 1) * mb:(i + 2) * mb]
        x[i * mb:(i + 1) * mb] = np.linalg.solve(L[i].T, rhs)
    return x[:n]


def stresses(m, sol, aggregate_pressure_recovery):
    """Gauss-point deviators (xx, yy, xy, zz) and cell pressures."""
    conn, parts, u = m["conn"], sol["parts"], sol["u"]
    group = sol["group"]
    ncell = len(conn)
    dev = np.zeros((ncell, 4, 4))
    div_int = np.zeros(ncell)
    vol = np.zeros(ncell)
    for k in range(ncell):
        bs, ws, _ = parts[k]
        ue = u[conn[k]].ravel()
        for g, B in enumerate(bs):
            e = B @ ue
            tr = e[0] + e[1]
            dev[k, g] = 2 * SHEAR * np.array([e[0] - tr / 3, e[1] - tr / 3, e[2] / 2, -tr / 3])
            div_int[k] += ws[g] * tr
        vol[k] = ws.sum()
    # pressure per volume group (cell, or aggregate when the solve aggregates)
    gdiv = np.bincount(group, div_int, minlength=ncell)
    gvol = np.bincount(group, vol, minlength=ncell)
    pressure = -BULK * gdiv[group] / gvol[group]
    if aggregate_pressure_recovery:
        root = sol["root"]
        agg = np.where(root >= 0, root, np.arange(ncell))
        pv = np.bincount(agg, pressure * vol, minlength=ncell)
        vv = np.bincount(agg, vol, minlength=ncell)
        pressure = pv[agg] / vv[agg]
    return dev, pressure, vol


def recover(m, sol, dev, pressure, vol, whole_only=False):
    """Nodal deviator (patch fit of Gauss points) and pressure (extended fit;
    with `whole_only`, at nodes with fewer than four squares, fitted to the
    whole squares within two rings of the node instead)."""
    conn, parts, xy, h = m["conn"], sol["parts"], m["xy"], m["h"]
    nn = len(xy)
    cells_of = [[] for _ in range(nn)]
    for k in range(len(conn)):
        for n in conn[k]:
            cells_of[n].append(k)
    nod_dev = np.zeros((nn, 4))
    nod_p = np.zeros(nn)
    centres = (m["cells"] + 0.5) * h
    for n in range(nn):
        pts, vals, wts = [], [], []
        for k in cells_of[n]:
            _, ws, ps = parts[k]
            for g in range(4):
                if m["quarter"][k][g] >= FLOOR and ws[g] > 0:
                    pts.append(ps[g]); vals.append(dev[k, g]); wts.append(ws[g])
        if not pts:
            for k in cells_of[n]:
                _, ws, ps = parts[k]
                for g in range(4):
                    pts.append(ps[g]); vals.append(dev[k, g]); wts.append(max(ws[g], 1e-300))
        pts, vals, wts = np.array(pts), np.array(vals), np.array(wts)
        nod_dev[n] = fit(pts, vals, wts, xy[n])
        ks = cells_of[n]
        if whole_only and len(ks) < 4:
            ring = set(ks)
            for _ in range(2):
                ring = {o for k in ring for corner in conn[k] for o in cells_of[corner]}
            whole = sorted(k for k in ring if m["fills"][k] >= 1 - 1e-9)
            if len(whole) >= 3:
                nod_p[n] = fit(centres[whole], pressure[whole][:, None], vol[whole], xy[n])[0]
                continue
        if len(ks) >= 4:
            nod_p[n] = np.sum(pressure[ks] * vol[ks]) / np.sum(vol[ks])
        else:
            patch = sorted({o for k in ks for corner in conn[k] for o in cells_of[corner]})
            nod_p[n] = fit(centres[patch], pressure[patch][:, None], vol[patch], xy[n])[0]
    return nod_dev, nod_p


def fit(pts, vals, wts, at):
    d = pts - at
    size = max(np.abs(d).max(), 1e-300)
    Bm = np.column_stack([np.ones(len(d)), d / size])
    Mn = (Bm * wts[:, None]).T @ Bm
    ev = np.linalg.eigvalsh(Mn)
    if ev.min() > 1e-8 * ev.max():
        coef = np.linalg.solve(Mn, (Bm * wts[:, None]).T @ vals)
        return coef[0]
    return (vals * wts[:, None]).sum(0) / wts.sum()


def wall_errors(m, nod_dev, nod_p):
    h, conn = m["h"], m["conn"]
    t = np.linspace(0, np.pi / 2, 2001)
    tm = 0.5 * (t[1:] + t[:-1])
    # plane strain: sigma_zz = nu (sigma_rr + sigma_tt) = 2 nu A, so the
    # pressure is -2 A (1 + nu) / 3, with A = -P b^2 / (b^2 - a^2)
    nu = (3 * BULK - 2 * SHEAR) / (2 * (3 * BULK + SHEAR))
    p_exact = 2 * (1 + nu) / 3 * P * B_OUT ** 2 / (B_OUT ** 2 - A_IN ** 2)
    hoop_exact = -2 * P * B_OUT ** 2 / (B_OUT ** 2 - A_IN ** 2)
    errs = []
    for th in tm:
        x, y = A_IN * np.cos(th), A_IN * np.sin(th)
        i, j = int(x // h), int(y // h)
        k = m["cell_at"].get((i, j))
        if k is None:  # a sliver the sub-sampling found no tissue in
            continue
        xi, eta = 2 * (x / h - i) - 1, 2 * (y / h - j) - 1
        nsh, _, _ = shape(xi, eta)
        s = nsh @ nod_dev[conn[k]]
        p = nsh @ nod_p[conn[k]]
        nrm = np.array([np.cos(th), np.sin(th)])
        tng = np.array([-np.sin(th), np.cos(th)])
        S = np.array([[s[0], s[2]], [s[2], s[1]]])
        snn = nrm @ S @ nrm
        stt = tng @ S @ tng
        traction = -(snn - p)  # compressive normal traction, as the test
        # the wall's known normal traction (nil) imposed on the recovered
        # stress there, as a constrained patch recovery would: p = s_nn, so
        # the hoop stress is s_tt - s_nn and depends on the deviator alone
        errs.append([traction - 0.0, p - p_exact, (traction - p) - (0.0 - p_exact),
                     (stt - p) - hoop_exact, (stt - snn) - hoop_exact])
    errs = np.array(errs)
    return np.sqrt(np.mean(errs ** 2, axis=0)) / P


def tie_reactions(m, sol):
    """Unbalanced force left on the tied nodes (the ties' reactions), as a
    traction (force over h, per unit thickness) over P: rms over tied nodes."""
    tied = sol["tied"]
    if not tied.any():
        return 0.0
    conn, parts, u = m["conn"], sol["parts"], sol["u"]
    nn = len(u)
    fint = np.zeros((nn, 2))
    group = sol["group"]
    ncell = len(conn)
    div_int = np.zeros(ncell)
    vol = np.zeros(ncell)
    bbar = np.zeros((ncell, 8))
    for k in range(ncell):
        bs, ws, _ = parts[k]
        ue = u[conn[k]].ravel()
        fe = sum(w * B.T @ DDEV @ (B @ ue) for B, w in zip(bs, ws))
        bbar[k] = sum(w * (MVOL @ B) for B, w in zip(bs, ws))
        div_int[k] = bbar[k] @ ue
        vol[k] = ws.sum()
        fint[conn[k]] += fe.reshape(4, 2)
    gdiv = np.bincount(group, div_int, minlength=ncell)
    gvol = np.bincount(group, vol, minlength=ncell)
    pk = BULK * gdiv[group] / gvol[group]
    for k in range(ncell):
        fint[conn[k]] += (pk[k] * bbar[k]).reshape(4, 2)
    res = fint - sol["full_f"]
    return np.sqrt(np.mean(np.sum(res[tied] ** 2, axis=1))) / m["h"] / P


def main():
    global BULK
    args = sys.argv[1:]
    for arg in [a for a in args if a.startswith("--bulk=")]:
        BULK = float(arg.split("=", 1)[1]) * SHEAR  # a control: K/mu given
        args.remove(arg)
    only = [a for a in args if a.startswith("--only=")]
    for arg in only:
        args.remove(arg)
    sizes = [float(s) for s in args] or [0.4, 0.2, 0.1, 0.0667, 0.05]
    variants = [
        ("tied (as the arm)", True, False, False),
        ("tied + aggregate p (recovery)", True, False, True),
        ("tied + whole squares' p fit (recovery)", True, False, "whole"),
        ("tied + aggregate volume law (solve)", True, True, False),
        ("free outer nodes", False, False, False),
    ]
    print("2-D Lame tube, a = 1, b = 12/3.5, outside pressed by P, channel wall free;"
          f" K/mu = {BULK:.0f}")
    print("errors over P, rms along the wall: normal traction | its pressure part |"
          " its deviator part | hoop stress | hoop stress with the wall's traction imposed;"
          " then the tied nodes' rms reaction (force/h/P)")
    if only:
        keep = only[0].split("=", 1)[1].split(",")
        variants = [v for i, v in enumerate(variants) if str(i) in keep]
    for name, tie, agg_solve, agg_rec in variants:
        print(f"\n{name}")
        print("  h/a   | nodes | traction | pressure | deviator |  hoop  | hoop, imposed |"
              " tie reaction | s")
        for h in sizes:
            t0 = time.time()
            m = build(h)
            sol = solve(m, tie, agg_solve)
            dev, pres, vol = stresses(m, sol, agg_rec is True)
            nd, npres = recover(m, sol, dev, pres, vol, whole_only=agg_rec == "whole")
            e = wall_errors(m, nd, npres)
            reaction = tie_reactions(m, sol)
            print(f"  {h:5.3f} | {len(m['xy']):5d} | {e[0]:8.3f} | {e[1]:8.3f} | {e[2]:8.3f} |"
                  f" {e[3]:6.3f} | {e[4]:13.3f} | {reaction:12.3f} | {time.time() - t0:4.1f}")


if __name__ == "__main__":
    main()
