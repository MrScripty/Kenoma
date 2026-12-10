// Kernels of the eight-node brick element with mean dilatation, its
// assembly into a block sparse matrix, and the reduction of that matrix to
// the unknowns of tied nodes, in double precision.
//
// The element is `biomech::tissue::element::Brick` with the material of
// `biomech::tissue::material::isochoric_response`: a neo-Hookean ground
// substance in the isochoric invariant, an optional family of fibres whose
// law is a function of the isochoric fibre stretch alone, and a volume law
// of the brick's mean volume ratio. Every sum is formed in the order the
// CPU forms it (corners, then Gauss points), and the program is compiled
// without contraction into fused multiply-adds, so that most results agree
// with the CPU's bit for bit and the rest differ by the last digits of
// `pow`, `sqrt` and division.
//
// Layouts (b = brick, g = Gauss point, a = corner, i, j, k, l = axes):
//   nodes[8b + a]               node of corner a
//   grads[(8b + g) 24 + 3a + j] shape-function gradient of corner a at g
//   weights[8b + g]             reference volume of point g times its share
//   volume[b]                   the sum of the brick's weights, in order
//   shear[b], fibre[3b + i], fibred[b], fill[b]
//   x[3n + i]                   node positions
//   fibre_law[3(8b + g) + 0..3] energy, stress, stiffness of the fibre law
//                               at the point's isochoric fibre stretch
//   coefficients[2b + 0..2]     alpha, beta: the volume law adds
//                               alpha dθ dθᵀ + beta ∇²θ to the stiffness
//   blocks[(64b + 8a + c) 9 + i + 3k]  the brick's stiffness between
//                               corners a and c, row i and column k
//                               (column major, as nalgebra stores a 3 × 3)

#define TWO_THIRDS (2.0 / 3.0)

// nalgebra's 3 × 3 determinant, row-major storage m[3 r + c].
__device__ double det3(const double* m) {
    double minor_m12_m23 = m[4] * m[8] - m[7] * m[5];
    double minor_m11_m23 = m[3] * m[8] - m[6] * m[5];
    double minor_m11_m22 = m[3] * m[7] - m[6] * m[4];
    return m[0] * minor_m12_m23 - m[1] * minor_m11_m23 + m[2] * minor_m11_m22;
}

// nalgebra's 3 × 3 inverse, row-major; the determinant must not be zero.
__device__ void inverse3(const double* m, double* out) {
    double m11 = m[0], m12 = m[1], m13 = m[2];
    double m21 = m[3], m22 = m[4], m23 = m[5];
    double m31 = m[6], m32 = m[7], m33 = m[8];
    double minor_m12_m23 = m22 * m33 - m32 * m23;
    double minor_m11_m23 = m21 * m33 - m31 * m23;
    double minor_m11_m22 = m21 * m32 - m31 * m22;
    double d = m11 * minor_m12_m23 - m12 * minor_m11_m23 + m13 * minor_m11_m22;
    out[0] = minor_m12_m23 / d;
    out[1] = (m13 * m32 - m33 * m12) / d;
    out[2] = (m12 * m23 - m22 * m13) / d;
    out[3] = -minor_m11_m23 / d;
    out[4] = (m11 * m33 - m31 * m13) / d;
    out[5] = (m13 * m21 - m23 * m11) / d;
    out[6] = minor_m11_m22 / d;
    out[7] = (m12 * m31 - m32 * m11) / d;
    out[8] = (m11 * m22 - m21 * m12) / d;
}

// The deformation gradient at a Gauss point, row-major.
__device__ void deformation_gradient(const double* corners, const double* grads, double* f) {
    for (int e = 0; e < 9; ++e) f[e] = 0.0;
    for (int a = 0; a < 8; ++a) {
        for (int i = 0; i < 3; ++i) {
            for (int j = 0; j < 3; ++j) {
                f[3 * i + j] = f[3 * i + j] + corners[3 * a + i] * grads[3 * a + j];
            }
        }
    }
}

