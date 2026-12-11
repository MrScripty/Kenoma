// A matrix kept on the device between the assembly and the factorisation
// (lane GPU3, `gpu/resident.rs`).

// Each node's force from the bricks: `out[3 n + i] = Σ (gradient + dilatation
// · beta) · fill` over the node's corners, in the order of the bricks and
// their corners (`incidence[p] = 8 b + a`, `start[n] .. start[n + 1]`), from
// zero, as the host adds each corner's `(force + change · beta) · weight`
// to its node in turn. One thread per node and axis.
extern "C" __global__ void node_forces(
    int nodes, const unsigned int* start, const unsigned int* incidence,
    const double* gradient, const double* dilatation, const double* coefficients,
    const double* fill, double* out
) {
    int id = blockIdx.x * blockDim.x + threadIdx.x;
    if (id >= 3 * nodes) return;
    int n = id / 3, i = id % 3;
    double sum = 0.0;
    for (unsigned int p = start[n]; p < start[n + 1]; ++p) {
        unsigned int b = incidence[p] / 8, a = incidence[p] % 8;
        double force = gradient[24 * b + 3 * a + i];
        double change = dilatation[24 * b + 3 * a + i];
        double total = force + change * coefficients[2 * b + 1];
        sum = sum + total * fill[b];
    }
    out[id] = sum;
}

// Lane GPU9: each node's force so far on the host (`running`) with up to
// two terms' brick forces added to it (`first_*`, then, when `two`,
// `second_*`; 24 per brick), each node's corners `8 b + a` in the order the
// host adds them (`start[n] .. start[n + 1]`): the host's running sum, one
// addition after another, bit for bit. One thread per node and axis.
extern "C" __global__ void term_node_sums(
    int nodes, const double* running,
    const unsigned int* first_start, const unsigned int* first_incidence,
    const double* first_gradient, int two,
    const unsigned int* second_start, const unsigned int* second_incidence,
    const double* second_gradient, double* out
) {
    int id = blockIdx.x * blockDim.x + threadIdx.x;
    if (id >= 3 * nodes) return;
    int n = id / 3, i = id % 3;
    double sum = running[id];
    for (unsigned int p = first_start[n]; p < first_start[n + 1]; ++p) {
        sum = sum + first_gradient[3 * first_incidence[p] + i];
    }
    if (two) {
        for (unsigned int p = second_start[n]; p < second_start[n + 1]; ++p) {
            sum = sum + second_gradient[3 * second_incidence[p] + i];
        }
    }
    out[id] = sum;
}

// Lane GPU9: each brick's volume ratio `θ = Σ_g w_g J_g / V`, the Gauss
// points' products summed in order from zero, as the host forms it. One
// thread per brick.
extern "C" __global__ void brick_theta(
    int bricks, const double* weights, const double* volumes, const double* jacobian,
    double* out
) {
    int b = blockIdx.x * blockDim.x + threadIdx.x;
    if (b >= bricks) return;
    double current = 0.0;
    for (int g = 0; g < 8; ++g) {
        current = current + weights[8 * b + g] * jacobian[8 * b + g];
    }
    out[b] = current / volumes[b];
}

// Lane GPU9: the aggregates' node vectors, `out[3 v + i] = Σ dilatation[24 b
// + 3 a + i] · factor` over the vector's parts (`incidence[p] = 8 b + a`,
// `start[v] .. start[v + 1]`) in the host's order, from zero: the host's
// sums, one product and addition after another. One thread per vector and
// axis.
extern "C" __global__ void aggregate_vectors(
    int vectors, const unsigned int* start, const unsigned int* incidence,
    const double* factors, const double* dilatation, double* out
) {
    int id = blockIdx.x * blockDim.x + threadIdx.x;
    if (id >= 3 * vectors) return;
    int v = id / 3, i = id % 3;
    double sum = 0.0;
    for (unsigned int p = start[v]; p < start[v + 1]; ++p) {
        sum = sum + dilatation[3 * incidence[p] + i] * factors[p];
    }
    out[id] = sum;
}

