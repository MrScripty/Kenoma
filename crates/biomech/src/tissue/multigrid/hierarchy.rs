//! The levels of a smoothed-aggregation multigrid and its V-cycle.
//!
//! Each level's unknowns are grouped into nodes (three coordinates of a
//! mesh node on the finest level; up to six coarse coordinates of an
//! aggregate below it). Coarsening follows Vaněk, Mandel & Brezina (1996,
//! `vanek-mandel-brezina-1996`):
//!
//! 1. **Strength.** Nodes `i` and `j` are strongly coupled when
//!    `‖A_ij‖ > θ √(‖A_ii‖ ‖A_jj‖)` (Frobenius norms of the node blocks).
//! 2. **Aggregation.** A node whose strong neighbours are all free of an
//!    aggregate starts one with them; nodes left over join the aggregate
//!    they are most strongly coupled to; what is still left forms
//!    aggregates of its own. A node with no strong neighbour (a held node)
//!    is left out of every aggregate and is only smoothed.
//! 3. **Tentative prolongation.** On each aggregate the near-null space
//!    (for elasticity the six rigid motions; for a Laplacian the constant)
//!    is orthonormalised (`B = Q R`); `Q` is the block of the tentative
//!    prolongation `T` and `R` the coarse level's near-null space, so the
//!    coarse space holds the rigid motions exactly.
//! 4. **Smoothing.** `P = (I − ω D⁻¹ A) T`, `ω = 4/(3 λ)`, `λ` the largest
//!    eigenvalue of `D⁻¹ A`, `D` the block diagonal.
//! 5. **Galerkin coarse operator.** `A_c = Pᵀ A P`.
//!
//! The smoother is a Chebyshev polynomial in `D⁻¹ A` aimed at the upper
//! part of its spectrum, `[λ/α, 1.1 λ]` (Adams, Brezina, Hu & Tuminaro 2003,
//! `adams2003-chebyshev`): it uses only products with the matrix, so it
//! runs row by row on any number of threads, and the V-cycle it makes is
//! symmetric and positive definite, as conjugate gradients need. The
//! coarsest level is solved by a dense Cholesky factorisation.

use super::csr::{Csr, DenseCholesky};
use super::par;

/// Settings of a [`Hierarchy`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MultigridOptions {
    /// `θ` of the strength test. Zero makes every coupling strong, which on
    /// a lattice of bricks gives aggregates of about 3 × 3 × 3 nodes.
    pub strength_threshold: f64,
    /// Degree of the Chebyshev smoother (products with the matrix per
    /// smoothing).
    pub smoother_degree: usize,
    /// `α`: the smoother damps the eigenvalues of `D⁻¹ A` from `λ/α` up.
    pub smoother_ratio: f64,
    /// A level with at most this many unknowns is solved directly.
    pub coarse_size: usize,
    /// Most levels, the coarsest included.
    pub max_levels: usize,
    /// Smooth the tentative prolongation (smoothed aggregation); without,
    /// plain aggregation.
    pub smooth_prolongation: bool,
}

impl Default for MultigridOptions {
    fn default() -> Self {
        Self {
            strength_threshold: 0.0,
            smoother_degree: 3,
            smoother_ratio: 30.0,
            coarse_size: 600,
            max_levels: 10,
            smooth_prolongation: true,
        }
    }
}

/// Why a [`Hierarchy`] could not be built.
#[derive(Clone, Debug, thiserror::Error, PartialEq)]
pub enum MultigridError {
    /// A node's diagonal block, or the coarsest matrix, is not positive
    /// definite: the matrix is not either, or nearly not.
    #[error("level {level} of the multigrid is not positive definite")]
    NotPositiveDefinite { level: usize },
    /// Coarsening stopped making the problem smaller before it was small
    /// enough to factorise.
    #[error("coarsening stalled at level {level} with {size} unknowns")]
    Stalled { level: usize, size: usize },
    /// The near-null space does not match the matrix.
    #[error("the near-null space has {found} rows, the matrix {expected}")]
    WrongLength { expected: usize, found: usize },
}

/// Marks a node outside every aggregate.
const NONE: usize = usize::MAX;

/// Power iterations for the largest eigenvalue of `D⁻¹ A`.
const POWER_ITERATIONS: usize = 20;

/// The Chebyshev smoother's upper bound over the estimated largest
/// eigenvalue: the power iteration approaches it from below.
const EIGENVALUE_BOOST: f64 = 1.1;

