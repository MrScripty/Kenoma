// The Prony series laws of the ground substance and of the tendon fibres
// over one step (`biomech::tissue::prony::Viscoelastic`), on the bricks of
// `bricks.cu` (this file is compiled after it and uses its functions).
//
// Per Gauss point: the matrix's equilibrium part `scale · ψ̂(F)` (neo-Hookean
// in Ī₁ with modulus `scale · r`, plus the transversely isotropic part
// `scale (1 − r) w` when r ≠ 1, its stiffness by central differences of its
// stress as the CPU forms it), the Green branches `c φ(E) + H : E` (or the
// isochoric branches' `H : E`), and the fibre branches' scaled fibre law;
// each part added with the point's volume, in the CPU's order.
//
// Layouts as in `bricks.cu`, plus, per brick b and point p = 8b + g:
//   prony_flags[b]      bit 0: the matrix law applies; bit 1: its branches
//                       are Green's (else isochoric); bit 2: the fibre
//                       branches apply; bit 3: the brick has a unit fibre
//                       direction for the Green branches
//   prony_values[4b + 0..4]  scale = μ_ref · matrix scale, r, c = μ_ref ·
//                       branch scale, unused
//   unit_fibre[3b + i]  the fibre direction divided by its length
//   point_volume[p]     the point's volume, its fill weight included
//   history[9p + 3i + j]  H, row-major (zero without a step)
//   prony_fibre[3p + 0..3]  the scaled fibre law's energy, stress, stiffness

// `w = ½ J^{-2/3} (I₅/I₄ − I₄) + (3/8)(Ī₄ − 1)²` and P = ∂w/∂F, row-major
// (`anisotropic_part`); `a` is the brick's fibre direction as stored.
__device__ double anisotropic_part(const double* f, const double* a, double* p) {
    double j = det3(f);
    double inv[9];
    inverse3(f, inv);
    double s = pow(j, -TWO_THIRDS);
    double c[9];
    for (int r = 0; r < 3; ++r)
        for (int q = 0; q < 3; ++q)
            c[3 * r + q] = (f[r] * f[q] + f[3 + r] * f[3 + q]) + f[6 + r] * f[6 + q];
    double fa[3], ca[3], fca[3];
    for (int r = 0; r < 3; ++r) {
        fa[r] = (f[3 * r] * a[0] + f[3 * r + 1] * a[1]) + f[3 * r + 2] * a[2];
        ca[r] = (c[3 * r] * a[0] + c[3 * r + 1] * a[1]) + c[3 * r + 2] * a[2];
    }
    for (int r = 0; r < 3; ++r)
        fca[r] = (f[3 * r] * ca[0] + f[3 * r + 1] * ca[1]) + f[3 * r + 2] * ca[2];
    double i4 = (a[0] * ca[0] + a[1] * ca[1]) + a[2] * ca[2];
    double i5 = (ca[0] * ca[0] + ca[1] * ca[1]) + ca[2] * ca[2];
    double u = i5 / i4 - i4;
    double i4_bar = s * i4;
    double e = i4_bar - 1.0;
    for (int r = 0; r < 3; ++r) {
        for (int q = 0; q < 3; ++q) {
            double d_i4 = fa[r] * a[q] * 2.0;
            double d_i5 = (fa[r] * ca[q] + fca[r] * a[q]) * 2.0;
            double d_u = (d_i5 / i4 - d_i4 * (i5 / (i4 * i4))) - d_i4;
            double d_s = inv[3 * q + r] * (-2.0 / 3.0 * s);
            double d_i4_bar = d_s * i4 + d_i4 * s;
            p[3 * r + q] = (d_s * u + d_u * s) * 0.5 + d_i4_bar * (0.75 * e);
        }
    }
    return 0.5 * s * u + 0.375 * e * e;
}

// The Green branches' unit stress `2 dev e − 2(1 − r) T(e)` (row-major),
// with `a` the unit fibre direction when `unit` (else `2 dev e`).
__device__ void green_unit_stress(const double* e, double r, const double* a, int unit, double* out) {
    double trace = (e[0] + e[4]) + e[8];
    double dev[9];
    for (int k = 0; k < 9; ++k) dev[k] = (k % 4 == 0) ? e[k] - trace / 3.0 : e[k];
    if (r != 1.0 && unit) {
        double p[9], pe[9], et[9];
        for (int i = 0; i < 3; ++i)
            for (int k = 0; k < 3; ++k) p[3 * i + k] = (i == k ? 1.0 : 0.0) - a[i] * a[k];
        for (int i = 0; i < 3; ++i)
            for (int k = 0; k < 3; ++k)
                pe[3 * i + k] = (p[3 * i] * e[k] + p[3 * i + 1] * e[3 + k]) + p[3 * i + 2] * e[6 + k];
        for (int i = 0; i < 3; ++i)
            for (int k = 0; k < 3; ++k)
                et[3 * i + k] = (pe[3 * i] * p[k] + pe[3 * i + 1] * p[3 + k]) + pe[3 * i + 2] * p[6 + k];
        double half = 0.5 * ((et[0] + et[4]) + et[8]);
        for (int k = 0; k < 9; ++k) {
            double t = et[k] - p[k] * half;
            out[k] = (dev[k] - t * (1.0 - r)) * 2.0;
        }
    } else {
        for (int k = 0; k < 9; ++k) out[k] = dev[k] * 2.0;
    }
}