// `out[9 k + e] = blocks[9 slots[k] + e]`: some blocks copied out.
extern "C" __global__ void gather_blocks(
    int count, const unsigned int* slots, const double* blocks, double* out
) {
    int id = blockIdx.x * blockDim.x + threadIdx.x;
    if (id >= 9 * count) return;
    int k = id / 9, e = id % 9;
    out[id] = blocks[9 * slots[k] + e];
}

// `blocks[9 slots[k] + e] = values[9 k + e]`: some blocks written, each
// named once.
extern "C" __global__ void scatter_blocks(
    int count, const unsigned int* slots, const double* values, double* blocks
) {
    int id = blockIdx.x * blockDim.x + threadIdx.x;
    if (id >= 9 * count) return;
    int k = id / 9, e = id % 9;
    blocks[9 * slots[k] + e] = values[id];
}

// The lower triangle's values in a factorisation's order, from the blocks
// (`9 · block + entry`, column major) or zero (`source` all ones): the
// host's `Layout::gather`, value for value.
extern "C" __global__ void gather_values(
    int entries, const unsigned int* source, const double* blocks, double* out
) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= entries) return;
    unsigned int from = source[i];
    out[i] = from == 0xFFFFFFFFu ? 0.0 : blocks[from];
}

// `out[places[k]] = values[k]`: the blocks outside the fixed pattern,
// each place named once.
extern "C" __global__ void scatter_values(
    int count, const unsigned int* places, const double* values, double* out
) {
    int k = blockIdx.x * blockDim.x + threadIdx.x;
    if (k >= count) return;
    out[places[k]] = values[k];
}

// Each value rounded to single precision (to nearest), for a factor in
// single precision (`Precision::Single`).
extern "C" __global__ void round_single(int count, const double* in, float* out) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= count) return;
    out[i] = __double2float_rn(in[i]);
}

// y = A x for a symmetric matrix given by its lower triangle, every row's
// entries listed (both triangles) in a fixed order: `y[i] = Σ values[place[p]]
// · x[column[p]]` over `p` in `start[i] .. start[i + 1]`. One thread per
// row; the same sum in the same order on every call.
extern "C" __global__ void symmetric_product(
    int n, const unsigned int* start, const unsigned int* place, const unsigned int* column,
    const double* values, const double* x, double* y
) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    double sum = 0.0;
    for (unsigned int p = start[i]; p < start[i + 1]; ++p) sum = sum + values[place[p]] * x[column[p]];
    y[i] = sum;
}

// `out[9 slots[k] + e] += I·amounts[k]` for the diagonal blocks `slots`
// (each named once): the identity times the amount added to a block as the
// host adds it (`BlockMatrix::add` of `Matrix3::identity() * amount`:
// `1 · amount` on the diagonal, `0 · amount` elsewhere).
extern "C" __global__ void add_identity(
    int count, const unsigned int* slots, const double* amounts, double* out
) {
    int id = blockIdx.x * blockDim.x + threadIdx.x;
    if (id >= 9 * count) return;
    int k = id / 9, e = id % 9;
    double amount = amounts[k];
    double add = (e == 0 || e == 4 || e == 8) ? 1.0 * amount : 0.0 * amount;
    double* place = out + 9 * slots[k] + e;
    *place = *place + add;
}

// y = B x for a block matrix's pattern blocks (each column major) in
// compressed rows: row `r`'s blocks are slots `start[r] .. start[r + 1]`,
// block `s` in column `column[s]`. Each block's product formed column by
// column and added to the row's sum, from zero, as the host forms it
// (`BlockMatrix::multiply`: `value += block * x[column]`). One thread per
// row and axis.
extern "C" __global__ void block_product(
    int rows, const unsigned int* start, const unsigned int* column,
    const double* blocks, const double* x, double* y
) {
    int id = blockIdx.x * blockDim.x + threadIdx.x;
    if (id >= 3 * rows) return;
    int r = id / 3, i = id % 3;
    double sum = 0.0;
    for (unsigned int s = start[r]; s < start[r + 1]; ++s) {
        const double* b = blocks + 9 * s;
        const double* v = x + 3 * column[s];
        double p = b[i] * v[0];
        p = p + b[3 + i] * v[1];
        p = p + b[6 + i] * v[2];
        sum = sum + p;
    }
    y[id] = sum;
}
