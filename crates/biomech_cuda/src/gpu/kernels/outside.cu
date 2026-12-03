// The blocks of a resident matrix outside its fixed pattern kept on the
// device (lane GPU5, `gpu/outside.rs`): the contact between bodies.

// Block `k` of the blocks outside the pattern as the host's map of extra
// blocks (`ExtraBlocks::add`) would hold it after the host's terms' parts
// (`host[from_host[k]]`, already the host's sum) and then the contact's
// (`blocks[slots[from_device[k]]]`) were added to it: the host's sum alone,
// `0 + contact` (so that a zero of either sign is the host's `+0`), or
// `host + contact`. A negative index: no part from there.
extern "C" __global__ void merge_outside(
    int count, const int* from_host, const int* from_device, const double* host,
    const unsigned int* slots, const double* blocks, double* out
) {
    int id = blockIdx.x * blockDim.x + threadIdx.x;
    if (id >= 9 * count) return;
    int k = id / 9, e = id % 9;
    int h = from_host[k], d = from_device[k];
    double sum = 0.0;
    if (h >= 0) sum = host[9 * h + e];
    if (d >= 0) sum = sum + blocks[9 * slots[d] + e];
    out[id] = sum;
}

// `out[places[i]] = values[i]` for every value whose place is not
// `0xFFFFFFFF` (an entry the factorisation does not store), each place
// named once: the blocks outside the fixed pattern put in a
// factorisation's values.
extern "C" __global__ void scatter_outside(
    int count, const unsigned int* places, const double* values, double* out
) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= count) return;
    unsigned int place = places[i];
    if (place == 0xFFFFFFFFu) return;
    out[place] = values[i];
}

// `y[row] += B x[column]` for each block outside the pattern, row by row
// in the order of the blocks (their columns increasing), after the
// pattern's own product: the host's `BlockMatrix::multiply`, which adds
// each such block's product, formed column by column, to the row's sum.
// Row `r` (node `row[r]`) has blocks `start[r] .. start[r + 1]`, block `k`
// in column `column[k]`. One thread per row and axis.
extern "C" __global__ void outside_product(
    int rows, const unsigned int* row, const unsigned int* start, const unsigned int* column,
    const double* blocks, const double* x, double* y
) {
    int id = blockIdx.x * blockDim.x + threadIdx.x;
    if (id >= 3 * rows) return;
    int r = id / 3, i = id % 3;
    double sum = y[3 * row[r] + i];
    for (unsigned int k = start[r]; k < start[r + 1]; ++k) {
        const double* b = blocks + 9 * k;
        const double* v = x + 3 * column[k];
        double p = b[i] * v[0];
        p = p + b[3 + i] * v[1];
        p = p + b[6 + i] * v[2];
        sum = sum + p;
    }
    y[3 * row[r] + i] = sum;
}
