//! Direct solution of the tissue's linear systems by sparse Cholesky
//! factorisation (the `faer` crate). Native builds only.
//!
//! Conjugate gradients need thousands of iterations on these systems because
//! the bulk modulus is tens of thousands of times the shear modulus. A direct
//! factorisation is insensitive to that, and also tells us whether the
//! matrix is positive definite: the factorisation fails if it is not.
//!
//! A factorisation has two parts. The symbolic part chooses the order in
//! which the unknowns are eliminated and works out where the factor's
//! non-zeros fall; it depends only on which blocks the matrix has and which
//! coordinates are held. The numeric part computes the factor's values.
//! Every Newton iteration of one solve has the same pattern, so a
//! [`DirectSolver`] does the symbolic part once and repeats only the numeric
//! part. What that saves is measured in `tests/tissue_cost.rs`.
//!
//! The analysis also keeps the order in which the matrix's entries are
//! sorted into compressed columns, so that each factorisation only reads
//! the values in that order instead of sorting the entries again (`faer`'s
//! own split of [`SparseColMat::try_new_from_triplets`] into
//! [`SymbolicSparseColMat::try_new_from_indices`] and
//! [`SparseColMat::new_from_argsort`]; the two give the same matrix, bit
//! for bit). The sort was a fifth of the cost of a factorisation of the
//! curl's tissue (`docs/plans/accurate-arm-baseline/reports/
//! p1-solver-performance.md`, section 3).

use std::sync::Arc;
use std::time::Instant;

use faer::dyn_stack::{MemBuffer, MemStack};
use faer::linalg::solvers::Solve;
use faer::sparse::linalg::cholesky::{
    factorize_symbolic_cholesky, LltRef, SymbolicCholesky, SymmetricOrdering,
};
use faer::sparse::linalg::solvers::{Llt, SymbolicLlt};
use faer::sparse::{Argsort, Pair, SparseColMat, SymbolicSparseColMat};
use faer::{Conj, Mat, Par, Side};
use nalgebra::Vector3;

use super::counters::{self, Counter, FactorSizes};
use super::sparse::{BlockMatrix, Held, Pattern};

mod condition;
#[cfg(feature = "cuda")]
mod gpu;

/// The GPU back end's work so far ([`super::backend::cuda_work`]).
#[cfg(feature = "cuda")]
pub(super) fn gpu_work() -> String {
    gpu::work()
}

/// The order in which a [`DirectSolver`] eliminates the free coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ordering {
    /// `faer`'s approximate minimum degree order, as `faer` chooses it by
    /// default.
    #[default]
    MinimumDegree,
    /// A nested-dissection order from the nodes' positions
    /// ([`super::ordering::nested_dissection`]).
    NestedDissection,
}

/// The symbolic factorisation: `faer`'s own, with its default order, or one
/// made with an order given to it.
enum Symbolic {
    Default(SymbolicLlt<usize>),
    Ordered(Arc<SymbolicCholesky<usize>>),
}

/// The symbolic factorisation of every matrix with one pattern of blocks and
/// one set of held coordinates.
pub struct DirectSolver {
    /// Number of each free coordinate, `usize::MAX` for a held one.
    index: Vec<[usize; 3]>,
    /// Number of free coordinates.
    count: usize,
    /// `None` when nothing is free.
    symbolic: Option<Symbolic>,
    /// The pattern of the lower triangle of the free–free part, and the
    /// order its entries, as [`Self::lower_values`] reads them, take in it.
    structure: Option<(SymbolicSparseColMat<usize>, Argsort<usize>)>,
    /// What the analysis was made for: the held coordinates, the fixed
    /// pattern itself (not only its number of blocks: two systems of one
    /// search's bodies can have as many blocks in different places, lane
    /// GPU2) and the blocks outside it.
    held: Vec<Held>,
    fixed: Pattern,
    extra_blocks: Vec<(usize, usize)>,
    /// The order asked for.
    ordering: Ordering,
    /// The pattern analysed on the GPU, when the CUDA back end was selected
    /// at the analysis ([`super::backend`]); `symbolic` and `structure` are
    /// then not made.
    #[cfg(feature = "cuda")]
    gpu: Option<Arc<gpu::Pattern>>,
}

impl DirectSolver {
    /// Analyses the pattern of `matrix` with the coordinates `held` left
    /// out. `None` if the analysis fails.
    pub fn analyse(matrix: &BlockMatrix, held: &[Held]) -> Option<Self> {
        Self::analyse_ordered(matrix, held, Ordering::MinimumDegree, &[])
    }

