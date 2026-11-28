"""R25b: a small plane-strain finite-element model of the MULTIS probe indentation (numpy, scipy).

The model, outside the solver, of a flat ultrasound probe pressed on skin, fat and muscle over a
rigid bone. It is the forward model R25a section 7 item 4 asks for: it turns the probe pressure and
the layers' measured thickness changes into the fat's and muscle's shear moduli, and it tells how a
prism fat layer one element thick (the planned layer body) differs from the resolved layer.

Geometry and laws (all linear, small strain, as the published linear fits through zero):
  - half model x in [0, W], symmetry at x = 0, roller at x = W; bone rigid and bonded at y = 0;
  - layers from the bone up: muscle h_m, fat h_f, skin h_s, each isotropic, nearly incompressible
    (bulk K = kappa_ratio * mu; skin given by E_s and nu_s);
  - the probe: rigid, flat, half-width a, frictionless (ultrasound gel) or bonded; full contact;
  - the fat-muscle face bonded or frictionless (tied normal, free slip);
  - Q4 elements with the mean-dilatation (B-bar) split, as the solver's bricks.
Plane strain across the probe's narrow width (the probe is 45 mm long, 3-5.6 times its width);
`rect_factor` gives the thin-layer correction for the finite length.

Usage as a library (`import layer_indent_fe` from this directory), or
    python -I tools/research/r25b/layer_indent_fe.py        # self-checks; exit 1 on a mismatch
"""
import math
import sys

import numpy as np
import scipy.sparse as sp
import scipy.sparse.linalg as spla


def grid_x(a, W, fine=0.25):
    """Node x positions: fine spacing to a + max(4 mm, 2 fine), then geometric growth to W (mm)."""
    edge = min(a + max(4.0, 2 * fine), W)
    xs = list(np.arange(0.0, edge + 1e-9, fine))
    if xs[-1] < edge - 1e-9:
        xs.append(edge)
    h = fine
    while xs[-1] < W:
        h *= 1.15
        xs.append(min(W, xs[-1] + h))
    # snap the probe edge onto a node
    xs = sorted(set([round(x, 6) for x in xs] + [round(a, 6)]))
    return np.array(xs)


def grid_y(layers, n_per_mm=3.0, nmin=2):
    """Node y positions through the layers (bottom up); returns ys and the layer index of each band."""
    ys, band = [0.0], []
    for li, (h, _mat) in enumerate(layers):
        n = max(nmin, int(math.ceil(h * n_per_mm)))
        y0 = ys[-1]
        for k in range(1, n + 1):
            ys.append(y0 + h * k / n)
            band.append(li)
    return np.array(ys), band


def d_matrices(mu, K):
    """Plane-strain deviatoric and volumetric material matrices (Voigt xx, yy, xy)."""
    m = np.array([1.0, 1.0, 0.0])
    Ivol = np.outer(m, m)
    Idev = np.diag([1.0, 1.0, 0.5]) - Ivol / 3.0
    # plane strain: the 3-D deviator with ezz = 0; trace part uses the 3-D 1/3
    Ddev = 2 * mu * (np.diag([1.0, 1.0, 0.5]) - Ivol / 3.0)
    Dvol = K * Ivol
    return Ddev, Dvol


GP = [(-1 / math.sqrt(3), -1 / math.sqrt(3)), (1 / math.sqrt(3), -1 / math.sqrt(3)),
      (1 / math.sqrt(3), 1 / math.sqrt(3)), (-1 / math.sqrt(3), 1 / math.sqrt(3))]


