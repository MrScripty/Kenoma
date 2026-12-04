// The contact terms on the device (lane GPU4, `gpu/contact.rs`): a body's
// surface points against a rigid obstacle's signed distance
// (`biomech::tissue::contact`, read through the smooth interpolant, with
// the augmented Lagrangian's pressures), and a body's points held against
// the planes of another body's triangles (`biomech::tissue::mesh_contact`).
//
// Every expression repeats the Rust's, operation for operation and in its
// order (nalgebra's products of 3 × 3 matrices and vectors are sums over
// the columns, first to last; a dot product is `(a0 b0 + a1 b1) + a2 b2`),
// and the kernels are compiled without fused multiply-adds, so that each
// term's energy, forces and stiffness are the CPU's bit for bit
// (`tests/contact.rs`). `round` rounds half away from zero, as Rust's.

// y = M v, M column major: y_i = ((M_i0 v0 + M_i1 v1) + M_i2 v2).
__device__ void gpu4_mat_vec(const double* m, const double* v, double* y) {
    for (int i = 0; i < 3; ++i) {
        double s = m[i] * v[0];
        s = m[i + 3] * v[1] + s;
        s = m[i + 6] * v[2] + s;
        y[i] = s;
    }
}

// y = Mᵀ v, M column major.
__device__ void gpu4_mat_t_vec(const double* m, const double* v, double* y) {
    for (int i = 0; i < 3; ++i) {
        double s = m[3 * i] * v[0];
        s = m[3 * i + 1] * v[1] + s;
        s = m[3 * i + 2] * v[2] + s;
        y[i] = s;
    }
}

// C = A B, all column major: each column of C is A times that column of B.
__device__ void gpu4_mat_mat(const double* a, const double* b, double* c) {
    for (int j = 0; j < 3; ++j) {
        gpu4_mat_vec(a, b + 3 * j, c + 3 * j);
    }
}

// The smooth interpolant (`smooth_interpolant`): value, gradient and
// second derivative (column major) at `p`, grid frame; 0 outside.
__device__ int gpu4_smooth(
    const double* values, unsigned long long first, const unsigned int* dims,
    const double* origin, double h, const double* p,
    double* value, double* gradient, double* hessian
) {
    int middle[3];
    double weights[3][3], slopes[3][3];
    double hh = h * h;
    double curvatures[3] = {1.0 / hh, -2.0 / hh, 1.0 / hh};
    for (int axis = 0; axis < 3; ++axis) {
        if (dims[axis] < 1) return 0;
        unsigned int last = dims[axis] - 1;
        double along = (p[axis] - origin[axis]) / h;
        if (!(along >= 0.5 && along <= (double)last - 0.5)) return 0;
        if (last < 1) return 0;
        long long nearest = (long long)round(along);
        long long high = (long long)last - 1;
        if (nearest < 1) nearest = 1;
        if (nearest > high) nearest = high;
        double t = along - (double)nearest;
        middle[axis] = (int)nearest;
        weights[axis][0] = 0.5 * (0.5 - t) * (0.5 - t);
        weights[axis][1] = 0.75 - t * t;
        weights[axis][2] = 0.5 * (0.5 + t) * (0.5 + t);
        slopes[axis][0] = -(0.5 - t) / h;
        slopes[axis][1] = -2.0 * t / h;
        slopes[axis][2] = (0.5 + t) / h;
    }
    double v = 0.0;
    double g[3] = {0.0, 0.0, 0.0};
    double m[9] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
    unsigned long long nx = dims[0], ny = dims[1];
    for (int c = 0; c < 3; ++c) {
        for (int b = 0; b < 3; ++b) {
            for (int a = 0; a < 3; ++a) {
                unsigned long long i = (unsigned long long)(middle[0] + a - 1);
                unsigned long long j = (unsigned long long)(middle[1] + b - 1);
                unsigned long long k = (unsigned long long)(middle[2] + c - 1);
                double node = values[first + i + nx * (j + ny * k)];
                double wx = weights[0][a], wy = weights[1][b], wz = weights[2][c];
                double sx = slopes[0][a], sy = slopes[1][b], sz = slopes[2][c];
                v = v + wx * wy * wz * node;
                g[0] = g[0] + sx * wy * wz * node;
                g[1] = g[1] + wx * sy * wz * node;
                g[2] = g[2] + wx * wy * sz * node;
                m[0] = m[0] + curvatures[a] * wy * wz * node;
                m[4] = m[4] + wx * curvatures[b] * wz * node;
                m[8] = m[8] + wx * wy * curvatures[c] * node;
                double xy = sx * sy * wz, xz = sx * wy * sz, yz = wx * sy * sz;
                m[3] = m[3] + xy * node;
                m[1] = m[1] + xy * node;
                m[6] = m[6] + xz * node;
                m[2] = m[2] + xz * node;
                m[7] = m[7] + yz * node;
                m[5] = m[5] + yz * node;
            }
        }
    }
    *value = v;
    for (int i = 0; i < 3; ++i) gradient[i] = g[i];
    for (int i = 0; i < 9; ++i) hessian[i] = m[i];
    return 1;
}