    /// [`Self::analyse`] with the free coordinates eliminated in the order
    /// `ordering` gives. [`Ordering::NestedDissection`] makes it from the
    /// nodes' `positions`, and falls back on the default order unless there
    /// is one position for each node. With [`Ordering::MinimumDegree`] this
    /// is [`Self::analyse`], bit for bit.
    pub fn analyse_ordered(
        matrix: &BlockMatrix,
        held: &[Held],
        ordering: Ordering,
        positions: &[Vector3<f64>],
    ) -> Option<Self> {
        Self::analyse_after(matrix, held, ordering, positions, None)
    }

    /// [`Self::analyse_ordered`] for a search whose last analysis was
    /// `previous`. On the CPU back end `previous` is not read, and this is
    /// [`Self::analyse_ordered`] bit for bit. On the GPU it lends its order
    /// of elimination to the new pattern (see `gpu::Pattern::analyse`).
    pub fn analyse_after(
        matrix: &BlockMatrix,
        held: &[Held],
        ordering: Ordering,
        positions: &[Vector3<f64>],
        previous: Option<&DirectSolver>,
    ) -> Option<Self> {
        #[cfg(not(feature = "cuda"))]
        let _ = previous;
        let mut index = vec![[usize::MAX; 3]; held.len()];
        let mut count = 0;
        for (node, flags) in held.iter().enumerate() {
            for axis in 0..3 {
                if !flags[axis] {
                    index[node][axis] = count;
                    count += 1;
                }
            }
        }
        let mut solver = Self {
            index,
            count,
            symbolic: None,
            structure: None,
            held: held.to_vec(),
            fixed: matrix.pattern(),
            extra_blocks: matrix.extra_blocks(),
            ordering,
            #[cfg(feature = "cuda")]
            gpu: None,
        };
        #[cfg(feature = "cuda")]
        let on_gpu = count > 0
            && super::backend::selected() == super::backend::SolverBackend::Cuda
            && count >= super::backend::cuda_min_unknowns();
        #[cfg(feature = "cuda")]
        let dissect = ordering == Ordering::NestedDissection && positions.len() == held.len();
        // Lane GPU5: a pattern made for these held coordinates by another
        // solver (another search of the step, or the bound nodes'
        // predictor) serves when it covers the matrix: no analysis.
        #[cfg(feature = "cuda")]
        if on_gpu && !dissect {
            if let Some(shared) = gpu::shared(matrix, held) {
                solver.gpu = Some(shared);
                return Some(solver);
            }
        }
        counters::count(Counter::Analyses);
        #[cfg(feature = "cuda")]
        if on_gpu {
            let given = dissect.then(|| solver.dissection(matrix, positions));
            let lender = match previous.and_then(|previous| previous.gpu.as_ref()) {
                Some(lent) => Some(Arc::clone(lent)),
                None => gpu::lender(matrix, held),
            };
            solver.gpu =
                gpu::Pattern::analyse(matrix, &solver.index, count, given, lender.as_deref())
                    .map(Arc::new);
            if let Some(pattern) = &solver.gpu {
                if !dissect {
                    gpu::remember(held, pattern);
                }
                return Some(solver);
            }
        }
        if count > 0 {
            let mut pairs = Vec::new();
            solver.visit_lower(matrix, |row, column, _| {
                pairs.push(Pair::new(row, column));
            });
            let (structure, order) =
                SymbolicSparseColMat::try_new_from_indices(count, count, &pairs).ok()?;
            let dissect = ordering == Ordering::NestedDissection && positions.len() == held.len();
            solver.symbolic = Some(if dissect {
                let permutation = solver.dissection(matrix, positions);
                let inverse = inverse_permutation(&permutation);
                let symbolic = factorize_symbolic_cholesky(
                    structure.as_ref(),
                    Side::Lower,
                    SymmetricOrdering::Custom(faer::perm::PermRef::new_checked(
                        &permutation,
                        &inverse,
                        count,
                    )),
                    Default::default(),
                )
                .ok()?;
                Symbolic::Ordered(Arc::new(symbolic))
            } else {
                Symbolic::Default(SymbolicLlt::try_new(structure.as_ref(), Side::Lower).ok()?)
            });
            solver.structure = Some((structure, order));
        }
        Some(solver)
    }