// One part of a point (the matrix, or the fibres): what the threads that
// contract it share.
struct Part {
    double s[9];  // the Green branches' stress S = c Ŝ_G(E) + H
    double volume;
};

// One block of 64 threads per brick, thread t owning corners (t / 8, t % 8)
// as in `brick_response`. Writes the brick's Prony energy and forces and,
// with the stiffness, adds its stiffness to the brick's blocks (which
// `brick_response` wrote first, on the same stream).
extern "C" __global__ void prony_response(
    int bricks,
    int with_stiffness,
    const unsigned int* nodes,
    const double* grads,
    const double* fibre,
    const double* x,
    const int* prony_flags,
    const double* prony_values,
    const double* unit_fibre,
    const double* point_volume,
    const double* history,
    const double* prony_fibre,
    double* energy,
    double* gradient,
    double* blocks
) {
    int b = blockIdx.x;
    if (b >= bricks) return;
    int t = threadIdx.x;
    int a = t / 8, c = t % 8;
    int flags = prony_flags[b];
    if (flags == 0) {
        if (t < 24) gradient[24 * b + t] = 0.0;
        if (t == 0) energy[b] = 0.0;
        return;
    }
    __shared__ double corners[24];
    __shared__ double g[8][24];
    __shared__ double f[9];
    __shared__ Point q;
    __shared__ Part part;
    __shared__ double A[81];
    __shared__ double fd[9][9];  // the anisotropic stress's differences, [kl][ij]
    __shared__ double sgd[9][9]; // Ŝ_G(dE) for the unit dF at (k, l), [kl][rs]
    __shared__ double dir[3];
    __shared__ double unit[3];
    if (t < 8) {
        unsigned int n = nodes[8 * b + t];
        corners[3 * t + 0] = x[3 * n + 0];
        corners[3 * t + 1] = x[3 * n + 1];
        corners[3 * t + 2] = x[3 * n + 2];
    }
    if (t < 3) {
        dir[t] = fibre[3 * b + t];
        unit[t] = unit_fibre[3 * b + t];
    }
    for (int e = t; e < 192; e += 64) g[e / 24][e % 24] = grads[192 * b + e];
    double scale = prony_values[4 * b + 0];
    double ratio = prony_values[4 * b + 1];
    double branch = prony_values[4 * b + 2];
    int matrix = flags & 1, green = flags & 2, fibres = flags & 4, has_unit = (flags & 8) != 0;
    double force[3] = {0.0, 0.0, 0.0};
    double hess[9];
    for (int e = 0; e < 9; ++e) hess[e] = 0.0;
    double total = 0.0;
    __syncthreads();
    for (int gp = 0; gp < 8; ++gp) {
        int p = 8 * b + gp;
        const double* hist = history + 9 * p;
        if (t == 0) deformation_gradient(corners, g[gp], f);
        __syncthreads();
        for (int which = 0; which < 2; ++which) {
            if (which == 0 && !matrix) continue;
            if (which == 1 && !fibres) continue;
            if (which == 0) {
                // The anisotropic stress's central differences, one (k, l)
                // per thread, as `matrix_response` forms them.
                // Beside thread 0's point, threads 1-9 difference the
                // anisotropic stress (one (k, l) each) and threads 10-18
                // form the Green branches' Ŝ_G(dE) of each unit dF.
                if (ratio != 1.0 && t >= 1 && t < 10 && with_stiffness) {
                    int kl = t - 1;
                    double h = 1e-6;
                    double plus[9], minus[9], pp[9], pm[9];
                    for (int e = 0; e < 9; ++e) {
                        plus[e] = f[e];
                        minus[e] = f[e];
                    }
                    plus[kl] = plus[kl] + h;
                    minus[kl] = minus[kl] - h;
                    anisotropic_part(plus, dir, pp);
                    anisotropic_part(minus, dir, pm);
                    for (int e = 0; e < 9; ++e) fd[kl][e] = (pp[e] - pm[e]) / (2.0 * h);
                }
                if (green && t >= 10 && t < 19 && with_stiffness) {
                    int kl = t - 10, k = kl / 3, l = kl % 3;
                    double de[9];
                    for (int r = 0; r < 3; ++r)
                        for (int s2 = 0; s2 < 3; ++s2)
                            de[3 * r + s2] = ((r == l ? f[3 * k + s2] : 0.0)
                                              + (s2 == l ? f[3 * k + r] : 0.0)) * 0.5;
                    green_unit_stress(de, ratio, unit, has_unit, sgd[kl]);
                }
                if (t == 0) {
                    double none[3] = {0.0, 0.0, 0.0};
                    respond_at(q, f, scale * ratio, dir, 0, none);
                    double e_point = q.energy;
                    double stress[9];
                    for (int e = 0; e < 9; ++e) stress[e] = q.stress[e];
                    if (ratio != 1.0) {
                        double cc = scale * (1.0 - ratio);
                        double pa[9];
                        double w = anisotropic_part(f, dir, pa);
                        e_point = e_point + cc * w;
                        for (int e = 0; e < 9; ++e) stress[e] = stress[e] + pa[e] * cc;
                    }
                    double ee[9];
                    for (int i = 0; i < 3; ++i)
                        for (int k = 0; k < 3; ++k)
                            ee[3 * i + k] = (((f[i] * f[k] + f[3 + i] * f[3 + k]) + f[6 + i] * f[6 + k])
                                             - (i == k ? 1.0 : 0.0)) * 0.5;
                    // H : E, summed column by column as nalgebra sums.
                    double he = 0.0;
                    for (int col = 0; col < 3; ++col)
                        for (int row = 0; row < 3; ++row)
                            he = he + hist[3 * row + col] * ee[3 * row + col];
                    const double* s = hist;
                    if (green) {
                        double sg[9];
                        green_unit_stress(ee, ratio, unit, has_unit, sg);
                        for (int e = 0; e < 9; ++e) part.s[e] = sg[e] * branch + hist[e];
                        double phi = 0.0;
                        for (int col = 0; col < 3; ++col)
                            for (int row = 0; row < 3; ++row)
                                phi = phi + ee[3 * row + col] * sg[3 * row + col];
                        e_point = e_point + (branch * (0.5 * phi) + he);
                        s = part.s;
                    } else {
                        e_point = e_point + he;
                    }
                    // P += F S (F H for the isochoric branches).
                    for (int i = 0; i < 3; ++i)
                        for (int k = 0; k < 3; ++k)
                            stress[3 * i + k] = stress[3 * i + k]
                                + ((f[3 * i] * s[k] + f[3 * i + 1] * s[3 + k]) + f[3 * i + 2] * s[6 + k]);
                    q.energy = e_point;
                    for (int e = 0; e < 9; ++e) q.stress[e] = stress[e];
                    part.volume = point_volume[p];
                }
            } else if (t == 0) {
                respond_at(q, f, 0.0, dir, 1, prony_fibre + 3 * p);
                part.volume = point_volume[p];
            }
            __syncthreads();
            if (with_stiffness) {
                for (int e = t; e < 81; e += 64) {
                    int m = e / 9, n = e % 9;
                    double value = stiffness_entry(q, m, n);
                    if (which == 0) {
                        if (ratio != 1.0) {
                            double cc = scale * (1.0 - ratio);
                            value = value + (fd[n][m] + fd[m][n]) * (0.5 * cc);
                        }
                        int i = m / 3, j = m % 3, k = n / 3, l = n % 3;
                        if (green) {
                            // dP = dF S + F Ŝ_G(dE) c, dF the unit at (k, l).
                            const double* sg = sgd[n];
                            double dp = (i == k ? part.s[3 * l + j] : 0.0)
                                + ((f[3 * i] * sg[j] + f[3 * i + 1] * sg[3 + j]) + f[3 * i + 2] * sg[6 + j]) * branch;
                            value = value + dp;
                        } else if (i == k) {
                            value = value + hist[3 * l + j];
                        }
                    }
                    A[e] = value;
                }
            }
            if (t < 8) {
                const double* ga = &g[gp][3 * t];
                for (int i = 0; i < 3; ++i) {
                    double pv = (q.stress[3 * i] * part.volume * ga[0]
                                 + q.stress[3 * i + 1] * part.volume * ga[1])
                        + q.stress[3 * i + 2] * part.volume * ga[2];
                    force[i] = force[i] + pv;
                }
            }
            if (t == 0) total = total + part.volume * q.energy;
            __syncthreads();
            if (with_stiffness) {
                const double* ga = &g[gp][3 * a];
                const double* gc = &g[gp][3 * c];
                double tt[3][9];
                for (int i = 0; i < 3; ++i)
                    for (int col = 0; col < 9; ++col)
                        tt[i][col] = (A[9 * (3 * i) + col] * ga[0] + A[9 * (3 * i + 1) + col] * ga[1])
                            + A[9 * (3 * i + 2) + col] * ga[2];
                for (int i = 0; i < 3; ++i)
                    for (int k = 0; k < 3; ++k) {
                        double value = (tt[i][3 * k] * gc[0] + tt[i][3 * k + 1] * gc[1]) + tt[i][3 * k + 2] * gc[2];
                        hess[i + 3 * k] = hess[i + 3 * k] + value * part.volume;
                    }
            }
            __syncthreads();
        }
    }
    if (t < 8)
        for (int i = 0; i < 3; ++i) gradient[24 * b + 3 * t + i] = force[i];
    if (t == 0) energy[b] = total;
    if (!with_stiffness) return;
    double* out = blocks + 9 * (64 * b + 8 * a + c);
    for (int e = 0; e < 9; ++e) out[e] = out[e] + hess[e];
}