// One surface point of one obstacle term (`ObstacleContact::accumulate_as`
// with the smooth distance): `kind[i]` 0 outside the grid (`energy[i]` is
// what the term's energy loses there), 1 inside (`energy[i]` is what it
// gains); `active[i]` whether it presses; `pull` its force before the
// corner weights, `core` its block before them (the Gauss–Newton part, less
// the distance's curvature times its pressure when `exact`); `near[i]`
// whether it would press were its gap `margin` smaller (lane GPU5: the
// candidates a covering pattern is made for).
extern "C" __global__ void obstacle_items(
    int count, int exact, double margin,
    const unsigned int* item_term, const unsigned int* item_point,
    const double* multipliers,
    const unsigned int* point_nodes, const double* point_weights, const double* point_areas,
    const double* term_real, const unsigned int* term_grid,
    const double* grid_real, const unsigned int* grid_dims,
    const unsigned long long* grid_first, const double* grid_values,
    const double* x,
    int* kind, unsigned char* active, double* energy, double* pull, double* core,
    unsigned char* near
) {
    int item = blockIdx.x * blockDim.x + threadIdx.x;
    if (item >= count) return;
    near[item] = 0;
    unsigned int term = item_term[item], point = item_point[item];
    const double* real = term_real + 14 * term;  // rotation (9), translation (3), k, offset
    double position[3] = {0.0, 0.0, 0.0};
    for (int n = 0; n < 8; ++n) {
        unsigned int node = point_nodes[8 * point + n];
        double w = point_weights[8 * point + n];
        for (int i = 0; i < 3; ++i) position[i] = position[i] + x[3 * node + i] * w;
    }
    double offset_from[3];
    for (int i = 0; i < 3; ++i) offset_from[i] = position[i] - real[9 + i];
    double local[3];
    gpu4_mat_t_vec(real, offset_from, local);
    unsigned int grid = term_grid[term];
    double value, slope[3], curve[9];
    double k = real[12];
    double area = point_areas[point];
    double m = multipliers[item];
    active[item] = 0;
    for (int e = 0; e < 3; ++e) pull[3 * item + e] = 0.0;
    for (int e = 0; e < 9; ++e) core[9 * item + e] = 0.0;
    if (!gpu4_smooth(grid_values, grid_first[grid], grid_dims + 3 * grid, grid_real + 4 * grid,
                     grid_real[4 * grid + 3], local, &value, slope, curve)) {
        kind[item] = 0;
        energy[item] = 0.5 * area * m * m / k;
        return;
    }
    double normal[3];
    gpu4_mat_vec(real, slope, normal);
    // R H Rᵀ: (R H) first, then times Rᵀ.
    double rh[9], rt[9], bend[9];
    gpu4_mat_mat(real, curve, rh);
    for (int i = 0; i < 3; ++i)
        for (int j = 0; j < 3; ++j) rt[i + 3 * j] = real[j + 3 * i];
    gpu4_mat_mat(rh, rt, bend);
    double gap = value + real[13];
    double pressure = m - k * gap;
    near[item] = m - k * (gap - margin) > 0.0 ? 1 : 0;
    pressure = pressure > 0.0 ? pressure : 0.0;
    kind[item] = 1;
    energy[item] = 0.5 * area * (pressure * pressure - m * m) / k;
    if (!(pressure > 0.0)) return;
    active[item] = 1;
    double scale = -pressure * area;
    for (int i = 0; i < 3; ++i) pull[3 * item + i] = normal[i] * scale;
    double stiff = k * area;
    double held = pressure * area;
    for (int j = 0; j < 3; ++j) {
        for (int i = 0; i < 3; ++i) {
            double b = normal[i] * normal[j] * stiff;
            if (exact) b = b - bend[i + 3 * j] * held;
            core[9 * item + i + 3 * j] = b;
        }
    }
}