    /// The free coordinates in a nested-dissection order of their nodes
    /// ([`super::ordering::nested_dissection`]): `permutation[k]` is the
    /// coordinate eliminated `k`-th.
    fn dissection(&self, matrix: &BlockMatrix, positions: &[Vector3<f64>]) -> Vec<usize> {
        let free = |node: usize| self.index[node].iter().any(|&i| i != usize::MAX);
        let mut neighbours = vec![Vec::new(); self.index.len()];
        // The blocks' places only (not their values, which a matrix kept on
        // the GPU would have to copy back).
        for (row, column) in matrix.pattern_entries().chain(matrix.extra_keys()) {
            if row != column && free(row) && free(column) {
                neighbours[row].push(column);
            }
        }
        let placed: Vec<Option<Vector3<f64>>> = positions
            .iter()
            .enumerate()
            .map(|(node, p)| free(node).then_some(*p))
            .collect();
        super::ordering::nested_dissection(&placed, &neighbours)
            .into_iter()
            .flat_map(|node| self.index[node].into_iter().filter(|&i| i != usize::MAX))
            .collect()
    }

    /// Whether the analysis holds for `matrix` and `held`: the same blocks
    /// and the same held coordinates.
    pub fn matches(&self, matrix: &BlockMatrix, held: &[Held]) -> bool {
        // On the GPU, an analysis serves every matrix its pattern covers.
        #[cfg(feature = "cuda")]
        if let Some(pattern) = &self.gpu {
            return self.held == held && pattern.covers(matrix);
        }
        self.held == held
            && self.fixed.matches(matrix)
            && self.extra_blocks.len() == matrix.extra_block_count()
            && self.extra_blocks.iter().copied().eq(matrix.extra_keys())
    }

    /// The order of elimination the analysis was asked for.
    pub fn ordering(&self) -> Ordering {
        self.ordering
    }

    /// Number of coordinates solved for.
    pub fn free_coordinates(&self) -> usize {
        self.count
    }

    /// Each entry of the lower triangle of the free–free part of `matrix`,
    /// as its row, its column and its value, in the order of the matrix's
    /// blocks.
    fn visit_lower(&self, matrix: &BlockMatrix, mut visit: impl FnMut(usize, usize, f64)) {
        for (row, column, block) in matrix.blocks() {
            for a in 0..3 {
                for b in 0..3 {
                    let (i, j) = (self.index[row][a], self.index[column][b]);
                    if i != usize::MAX && j != usize::MAX && i >= j {
                        visit(i, j, block[(a, b)]);
                    }
                }
            }
        }
    }

    /// Lower triangle of the free–free part of a matrix the analysis
    /// [matches](Self::matches), in compressed columns.
    fn lower_triangle(&self, matrix: &BlockMatrix) -> Option<SparseColMat<usize, f64>> {
        let (structure, order) = self.structure.as_ref()?;
        let mut values = Vec::with_capacity(structure.row_idx().len());
        self.visit_lower(matrix, |_, _, value| values.push(value));
        SparseColMat::new_from_argsort(structure.clone(), order, &values).ok()
    }

    /// Solves `K d = b` on the free coordinates for a matrix the analysis
    /// [matches](Self::matches). Returns `None` when `K` restricted to the
    /// free coordinates is not positive definite (or cannot be factorised
    /// for any other reason).
    pub fn solve(&self, matrix: &BlockMatrix, rhs: &[Vector3<f64>]) -> Option<Vec<Vector3<f64>>> {
        self.factorise(matrix)?.solve(rhs)
    }