/// A column of the tentative prolongation is dropped when orthogonalising
/// it against the earlier ones leaves less than this fraction of its length
/// (the near-null space is not of full rank on that aggregate).
const RANK_TOLERANCE: f64 = 1e-8;

/// One level: its matrix, its smoother and the prolongation from the next.
#[derive(Clone, Debug)]
pub(super) struct Level {
    pub(super) a: Csr,
    /// First unknown of each node, and one past the last.
    starts: Vec<usize>,
    /// The node of each unknown.
    node_of: Vec<usize>,
    /// Each node's diagonal block and its inverse, row-major, at
    /// `block_offsets[node]`.
    blocks: Vec<f64>,
    inverses: Vec<f64>,
    block_offsets: Vec<usize>,
    /// Estimate of the largest eigenvalue of `D⁻¹ A`.
    lambda: f64,
    /// From the next coarser level, and its transpose.
    p: Option<(Csr, Csr)>,
}

impl Level {
    fn new(a: Csr, starts: Vec<usize>, index: usize) -> Result<Self, MultigridError> {
        let nodes = starts.len() - 1;
        let mut block_offsets = Vec::with_capacity(nodes + 1);
        block_offsets.push(0);
        for node in 0..nodes {
            let size = starts[node + 1] - starts[node];
            block_offsets.push(block_offsets[node] + size * size);
        }
        let pairs: Vec<Option<(Vec<f64>, Vec<f64>)>> = par::map(nodes, |node| {
            let range = starts[node]..starts[node + 1];
            let size = range.len();
            let block = a.dense_block(range);
            let factor = DenseCholesky::new(size, &block)?;
            Some((block, factor.inverse()))
        });
        let mut blocks = Vec::with_capacity(block_offsets[nodes]);
        let mut inverses = Vec::with_capacity(block_offsets[nodes]);
        for pair in pairs {
            let (block, inverse) =
                pair.ok_or(MultigridError::NotPositiveDefinite { level: index })?;
            blocks.extend(block);
            inverses.extend(inverse);
        }
        let node_of = (0..nodes)
            .flat_map(|node| std::iter::repeat_n(node, starts[node + 1] - starts[node]))
            .collect();
        let mut level = Self {
            a,
            starts,
            node_of,
            blocks,
            inverses,
            block_offsets,
            lambda: 0.0,
            p: None,
        };
        level.lambda = level.largest_eigenvalue();
        Ok(level)
    }

    fn nodes(&self) -> usize {
        self.starts.len() - 1
    }

    pub(super) fn size(&self) -> usize {
        self.a.rows
    }

    /// `out = M x`, `M` the blocks at `values` (the diagonal or its inverse).
    fn block_multiply(&self, values: &[f64], x: &[f64], out: &mut [f64]) {
        par::fill_chunks(out, |first, piece| {
            for (offset, value) in piece.iter_mut().enumerate() {
                let row = first + offset;
                let node = self.node_of[row];
                let start = self.starts[node];
                let size = self.starts[node + 1] - start;
                let base = self.block_offsets[node] + (row - start) * size;
                let mut sum = 0.0;
                for k in 0..size {
                    sum += values[base + k] * x[start + k];
                }
                *value = sum;
            }
        });
    }

    fn largest_eigenvalue(&self) -> f64 {
        let n = self.size();
        if n == 0 {
            return 1.0;
        }
        // A fixed start with every sign mixed in, so that the largest
        // eigenvector has some part in it.
        let mut x: Vec<f64> = (0..n)
            .map(|i| {
                let h = (i as u64)
                    .wrapping_mul(0x9e37_79b9_7f4a_7c15)
                    .rotate_left(17)
                    .wrapping_mul(0xbf58_476d_1ce4_e5b9);
                (h >> 11) as f64 / (1u64 << 53) as f64 - 0.5
            })
            .collect();
        let mut ax = vec![0.0; n];
        let mut dx = vec![0.0; n];
        let mut estimate: f64 = 0.0;
        for _ in 0..POWER_ITERATIONS {
            self.a.multiply_into(&x, &mut ax);
            self.block_multiply(&self.blocks, &x, &mut dx);
            let (numerator, denominator) = (par::dot(&x, &ax), par::dot(&x, &dx));
            if denominator <= 0.0 || !numerator.is_finite() {
                break;
            }
            estimate = estimate.max(numerator / denominator);
            // x ← D⁻¹ A x, normalised.
            self.block_multiply(&self.inverses, &ax, &mut x);
            let norm = par::dot(&x, &x).sqrt();
            if norm == 0.0 || !norm.is_finite() {
                break;
            }
            for value in &mut x {
                *value /= norm;
            }
        }
        if estimate > 0.0 {
            estimate
        } else {
            1.0
        }
    }