// The volume ratio and isochoric fibre stretch at every Gauss point
// (`count` points): the inputs the host's fibre laws and volume laws need.
// `bad[b]` is set to 1 when a point of brick b is inverted (J NaN or not
// positive), as `biomech::tissue::material::invertible` refuses it.
extern "C" __global__ void brick_points(
    int count,
    const unsigned int* nodes,
    const double* grads,
    const double* fibre,
    const int* fibred,
    const double* x,
    double* jacobian,
    double* stretch,
    int* bad
) {
    int p = blockIdx.x * blockDim.x + threadIdx.x;
    if (p >= count) return;
    int b = p / 8;
    double corners[24];
    for (int a = 0; a < 8; ++a) {
        unsigned int n = nodes[8 * b + a];
        corners[3 * a + 0] = x[3 * n + 0];
        corners[3 * a + 1] = x[3 * n + 1];
        corners[3 * a + 2] = x[3 * n + 2];
    }
    double f[9];
    deformation_gradient(corners, grads + 24 * p, f);
    double j = det3(f);
    jacobian[p] = j;
    double lambda = 1.0;
    if (!(j > 0.0)) {
        bad[b] = 1;
    } else if (fibred[b]) {
        double scale = pow(j, -TWO_THIRDS);
        double a0 = fibre[3 * b + 0], a1 = fibre[3 * b + 1], a2 = fibre[3 * b + 2];
        double fa0 = f[0] * a0 + f[1] * a1 + f[2] * a2;
        double fa1 = f[3] * a0 + f[4] * a1 + f[5] * a2;
        double fa2 = f[6] * a0 + f[7] * a1 + f[8] * a2;
        double value = fa0 * fa0 + fa1 * fa1 + fa2 * fa2;
        lambda = sqrt(scale * value);
    }
    stretch[p] = lambda;
}

// What a point of a brick shares with the threads that contract it.
struct Point {
    double h[9];       // F⁻ᵀ, row-major
    double g1[9];      // 2F
    double gp1[9];     // ∂Ī₁/∂F
    double g4[9];      // ∂I₄/∂F
    double gp4[9];     // ∂Ī₄/∂F
    double stress[9];  // P, row-major
    double a[3];       // fibre direction
    double scale;      // J^(-2/3)
    double phi1, phi4; // Ī₁, Ī₄
    double half_shear; // μ / 2
    double c1, c2;     // the fibre law's g' and g''
    double j;
    double energy;
    int fibred;
};

// Entry (m, n) = (3i + j, 3k + l) of A = ∂P/∂F at the point, formed as
// `isochoric_response` forms it.
__device__ double stiffness_entry(const Point& q, int m, int n) {
    int i = m / 3, j = m % 3, k = n / 3, l = n % 3;
    const double* h = q.h;
    double hess1 = (m == n ? 2.0 : 0.0) * q.scale;
    hess1 = hess1 + ((-2.0 / 3.0 * q.scale * h[3 * k + l] * q.g1[3 * i + j]
                      - 2.0 / 3.0 * q.gp1[3 * k + l] * h[3 * i + j])
                     + 2.0 / 3.0 * q.phi1 * h[3 * i + l] * h[3 * k + j]);
    double value = hess1 * q.half_shear;
    if (q.fibred) {
        double hess4 = (i == k ? 2.0 * q.a[j] * q.a[l] : 0.0) * q.scale;
        hess4 = hess4 + ((-2.0 / 3.0 * q.scale * h[3 * k + l] * q.g4[3 * i + j]
                          - 2.0 / 3.0 * q.gp4[3 * k + l] * h[3 * i + j])
                         + 2.0 / 3.0 * q.phi4 * h[3 * i + l] * h[3 * k + j]);
        value = value + (hess4 * q.c1 + q.gp4[3 * i + j] * q.gp4[3 * k + l] * q.c2);
    }
    return value;
}

