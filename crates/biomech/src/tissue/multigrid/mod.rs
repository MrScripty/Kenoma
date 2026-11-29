//! An iterative solver for the tissue's linear systems: conjugate gradients
//! preconditioned by a smoothed-aggregation algebraic multigrid, a toggle
//! beside the direct factorisation ([`super::newton::LinearSolver`]).
//!
//! The direct factorisation's cost grows as the number of unknowns to the
//! power 2.2–2.3 on the tissue's lattices (round R12c), so halving the cell
//! costs 65–100 times as much in the solve. A multigrid cycle costs a fixed
//! number of products with the matrix, so its cost grows with the number of
//! unknowns; what it needs to be useful is a rate of convergence that does
//! not grow with refinement either. The method and its limits are set out
//! in `docs/plans/accurate-arm-baseline/reports/p4-multigrid.md`.
//!
//! - [`hierarchy`]: the levels, built from the matrix and its near-null
//!   space by smoothed aggregation (`vanek-mandel-brezina-1996`), and the
//!   V-cycle with a Chebyshev smoother (`adams2003-chebyshev`).
//! - [`krylov`]: conjugate gradients truncated at negative curvature
//!   (`steihaug-1983`), MINRES for saddle points (`paige-saunders-1975`),
//!   and the cycle as a stationary iteration, to measure its rate.
//! - [`mixed`]: the same multigrid inside a block preconditioner for the
//!   brick's displacement–pressure form, a prototype.
//! - [`forcing`]: the linear tolerance of each Newton iteration, chosen
//!   from the progress of the nonlinear residual (`eisenstat-walker-1996`).
//!
//! Everything here is plain Rust without a dependency beyond the crate's,
//! so it builds for the browser too; with the crate's `parallel` feature
//! the products, smoothing and setup run on several threads and give the
//! same numbers bit for bit.

pub mod csr;
pub mod forcing;
pub mod hierarchy;
pub mod krylov;
pub mod mixed;
mod par;
pub mod record;
pub(crate) mod step;

use nalgebra::Vector3;

pub use csr::Csr;
pub use hierarchy::{Complexity, Hierarchy, MultigridError, MultigridOptions};
pub use krylov::KrylovReport;

use super::sparse::{BlockMatrix, Held};

/// The six rigid motions of the nodes at `positions`, about their centroid,
/// as the near-null space of a stiffness (row-major: one row per
/// coordinate `3 n + axis`, six columns), zero on held coordinates.
pub fn rigid_motions(positions: &[Vector3<f64>], held: &[Held]) -> Vec<f64> {
    let count = positions.len().max(1) as f64;
    let centre = positions.iter().sum::<Vector3<f64>>() / count;
    let mut null = vec![0.0; positions.len() * 18];
    for (node, p) in positions.iter().enumerate() {
        let d = p - centre;
        // Translations, then rotations about x, y and z.
        let rows = [
            [1.0, 0.0, 0.0, 0.0, d.z, -d.y],
            [0.0, 1.0, 0.0, -d.z, 0.0, d.x],
            [0.0, 0.0, 1.0, d.y, -d.x, 0.0],
        ];
        for (axis, row) in rows.iter().enumerate() {
            if held.get(node).is_some_and(|flags| flags[axis]) {
                continue;
            }
            let start = (3 * node + axis) * 6;
            null[start..start + 6].copy_from_slice(row);
        }
    }
    null
}

/// The multigrid hierarchy for a stiffness `matrix` with `held` coordinates
/// decoupled, its nodes at `positions` (for the rigid motions).
pub fn stiffness_hierarchy(
    matrix: &BlockMatrix,
    held: &[Held],
    positions: &[Vector3<f64>],
    options: &MultigridOptions,
) -> Result<Hierarchy, MultigridError> {
    let a = Csr::from_blocks(matrix, held);
    let starts: Vec<usize> = (0..=matrix.node_count()).map(|node| 3 * node).collect();
    Hierarchy::new(a, starts, rigid_motions(positions, held), 6, options)
}

/// Flattens node vectors to coordinates, zero on the held ones.
pub fn flatten(vectors: &[Vector3<f64>], held: &[Held]) -> Vec<f64> {
    let mut flat = Vec::with_capacity(3 * vectors.len());
    for (node, v) in vectors.iter().enumerate() {
        for axis in 0..3 {
            let is_held = held.get(node).is_some_and(|flags| flags[axis]);
            flat.push(if is_held { 0.0 } else { v[axis] });
        }
    }
    flat
}

/// Node vectors from coordinates.
pub fn unflatten(flat: &[f64]) -> Vec<Vector3<f64>> {
    flat.chunks_exact(3)
        .map(|c| Vector3::new(c[0], c[1], c[2]))
        .collect()
}

/// Solves `K d = b` on the free coordinates by conjugate gradients
/// preconditioned with one V-cycle of `hierarchy` (made for `K` by
/// [`stiffness_hierarchy`]), to a relative residual of `tolerance`. The
/// held coordinates of the result are zero. The iteration stops at negative
/// curvature as [`krylov::conjugate_gradient`] does.
pub fn solve(
    hierarchy: &Hierarchy,
    rhs: &[Vector3<f64>],
    held: &[Held],
    tolerance: f64,
    max_iterations: usize,
) -> (Vec<Vector3<f64>>, KrylovReport) {
    let b = flatten(rhs, held);
    let precondition = |r: &[f64], z: &mut [f64]| hierarchy.apply(r, z);
    let Some(a) = hierarchy.matrix() else {
        return (
            vec![Vector3::zeros(); rhs.len()],
            KrylovReport {
                iterations: 0,
                relative_residual: 0.0,
                truncated: false,
                preconditioner_failed: false,
                converged: true,
            },
        );
    };
    let (x, report) = krylov::conjugate_gradient(a, &b, &precondition, tolerance, max_iterations);
    (unflatten(&x), report)
}

#[cfg(test)]
mod tests;