    /// Chebyshev smoothing of `A x = b` from `x` (zero when `zero`).
    fn smooth(&self, b: &[f64], x: &mut [f64], zero: bool, options: &MultigridOptions) {
        let n = self.size();
        let upper = EIGENVALUE_BOOST * self.lambda;
        let lower = upper / options.smoother_ratio;
        let theta = 0.5 * (upper + lower);
        let delta = 0.5 * (upper - lower);
        let sigma = theta / delta;
        let mut rho = 1.0 / sigma;
        let mut r = if zero {
            b.to_vec()
        } else {
            let mut ax = vec![0.0; n];
            self.a.multiply_into(x, &mut ax);
            b.iter().zip(&ax).map(|(p, q)| p - q).collect()
        };
        let mut z = vec![0.0; n];
        self.block_multiply(&self.inverses, &r, &mut z);
        let mut d: Vec<f64> = z.iter().map(|value| value / theta).collect();
        let mut ad = vec![0.0; n];
        for _ in 1..options.smoother_degree.max(1) {
            par::axpy(1.0, &d, x);
            self.a.multiply_into(&d, &mut ad);
            par::axpy(-1.0, &ad, &mut r);
            let next = 1.0 / (2.0 * sigma - rho);
            self.block_multiply(&self.inverses, &r, &mut z);
            let (keep, add) = (next * rho, 2.0 * next / delta);
            par::fill_chunks(&mut d, |first, piece| {
                for (offset, value) in piece.iter_mut().enumerate() {
                    *value = keep * *value + add * z[first + offset];
                }
            });
            rho = next;
        }
        par::axpy(1.0, &d, x);
    }
}

/// A multigrid hierarchy for one matrix: its levels and the factor of the
/// coarsest.
#[derive(Clone, Debug)]
pub struct Hierarchy {
    levels: Vec<Level>,
    coarse: DenseCholesky,
    options: MultigridOptions,
}

/// The size and cost of a [`Hierarchy`], counted rather than timed, so that
/// it does not depend on what else the machine is doing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Complexity {
    /// Unknowns of each level, finest first.
    pub sizes: Vec<usize>,
    /// Stored entries of each level's matrix.
    pub nonzeros: Vec<usize>,
    /// Stored entries of each prolongation.
    pub prolongation_nonzeros: Vec<usize>,
    /// Sum of the levels' entries over the finest level's.
    pub operator_complexity: f64,
    /// Floating-point operations of one V-cycle (multiplies and adds).
    pub cycle_flops: f64,
    /// Bytes held by the matrices, prolongations, smoother blocks and the
    /// coarse factor.
    pub bytes: usize,
}

impl Hierarchy {
    /// Builds the levels for `a`, whose unknowns are grouped into nodes
    /// starting at `starts` (with one past the last at the end), with
    /// near-null space `null`: row-major, one row per unknown, `width`
    /// vectors.
    pub fn new(
        a: Csr,
        starts: Vec<usize>,
        null: Vec<f64>,
        width: usize,
        options: &MultigridOptions,
    ) -> Result<Self, MultigridError> {
        if null.len() != a.rows * width {
            return Err(MultigridError::WrongLength {
                expected: a.rows * width,
                found: null.len() / width.max(1),
            });
        }
        let mut levels: Vec<Level> = Vec::new();
        let (mut a, mut starts, mut null, mut width) = (a, starts, null, width);
        loop {
            let index = levels.len();
            let small = a.rows <= options.coarse_size || index + 1 >= options.max_levels;
            if small {
                let n = a.rows;
                if n > 4 * options.coarse_size.max(1) {
                    return Err(MultigridError::Stalled {
                        level: index,
                        size: n,
                    });
                }
                let dense = a.dense_block(0..n);
                let coarse = DenseCholesky::new(n, &dense)
                    .ok_or(MultigridError::NotPositiveDefinite { level: index })?;
                // The coarsest level keeps its matrix for the cost count.
                levels.push(Level {
                    a,
                    starts,
                    node_of: Vec::new(),
                    blocks: Vec::new(),
                    inverses: Vec::new(),
                    block_offsets: Vec::new(),
                    lambda: 1.0,
                    p: None,
                });
                return Ok(Self {
                    levels,
                    coarse,
                    options: *options,
                });
            }
            let mut level = Level::new(a, starts, index)?;
            let (aggregate, count) = aggregate(&level, options.strength_threshold);
            let (t, coarse_null, coarse_starts, coarse_width) =
                tentative(&level, &aggregate, count, &null, width);
            let coarse_size = coarse_starts.last().copied().unwrap_or(0);
            if coarse_size == 0 || coarse_size * 10 > level.size() * 9 {
                // Coarsening no longer pays: factorise this level instead if
                // it is small enough.
                return Self::stalled(levels, level, options);
            }
            let p = if options.smooth_prolongation {
                smoothed(&level, &t)
            } else {
                t
            };
            let pt = p.transpose();
            let coarse_a = pt.product(&level.a.product(&p));
            level.p = Some((p, pt));
            let (next_a, next_starts) = (coarse_a, coarse_starts);
            levels.push(level);
            a = next_a;
            starts = next_starts;
            null = coarse_null;
            width = coarse_width;
        }
    }