// Each obstacle term's energy: its points' parts added in their order
// from zero, as `accumulate_as` adds them.
extern "C" __global__ void obstacle_energies(
    int terms, const unsigned int* term_first, const int* kind, const double* energy,
    double* out
) {
    int term = blockIdx.x * blockDim.x + threadIdx.x;
    if (term >= terms) return;
    double sum = 0.0;
    for (unsigned int i = term_first[term]; i < term_first[term + 1]; ++i) {
        if (kind[i]) sum = sum + energy[i];
        else sum = sum - energy[i];
    }
    out[term] = sum;
}

// One held plane (`MeshContact::readings` with held planes, then `hit`):
// its point's gap beyond the offset against the plane, its pressure, and
// what it adds to the term's energy when it presses; `near[i]` whether it
// would press were its gap `margin` smaller (lane GPU5).
extern "C" __global__ void plane_items(
    int count, double margin,
    const unsigned int* plane_term, const unsigned int* plane_point,
    const unsigned int* plane_triangle, const double* plane_real,
    const double* multipliers, const double* term_real,
    const unsigned int* sample_start, const unsigned int* sample_nodes,
    const double* sample_weights,
    const unsigned int* vertex_nodes, const double* vertex_weights,
    const unsigned int* triangles,
    const double* x,
    unsigned char* active, double* energy, double* pressure_out, unsigned char* near
) {
    int item = blockIdx.x * blockDim.x + threadIdx.x;
    if (item >= count) return;
    const double* real = plane_real + 7 * item;  // weights (3), normal (3), area
    const double* term = term_real + 3 * plane_term[item];  // k, offset, energy start
    unsigned int point = plane_point[item];
    double at[3] = {0.0, 0.0, 0.0};
    for (unsigned int p = sample_start[point]; p < sample_start[point + 1]; ++p) {
        unsigned int node = sample_nodes[p];
        double w = sample_weights[p];
        for (int i = 0; i < 3; ++i) at[i] = at[i] + x[3 * node + i] * w;
    }
    double on[3] = {0.0, 0.0, 0.0};
    unsigned int triangle = plane_triangle[item];
    for (int c = 0; c < 3; ++c) {
        unsigned int vertex = triangles[3 * triangle + c];
        double corner[3] = {0.0, 0.0, 0.0};
        for (int n = 0; n < 8; ++n) {
            unsigned int node = vertex_nodes[8 * vertex + n];
            double w = vertex_weights[8 * vertex + n];
            for (int i = 0; i < 3; ++i) corner[i] = corner[i] + x[3 * node + i] * w;
        }
        double share = real[c];
        for (int i = 0; i < 3; ++i) on[i] = on[i] + corner[i] * share;
    }
    double d0 = at[0] - on[0], d1 = at[1] - on[1], d2 = at[2] - on[2];
    double gap = real[3] * d0 + real[4] * d1 + real[5] * d2;
    gap = gap + term[1];
    double k = term[0];
    double pressure = multipliers[item] - k * gap;
    near[item] = multipliers[item] - k * (gap - margin) > 0.0 ? 1 : 0;
    pressure = pressure > 0.0 ? pressure : 0.0;
    pressure_out[item] = pressure;
    if (pressure <= 0.0) {
        active[item] = 0;
        energy[item] = 0.0;
        return;
    }
    active[item] = 1;
    double area = real[6];
    energy[item] = 0.5 * area * pressure * pressure / k;
}