def q4_stiffness(xe, ye, mu, K):
    """B-bar Q4: deviatoric part at 2x2 points, volumetric with the element-mean dilatation."""
    Ddev, Dvol = d_matrices(mu, K)
    ke = np.zeros((8, 8))
    bvol_mean = np.zeros(8)
    area = 0.0
    Bs = []
    for xi, eta in GP:
        dN = 0.25 * np.array([[-(1 - eta), (1 - eta), (1 + eta), -(1 + eta)],
                              [-(1 - xi), -(1 + xi), (1 + xi), (1 - xi)]])
        J = dN @ np.column_stack([xe, ye])
        detJ = np.linalg.det(J)
        dNx = np.linalg.solve(J, dN)
        B = np.zeros((3, 8))
        B[0, 0::2] = dNx[0]
        B[1, 1::2] = dNx[1]
        B[2, 0::2] = dNx[1]
        B[2, 1::2] = dNx[0]
        Bs.append((B, detJ))
        bvol_mean += (B[0] + B[1]) * detJ
        area += detJ
    bvol_mean /= area
    for B, detJ in Bs:
        ke += B.T @ Ddev @ B * detJ
    ke += K * np.outer(bvol_mean, bvol_mean) * area
    return ke


class Model:
    """The indentation model for one geometry. The stiffness is linear in the three moduli
    (fat mu_f, muscle mu_m, skin E_s), so the per-layer matrices are assembled once and each
    response is one sparse solve. Lengths in mm, moduli in MPa (pressure out in MPa)."""

    def __init__(self, h_s, h_f, h_m, a, nu_s=0.45, kappa_ratio=500.0, W=None, probe="frictionless",
                 fat_muscle="bonded", n_per_mm=3.0, fat_layers=None, far="roller", base="bonded",
                 dx=0.25):
        if W is None:
            W = max(60.0, 8 * a + 4 * (h_s + h_f + h_m))
        layers = [(h_m, "m"), (h_f, "f")] + ([(h_s, "s")] if h_s > 0 else [])
        xs = grid_x(a, W, fine=dx)
        ys, band = [0.0], []
        for li, (h, tag) in enumerate(layers):
            n = fat_layers if (tag == "f" and fat_layers is not None) else max(2, int(math.ceil(h * n_per_mm)))
            y0 = ys[-1]
            for k in range(1, n + 1):
                ys.append(y0 + h * k / n)
                band.append(li)
        ys = np.array(ys)
        nx, ny = len(xs), len(ys)
        face_row = sum(1 for b in band if b == 0)
        node = np.arange(nx * ny).reshape(ny, nx)
        extra = {}
        nnode = nx * ny
        if fat_muscle == "frictionless":
            for i in range(nx):
                extra[(face_row, i)] = nnode
                nnode += 1
        coords = np.zeros((nnode, 2))
        for j in range(ny):
            for i in range(nx):
                coords[node[j, i]] = (xs[i], ys[j])
        for (j, i), n in extra.items():
            coords[n] = (xs[i], ys[j])
        ndof = 2 * nnode
        parts = {"m": ([], [], []), "f": ([], [], []), "s": ([], [], [])}
        for j in range(ny - 1):
            li = band[j]
            tag = layers[li][1]
            if tag == "s":   # unit E with nu_s
                mu, K = 1.0 / (2 * (1 + nu_s)), 1.0 / (3 * (1 - 2 * nu_s))
            else:            # unit mu with K = kappa_ratio mu
                mu, K = 1.0, kappa_ratio
            for i in range(nx - 1):
                ids = [node[j, i], node[j, i + 1], node[j + 1, i + 1], node[j + 1, i]]
                if extra and li == 1 and j == face_row:
                    ids[0], ids[1] = extra[(j, i)], extra[(j, i + 1)]
                ke = q4_stiffness(coords[ids, 0], coords[ids, 1], mu, K)
                dofs = np.array([[2 * n, 2 * n + 1] for n in ids]).ravel()
                r, c, v = parts[tag]
                r.append(np.repeat(dofs, 8))
                c.append(np.tile(dofs, 8))
                v.append(ke.ravel())
        self.K = {}
        for tag, (r, c, v) in parts.items():
            if r:
                self.K[tag] = sp.csr_matrix((np.concatenate(v), (np.concatenate(r), np.concatenate(c))), shape=(ndof, ndof))
        fixed = {}
        for i in range(nx):
            if base == "bonded":
                fixed[2 * node[0, i]] = 0.0
            fixed[2 * node[0, i] + 1] = 0.0
        fixed[2 * node[0, 0]] = 0.0
        for j in range(ny):
            fixed[2 * node[j, 0]] = 0.0
            if far == "roller":
                fixed[2 * node[j, nx - 1]] = 0.0
        for (j, i), n in extra.items():
            if i == 0 or (i == nx - 1 and far == "roller"):
                fixed[2 * n] = 0.0
        top = ny - 1
        self.probe_dofs = []
        for i in range(nx):
            if xs[i] <= a + 1e-9:
                fixed[2 * node[top, i] + 1] = -1.0
                self.probe_dofs.append(2 * node[top, i] + 1)
                if probe == "bonded":
                    fixed[2 * node[top, i]] = 0.0
        slave = {2 * n + 1: 2 * node[j, i] + 1 for (j, i), n in extra.items()}
        q_index = {}
        for d in range(ndof):
            if d not in fixed and d not in slave:
                q_index[d] = len(q_index)
        Tr, Tc = list(q_index.keys()), list(q_index.values())
        for s, m in slave.items():
            if m in q_index:
                Tr.append(s)
                Tc.append(q_index[m])
        self.T = sp.csr_matrix((np.ones(len(Tr)), (Tr, Tc)), shape=(ndof, len(q_index)))
        self.u_fix = np.zeros(ndof)
        for d, v in fixed.items():
            self.u_fix[d] = v
        for s, m in slave.items():
            if m in fixed:
                self.u_fix[s] = fixed[m]
        self.a, self.h = a, (h_s, h_f, h_m)
        j_fat_top = len([b for b in band if b <= 1])
        self.dof_muscle_top = 2 * node[face_row, 0] + 1
        self.dof_fat_bottom = 2 * extra.get((face_row, 0), node[face_row, 0]) + 1
        self.dof_fat_top = 2 * node[j_fat_top, 0] + 1
        self.dof_top = 2 * node[top, 0] + 1
        self.ndof = ndof
        self.has_skin = h_s > 0
        self.xs, self.node, self.face_row, self.extra = xs, node, face_row, extra

    def _reduce(self):
        """Per-layer reduced matrices T' K T, right-hand sides and reaction rows, built once."""
        if hasattr(self, "_red"):
            return
        sel = np.zeros(self.ndof)
        sel[self.probe_dofs] = 1.0
        self._red = {}
        for tag, K in self.K.items():
            KT = (K @ self.T).tocsc()
            self._red[tag] = ((self.T.T @ KT).tocsc(), self.T.T @ (K @ self.u_fix), sel @ KT, sel @ (K @ self.u_fix))

    def response(self, mu_f, mu_m, E_s=0.0, delta=1.0, full=False):
        """Indent by delta (mm): mean pressure under the probe and each layer's thinning at x = 0."""
        self._reduce()
        w = {"f": mu_f, "m": mu_m, "s": E_s if self.has_skin else 0.0}
        tags = [k for k in self._red if w[k] != 0.0]
        A = sum(w[k] * self._red[k][0] for k in tags)
        b = -delta * sum(w[k] * self._red[k][1] for k in tags)
        q = spla.spsolve(A.tocsc(), b)
        u = self.T @ q + self.u_fix * delta
        P = -sum(w[k] * (self._red[k][2] @ q + delta * self._red[k][3]) for k in tags) / self.a
        out = {"P": float(P), "d_bulk": delta, "d_muscle": -u[self.dof_muscle_top],
               "d_fat": -(u[self.dof_fat_top] - u[self.dof_fat_bottom]),
               "d_skin": -(u[self.dof_top] - u[self.dof_fat_top]) if self.has_skin else 0.0}
        if full:
            out["u"] = u
        return out

    def apparent(self, mu_f, mu_m, E_s=0.0):
        """Pressure per strain of fat, of muscle and of the bulk (MPa), as the trials report them."""
        r = self.response(mu_f, mu_m, E_s)
        hs, hf, hm = self.h
        return r["P"] / (r["d_fat"] / hf), r["P"] / (r["d_muscle"] / hm), r["P"] / (r["d_bulk"] / (hs + hf + hm))