    /// Ends the hierarchy at `level` when coarsening stalls: its matrix is
    /// factorised if it is small enough.
    fn stalled(
        mut levels: Vec<Level>,
        level: Level,
        options: &MultigridOptions,
    ) -> Result<Self, MultigridError> {
        let index = levels.len();
        let n = level.size();
        if n > 4 * options.coarse_size.max(1) {
            return Err(MultigridError::Stalled {
                level: index,
                size: n,
            });
        }
        let dense = level.a.dense_block(0..n);
        let coarse = DenseCholesky::new(n, &dense)
            .ok_or(MultigridError::NotPositiveDefinite { level: index })?;
        levels.push(level);
        Ok(Self {
            levels,
            coarse,
            options: *options,
        })
    }

    /// Unknowns of the finest level.
    pub fn size(&self) -> usize {
        self.levels.first().map_or(0, Level::size)
    }

    /// The finest level's matrix.
    pub fn matrix(&self) -> Option<&Csr> {
        self.levels.first().map(|level| &level.a)
    }

    /// One V-cycle for `A z = r` from `z = 0`.
    pub fn apply(&self, r: &[f64], z: &mut [f64]) {
        z.fill(0.0);
        self.cycle(0, r, z);
    }

    fn cycle(&self, index: usize, b: &[f64], x: &mut [f64]) {
        let Some(level) = self.levels.get(index) else {
            return;
        };
        let Some((p, pt)) = &level.p else {
            x.copy_from_slice(b);
            self.coarse.solve_in_place(x);
            return;
        };
        level.smooth(b, x, true, &self.options);
        let mut residual = level.a.multiply(x);
        for (value, rhs) in residual.iter_mut().zip(b) {
            *value = rhs - *value;
        }
        let coarse_b = pt.multiply(&residual);
        let mut coarse_x = vec![0.0; coarse_b.len()];
        self.cycle(index + 1, &coarse_b, &mut coarse_x);
        let correction = p.multiply(&coarse_x);
        par::axpy(1.0, &correction, x);
        level.smooth(b, x, false, &self.options);
    }

    /// What the hierarchy holds and what a cycle costs.
    pub fn complexity(&self) -> Complexity {
        let degree = self.options.smoother_degree.max(1) as f64;
        let sizes: Vec<usize> = self.levels.iter().map(Level::size).collect();
        let nonzeros: Vec<usize> = self.levels.iter().map(|l| l.a.nonzeros()).collect();
        let prolongation_nonzeros: Vec<usize> = self
            .levels
            .iter()
            .filter_map(|l| l.p.as_ref().map(|(p, _)| p.nonzeros()))
            .collect();
        let finest = nonzeros.first().copied().unwrap_or(1).max(1) as f64;
        let operator_complexity = nonzeros.iter().sum::<usize>() as f64 / finest;
        let mut flops = 0.0;
        let mut bytes = 0;
        for level in &self.levels {
            let entries = level.a.nonzeros() as f64;
            bytes += level.a.nonzeros() * 12 + (level.a.rows + 1) * 8;
            match &level.p {
                Some((p, _)) => {
                    // Pre-smoothing: degree − 1 products and the residual;
                    // post-smoothing: degree products and its residual.
                    // Each smoothing step applies the block inverse.
                    let products = 2.0 * degree + 1.0;
                    flops += 2.0 * entries * products;
                    flops += 2.0 * (2.0 * degree) * level.inverses.len() as f64;
                    flops += 2.0 * 2.0 * p.nonzeros() as f64;
                    bytes += 2 * (p.nonzeros() * 12 + (p.rows + 1) * 8);
                    bytes += (level.blocks.len() + level.inverses.len()) * 8;
                }
                None => {
                    let n = level.a.rows as f64;
                    flops += 2.0 * n * n;
                    bytes += level.a.rows * level.a.rows * 8;
                }
            }
        }
        Complexity {
            sizes,
            nonzeros,
            prolongation_nonzeros,
            operator_complexity,
            cycle_flops: flops,
            bytes,
        }
    }
}

