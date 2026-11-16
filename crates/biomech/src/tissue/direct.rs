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

use faer::linalg::solvers::Solve;
use faer::sparse::linalg::solvers::{Llt, SymbolicLlt};
use faer::sparse::{Argsort, Pair, SparseColMat, SymbolicSparseColMat};
use faer::{Mat, Side};
use nalgebra::Vector3;

use super::sparse::{BlockMatrix, Held};

/// The symbolic factorisation of every matrix with one pattern of blocks and
/// one set of held coordinates.
pub struct DirectSolver {
    /// Number of each free coordinate, `usize::MAX` for a held one.
    index: Vec<[usize; 3]>,
    /// Number of free coordinates.
    count: usize,
    /// `None` when nothing is free.
    symbolic: Option<SymbolicLlt<usize>>,
    /// The pattern of the lower triangle of the free–free part, and the
    /// order its entries, as [`Self::lower_values`] reads them, take in it.
    structure: Option<(SymbolicSparseColMat<usize>, Argsort<usize>)>,
    /// What the analysis was made for.
    held: Vec<Held>,
    pattern_blocks: usize,
    extra_blocks: Vec<(usize, usize)>,
}

impl DirectSolver {
    /// Analyses the pattern of `matrix` with the coordinates `held` left
    /// out. `None` if the analysis fails.
    pub fn analyse(matrix: &BlockMatrix, held: &[Held]) -> Option<Self> {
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
            pattern_blocks: matrix.pattern_block_count(),
            extra_blocks: matrix.extra_blocks(),
        };
        if count > 0 {
            let mut pairs = Vec::new();
            solver.visit_lower(matrix, |row, column, _| {
                pairs.push(Pair::new(row, column));
            });
            let (structure, order) =
                SymbolicSparseColMat::try_new_from_indices(count, count, &pairs).ok()?;
            solver.symbolic = Some(SymbolicLlt::try_new(structure.as_ref(), Side::Lower).ok()?);
            solver.structure = Some((structure, order));
        }
        Some(solver)
    }

    /// Whether the analysis holds for `matrix` and `held`: the same blocks
    /// and the same held coordinates.
    pub fn matches(&self, matrix: &BlockMatrix, held: &[Held]) -> bool {
        self.held == held
            && self.pattern_blocks == matrix.pattern_block_count()
            && self.extra_blocks.len() == matrix.extra_block_count()
            && self.extra_blocks.iter().copied().eq(matrix.extra_keys())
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
        let factor = match &self.symbolic {
            None => None,
            Some(symbolic) => {
                let sparse = self.lower_triangle(matrix)?;
                Some(
                    Llt::try_new_with_symbolic(symbolic.clone(), sparse.as_ref(), Side::Lower)
                        .ok()?,
                )
            }
        };
        Some(Factor {
            index: self.index.clone(),
            count: self.count,
            factor,
        })
    }
}

/// A factorised matrix ([`DirectSolver::factorise`]).
pub struct Factor {
    index: Vec<[usize; 3]>,
    count: usize,
    /// `None` when nothing is free.
    factor: Option<Llt<usize, f64>>,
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
        let mut solution = Mat::<f64>::zeros(self.count, 1);
        for (node, value) in rhs.iter().enumerate() {
            for axis in 0..3 {
                if self.index[node][axis] != usize::MAX {
                    solution[(self.index[node][axis], 0)] = value[axis];
                }
            }
        }
        factor.solve_in_place(&mut solution);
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
            let Some(symbolic) = &solver.symbolic else {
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
                factor: Some(factor),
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