// Lane GPU7: `prony_response` with its work shared out, each value the one
// `prony_response` forms, bit for bit (with `Real` double):
//
// - the eight points' deformation gradients by eight threads at once;
// - every point's matrix response (threads 0-7) and fibre response
//   (threads 8-15) side by side, and the anisotropic stress's 72
//   differences and the Green branches' 72 unit stresses of the eight
//   points by the other 48 threads, where `prony_response` makes them
//   point by point, the two responses one after the other in thread 0;
// - at each point both parts' 81 entries of the stiffness in one pass,
//   and the contraction with corner a's gradient (27 sums) made once for
//   the eight threads of row a.
//
// The sums keep their order: the points in turn and, at each, the matrix
// before the fibres. With `Real` float (`prony_response_single`) the
// stiffness's entries after their 64-bit parts, its contraction and its
// sums are made in 32 bits; energy and forces are unchanged.

// The matrix part's response at a point (thread 0's work in
// `prony_response`): `m`, its Green branches' stress `part.s` and volume.
__device__ void prony_matrix_point(
    Point& m, Part& part, const double* f, const double* hist, double scale, double ratio,
    double branch, int green, const double* dir, const double* unit, int has_unit, double volume
) {
    double none[3] = {0.0, 0.0, 0.0};
    respond_at(m, f, scale * ratio, dir, 0, none);
    double e_point = m.energy;
    double stress[9];
    for (int e = 0; e < 9; ++e) stress[e] = m.stress[e];
    if (ratio != 1.0) {
        double cc = scale * (1.0 - ratio);
        double pa[9];
        double w = anisotropic_part(f, dir, pa);
        e_point = e_point + cc * w;
        for (int e = 0; e < 9; ++e) stress[e] = stress[e] + pa[e] * cc;
    }
    double ee[9];
    for (int i = 0; i < 3; ++i)
        for (int k = 0; k < 3; ++k)
            ee[3 * i + k] = (((f[i] * f[k] + f[3 + i] * f[3 + k]) + f[6 + i] * f[6 + k])
                             - (i == k ? 1.0 : 0.0)) * 0.5;
    // H : E, summed column by column as nalgebra sums.
    double he = 0.0;
    for (int col = 0; col < 3; ++col)
        for (int row = 0; row < 3; ++row)
            he = he + hist[3 * row + col] * ee[3 * row + col];
    const double* s = hist;
    if (green) {
        double sg[9];
        green_unit_stress(ee, ratio, unit, has_unit, sg);
        for (int e = 0; e < 9; ++e) part.s[e] = sg[e] * branch + hist[e];
        double phi = 0.0;
        for (int col = 0; col < 3; ++col)
            for (int row = 0; row < 3; ++row)
                phi = phi + ee[3 * row + col] * sg[3 * row + col];
        e_point = e_point + (branch * (0.5 * phi) + he);
        s = part.s;
    } else {
        e_point = e_point + he;
    }
    // P += F S (F H for the isochoric branches).
    for (int i = 0; i < 3; ++i)
        for (int k = 0; k < 3; ++k)
            stress[3 * i + k] = stress[3 * i + k]
                + ((f[3 * i] * s[k] + f[3 * i + 1] * s[3 + k]) + f[3 * i + 2] * s[6 + k]);
    m.energy = e_point;
    for (int e = 0; e < 9; ++e) m.stress[e] = stress[e];
    part.volume = volume;
}