// The point's response, by one thread, from its deformation gradient f
// (row-major) and the fibre law's response there.
__device__ void respond_at(
    Point& q, const double* f, double shear, const double* fibre, int fibred,
    const double* law
) {
    double j = det3(f);
    double inv[9];
    inverse3(f, inv);
    for (int r = 0; r < 3; ++r)
        for (int c = 0; c < 3; ++c) q.h[3 * r + c] = inv[3 * c + r];
    q.j = j;
    q.scale = pow(j, -TWO_THIRDS);
    q.half_shear = 0.5 * shear;
    // nalgebra's squared norm: column by column.
    double norm = 0.0;
    for (int c = 0; c < 3; ++c)
        norm = norm + ((f[c] * f[c] + f[3 + c] * f[3 + c]) + f[6 + c] * f[6 + c]);
    q.phi1 = q.scale * norm;
    for (int e = 0; e < 9; ++e) {
        q.g1[e] = f[e] * 2.0;
        q.gp1[e] = q.g1[e] * q.scale - q.h[e] * (TWO_THIRDS * q.phi1);
    }
    q.energy = 0.5 * shear * (q.phi1 - 3.0);
    for (int e = 0; e < 9; ++e) q.stress[e] = q.gp1[e] * (0.5 * shear);
    q.fibred = fibred;
    if (fibred) {
        q.a[0] = fibre[0];
        q.a[1] = fibre[1];
        q.a[2] = fibre[2];
        double fa[3];
        for (int r = 0; r < 3; ++r)
            fa[r] = f[3 * r + 0] * q.a[0] + f[3 * r + 1] * q.a[1] + f[3 * r + 2] * q.a[2];
        for (int r = 0; r < 3; ++r)
            for (int c = 0; c < 3; ++c) q.g4[3 * r + c] = fa[r] * q.a[c] * 2.0;
        double value = fa[0] * fa[0] + fa[1] * fa[1] + fa[2] * fa[2];
        q.phi4 = q.scale * value;
        for (int e = 0; e < 9; ++e)
            q.gp4[e] = q.g4[e] * q.scale - q.h[e] * (TWO_THIRDS * q.phi4);
        double lambda = sqrt(q.phi4);
        double w = law[0], s = law[1], k = law[2];
        q.c1 = s / (2.0 * lambda);
        q.c2 = (k * lambda - s) / (4.0 * (lambda * lambda * lambda));
        q.energy = q.energy + w;
        for (int e = 0; e < 9; ++e) q.stress[e] = q.stress[e] + q.gp4[e] * q.c1;
    } else {
        q.phi4 = 0.0;
        q.c1 = 0.0;
        q.c2 = 0.0;
    }
}