    /// The numeric factorisation of a matrix the analysis
    /// [matches](Self::matches), kept to solve with many right-hand sides.
    /// `None` when `K` restricted to the free coordinates is not positive
    /// definite (or cannot be factorised for any other reason).
    pub fn factorise(&self, matrix: &BlockMatrix) -> Option<Factor> {
        #[cfg(feature = "cuda")]
        if let Some(pattern) = &self.gpu {
            let numeric = match pattern.factorise(matrix, &self.index, self.count) {
                gpu::Outcome::Factor(factor) => Numeric::Gpu(factor),
                gpu::Outcome::NotPositiveDefinite | gpu::Outcome::Cpu(None) => return None,
                gpu::Outcome::Cpu(Some(factor)) => Numeric::Default(factor),
            };
            return Some(Factor {
                index: self.index.clone(),
                count: self.count,
                factor: Some(numeric),
            });
        }
        let factor = match &self.symbolic {
            None => None,
            Some(symbolic) => {
                let sparse = self.lower_triangle(matrix)?;
                counters::count(Counter::Factorisations);
                let started = Instant::now();
                let factor = match symbolic {
                    Symbolic::Default(symbolic) => {
                        Llt::try_new_with_symbolic(symbolic.clone(), sparse.as_ref(), Side::Lower)
                            .ok()
                            .map(Numeric::Default)
                    }
                    Symbolic::Ordered(symbolic) => {
                        factorise_ordered(symbolic, &sparse).map(|values| Numeric::Ordered {
                            symbolic: Arc::clone(symbolic),
                            values,
                        })
                    }
                };
                counters::add(
                    Counter::FactorisationNanos,
                    started.elapsed().as_nanos() as u64,
                );
                let factor = factor?;
                // Lane GPU3: the matrix's condition, when asked for
                // (`KENOMA_CONDITION`); nothing changes.
                if condition::wanted() {
                    report_condition(&sparse, &factor);
                }
                Some(factor)
            }
        };
        Some(Factor {
            index: self.index.clone(),
            count: self.count,
            factor,
        })
    }
}

/// A matrix kept on the GPU for factorisations with shifts of its diagonal
/// ([`DirectSolver::shift_base`]); never made on the CPU.
pub struct ShiftBase {
    #[cfg(feature = "cuda")]
    base: biomech_cuda::ShiftBase,
    #[cfg(not(feature = "cuda"))]
    _never: std::convert::Infallible,
}

impl DirectSolver {
    /// `matrix` (which the analysis must [match](Self::matches)) kept on the
    /// GPU for factorisations with a shift of its diagonal,
    /// `size · weights[node]` (or `size`) on each free coordinate, as the
    /// search's Levenberg–Marquardt tries add it: each try then forms its
    /// matrix on the GPU instead of copying it there (lane GPU2). `None` on
    /// the CPU, and when the GPU cannot keep it.
    pub fn shift_base(&self, matrix: &BlockMatrix, weights: Option<&[f64]>) -> Option<ShiftBase> {
        #[cfg(feature = "cuda")]
        if let Some(pattern) = &self.gpu {
            return pattern
                .shift_base(matrix, &self.index, weights)
                .map(|base| ShiftBase { base });
        }
        let _ = (matrix, weights);
        None
    }

    /// The factor of `base`'s matrix with its shift of `size`: the factor
    /// [`Self::factorise`] gives of the shifted matrix. The outer `None`
    /// when the GPU failed (the shifted matrix must then be factorised as
    /// usual); the inner when it is not positive definite.
    pub fn factorise_shifted(&self, base: &ShiftBase, size: f64) -> Option<Option<Factor>> {
        #[cfg(feature = "cuda")]
        if let Some(pattern) = &self.gpu {
            let numeric = match pattern.factorise_shifted(&base.base, size)? {
                gpu::Outcome::Factor(factor) => Numeric::Gpu(factor),
                gpu::Outcome::NotPositiveDefinite | gpu::Outcome::Cpu(None) => return Some(None),
                gpu::Outcome::Cpu(Some(factor)) => Numeric::Default(factor),
            };
            return Some(Some(Factor {
                index: self.index.clone(),
                count: self.count,
                factor: Some(numeric),
            }));
        }
        let _ = (base, size);
        None
    }
}

/// Prints the condition of the matrix whose `lower` triangle `factor` is
/// the factor of ([`condition`]).
fn report_condition(lower: &SparseColMat<usize, f64>, factor: &Numeric) {
    match factor {
        Numeric::Default(llt) => condition::report(lower, &|column| llt.solve_in_place(column)),
        Numeric::Ordered { symbolic, values } => condition::report(lower, &|column| {
            let mut buffer = MemBuffer::new(symbolic.solve_in_place_scratch::<f64>(1, Par::Seq));
            LltRef::<'_, usize, f64>::new(symbolic, values).solve_in_place_with_conj(
                Conj::No,
                column.as_mut(),
                Par::Seq,
                MemStack::new(&mut buffer),
            );
        }),
        #[cfg(feature = "cuda")]
        Numeric::Gpu(_) => {}
    }
}