template <typename Real>
__device__ void prony_response_body(
    int bricks,
    int with_stiffness,
    const unsigned int* nodes,
    const double* grads,
    const double* fibre,
    const double* x,
    const int* prony_flags,
    const double* prony_values,
    const double* unit_fibre,
    const double* point_volume,
    const double* history,
    const double* prony_fibre,
    double* energy,
    double* gradient,
    double* blocks
) {
    int b = blockIdx.x;
    if (b >= bricks) return;
    int t = threadIdx.x;
    int a = t / 8, c = t % 8;
    int flags = prony_flags[b];
    if (flags == 0) {
        if (t < 24) gradient[24 * b + t] = 0.0;
        if (t == 0) energy[b] = 0.0;
        return;
    }
    __shared__ double corners[24];
    __shared__ double g[8][24];
    __shared__ double fs[8][9];
    // q[2 gp + 0] the matrix at point gp, q[2 gp + 1] the fibres.
    __shared__ Point q[16];
    __shared__ Part part[16];
    __shared__ double fd[8][9][9];
    __shared__ double sgd[8][9][9];
    __shared__ Real A[2][81];
    __shared__ Real ag[2][8][27];
    __shared__ double dir[3];
    __shared__ double unit[3];
    if (t < 8) {
        unsigned int n = nodes[8 * b + t];
        corners[3 * t + 0] = x[3 * n + 0];
        corners[3 * t + 1] = x[3 * n + 1];
        corners[3 * t + 2] = x[3 * n + 2];
    }
    if (t < 3) {
        dir[t] = fibre[3 * b + t];
        unit[t] = unit_fibre[3 * b + t];
    }
    for (int e = t; e < 192; e += 64) g[e / 24][e % 24] = grads[192 * b + e];
    double scale = prony_values[4 * b + 0];
    double ratio = prony_values[4 * b + 1];
    double branch = prony_values[4 * b + 2];
    int matrix = flags & 1, green = flags & 2, fibres = flags & 4, has_unit = (flags & 8) != 0;
    __syncthreads();
    if (t < 8) deformation_gradient(corners, g[t], fs[t]);
    __syncthreads();
    if (t < 8) {
        if (matrix) {
            int p = 8 * b + t;
            prony_matrix_point(q[2 * t], part[2 * t], fs[t], history + 9 * p, scale, ratio,
                               branch, green, dir, unit, has_unit, point_volume[p]);
        }
    } else if (t < 16) {
        int gp = t - 8, p = 8 * b + gp;
        if (fibres) {
            respond_at(q[2 * gp + 1], fs[gp], 0.0, dir, 1, prony_fibre + 3 * p);
            part[2 * gp + 1].volume = point_volume[p];
        }
    } else if (matrix && with_stiffness) {
        // The anisotropic stress's differences (tasks 0-71) and the Green
        // branches' unit stresses (72-143), point by point.
        for (int task = t - 16; task < 144; task += 48) {
            int kind = task / 72, gp = (task % 72) / 9, kl = task % 9;
            const double* f = fs[gp];
            if (kind == 0 && ratio != 1.0) {
                double h = 1e-6;
                double plus[9], minus[9], pp[9], pm[9];
                for (int e = 0; e < 9; ++e) {
                    plus[e] = f[e];
                    minus[e] = f[e];
                }
                plus[kl] = plus[kl] + h;
                minus[kl] = minus[kl] - h;
                anisotropic_part(plus, dir, pp);
                anisotropic_part(minus, dir, pm);
                for (int e = 0; e < 9; ++e) fd[gp][kl][e] = (pp[e] - pm[e]) / (2.0 * h);
            } else if (kind == 1 && green) {
                int k = kl / 3, l = kl % 3;
                double de[9];
                for (int r = 0; r < 3; ++r)
                    for (int s2 = 0; s2 < 3; ++s2)
                        de[3 * r + s2] = ((r == l ? f[3 * k + s2] : 0.0)
                                          + (s2 == l ? f[3 * k + r] : 0.0)) * 0.5;
                green_unit_stress(de, ratio, unit, has_unit, sgd[gp][kl]);
            }
        }
    }
    __syncthreads();
    // Each corner's forces and the brick's energy, the points in turn and
    // at each the matrix before the fibres.
    if (t < 8) {
        double force[3] = {0.0, 0.0, 0.0};
        double total = 0.0;
        for (int gp = 0; gp < 8; ++gp) {
            const double* ga = &g[gp][3 * t];
            for (int which = 0; which < 2; ++which) {
                if (which == 0 && !matrix) continue;
                if (which == 1 && !fibres) continue;
                const Point& pq = q[2 * gp + which];
                double volume = part[2 * gp + which].volume;
                for (int i = 0; i < 3; ++i) {
                    double pv = (pq.stress[3 * i] * volume * ga[0]
                                 + pq.stress[3 * i + 1] * volume * ga[1])
                        + pq.stress[3 * i + 2] * volume * ga[2];
                    force[i] = force[i] + pv;
                }
                total = total + volume * pq.energy;
            }
        }
        for (int i = 0; i < 3; ++i) gradient[24 * b + 3 * t + i] = force[i];
        if (t == 0) energy[b] = total;
    }
    if (!with_stiffness) return;
    Real hess[9];
    for (int e = 0; e < 9; ++e) hess[e] = (Real)0.0;
    for (int gp = 0; gp < 8; ++gp) {
        int p = 8 * b + gp;
        const double* hist = history + 9 * p;
        const double* f = fs[gp];
        for (int e = t; e < 162; e += 64) {
            int which = e / 81, r = e % 81;
            if (which == 0 && !matrix) continue;
            if (which == 1 && !fibres) continue;
            int m = r / 9, n = r % 9;
            if (which == 1) {
                if (sizeof(Real) == sizeof(double))
                    A[1][r] = (Real)stiffness_entry(q[2 * gp + 1], m, n);
                else
                    A[1][r] = (Real)stiffness_entry_single(q[2 * gp + 1], m, n);
                continue;
            }
            double value = stiffness_entry(q[2 * gp], m, n);
            if (ratio != 1.0) {
                double cc = scale * (1.0 - ratio);
                value = value + (fd[gp][n][m] + fd[gp][m][n]) * (0.5 * cc);
            }
            int i = m / 3, j = m % 3, k = n / 3, l = n % 3;
            if (green) {
                // dP = dF S + F Ŝ_G(dE) c, dF the unit at (k, l).
                const double* sg = sgd[gp][n];
                double dp = (i == k ? part[2 * gp].s[3 * l + j] : 0.0)
                    + ((f[3 * i] * sg[j] + f[3 * i + 1] * sg[3 + j]) + f[3 * i + 2] * sg[6 + j]) * branch;
                value = value + dp;
            } else if (i == k) {
                value = value + hist[3 * l + j];
            }
            A[0][r] = (Real)value;
        }
        __syncthreads();
        for (int e = t; e < 432; e += 64) {
            int which = e / 216, rest = e % 216;
            if (which == 0 && !matrix) continue;
            if (which == 1 && !fibres) continue;
            int corner = rest / 27, r = rest % 27, i = r / 9, col = r % 9;
            const double* gg = &g[gp][3 * corner];
            const Real* Ap = A[which];
            ag[which][corner][r] = (Ap[9 * (3 * i) + col] * (Real)gg[0]
                                    + Ap[9 * (3 * i + 1) + col] * (Real)gg[1])
                + Ap[9 * (3 * i + 2) + col] * (Real)gg[2];
        }
        __syncthreads();
        const double* gc = &g[gp][3 * c];
        for (int which = 0; which < 2; ++which) {
            if (which == 0 && !matrix) continue;
            if (which == 1 && !fibres) continue;
            Real volume = (Real)part[2 * gp + which].volume;
            const Real* row = ag[which][a];
            for (int i = 0; i < 3; ++i)
                for (int k = 0; k < 3; ++k) {
                    Real value = (row[9 * i + 3 * k] * (Real)gc[0]
                                  + row[9 * i + 3 * k + 1] * (Real)gc[1])
                        + row[9 * i + 3 * k + 2] * (Real)gc[2];
                    hess[i + 3 * k] = hess[i + 3 * k] + value * volume;
                }
        }
    }
    double* out = blocks + 9 * (64 * b + 8 * a + c);
    for (int e = 0; e < 9; ++e) out[e] = out[e] + (double)hess[e];
}