// One block of 64 threads per brick; thread t owns the 3 × 3 block between
// corners a = t / 8 and c = t % 8. Writes the brick's energy of shape
// change and fibres (`energy[b]`, before its fill weight), the derivative
// of that energy (`gradient[24 b ..]`, before the fill weight), the
// derivative of its mean volume ratio (`dilatation[24 b ..]`) and, when
// `with_stiffness`, its whole stiffness times its fill weight
// (`blocks`), the volume law's part `alpha dθ dθᵀ + beta ∇²θ` included.
extern "C" __global__ void brick_response(
    int bricks,
    int with_stiffness,
    const unsigned int* nodes,
    const double* grads,
    const double* weights,
    const double* volume,
    const double* shear,
    const double* fibre,
    const int* fibred,
    const double* fill,
    const double* x,
    const double* fibre_law,
    const double* coefficients,
    double* energy,
    double* gradient,
    double* dilatation,
    double* blocks
) {
    int b = blockIdx.x;
    if (b >= bricks) return;
    int t = threadIdx.x;
    int a = t / 8, c = t % 8;
    __shared__ double corners[24];
    __shared__ double g[8][24];
    __shared__ Point q;
    __shared__ double A[81];
    __shared__ double pushed[24];
    __shared__ double dtheta[24];
    if (t < 8) {
        unsigned int n = nodes[8 * b + t];
        corners[3 * t + 0] = x[3 * n + 0];
        corners[3 * t + 1] = x[3 * n + 1];
        corners[3 * t + 2] = x[3 * n + 2];
    }
    for (int e = t; e < 192; e += 64) g[e / 24][e % 24] = grads[192 * b + e];
    double V = volume[b];
    // Thread t < 8 accumulates corner t's forces and dθ; thread t its block.
    double force[3] = {0.0, 0.0, 0.0};
    double dth[3] = {0.0, 0.0, 0.0};
    double hess[9];
    double dhess[9];
    for (int e = 0; e < 9; ++e) {
        hess[e] = 0.0;
        dhess[e] = 0.0;
    }
    double point_energy = 0.0;
    __syncthreads();
    for (int gp = 0; gp < 8; ++gp) {
        double w = weights[8 * b + gp];
        if (t == 0) {
            double f[9];
            deformation_gradient(corners, g[gp], f);
            respond_at(q, f, shear[b], fibre + 3 * b, fibred[b], fibre_law + 3 * (8 * b + gp));
            point_energy = point_energy + w * q.energy;
        }
        __syncthreads();
        if (t < 8) {
            const double* ga = &g[gp][3 * t];
            for (int i = 0; i < 3; ++i) {
                pushed[3 * t + i] = q.h[3 * i + 0] * ga[0] + q.h[3 * i + 1] * ga[1]
                    + q.h[3 * i + 2] * ga[2];
                double p = q.stress[3 * i + 0] * ga[0] + q.stress[3 * i + 1] * ga[1]
                    + q.stress[3 * i + 2] * ga[2];
                force[i] = force[i] + w * p;
            }
            for (int i = 0; i < 3; ++i)
                dth[i] = dth[i] + w * (pushed[3 * t + i] * q.j) / V;
        }
        if (with_stiffness) {
            for (int e = t; e < 81; e += 64) A[e] = stiffness_entry(q, e / 9, e % 9);
        }
        __syncthreads();
        if (with_stiffness) {
            const double* ga = &g[gp][3 * a];
            const double* gc = &g[gp][3 * c];
            // contracted[i][col] = Σ_jj A[3i + jj][col] g_a[jj].
            double contracted[3][9];
            for (int i = 0; i < 3; ++i)
                for (int col = 0; col < 9; ++col)
                    contracted[i][col] = (A[9 * (3 * i + 0) + col] * ga[0]
                                          + A[9 * (3 * i + 1) + col] * ga[1])
                        + A[9 * (3 * i + 2) + col] * ga[2];
            for (int i = 0; i < 3; ++i) {
                for (int k = 0; k < 3; ++k) {
                    double s = (contracted[i][3 * k + 0] * gc[0]
                                + contracted[i][3 * k + 1] * gc[1])
                        + contracted[i][3 * k + 2] * gc[2];
                    double geometric = q.j
                        * (pushed[3 * a + i] * pushed[3 * c + k]
                           - pushed[3 * c + i] * pushed[3 * a + k]);
                    hess[i + 3 * k] = hess[i + 3 * k] + w * s;
                    dhess[i + 3 * k] = dhess[i + 3 * k] + w * geometric / V;
                }
            }
        }
        __syncthreads();
    }
    if (t < 8) {
        for (int i = 0; i < 3; ++i) {
            gradient[24 * b + 3 * t + i] = force[i];
            dilatation[24 * b + 3 * t + i] = dth[i];
            dtheta[3 * t + i] = dth[i];
        }
    }
    if (t == 0) energy[b] = point_energy;
    if (!with_stiffness) return;
    __syncthreads();
    double alpha = coefficients[2 * b + 0];
    double beta = coefficients[2 * b + 1];
    double weight = fill[b];
    double* out = blocks + 9 * (64 * b + 8 * a + c);
    for (int i = 0; i < 3; ++i) {
        for (int k = 0; k < 3; ++k) {
            double volume_part = dtheta[3 * a + i] * dtheta[3 * c + k] * alpha
                + dhess[i + 3 * k] * beta;
            out[i + 3 * k] = (hess[i + 3 * k] + volume_part) * weight;
        }
    }
}