// Each mesh term's energy: its pressures' constant (from the host, as the
// term sums it), then each pressing plane's part in the order of the
// planes.
extern "C" __global__ void plane_energies(
    int terms, const unsigned int* term_first, const double* term_real,
    const unsigned char* active, const double* energy, double* out
) {
    int term = blockIdx.x * blockDim.x + threadIdx.x;
    if (term >= terms) return;
    double sum = term_real[3 * term + 2];
    for (unsigned int i = term_first[term]; i < term_first[term + 1]; ++i) {
        if (active[i]) sum = sum + energy[i];
    }
    out[term] = sum;
}

// The force on each listed node from the pressing items that reach it, in
// the order of the items from zero: `+= pull · w` for an obstacle's point,
// `-= slope · (p A)` for a plane (`accumulate`'s own additions). Item `j`
// of the plan is `items[j]`: an obstacle item below `obstacle_count`, else
// plane `items[j] − obstacle_count`; its nodes' coefficients are
// `coef[3 (start[j] + s) ..]` (a weight in the first for an obstacle).
extern "C" __global__ void contact_forces(
    int rows, const unsigned int* row_start, const unsigned int* entry_item,
    const unsigned int* entry_slot,
    const unsigned int* items, unsigned int obstacle_count,
    const unsigned int* start, const double* coef,
    const double* pull, const double* pressure, const double* plane_real,
    double* out
) {
    int row = blockIdx.x * blockDim.x + threadIdx.x;
    if (row >= rows) return;
    double g[3] = {0.0, 0.0, 0.0};
    for (unsigned int e = row_start[row]; e < row_start[row + 1]; ++e) {
        unsigned int j = entry_item[e];
        unsigned int item = items[j];
        const double* c = coef + 3 * (start[j] + entry_slot[e]);
        if (item < obstacle_count) {
            double w = c[0];
            for (int i = 0; i < 3; ++i) g[i] = g[i] + pull[3 * item + i] * w;
        } else {
            unsigned int plane = item - obstacle_count;
            double held = pressure[plane] * plane_real[7 * plane + 6];
            for (int i = 0; i < 3; ++i) g[i] = g[i] - c[i] * held;
        }
    }
    for (int i = 0; i < 3; ++i) out[3 * row + i] = g[i];
}

// The block a plan's item `j` gives between its nodes `a` and `b` (slots of
// its reduced list): `s_a s_bᵀ (k A)` for a plane, `core (u_a u_b)` for an
// obstacle's point. Added to `block`.
__device__ void gpu4_add_part(
    unsigned int j, unsigned int a, unsigned int b,
    const unsigned int* items, unsigned int obstacle_count,
    const unsigned int* start, const double* coef,
    const double* core, const unsigned int* plane_term, const double* term_real,
    const double* plane_real, double* block
) {
    unsigned int item = items[j];
    const double* ca = coef + 3 * (start[j] + a);
    const double* cb = coef + 3 * (start[j] + b);
    if (item < obstacle_count) {
        double w = ca[0] * cb[0];
        for (int e = 0; e < 9; ++e) block[e] = block[e] + core[9 * item + e] * w;
    } else {
        unsigned int plane = item - obstacle_count;
        double scale = term_real[3 * plane_term[plane]] * plane_real[7 * plane + 6];
        for (int jj = 0; jj < 3; ++jj)
            for (int ii = 0; ii < 3; ++ii)
                block[ii + 3 * jj] = block[ii + 3 * jj] + ca[ii] * cb[jj] * scale;
    }
}