/// The strongly coupled neighbours of every node of `level`, with the
/// strength of each coupling.
fn strong_neighbours(level: &Level, threshold: f64) -> Vec<Vec<(usize, f64)>> {
    let nodes = level.nodes();
    let node_of = &level.node_of;
    // Squared Frobenius norm of each node's blocks, by column node.
    let norms: Vec<Vec<(usize, f64)>> = par::map(nodes, |node| {
        let mut sums: Vec<(usize, f64)> = Vec::new();
        for row in level.starts[node]..level.starts[node + 1] {
            for (column, value) in level.a.row(row) {
                sums.push((node_of[column], value * value));
            }
        }
        sums.sort_unstable_by_key(|&(other, _)| other);
        sums.dedup_by(|later, earlier| {
            if later.0 == earlier.0 {
                earlier.1 += later.1;
                true
            } else {
                false
            }
        });
        sums
    });
    let diagonal: Vec<f64> = norms
        .iter()
        .enumerate()
        .map(|(node, list)| {
            list.iter()
                .find(|&&(other, _)| other == node)
                .map_or(0.0, |&(_, value)| value.sqrt())
        })
        .collect();
    par::map(nodes, |node| {
        norms[node]
            .iter()
            .filter(|&&(other, _)| other != node)
            .filter_map(|&(other, squared)| {
                let scale = (diagonal[node] * diagonal[other]).sqrt();
                let strength = if scale > 0.0 {
                    squared.sqrt() / scale
                } else {
                    0.0
                };
                (strength > threshold && squared > 0.0).then_some((other, strength))
            })
            .collect()
    })
}

/// The aggregate of each node of `level` ([`NONE`] for a node left out),
/// and the number of aggregates.
fn aggregate(level: &Level, threshold: f64) -> (Vec<usize>, usize) {
    let strong = strong_neighbours(level, threshold);
    let nodes = level.nodes();
    let mut of = vec![NONE; nodes];
    let mut count = 0;
    // Phase 1: a node whose strong neighbourhood is untouched starts an
    // aggregate with it.
    for node in 0..nodes {
        if of[node] != NONE || strong[node].is_empty() {
            continue;
        }
        if strong[node].iter().all(|&(other, _)| of[other] == NONE) {
            of[node] = count;
            for &(other, _) in &strong[node] {
                of[other] = count;
            }
            count += 1;
        }
    }
    // Phase 2: the rest join the aggregate they are most strongly coupled
    // to among those of phase 1.
    let first = of.clone();
    for node in 0..nodes {
        if of[node] != NONE {
            continue;
        }
        let best = strong[node]
            .iter()
            .filter(|&&(other, _)| first[other] != NONE)
            .max_by(|a, b| a.1.total_cmp(&b.1));
        if let Some(&(other, _)) = best {
            of[node] = first[other];
        }
    }
    // Phase 3: what is left forms aggregates of its own.
    for node in 0..nodes {
        if of[node] != NONE || strong[node].is_empty() {
            continue;
        }
        of[node] = count;
        for &(other, _) in &strong[node] {
            if of[other] == NONE {
                of[other] = count;
            }
        }
        count += 1;
    }
    (of, count)
}

/// One aggregate's unknowns, its orthonormal columns `Q` and their `R`.
type LocalBasis = (Vec<usize>, Vec<Vec<f64>>, Vec<Vec<f64>>);