// Entry (m, n) of A = ∂P/∂F as `stiffness_entry` forms it, in single
// precision from the point's double values (lane GPU7's measured option:
// the stiffness alone in 32 bits; the energy and forces stay in 64).
__device__ float stiffness_entry_single(const Point& q, int m, int n) {
    int i = m / 3, j = m % 3, k = n / 3, l = n % 3;
    float scale = (float)q.scale;
    float hkl = (float)q.h[3 * k + l], hij = (float)q.h[3 * i + j];
    float hil = (float)q.h[3 * i + l], hkj = (float)q.h[3 * k + j];
    float hess1 = (m == n ? 2.0f : 0.0f) * scale;
    hess1 = hess1 + ((-2.0f / 3.0f * scale * hkl * (float)q.g1[3 * i + j]
                      - 2.0f / 3.0f * (float)q.gp1[3 * k + l] * hij)
                     + 2.0f / 3.0f * (float)q.phi1 * hil * hkj);
    float value = hess1 * (float)q.half_shear;
    if (q.fibred) {
        float hess4 = (i == k ? 2.0f * (float)q.a[j] * (float)q.a[l] : 0.0f) * scale;
        hess4 = hess4 + ((-2.0f / 3.0f * scale * hkl * (float)q.g4[3 * i + j]
                          - 2.0f / 3.0f * (float)q.gp4[3 * k + l] * hij)
                         + 2.0f / 3.0f * (float)q.phi4 * hil * hkj);
        value = value + (hess4 * (float)q.c1
                         + (float)q.gp4[3 * i + j] * (float)q.gp4[3 * k + l] * (float)q.c2);
    }
    return value;
}