/// The values of `L` in `L Lᵀ` for the `lower` triangle of a matrix
/// analysed with a given order, or `None` when it is not positive definite.
fn factorise_ordered(
    symbolic: &SymbolicCholesky<usize>,
    lower: &SparseColMat<usize, f64>,
) -> Option<Vec<f64>> {
    let mut values = vec![0.0; symbolic.len_val()];
    let mut buffer = MemBuffer::try_new(
        symbolic.factorize_numeric_llt_scratch::<f64>(Par::Seq, Default::default()),
    )
    .ok()?;
    symbolic
        .factorize_numeric_llt::<f64>(
            &mut values,
            lower.as_ref(),
            Side::Lower,
            Default::default(),
            Par::Seq,
            MemStack::new(&mut buffer),
            Default::default(),
        )
        .ok()?;
    Some(values)
}

/// [`FactorSizes`] of `matrix` with `held` coordinates and the nodes at
/// `positions`. `None` when an analysis fails.
pub fn factor_sizes(
    matrix: &BlockMatrix,
    held: &[Held],
    positions: &[Vector3<f64>],
) -> Option<FactorSizes> {
    let solver = DirectSolver::analyse(matrix, held)?;
    let (structure, _) = solver.structure.as_ref()?;
    let size = |ordering: SymmetricOrdering<'_, usize>| {
        factorize_symbolic_cholesky(
            structure.as_ref(),
            Side::Lower,
            ordering,
            Default::default(),
        )
        .ok()
        .map(|symbolic| symbolic.len_val())
    };
    let permutation = solver.dissection(matrix, positions);
    let inverse = inverse_permutation(&permutation);
    let free = |node: usize| solver.index[node].iter().any(|&i| i != usize::MAX);
    let mut interface = vec![false; held.len()];
    for (row, column) in matrix.extra_keys() {
        for node in [row, column] {
            interface[node] = free(node);
        }
    }
    Some(FactorSizes {
        free: solver.count,
        matrix: structure.row_idx().len(),
        minimum_degree: size(SymmetricOrdering::Amd)?,
        nested_dissection: size(SymmetricOrdering::Custom(faer::perm::PermRef::new_checked(
            &permutation,
            &inverse,
            solver.count,
        )))?,
        interface_nodes: interface.iter().filter(|&&flag| flag).count(),
    })
}

/// `inverse[permutation[k]] = k`.
fn inverse_permutation(permutation: &[usize]) -> Vec<usize> {
    let mut inverse = vec![0; permutation.len()];
    for (position, &coordinate) in permutation.iter().enumerate() {
        inverse[coordinate] = position;
    }
    inverse
}

/// A numeric factorisation, as [`Symbolic`] made it.
enum Numeric {
    Default(Llt<usize, f64>),
    Ordered {
        symbolic: Arc<SymbolicCholesky<usize>>,
        values: Vec<f64>,
    },
    /// Factorised on the GPU.
    #[cfg(feature = "cuda")]
    Gpu(biomech_cuda::Factor),
}

/// A factorised matrix ([`DirectSolver::factorise`]).
pub struct Factor {
    index: Vec<[usize; 3]>,
    count: usize,
    /// `None` when nothing is free.
    factor: Option<Numeric>,
}

impl Factor {
    /// Solves `K d = b` on the free coordinates; zero on the held ones.
    /// `None` when `b` has the wrong length or the solution is not finite.
    pub fn solve(&self, rhs: &[Vector3<f64>]) -> Option<Vec<Vector3<f64>>> {
        if rhs.len() != self.index.len() {
            return None;
        }
        let Some(factor) = &self.factor else {
            return Some(vec![Vector3::zeros(); rhs.len()]);
        };
        #[cfg(feature = "cuda")]
        if let Numeric::Gpu(factor) = factor {
            return self.solve_on_gpu(factor, rhs);
        }
        let mut solution = Mat::<f64>::zeros(self.count, 1);
        for (node, value) in rhs.iter().enumerate() {
            for axis in 0..3 {
                if self.index[node][axis] != usize::MAX {
                    solution[(self.index[node][axis], 0)] = value[axis];
                }
            }
        }
        match factor {
            Numeric::Default(factor) => factor.solve_in_place(&mut solution),
            Numeric::Ordered { symbolic, values } => {
                let mut buffer =
                    MemBuffer::new(symbolic.solve_in_place_scratch::<f64>(1, Par::Seq));
                LltRef::<'_, usize, f64>::new(symbolic, values).solve_in_place_with_conj(
                    Conj::No,
                    solution.as_mut(),
                    Par::Seq,
                    MemStack::new(&mut buffer),
                );
            }
            #[cfg(feature = "cuda")]
            Numeric::Gpu(_) => return None,
        }
        let mut out = vec![Vector3::zeros(); rhs.len()];
        for (node, value) in out.iter_mut().enumerate() {
            for axis in 0..3 {
                if self.index[node][axis] != usize::MAX {
                    value[axis] = solution[(self.index[node][axis], 0)];
                }
            }
        }
        out.iter()
            .all(|v| v.iter().all(|c| c.is_finite()))
            .then_some(out)
    }
}