def solve(h_s, h_f, h_m, a, mu_f, mu_m, E_s=0.0, delta=0.1, **kw):
    """One-off solve (builds the model each call)."""
    return Model(h_s, h_f, h_m, a, **kw).response(mu_f, mu_m, E_s, delta=delta)


def rect_factor(aspect, terms=200):
    """Thin incompressible layer under a rectangular punch (lubrication limit): the mean pressure of
    a rectangle 2a x 2b (aspect b/a) over that of the infinite strip 2a wide, for the same squeeze.
    Poisson's equation with p = 0 on the edges, solved by the Fourier series."""
    # mean p over the strip's c a^2 / 3: the torsion-constant series of a rectangle
    return 1.0 - (192.0 / math.pi ** 5) / aspect * sum(math.tanh((2 * k + 1) * math.pi * aspect / 2) / (2 * k + 1) ** 5 for k in range(terms))


FAILS = []


def check(label, computed, printed, rel):
    ok = abs(computed - printed) <= abs(printed) * rel
    print(f"{'ok  ' if ok else 'FAIL'} {label}: computed {computed:.5g}, printed {printed:g}")
    if not ok:
        FAILS.append(label)


if __name__ == "__main__":
    mu = 1.0e-3
    # 1. exact: a free block squeezed by a frictionless plate on a frictionless base, plane strain,
    #    nearly incompressible: E' = E / (1 - nu^2) = 4 mu
    r = solve(0.0, 3.0, 3.0, 10.0, mu, mu, probe="frictionless", W=10.0, far="free", base="frictionless",
              kappa_ratio=5000, n_per_mm=2)
    check("homogeneous block, frictionless, E_app / mu (exact 4)", r["P"] / (r["d_bulk"] / 6.0) / mu, 4.0, 0.002)
    # 2. a thin incompressible layer bonded to a rigid base under a bonded punch: lubrication theory
    #    gives 4 mu (a/h)^2 as a/h grows; the edge zones add a term of order a/h
    prev = None
    for a_over_h in (4.0, 8.0, 16.0):
        h = 2.0
        a = a_over_h * h
        r = solve(0.0, h, 1.0, a, mu, 1e3, probe="bonded", W=a + 40, kappa_ratio=20000, n_per_mm=4)
        ratio = r["P"] / (r["d_fat"] / h) / mu / (4 * a_over_h ** 2)
        print(f"     a/h {a_over_h:g}: apparent modulus over 4 mu (a/h)^2 = {ratio:.3f}")
        if prev is not None and not ratio < prev:
            FAILS.append("lubrication limit not approached")
        prev = ratio
    check("bonded thin layer a/h 16, E_app over 4 mu (a/h)^2 (tends to 1)", ratio, 1.0, 0.10)
    # 3. mesh convergence on a MULTIS-like case (9L4, fat 5 mm, muscle 20 mm)
    c = [solve(1.4, 5.0, 20.0, 7.5, 1e-3, 3e-3, E_s=0.1, n_per_mm=n) for n in (2.0, 4.0)]
    check("mesh: fat thickness change, 2 against 4 elements per mm", c[0]["d_fat"], c[1]["d_fat"], 0.02)
    check("mesh: pressure, 2 against 4 elements per mm", c[0]["P"], c[1]["P"], 0.02)
    # 2. the rectangle factor: square 0.4217 of the strip (Timoshenko's torsion constant analogue)
    check("rectangle factor, square (torsion analogue 0.4217)", rect_factor(1.0), 0.4217, 0.005)
    check("rectangle factor tends to 1 for a long strip (aspect 100)", rect_factor(100.0), 1.0 - 0.0063, 0.002)
    print("     45x15 mm probe (aspect 3):", round(rect_factor(3.0), 4), "; 45x8 mm (aspect 5.625):", round(rect_factor(5.625), 4))
    if FAILS:
        print(len(FAILS), "mismatches")
        sys.exit(1)
    print("all self-checks agree")