// Lane GPU7: `brick_response` with the same arithmetic shared between the
// brick's threads instead of repeated or made by one thread alone, so that
// every value is the one `brick_response` forms, bit for bit:
//
// - the eight Gauss points' responses (`respond_at`) by eight threads at
//   once, where `brick_response` makes them one after another in thread 0;
// - each point's 81 entries of ∂P/∂F for all eight points in one pass;
// - the contraction of ∂P/∂F with corner a's gradient, the same 27 sums
//   for the eight threads of row a, made once (`ag`) and read by the eight,
//   where `brick_response` makes them in each of the 64 threads.
//
// Each sum keeps its order (the points in turn, then the corners), so the
// energy, forces, volume derivative and blocks are `brick_response`'s.
// With `Real` float (`brick_response_single`) the stiffness's entries, its
// contraction and its sums over the points are made in 32 bits; the energy,
// the forces and the volume derivative are the same 64-bit values.
template <typename Real>
__device__ void brick_response_body(
    int bricks,
    int with_stiffness,
    const unsigned int* nodes,
    const double* grads,
    const double* weights,
    const double* volume,
    const double* shear,
    const double* fibre,
    const int* fibred,
    const double* fill,
    const double* x,
    const double* fibre_law,
    const double* coefficients,
    double* energy,
    double* gradient,
    double* dilatation,
    double* blocks
) {
    int b = blockIdx.x;
    if (b >= bricks) return;
    int t = threadIdx.x;
    int a = t / 8, c = t % 8;
    __shared__ double corners[24];
    __shared__ double g[8][24];
    __shared__ Point q[8];
    __shared__ double pushed[8][24];
    __shared__ Real A[8][81];
    __shared__ Real ag[2][8][27];
    __shared__ double dtheta[24];
    if (t < 8) {
        unsigned int n = nodes[8 * b + t];
        corners[3 * t + 0] = x[3 * n + 0];
        corners[3 * t + 1] = x[3 * n + 1];
        corners[3 * t + 2] = x[3 * n + 2];
    }
    for (int e = t; e < 192; e += 64) g[e / 24][e % 24] = grads[192 * b + e];
    __syncthreads();
    // Point t's response.
    if (t < 8) {
        double f[9];
        deformation_gradient(corners, g[t], f);
        respond_at(q[t], f, shear[b], fibre + 3 * b, fibred[b], fibre_law + 3 * (8 * b + t));
    }
    __syncthreads();
    double V = volume[b];
    // Corner t's forces and dθ over the points in turn; the brick's energy.
    if (t < 8) {
        double force[3] = {0.0, 0.0, 0.0};
        double dth[3] = {0.0, 0.0, 0.0};
        for (int gp = 0; gp < 8; ++gp) {
            double w = weights[8 * b + gp];
            const Point& p = q[gp];
            const double* ga = &g[gp][3 * t];
            for (int i = 0; i < 3; ++i) {
                pushed[gp][3 * t + i] = p.h[3 * i + 0] * ga[0] + p.h[3 * i + 1] * ga[1]
                    + p.h[3 * i + 2] * ga[2];
                double s = p.stress[3 * i + 0] * ga[0] + p.stress[3 * i + 1] * ga[1]
                    + p.stress[3 * i + 2] * ga[2];
                force[i] = force[i] + w * s;
            }
            for (int i = 0; i < 3; ++i)
                dth[i] = dth[i] + w * (pushed[gp][3 * t + i] * p.j) / V;
        }
        for (int i = 0; i < 3; ++i) {
            gradient[24 * b + 3 * t + i] = force[i];
            dilatation[24 * b + 3 * t + i] = dth[i];
            dtheta[3 * t + i] = dth[i];
        }
        if (t == 0) {
            double point_energy = 0.0;
            for (int gp = 0; gp < 8; ++gp)
                point_energy = point_energy + weights[8 * b + gp] * q[gp].energy;
            energy[b] = point_energy;
        }
    }
    if (!with_stiffness) return;
    for (int e = t; e < 648; e += 64) {
        int gp = e / 81, r = e % 81;
        if (sizeof(Real) == sizeof(double))
            A[gp][r] = (Real)stiffness_entry(q[gp], r / 9, r % 9);
        else
            A[gp][r] = (Real)stiffness_entry_single(q[gp], r / 9, r % 9);
    }
    Real hess[9];
    Real dhess[9];
    for (int e = 0; e < 9; ++e) {
        hess[e] = (Real)0.0;
        dhess[e] = (Real)0.0;
    }
    for (int gp = 0; gp < 8; ++gp) {
        __syncthreads();
        Real (*row)[27] = ag[gp & 1];
        const Real* Ap = A[gp];
        for (int e = t; e < 216; e += 64) {
            int corner = e / 27, r = e % 27, i = r / 9, col = r % 9;
            const double* gg = &g[gp][3 * corner];
            row[corner][r] = (Ap[9 * (3 * i + 0) + col] * (Real)gg[0]
                              + Ap[9 * (3 * i + 1) + col] * (Real)gg[1])
                + Ap[9 * (3 * i + 2) + col] * (Real)gg[2];
        }
        __syncthreads();
        Real w = (Real)weights[8 * b + gp];
        const double* gc = &g[gp][3 * c];
        Real j = (Real)q[gp].j;
        Real Vr = (Real)V;
        for (int i = 0; i < 3; ++i) {
            for (int k = 0; k < 3; ++k) {
                Real s = (row[a][9 * i + 3 * k + 0] * (Real)gc[0]
                          + row[a][9 * i + 3 * k + 1] * (Real)gc[1])
                    + row[a][9 * i + 3 * k + 2] * (Real)gc[2];
                Real geometric = j
                    * ((Real)pushed[gp][3 * a + i] * (Real)pushed[gp][3 * c + k]
                       - (Real)pushed[gp][3 * c + i] * (Real)pushed[gp][3 * a + k]);
                hess[i + 3 * k] = hess[i + 3 * k] + w * s;
                dhess[i + 3 * k] = dhess[i + 3 * k] + w * geometric / Vr;
            }
        }
    }
    double alpha = coefficients[2 * b + 0];
    double beta = coefficients[2 * b + 1];
    double weight = fill[b];
    double* out = blocks + 9 * (64 * b + 8 * a + c);
    for (int i = 0; i < 3; ++i) {
        for (int k = 0; k < 3; ++k) {
            double volume_part = dtheta[3 * a + i] * dtheta[3 * c + k] * alpha
                + (double)dhess[i + 3 * k] * beta;
            out[i + 3 * k] = ((double)hess[i + 3 * k] + volume_part) * weight;
        }
    }
}