/// The tentative prolongation of `level` for `aggregate`, the coarse
/// near-null space, the coarse nodes' first unknowns and the coarse
/// near-null space's width.
fn tentative(
    level: &Level,
    aggregate: &[usize],
    count: usize,
    null: &[f64],
    width: usize,
) -> (Csr, Vec<f64>, Vec<usize>, usize) {
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); count];
    for (node, &group) in aggregate.iter().enumerate() {
        if group != NONE {
            members[group].push(node);
        }
    }
    // Orthonormalise each aggregate's part of the near-null space.
    let local: Vec<LocalBasis> = par::map(count, |group| {
        let rows: Vec<usize> = members[group]
            .iter()
            .flat_map(|&node| level.starts[node]..level.starts[node + 1])
            .collect();
        let mut kept: Vec<Vec<f64>> = Vec::new();
        // `r[i][j]`: component of null vector `j` along kept column `i`.
        let mut r: Vec<Vec<f64>> = Vec::new();
        for column in 0..width {
            let mut v: Vec<f64> = rows.iter().map(|&row| null[row * width + column]).collect();
            let original = v.iter().map(|x| x * x).sum::<f64>().sqrt();
            let mut along = vec![0.0; kept.len()];
            // Gram–Schmidt twice is enough for orthogonality to rounding.
            for _ in 0..2 {
                for (i, q) in kept.iter().enumerate() {
                    let c: f64 = q.iter().zip(&v).map(|(a, b)| a * b).sum();
                    along[i] += c;
                    for (value, qi) in v.iter_mut().zip(q) {
                        *value -= c * qi;
                    }
                }
            }
            let norm = v.iter().map(|x| x * x).sum::<f64>().sqrt();
            for (i, value) in along.into_iter().enumerate() {
                r[i][column] = value;
            }
            if original > 0.0 && norm > RANK_TOLERANCE * original {
                for value in &mut v {
                    *value /= norm;
                }
                kept.push(v);
                let mut row = vec![0.0; width];
                row[column] = norm;
                r.push(row);
            }
        }
        (rows, kept, r)
    });
    let mut coarse_starts = Vec::with_capacity(count + 1);
    coarse_starts.push(0);
    let mut coarse_null: Vec<f64> = Vec::new();
    let mut entries: Vec<Vec<(usize, f64)>> = vec![Vec::new(); level.size()];
    for (rows, kept, r) in &local {
        let first = coarse_starts.last().copied().unwrap_or(0);
        for (k, q) in kept.iter().enumerate() {
            for (&row, &value) in rows.iter().zip(q) {
                if value != 0.0 {
                    entries[row].push((first + k, value));
                }
            }
        }
        for row in r {
            coarse_null.extend_from_slice(row);
        }
        coarse_starts.push(first + kept.len());
    }
    // An aggregate whose near-null space vanishes (every node held) has no
    // coarse unknowns; drop its empty node.
    coarse_starts.dedup();
    let coarse_size = coarse_starts.last().copied().unwrap_or(0);
    (
        Csr::from_rows(coarse_size, entries),
        coarse_null,
        coarse_starts,
        width,
    )
}

/// `(I − ω D⁻¹ A) T`, `ω = 4/(3 λ)`.
fn smoothed(level: &Level, t: &Csr) -> Csr {
    let omega = 4.0 / (3.0 * level.lambda);
    let at = level.a.product(t);
    let nodes = level.nodes();
    let rows: Vec<Vec<Vec<(usize, f64)>>> = par::map(nodes, |node| {
        let range = level.starts[node]..level.starts[node + 1];
        let size = range.len();
        let mut columns: Vec<usize> = range
            .clone()
            .flat_map(|row| {
                at.row(row)
                    .map(|(c, _)| c)
                    .chain(t.row(row).map(|(c, _)| c))
            })
            .collect();
        columns.sort_unstable();
        columns.dedup();
        let width = columns.len();
        let place = |column: usize| columns.binary_search(&column).unwrap_or(0);
        let mut dense_at = vec![0.0; size * width];
        let mut dense = vec![0.0; size * width];
        for (i, row) in range.clone().enumerate() {
            for (column, value) in at.row(row) {
                dense_at[i * width + place(column)] = value;
            }
            for (column, value) in t.row(row) {
                dense[i * width + place(column)] = value;
            }
        }
        let base = level.block_offsets[node];
        for i in 0..size {
            for k in 0..size {
                let factor = omega * level.inverses[base + i * size + k];
                if factor == 0.0 {
                    continue;
                }
                for c in 0..width {
                    dense[i * width + c] -= factor * dense_at[k * width + c];
                }
            }
        }
        (0..size)
            .map(|i| {
                (0..width)
                    .filter_map(|c| {
                        let value = dense[i * width + c];
                        (value != 0.0).then_some((columns[c], value))
                    })
                    .collect()
            })
            .collect()
    });
    Csr::from_rows(t.cols, rows.into_iter().flatten().collect())
}
