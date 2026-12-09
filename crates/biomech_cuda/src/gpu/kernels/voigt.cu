// The Kelvin–Voigt viscosity of one time step on the bricks
// (`biomech::tissue::viscosity::Voigt`, `brick_response` there), lane GPU7.
// This file is compiled after `bricks.cu`, whose functions it uses.
//
// Per Gauss point, with the step's start shape xₙ and the current x:
//   Fₙ, Cₙ = FₙᵀFₙ, Jₙ = det Fₙ, A = sym(Cₙ⁻¹);
//   Z = ½ (FᵀF − Cₙ) + b/k,  c = η V Jₙ k,  Y = A Z;
//   energy c [tr(Y Y) − tr(Y)²/3];
//   S = sym(2c (Y A − A tr(Y)/3)), force of corner a: F S G_a;
//   stiffness: 2c [Σ Y_i ∘ Y_jᵀ − tr Y_i tr Y_j / 3] with
//   Y_(3b+k) = A sym(F_k ⊗ G_b) (F_k row k of F), and with the exact
//   curvature and the geometric part asked for, (G_aᵀ S G_b) I.
// The same operations as the CPU's, in 64 bits; nalgebra's own orders of
// its 3 × 3 products and sums are not repeated, so the results agree with
// the CPU's to rounding.
//
// Layouts, per brick b and point p = 8b + g:
//   viscosity[b]       η, in Pa·s (0: the brick is not damped)
//   voigt_volume[p]    the point's reference volume
//   voigt_rate[p]      k; voigt_shift[9p + 3i + j] (b/k), row-major
//   start[3n + i]      the step's start positions

struct ViscousPoint {
    double f[9];   // F, row-major
    double a[9];   // A
    double s[9];   // S
    double c;      // η V Jₙ k
};

// m = l r, row-major 3 × 3.
__device__ void product3(const double* l, const double* r, double* m) {
    for (int i = 0; i < 3; ++i)
        for (int j = 0; j < 3; ++j)
            m[3 * i + j] = (l[3 * i] * r[j] + l[3 * i + 1] * r[3 + j]) + l[3 * i + 2] * r[6 + j];
}