extern "C" __global__ void brick_response_shared(
    int bricks, int with_stiffness, const unsigned int* nodes, const double* grads,
    const double* weights, const double* volume, const double* shear, const double* fibre,
    const int* fibred, const double* fill, const double* x, const double* fibre_law,
    const double* coefficients, double* energy, double* gradient, double* dilatation,
    double* blocks
) {
    brick_response_body<double>(bricks, with_stiffness, nodes, grads, weights, volume, shear,
                                fibre, fibred, fill, x, fibre_law, coefficients, energy,
                                gradient, dilatation, blocks);
}

extern "C" __global__ void brick_response_single(
    int bricks, int with_stiffness, const unsigned int* nodes, const double* grads,
    const double* weights, const double* volume, const double* shear, const double* fibre,
    const int* fibred, const double* fill, const double* x, const double* fibre_law,
    const double* coefficients, double* energy, double* gradient, double* dilatation,
    double* blocks
) {
    brick_response_body<float>(bricks, with_stiffness, nodes, grads, weights, volume, shear,
                               fibre, fibred, fill, x, fibre_law, coefficients, energy,
                               gradient, dilatation, blocks);
}

// Each block of a block sparse matrix as the sum of its parts:
// out[9 s + e] = Σ_{p in start[s] .. start[s + 1]} blocks[9 part[p] + e]
//              + Σ_{p in pair_start[s] ..} g[3 left[p] + e % 3]
//                  g[3 right[p] + e / 3] curvature[group[p]]  (has_pairs)
//              + extra[9 s + e]                              (has_extra)
// One thread per entry of a block.
extern "C" __global__ void assemble_blocks(
    int slots,
    const unsigned int* start,
    const unsigned int* part,
    const double* blocks,
    int has_pairs,
    const unsigned int* pair_start,
    const unsigned int* left,
    const unsigned int* right,
    const unsigned int* group,
    const double* curvature,
    const double* vectors,
    int has_extra,
    const double* extra,
    double* out
) {
    int id = blockIdx.x * blockDim.x + threadIdx.x;
    if (id >= 9 * slots) return;
    int s = id / 9, e = id % 9;
    double sum = 0.0;
    for (unsigned int p = start[s]; p < start[s + 1]; ++p) sum = sum + blocks[9 * part[p] + e];
    if (has_pairs) {
        int r = e % 3, col = e / 3;
        for (unsigned int p = pair_start[s]; p < pair_start[s + 1]; ++p) {
            sum = sum
                + vectors[3 * left[p] + r] * vectors[3 * right[p] + col] * curvature[group[p]];
        }
    }
    if (has_extra) sum = sum + extra[id];
    out[id] = sum;
}

// The reduction to the unknowns: out[9 s + e] = Σ_p weights[p] ·
// full[9 sources[p] + e] over p in start[s] .. start[s + 1], formed from
// zero in the order of the parts (`biomech::tissue::extension::Reduction`).
extern "C" __global__ void reduce_blocks(
    int slots,
    const unsigned int* start,
    const unsigned int* sources,
    const double* weights,
    const double* full,
    double* out
) {
    int id = blockIdx.x * blockDim.x + threadIdx.x;
    if (id >= 9 * slots) return;
    int s = id / 9, e = id % 9;
    double sum = 0.0;
    for (unsigned int p = start[s]; p < start[s + 1]; ++p)
        sum = sum + full[9 * sources[p] + e] * weights[p];
    out[id] = sum;
}