#[cfg(feature = "cuda")]
impl Factor {
    /// [`Self::solve`] with a factor on the GPU.
    fn solve_on_gpu(
        &self,
        factor: &biomech_cuda::Factor,
        rhs: &[Vector3<f64>],
    ) -> Option<Vec<Vector3<f64>>> {
        let mut free = vec![0.0; self.count];
        for (node, value) in rhs.iter().enumerate() {
            for axis in 0..3 {
                if let Some(slot) = free.get_mut(self.index[node][axis]) {
                    *slot = value[axis];
                }
            }
        }
        let solution = match factor.solve(&free) {
            Ok(solution) => solution,
            Err(error) => {
                gpu::warn(&format!("a solve on the GPU failed ({error})"));
                return None;
            }
        };
        let mut out = vec![Vector3::zeros(); rhs.len()];
        for (node, value) in out.iter_mut().enumerate() {
            for axis in 0..3 {
                if let Some(&x) = solution.get(self.index[node][axis]) {
                    value[axis] = x;
                }
            }
        }
        out.iter()
            .all(|v| v.iter().all(|c| c.is_finite()))
            .then_some(out)
    }
}

/// Solves `K d = b` on the free coordinates by Cholesky factorisation,
/// analysing the pattern afresh. Returns `None` when `K` restricted to the
/// free coordinates is not positive definite (or cannot be factorised for
/// any other reason).
pub fn solve(
    matrix: &BlockMatrix,
    rhs: &[Vector3<f64>],
    held: &[Held],
) -> Option<Vec<Vector3<f64>>> {
    DirectSolver::analyse(matrix, held)?.solve(matrix, rhs)
}

#[cfg(test)]
mod tests {
    use faer::sparse::Triplet;
    use nalgebra::Matrix3;

    use super::*;

    #[test]
    fn the_kept_order_gives_the_factor_of_sorted_triplets_bit_for_bit() {
        // A check of the CPU's own factorisation: on the CPU back end
        // whatever `KENOMA_SOLVER` selects.
        super::super::backend::on_this_thread(
            super::super::backend::SolverBackend::Cpu,
            the_kept_order_gives_the_factor_of_sorted_triplets_bit_for_bit_on_the_cpu,
        );
    }

    /// Lane GPU3: an analysis is of its fixed pattern itself, not only of
    /// its number of blocks. Two matrices with as many blocks in different
    /// places, and the same blocks outside them, used to be taken for one
    /// pattern, and the second factorised with the first's order of
    /// entries: a different matrix, without any sign.
    #[test]
    fn an_analysis_matches_only_its_own_fixed_pattern() {
        super::super::backend::on_this_thread(
            super::super::backend::SolverBackend::Cpu,
            an_analysis_matches_only_its_own_fixed_pattern_on_the_cpu,
        );
    }