// One block of the reduced matrix from the pressing items: block `k` of
// the host's list of each block row's columns (`columns`, increasing
// within a row, rows from `column_start`), summed from zero over the row's
// items in their order (its entries), each item's part found by bisection
// in its increasing node list, and written at `out[9 k ..]` (column
// major). One thread per block.
extern "C" __global__ void contact_blocks(
    int total, int rows,
    const unsigned int* row_start,
    const unsigned int* entry_item, const unsigned int* entry_slot,
    const unsigned int* items, unsigned int obstacle_count,
    const unsigned int* start, const unsigned int* nodes, const double* coef,
    const double* core, const unsigned int* plane_term, const double* term_real,
    const double* plane_real,
    const unsigned int* column_start, const unsigned int* columns,
    double* out
) {
    int k = blockIdx.x * blockDim.x + threadIdx.x;
    if (k >= total) return;
    // The row: the last whose first column is at or before `k`.
    int low = 0, high = rows;
    while (high - low > 1) {
        int mid = low + (high - low) / 2;
        if (column_start[mid] <= (unsigned int)k) low = mid;
        else high = mid;
    }
    int row = low;
    unsigned int column = columns[k];
    double block[9] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
    for (unsigned int e = row_start[row]; e < row_start[row + 1]; ++e) {
        unsigned int j = entry_item[e];
        unsigned int first = start[j], last = start[j + 1];
        unsigned int a = first, b = last;
        while (a < b) {
            unsigned int mid = a + (b - a) / 2;
            if (nodes[mid] < column) a = mid + 1;
            else b = mid;
        }
        if (a < last && nodes[a] == column) {
            gpu4_add_part(j, entry_slot[e], a - first, items, obstacle_count,
                          start, coef, core, plane_term, term_real, plane_real, block);
        }
    }
    for (int i = 0; i < 9; ++i) out[9 * k + i] = block[i];
}

// `out[9 slots[k] + e] += values[9 k + e]` for the blocks whose slot is not
// all ones (the contact blocks in the pattern, added after the host's
// parts); each slot named once.
extern "C" __global__ void add_slotted_blocks(
    int count, const unsigned int* slots, const double* values, double* out
) {
    int id = blockIdx.x * blockDim.x + threadIdx.x;
    if (id >= 9 * count) return;
    int k = id / 9, e = id % 9;
    unsigned int slot = slots[k];
    if (slot == 0xFFFFFFFFu) return;
    double* place = out + 9 * slot + e;
    *place = *place + values[id];
}

// The saturating shear law (`SaturatingShear::at`) at slip `s`: energy per
// area, curvature and slope over slip. `tanh`, `exp` and `log1p` are the
// device's, which may differ from the host's in the last digit.
__device__ void gpu4_saturating(double slip, double stiffness, double limit,
                                double* energy, double* curvature, double* slope_over_slip) {
    double z = stiffness * slip / limit;
    double t = tanh(z);
    double log_cosh;
    if (fabs(z) < 1e-3) {
        double square = z * z;
        log_cosh = square * (0.5 - square / 12.0);
    } else {
        log_cosh = fabs(z) + log1p(exp(-2.0 * fabs(z))) - 0.6931471805599453;
    }
    if (fabs(z) < 1e-4) {
        *slope_over_slip = stiffness * (1.0 - z * z / 3.0);
    } else {
        *slope_over_slip = limit * t / slip;
    }
    *energy = limit * limit / stiffness * log_cosh;
    *curvature = stiffness * (1.0 - t * t);
}