// One block of 64 threads per brick, thread t owning corners (t / 8, t % 8)
// as in `brick_response`. Writes each brick's viscous energy and forces and
// adds its stiffness to the brick's blocks (after the bricks' own and the
// Prony laws', on the same stream). `bad[b]` (zeroed before the launch) is
// set to 1 when a point's Jₙ is not positive: the CPU reports the brick
// inverted, and the host then evaluates the term there for its error.
extern "C" __global__ void voigt_response(
    int bricks,
    int with_stiffness,
    int geometric,
    const unsigned int* nodes,
    const double* grads,
    const double* x,
    const double* start,
    const double* viscosity,
    const double* voigt_volume,
    const double* voigt_rate,
    const double* voigt_shift,
    double* energy,
    double* gradient,
    double* blocks,
    double* bad
) {
    int b = blockIdx.x;
    if (b >= bricks) return;
    int t = threadIdx.x;
    int a = t / 8, c = t % 8;
    double eta = viscosity[b];
    if (eta == 0.0) {
        if (t < 24) gradient[24 * b + t] = 0.0;
        if (t == 0) energy[b] = 0.0;
        return;
    }
    __shared__ double corners[24];
    __shared__ double before[24];
    __shared__ double g[8][24];
    __shared__ ViscousPoint q[8];
    __shared__ double point_energy[8];
    __shared__ double ys[24][9];
    __shared__ double traces[24];
    __shared__ int inverted;
    if (t == 0) inverted = 0;
    if (t < 8) {
        unsigned int n = nodes[8 * b + t];
        for (int i = 0; i < 3; ++i) {
            corners[3 * t + i] = x[3 * n + i];
            before[3 * t + i] = start[3 * n + i];
        }
    }
    for (int e = t; e < 192; e += 64) g[e / 24][e % 24] = grads[192 * b + e];
    __syncthreads();
    // Point t's lagged metric, stress and energy.
    if (t < 8) {
        int p = 8 * b + t;
        ViscousPoint& v = q[t];
        double f0[9];
        deformation_gradient(before, g[t], f0);
        deformation_gradient(corners, g[t], v.f);
        double c0[9];
        for (int i = 0; i < 3; ++i)
            for (int j = 0; j < 3; ++j)
                c0[3 * i + j] = (f0[i] * f0[j] + f0[3 + i] * f0[3 + j]) + f0[6 + i] * f0[6 + j];
        double j0 = det3(f0);
        if (!(isfinite(j0) && j0 > 0.0)) {
            atomicExch(&inverted, 1);
            bad[b] = 1.0;
            point_energy[t] = 0.0;
        } else {
            double inv[9];
            inverse3(c0, inv);
            for (int i = 0; i < 3; ++i)
                for (int j = 0; j < 3; ++j) v.a[3 * i + j] = (inv[3 * i + j] + inv[3 * j + i]) * 0.5;
            const double* shift = voigt_shift + 9 * p;
            double z[9];
            for (int i = 0; i < 3; ++i)
                for (int j = 0; j < 3; ++j) {
                    double cij = (v.f[i] * v.f[j] + v.f[3 + i] * v.f[3 + j]) + v.f[6 + i] * v.f[6 + j];
                    z[3 * i + j] = (cij - c0[3 * i + j]) * 0.5 + shift[3 * i + j];
                }
            v.c = eta * voigt_volume[p] * j0 * voigt_rate[p];
            double y[9], yy[9], ya[9];
            product3(v.a, z, y);
            product3(y, y, yy);
            product3(y, v.a, ya);
            double trace = (y[0] + y[4]) + y[8];
            double trace_yy = (yy[0] + yy[4]) + yy[8];
            point_energy[t] = v.c * (trace_yy - trace * trace / 3.0);
            double s[9];
            for (int e = 0; e < 9; ++e) s[e] = (ya[e] - v.a[e] * (trace / 3.0)) * (2.0 * v.c);
            for (int i = 0; i < 3; ++i)
                for (int j = 0; j < 3; ++j) v.s[3 * i + j] = (s[3 * i + j] + s[3 * j + i]) * 0.5;
        }
    }
    __syncthreads();
    if (inverted) {
        if (t < 24) gradient[24 * b + t] = 0.0;
        if (t == 0) energy[b] = 0.0;
        return;
    }
    // Corner t's force over the points in turn; the brick's energy.
    if (t < 8) {
        double force[3] = {0.0, 0.0, 0.0};
        for (int gp = 0; gp < 8; ++gp) {
            const ViscousPoint& v = q[gp];
            double fs[9];
            product3(v.f, v.s, fs);
            const double* ga = &g[gp][3 * t];
            for (int i = 0; i < 3; ++i)
                force[i] = force[i] + ((fs[3 * i] * ga[0] + fs[3 * i + 1] * ga[1]) + fs[3 * i + 2] * ga[2]);
        }
        for (int i = 0; i < 3; ++i) gradient[24 * b + 3 * t + i] = force[i];
        if (t == 0) {
            double total = 0.0;
            for (int gp = 0; gp < 8; ++gp) total = total + point_energy[gp];
            energy[b] = total;
        }
    }
    if (!with_stiffness) return;
    double hess[9];
    for (int e = 0; e < 9; ++e) hess[e] = 0.0;
    for (int gp = 0; gp < 8; ++gp) {
        const ViscousPoint& v = q[gp];
        if (t < 24) {
            int corner = t / 3, k = t % 3;
            const double* grad = &g[gp][3 * corner];
            double w[9];
            for (int i = 0; i < 3; ++i)
                for (int j = 0; j < 3; ++j)
                    w[3 * i + j] = (v.f[3 * k + i] * grad[j] + v.f[3 * k + j] * grad[i]) * 0.5;
            product3(v.a, w, ys[t]);
            traces[t] = (ys[t][0] + ys[t][4]) + ys[t][8];
        }
        __syncthreads();
        for (int i = 0; i < 3; ++i) {
            for (int k = 0; k < 3; ++k) {
                int row = 3 * a + i, column = 3 * c + k;
                int low = row < column ? row : column, high = row < column ? column : row;
                double product = 0.0;
                for (int r = 0; r < 3; ++r)
                    for (int s2 = 0; s2 < 3; ++s2)
                        product = product + ys[low][3 * r + s2] * ys[high][3 * s2 + r];
                double value = 2.0 * v.c * (product - traces[low] * traces[high] / 3.0);
                hess[i + 3 * k] = hess[i + 3 * k] + value;
            }
        }
        if (geometric) {
            const double* ga = &g[gp][3 * a];
            const double* gc = &g[gp][3 * c];
            double value = 0.0;
            for (int i = 0; i < 3; ++i) {
                double sa = (v.s[3 * i] * ga[0] + v.s[3 * i + 1] * ga[1]) + v.s[3 * i + 2] * ga[2];
                value = value + sa * gc[i];
            }
            for (int i = 0; i < 3; ++i) hess[i + 3 * i] = hess[i + 3 * i] + value;
        }
        __syncthreads();
    }
    double* out = blocks + 9 * (64 * b + 8 * a + c);
    for (int e = 0; e < 9; ++e) out[e] = out[e] + hess[e];
}