extern "C" __global__ void prony_response_shared(
    int bricks, int with_stiffness, const unsigned int* nodes, const double* grads,
    const double* fibre, const double* x, const int* prony_flags, const double* prony_values,
    const double* unit_fibre, const double* point_volume, const double* history,
    const double* prony_fibre, double* energy, double* gradient, double* blocks
) {
    prony_response_body<double>(bricks, with_stiffness, nodes, grads, fibre, x, prony_flags,
                                prony_values, unit_fibre, point_volume, history, prony_fibre,
                                energy, gradient, blocks);
}

extern "C" __global__ void prony_response_single(
    int bricks, int with_stiffness, const unsigned int* nodes, const double* grads,
    const double* fibre, const double* x, const int* prony_flags, const double* prony_values,
    const double* unit_fibre, const double* point_volume, const double* history,
    const double* prony_fibre, double* energy, double* gradient, double* blocks
) {
    prony_response_body<float>(bricks, with_stiffness, nodes, grads, fibre, x, prony_flags,
                               prony_values, unit_fibre, point_volume, history, prony_fibre,
                               energy, gradient, blocks);
}

// The positive part of each brick's 24 × 24 stiffness, in place in its
// blocks (`biomech::tissue::solid::positive_part`, and with `symmetrise`
// the Prony term's `positive`): left as it is when adding a ten-billionth
// of its mean diagonal makes it positive definite (a Cholesky
// factorisation succeeds), else its negative eigenvalues set to zero
// (cyclic Jacobi rotations to convergence). One thread per brick; the
// matrix and its eigenvectors in the thread's own memory.
__device__ double& entry(double* blocks, int b, int r, int c) {
    int a = r / 3, i = r % 3, cc = c / 3, k = c % 3;
    return blocks[9 * (64 * b + 8 * a + cc) + i + 3 * k];
}

