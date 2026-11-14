//! Direct solution of the tissue's linear systems by sparse Cholesky
//! factorisation (the `faer` crate). Native builds only.
//!
//! Conjugate gradients need thousands of iterations on these systems because
//! the bulk modulus is tens of thousands of times the shear modulus. A direct
//! factorisation is insensitive to that, and also tells us whether the
//! matrix is positive definite: the factorisation fails if it is not.

use faer::linalg::solvers::Solve;
use faer::sparse::linalg::solvers::{Llt, SymbolicLlt};
use faer::sparse::{SparseColMat, Triplet};
use faer::{Mat, Side};
use nalgebra::Vector3;

use super::sparse::{BlockMatrix, Held};

/// Solves `K d = b` on the free coordinates by Cholesky factorisation.
/// Returns `None` when `K` restricted to the free coordinates is not positive
/// definite (or cannot be factorised for any other reason).
pub fn solve(
    matrix: &BlockMatrix,
    rhs: &[Vector3<f64>],
    held: &[Held],
) -> Option<Vec<Vector3<f64>>> {
    // Number the free coordinates.
    let mut index = vec![[usize::MAX; 3]; rhs.len()];
    let mut count = 0;
    for (node, flags) in held.iter().enumerate() {
        for axis in 0..3 {
            if !flags[axis] {
                index[node][axis] = count;
                count += 1;
            }
        }
    }
    if count == 0 {
        return Some(vec![Vector3::zeros(); rhs.len()]);
    }
    // Lower triangle of the free–free part.
    let mut triplets = Vec::new();
    for (row, column, block) in matrix.blocks() {
        for a in 0..3 {
            for b in 0..3 {
                let (i, j) = (index[row][a], index[column][b]);
                if i != usize::MAX && j != usize::MAX && i >= j {
                    triplets.push(Triplet::new(i, j, block[(a, b)]));
                }
            }
        }
    }
    let sparse = SparseColMat::<usize, f64>::try_new_from_triplets(count, count, &triplets).ok()?;
    let symbolic = SymbolicLlt::try_new(sparse.symbolic(), Side::Lower).ok()?;
    let factor = Llt::try_new_with_symbolic(symbolic, sparse.as_ref(), Side::Lower).ok()?;
    let mut solution = Mat::<f64>::zeros(count, 1);
    for (node, value) in rhs.iter().enumerate() {
        for axis in 0..3 {
            if index[node][axis] != usize::MAX {
                solution[(index[node][axis], 0)] = value[axis];
            }
        }
    }
    factor.solve_in_place(&mut solution);
    let mut out = vec![Vector3::zeros(); rhs.len()];
    for (node, value) in out.iter_mut().enumerate() {
        for axis in 0..3 {
            if index[node][axis] != usize::MAX {
                value[axis] = solution[(index[node][axis], 0)];
            }
        }
    }
    out.iter()
        .all(|v| v.iter().all(|c| c.is_finite()))
        .then_some(out)
}