// The place `weights` on triangle `triangle` of the carried meshes
// (`InterfacePatch::position`): each corner `Σ x w` over its 8 nodes, the
// corners added from zero with their shares.
__device__ void gpu6_place(unsigned int triangle, const double* weights,
                           const unsigned int* vertex_nodes, const double* vertex_weights,
                           const unsigned int* triangles, const double* x, double* out) {
    for (int i = 0; i < 3; ++i) out[i] = 0.0;
    for (int c = 0; c < 3; ++c) {
        unsigned int vertex = triangles[3 * triangle + c];
        double corner[3] = {0.0, 0.0, 0.0};
        for (int n = 0; n < 8; ++n) {
            unsigned int node = vertex_nodes[8 * vertex + n];
            double w = vertex_weights[8 * vertex + n];
            for (int i = 0; i < 3; ++i) corner[i] = corner[i] + x[3 * node + i] * w;
        }
        double share = weights[c];
        for (int i = 0; i < 3; ++i) out[i] = out[i] + corner[i] * share;
    }
}

// The saturating shear's block before the area (`accumulate`): `φ′/s I`
// and, at a slip, `(φ″ − φ′/s) u uᵀ`.
__device__ void gpu6_shear_block(const double* offset, double slip, double curvature,
                                 double slope_over_slip, double* block) {
    for (int j = 0; j < 3; ++j)
        for (int i = 0; i < 3; ++i)
            block[i + 3 * j] = (i == j ? 1.0 : 0.0) * slope_over_slip;
    if (slip > 0.0) {
        double unit[3];
        for (int i = 0; i < 3; ++i) unit[i] = offset[i] / slip;
        double bend = curvature - slope_over_slip;
        for (int j = 0; j < 3; ++j)
            for (int i = 0; i < 3; ++i)
                block[i + 3 * j] = block[i + 3 * j] + unit[i] * unit[j] * bend;
    }
}

