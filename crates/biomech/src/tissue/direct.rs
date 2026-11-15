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

use faer::linalg::solvers::Solve;
use faer::sparse::linalg::solvers::{Llt, SymbolicLlt};
use faer::sparse::{SparseColMat, Triplet};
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
            held: held.to_vec(),
            pattern_blocks: matrix.pattern_block_count(),
            extra_blocks: matrix.extra_blocks(),
        };
        if count > 0 {
            let sparse = solver.lower_triangle(matrix)?;
            solver.symbolic = Some(SymbolicLlt::try_new(sparse.symbolic(), Side::Lower).ok()?);
        }
        Some(solver)
    }

    /// Whether the analysis holds for `matrix` and `held`: the same blocks
    /// and the same held coordinates.
    pub fn matches(&self, matrix: &BlockMatrix, held: &[Held]) -> bool {
        self.held == held
            && self.pattern_blocks == matrix.pattern_block_count()
            && self.extra_blocks == matrix.extra_blocks()
    }

    /// Number of coordinates solved for.
    pub fn free_coordinates(&self) -> usize {
        self.count
    }

    /// Lower triangle of the free–free part of `matrix`.
    fn lower_triangle(&self, matrix: &BlockMatrix) -> Option<SparseColMat<usize, f64>> {
        let mut triplets = Vec::new();
        for (row, column, block) in matrix.blocks() {
            for a in 0..3 {
                for b in 0..3 {
                    let (i, j) = (self.index[row][a], self.index[column][b]);
                    if i != usize::MAX && j != usize::MAX && i >= j {
                        triplets.push(Triplet::new(i, j, block[(a, b)]));
                    }
                }
            }
        }
        SparseColMat::<usize, f64>::try_new_from_triplets(self.count, self.count, &triplets).ok()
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