    fn an_analysis_matches_only_its_own_fixed_pattern_on_the_cpu() {
        let count = 12;
        let links_a: Vec<[usize; 2]> = (0..count - 1).map(|n| [n, n + 1]).collect();
        // As many links, one of them elsewhere.
        let mut links_b = links_a.clone();
        links_b[5] = [2, 9];
        let make = |links: &[[usize; 2]]| {
            let mut matrix = BlockMatrix::for_elements(count, links);
            for node in 0..count {
                matrix.add(node, node, &(Matrix3::identity() * 40.0));
            }
            for (k, [a, b]) in links.iter().enumerate() {
                let link = Matrix3::from_fn(|i, j| ((k * 7 + 3 * i + j) % 5) as f64 * 0.3 - 0.6);
                matrix.add(*a, *b, &link);
                matrix.add(*b, *a, &link.transpose());
            }
            matrix
        };
        let (first, second) = (make(&links_a), make(&links_b));
        assert_eq!(first.pattern_block_count(), second.pattern_block_count());
        assert_eq!(first.extra_block_count(), second.extra_block_count());
        let held = vec![[false; 3]; count];
        let Some(solver) = DirectSolver::analyse(&first, &held) else {
            panic!("the analysis succeeds");
        };
        assert!(solver.matches(&first, &held));
        assert!(!solver.matches(&second, &held));
        // The second's own analysis solves it as a fresh one does.
        let rhs: Vec<Vector3<f64>> = (0..count)
            .map(|n| Vector3::new(n as f64, 1.0, -0.5 * n as f64))
            .collect();
        let (Some(own), Some(fresh)) = (
            DirectSolver::analyse(&second, &held).and_then(|s| s.solve(&second, &rhs)),
            solve(&second, &rhs, &held),
        ) else {
            panic!("both solve");
        };
        assert!(own.iter().zip(&fresh).all(|(a, b)| a == b));
        let residual = second
            .multiply(&own)
            .iter()
            .zip(&rhs)
            .map(|(k, b)| (k - b).norm())
            .fold(0.0, f64::max);
        assert!(residual < 1e-9);
    }

    fn the_kept_order_gives_the_factor_of_sorted_triplets_bit_for_bit_on_the_cpu() {
        // A chain of nodes, stiff on its diagonal, with couplings inside
        // its pattern and outside it, one node partly held. The solution
        // through the kept order of the entries is the solution through
        // triplets sorted afresh, to the last bit, for two matrices of the
        // same pattern.
        let count = 30;
        let links: Vec<[usize; 2]> = (0..count - 1).map(|n| [n, n + 1]).collect();
        let mut held = vec![[false; 3]; count];
        held[4] = [true, false, true];
        let mut state: u64 = 99;
        let mut next = move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 11) as f64 / (1u64 << 53) as f64 - 0.5
        };
        let mut matrix = |scale: f64| {
            let mut matrix = BlockMatrix::for_elements(count, &links);
            for node in 0..count {
                matrix.add(node, node, &(Matrix3::identity() * (40.0 * scale)));
            }
            for [a, b] in links.iter().copied().chain([[2, 17], [5, 29], [11, 23]]) {
                let link = Matrix3::from_fn(|_, _| next() * scale);
                matrix.add(a, b, &link);
                matrix.add(b, a, &link.transpose());
            }
            matrix
        };
        let first = matrix(1.0);
        let second = matrix(1.7);
        assert!(first.extra_block_count() > 0);
        let rhs: Vec<Vector3<f64>> = (0..count)
            .map(|n| Vector3::new(n as f64, 1.0, -0.5 * n as f64))
            .collect();
        let Some(solver) = DirectSolver::analyse(&first, &held) else {
            panic!("the analysis succeeds");
        };
        for matrix in [&first, &second] {
            assert!(solver.matches(matrix, &held));
            let mut triplets = Vec::new();
            solver.visit_lower(matrix, |i, j, value| {
                triplets.push(Triplet::new(i, j, value))
            });
            let sorted = SparseColMat::<usize, f64>::try_new_from_triplets(
                solver.count,
                solver.count,
                &triplets,
            );
            let (Ok(sorted), Some(kept)) = (sorted, solver.lower_triangle(matrix)) else {
                panic!("both matrices are built");
            };
            assert_eq!(sorted.symbolic().col_ptr(), kept.symbolic().col_ptr());
            assert_eq!(sorted.symbolic().row_idx(), kept.symbolic().row_idx());
            let bits = |values: &[f64]| values.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
            assert_eq!(bits(sorted.val()), bits(kept.val()));
            let Some(Symbolic::Default(symbolic)) = &solver.symbolic else {
                panic!("coordinates are free");
            };
            let Ok(factor) =
                Llt::try_new_with_symbolic(symbolic.clone(), sorted.as_ref(), Side::Lower)
            else {
                panic!("the matrix is positive definite");
            };
            let reference = Factor {
                index: solver.index.clone(),
                count: solver.count,
                factor: Some(Numeric::Default(factor)),
            }
            .solve(&rhs);
            let (Some(reference), Some(found)) = (reference, solver.solve(matrix, &rhs)) else {
                panic!("both solve");
            };
            for (a, b) in reference.iter().zip(&found) {
                for axis in 0..3 {
                    assert_eq!(a[axis].to_bits(), b[axis].to_bits());
                }
            }
        }
    }
}