extern "C" __global__ void positive_part(int bricks, int symmetrise, double* blocks) {
    int b = blockIdx.x * blockDim.x + threadIdx.x;
    if (b >= bricks) return;
    const int n = 24;
    double h[24 * 24];
    for (int r = 0; r < n; ++r)
        for (int c = 0; c < n; ++c) h[n * r + c] = entry(blocks, b, r, c);
    if (symmetrise) {
        for (int r = 0; r < n; ++r)
            for (int c = r + 1; c < n; ++c) {
                double mean = (h[n * r + c] + h[n * c + r]) * 0.5;
                h[n * r + c] = mean;
                h[n * c + r] = mean;
            }
    }
    double trace = 0.0;
    for (int r = 0; r < n; ++r) trace = trace + h[n * r + r];
    double shift = 1e-10 * fabs(trace) / 24.0;
    if (shift > 0.0) {
        // Cholesky of h + shift I, on a copy; success leaves h as it is.
        double l[24 * 24];
        bool positive = true;
        for (int j = 0; j < n && positive; ++j) {
            double d = h[n * j + j] + shift;
            for (int k = 0; k < j; ++k) d = d - l[n * j + k] * l[n * j + k];
            if (!(d > 0.0)) {
                positive = false;
                break;
            }
            double root = sqrt(d);
            l[n * j + j] = root;
            for (int i = j + 1; i < n; ++i) {
                double s = h[n * i + j];
                for (int k = 0; k < j; ++k) s = s - l[n * i + k] * l[n * j + k];
                l[n * i + j] = s / root;
            }
        }
        if (positive) {
            if (symmetrise)
                for (int r = 0; r < n; ++r)
                    for (int c = 0; c < n; ++c) entry(blocks, b, r, c) = h[n * r + c];
            return;
        }
    }
    // Cyclic Jacobi on the symmetric part, the rotations kept in v.
    double v[24 * 24];
    for (int r = 0; r < n; ++r)
        for (int c = 0; c < n; ++c) v[n * r + c] = (r == c) ? 1.0 : 0.0;
    for (int r = 0; r < n; ++r)
        for (int c = r + 1; c < n; ++c) {
            double mean = (h[n * r + c] + h[n * c + r]) * 0.5;
            h[n * r + c] = mean;
            h[n * c + r] = mean;
        }
    for (int sweep = 0; sweep < 60; ++sweep) {
        double off = 0.0, diagonal = 0.0;
        for (int r = 0; r < n; ++r) {
            diagonal = diagonal + h[n * r + r] * h[n * r + r];
            for (int c = r + 1; c < n; ++c) off = off + h[n * r + c] * h[n * r + c];
        }
        if (off <= 1e-30 * diagonal || off == 0.0) break;
        for (int p = 0; p < n; ++p) {
            for (int q = p + 1; q < n; ++q) {
                double apq = h[n * p + q];
                if (apq == 0.0) continue;
                double app = h[n * p + p], aqq = h[n * q + q];
                double theta = (aqq - app) / (2.0 * apq);
                double t = (theta >= 0.0 ? 1.0 : -1.0) / (fabs(theta) + sqrt(theta * theta + 1.0));
                double c = 1.0 / sqrt(t * t + 1.0), s = t * c;
                for (int k = 0; k < n; ++k) {
                    double hkp = h[n * k + p], hkq = h[n * k + q];
                    h[n * k + p] = c * hkp - s * hkq;
                    h[n * k + q] = s * hkp + c * hkq;
                }
                for (int k = 0; k < n; ++k) {
                    double hpk = h[n * p + k], hqk = h[n * q + k];
                    h[n * p + k] = c * hpk - s * hqk;
                    h[n * q + k] = s * hpk + c * hqk;
                }
                for (int k = 0; k < n; ++k) {
                    double vkp = v[n * k + p], vkq = v[n * k + q];
                    v[n * k + p] = c * vkp - s * vkq;
                    v[n * k + q] = s * vkp + c * vkq;
                }
            }
        }
    }
    // V max(Λ, 0) Vᵀ.
    for (int r = 0; r < n; ++r)
        for (int c = 0; c < n; ++c) {
            double sum = 0.0;
            for (int k = 0; k < n; ++k) {
                double lambda = h[n * k + k];
                if (lambda > 0.0) sum = sum + v[n * r + k] * lambda * v[n * c + k];
            }
            entry(blocks, b, r, c) = sum;
        }
}