// One item of a tether term (`SharedInterface::respond` and `accumulate`):
// its energy, its slope (written as the pull of point-like item
// `first + i`), its block before the node shares (as that item's core) and
// whether it pulls. Its law (its fifteenth number, `AnchorLaw`):
// - 0, the saturating shear of the offset from the anchor less the rest
//   offset (lane GPU4); the block is the law's exact second derivative
//   whatever the curvature asked (`exact` unused: every block here is
//   positive semi-definite);
// - 1, the bond, `½ k A |r|²` of the same offset, block `k A I` (GPU6);
// - 2, the held frictionless contact: the gap `g` along the held normal
//   from the held point, `½ k A min(0, g − g₀)²`, slope `n k A (g − g₀)`
//   and block `n nᵀ k A` while `g < g₀`, otherwise idle (GPU6);
// - 3, a frictionless sliding point's tied normal, `½ k A (g − g₀)²`, slope
//   and block as 2, always pulling; 4, the same without its energy (the
//   next item, 5, carries it);
// - 5, a sliding point's shear through its anchor: the point's energy
//   `½ k A (g − g₀)² + A φ(|r|)`, the slope `(n k A (g − g₀) + r A φ′/s)
//   − n k A (g − g₀)` as the CPU forms it, and the shear's block.
// Each repeats the Rust's operations in their order.
extern "C" __global__ void tether_items(
    int count, unsigned int first, int exact,
    const unsigned int* tether_term, const unsigned int* tether_point,
    const unsigned int* tether_triangle, const double* tether_real,
    const double* term_real,
    const unsigned int* sample_start, const unsigned int* sample_nodes,
    const double* sample_weights,
    const unsigned int* vertex_nodes, const double* vertex_weights,
    const unsigned int* triangles,
    const double* x,
    double* energy, unsigned char* active, double* pull, double* core
) {
    int item = blockIdx.x * blockDim.x + threadIdx.x;
    if (item >= count) return;
    (void)exact;
    // weights (3), rest offset (3), area, normal (3), rest gap, held
    // weights (3), law
    const double* real = tether_real + 15 * item;
    // stiffness, limit, penalty
    const double* term = term_real + 3 * tether_term[item];
    unsigned int point = tether_point[item];
    double at[3] = {0.0, 0.0, 0.0};
    for (unsigned int p = sample_start[point]; p < sample_start[point + 1]; ++p) {
        unsigned int node = sample_nodes[p];
        double w = sample_weights[p];
        for (int i = 0; i < 3; ++i) at[i] = at[i] + x[3 * node + i] * w;
    }
    double area = real[6];
    double law = real[14];
    double k = term[2];
    unsigned int place = first + (unsigned int)item;
    const double* normal = real + 7;
    // The held gap, for the laws that read one.
    double stretch = 0.0;
    if (law >= 2.0) {
        double closest[3];
        gpu6_place(tether_triangle[2 * item + 1], real + 11, vertex_nodes, vertex_weights,
                   triangles, x, closest);
        double d[3];
        for (int i = 0; i < 3; ++i) d[i] = at[i] - closest[i];
        double gap = (normal[0] * d[0] + normal[1] * d[1]) + normal[2] * d[2];
        stretch = gap - real[10];
    }
    if (law >= 2.0 && law <= 4.0) {
        double pressed = stretch;
        active[item] = 1;
        if (law == 2.0) {
            pressed = stretch < 0.0 ? stretch : 0.0;
            active[item] = stretch < 0.0 ? 1 : 0;
        }
        energy[item] = law == 4.0 ? 0.0 : 0.5 * k * area * pressed * pressed;
        double scale = k * area * pressed;
        for (int i = 0; i < 3; ++i) pull[3 * place + i] = normal[i] * scale;
        double ka = k * area;
        for (int j = 0; j < 3; ++j)
            for (int i = 0; i < 3; ++i)
                core[9 * place + i + 3 * j] = (normal[i] * normal[j]) * ka;
        return;
    }
    double anchor[3];
    gpu6_place(tether_triangle[2 * item], real, vertex_nodes, vertex_weights, triangles, x,
               anchor);
    double offset[3];
    for (int i = 0; i < 3; ++i) offset[i] = at[i] - anchor[i] - real[3 + i];
    active[item] = 1;
    if (law == 1.0) {
        double squared = (offset[0] * offset[0] + offset[1] * offset[1]) + offset[2] * offset[2];
        energy[item] = 0.5 * k * area * squared;
        double ka = k * area;
        for (int i = 0; i < 3; ++i) pull[3 * place + i] = offset[i] * ka;
        for (int j = 0; j < 3; ++j)
            for (int i = 0; i < 3; ++i)
                core[9 * place + i + 3 * j] = (i == j ? 1.0 : 0.0) * ka;
        return;
    }
    double slip = sqrt(offset[0] * offset[0] + offset[1] * offset[1] + offset[2] * offset[2]);
    double law_energy, curvature, slope_over_slip;
    gpu4_saturating(slip, term[0], term[1], &law_energy, &curvature, &slope_over_slip);
    double scale = area * slope_over_slip;
    if (law == 5.0) {
        double e = 0.5 * k * area * stretch * stretch;
        energy[item] = e + area * law_energy;
        double s = k * area * stretch;
        for (int i = 0; i < 3; ++i) {
            double normal_part = normal[i] * s;
            double slope = normal_part + offset[i] * scale;
            pull[3 * place + i] = slope - normal_part;
        }
    } else {
        energy[item] = area * law_energy;
        for (int i = 0; i < 3; ++i) pull[3 * place + i] = offset[i] * scale;
    }
    double block[9];
    gpu6_shear_block(offset, slip, curvature, slope_over_slip, block);
    for (int e = 0; e < 9; ++e) core[9 * place + e] = block[e] * area;
}

// Each tether term's energy: its points' parts added in their order from
// zero.
extern "C" __global__ void tether_energies(
    int terms, const unsigned int* term_first, const double* energy, double* out
) {
    int term = blockIdx.x * blockDim.x + threadIdx.x;
    if (term >= terms) return;
    double sum = 0.0;
    for (unsigned int i = term_first[term]; i < term_first[term + 1]; ++i) sum = sum + energy[i];
    out[term] = sum;
}