// Lane GPU7: `positive_part` with one block of 32 threads per brick and
// the matrix in shared memory (`positive_part` keeps three 24 × 24
// matrices in each thread's own memory, which spill to the device's
// memory). The Cholesky test is `positive_part`'s, bit for bit: column j's
// pivot formed by every thread alike, the entries below it one row a
// thread, each in its order; a brick that passes it is left as it is (or
// symmetrised) exactly as there. A brick that fails it has its negative
// eigenvalues set to zero by Jacobi rotations in the parallel (round-robin)
// order of Brent and Luk: each round rotates twelve disjoint pairs of rows
// and columns at once, every pair once in the 23 rounds of a sweep, where
// `positive_part` rotates the 276 pairs one after another. The result is
// the same matrix V max(Λ, 0) Vᵀ to rounding, not bit for bit.
#define POSITIVE_PITCH 25

extern "C" __global__ void positive_part_shared(int bricks, int symmetrise, double* blocks) {
    int b = blockIdx.x;
    if (b >= bricks) return;
    int t = threadIdx.x;
    const int n = 24;
    const int P = POSITIVE_PITCH;
    __shared__ double h[24 * POSITIVE_PITCH];
    __shared__ double w[24 * POSITIVE_PITCH];
    __shared__ int pair_p[12], pair_q[12];
    __shared__ double pair_c[12], pair_s[12];
    for (int e = t; e < n * n; e += 32) h[P * (e / n) + e % n] = entry(blocks, b, e / n, e % n);
    __syncthreads();
    if (symmetrise) {
        for (int e = t; e < n * n; e += 32) {
            int r = e / n, c = e % n;
            if (c > r) {
                double mean = (h[P * r + c] + h[P * c + r]) * 0.5;
                h[P * r + c] = mean;
                h[P * c + r] = mean;
            }
        }
        __syncthreads();
    }
    double trace = 0.0;
    for (int r = 0; r < n; ++r) trace = trace + h[P * r + r];
    double shift = 1e-10 * fabs(trace) / 24.0;
    if (shift > 0.0) {
        // Cholesky of h + shift I into w; success leaves h as it is.
        bool positive = true;
        for (int j = 0; j < n; ++j) {
            double d = h[P * j + j] + shift;
            for (int k = 0; k < j; ++k) d = d - w[P * j + k] * w[P * j + k];
            if (!(d > 0.0)) {
                positive = false;
                break;
            }
            double root = sqrt(d);
            for (int i = j + 1 + t; i < n; i += 32) {
                double s = h[P * i + j];
                for (int k = 0; k < j; ++k) s = s - w[P * i + k] * w[P * j + k];
                w[P * i + j] = s / root;
            }
            __syncthreads();
        }
        if (positive) {
            if (symmetrise)
                for (int e = t; e < n * n; e += 32)
                    entry(blocks, b, e / n, e % n) = h[P * (e / n) + e % n];
            return;
        }
        __syncthreads();
    }
    // Jacobi on the symmetric part, the rotations kept in w.
    for (int e = t; e < n * n; e += 32) {
        int r = e / n, c = e % n;
        w[P * r + c] = (r == c) ? 1.0 : 0.0;
        if (c > r) {
            double mean = (h[P * r + c] + h[P * c + r]) * 0.5;
            h[P * r + c] = mean;
            h[P * c + r] = mean;
        }
    }
    __syncthreads();
    for (int sweep = 0; sweep < 60; ++sweep) {
        double off = 0.0, diagonal = 0.0;
        for (int r = 0; r < n; ++r) {
            diagonal = diagonal + h[P * r + r] * h[P * r + r];
            for (int c = r + 1; c < n; ++c) off = off + h[P * r + c] * h[P * r + c];
        }
        if (off <= 1e-30 * diagonal || off == 0.0) break;
        for (int round = 0; round < n - 1; ++round) {
            __syncthreads();
            // Pair k: the players at places k and 23 - k, player 0 fixed at
            // place 0 and the others turned by one place a round.
            if (t < 12) {
                int first = t == 0 ? 0 : 1 + (t - 1 + round) % 23;
                int second = 1 + (22 - t + round) % 23;
                int p = first < second ? first : second;
                int q = first < second ? second : first;
                double apq = h[P * p + q];
                double c = 1.0, s = 0.0;
                if (apq != 0.0) {
                    double app = h[P * p + p], aqq = h[P * q + q];
                    double theta = (aqq - app) / (2.0 * apq);
                    double tt = (theta >= 0.0 ? 1.0 : -1.0) / (fabs(theta) + sqrt(theta * theta + 1.0));
                    c = 1.0 / sqrt(tt * tt + 1.0);
                    s = tt * c;
                }
                pair_p[t] = p;
                pair_q[t] = q;
                pair_c[t] = c;
                pair_s[t] = s;
            }
            __syncthreads();
            // The columns p and q of h and of the rotations.
            for (int task = t; task < 12 * n; task += 32) {
                int k = task / n, i = task % n;
                double s = pair_s[k];
                if (s == 0.0) continue;
                int p = pair_p[k], q = pair_q[k];
                double c = pair_c[k];
                double hip = h[P * i + p], hiq = h[P * i + q];
                h[P * i + p] = c * hip - s * hiq;
                h[P * i + q] = s * hip + c * hiq;
                double vip = w[P * i + p], viq = w[P * i + q];
                w[P * i + p] = c * vip - s * viq;
                w[P * i + q] = s * vip + c * viq;
            }
            __syncthreads();
            // Then the rows p and q of h.
            for (int task = t; task < 12 * n; task += 32) {
                int k = task / n, j = task % n;
                double s = pair_s[k];
                if (s == 0.0) continue;
                int p = pair_p[k], q = pair_q[k];
                double c = pair_c[k];
                double hpj = h[P * p + j], hqj = h[P * q + j];
                h[P * p + j] = c * hpj - s * hqj;
                h[P * q + j] = s * hpj + c * hqj;
            }
        }
        __syncthreads();
    }
    // V max(Λ, 0) Vᵀ.
    for (int e = t; e < n * n; e += 32) {
        int r = e / n, c = e % n;
        double sum = 0.0;
        for (int k = 0; k < n; ++k) {
            double lambda = h[P * k + k];
            if (lambda > 0.0) sum = sum + w[P * r + k] * lambda * w[P * c + k];
        }
        entry(blocks, b, r, c) = sum;
    }
}

// out[i] += add[i] for i < count.
extern "C" __global__ void add_values(int count, const double* add, double* out) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= count) return;
    out[i] = out[i] + add[i];
}

// The Levenberg–Marquardt shift of a matrix whose values were copied in
// from its unshifted base: `values[positions[k]] += size · weights[k]`,
// each position (a diagonal entry) named once; formed as the CPU forms
// it (`size · weight` first, then added), so the shifted values are the
// CPU's bit for bit.
extern "C" __global__ void shift_diagonal(
    int count, const unsigned int* positions, const double* weights, double size, double* values
) {
    int k = blockIdx.x * blockDim.x + threadIdx.x;
    if (k >= count) return;
    double amount = size * weights[k];
    double* place = values + positions[k];
    *place = *place + amount;
}

// Adds `values[9 k + e]` to block `slots[k]` of `out`, for `count` blocks
// each named once (the host's terms' blocks inside the pattern).
extern "C" __global__ void add_blocks(int count, const unsigned int* slots, const double* values, double* out) {
    int id = blockIdx.x * blockDim.x + threadIdx.x;
    if (id >= 9 * count) return;
    int k = id / 9, e = id % 9;
    double* place = out + 9 * slots[k] + e;
    *place = *place + values[id];
}
