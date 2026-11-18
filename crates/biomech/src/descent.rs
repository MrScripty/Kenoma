//! Steepest descent and Gauss–Seidel for the tissue's linear systems.
//!
//! The simulator solves these systems by conjugate gradients
//! ([`crate::tissue::sparse::conjugate_gradient`]) or by direct factorisation.
//! Steepest descent is the plain method conjugate gradients improve on, kept
//! here as the baseline they are measured against: at every iteration it steps
//! along the residual, the direction in which the energy `½ xᵀK x − bᵀx` falls
//! fastest, as far as the lowest point on that line (Shewchuk 1994, *An
//! introduction to the conjugate gradient method without the agonizing pain*,
//! section 4). Gauss–Seidel, node by node, is the relaxation that
//! position-based methods use, kept as the baseline that shows what a fixed
//! number of sweeps leaves undone.

use nalgebra::Vector3;

use crate::tissue::sparse::{BlockMatrix, Held, LinearReport};

fn mask(vector: &mut [Vector3<f64>], held: &[Held]) {
    for (value, flags) in vector.iter_mut().zip(held) {
        for axis in 0..3 {
            if flags[axis] {
                value[axis] = 0.0;
            }
        }
    }
}

fn dot(a: &[Vector3<f64>], b: &[Vector3<f64>]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x.dot(y)).sum()
}

/// Solves `K d = b` on the free coordinates by steepest descent from `d = 0`,
/// stopping after `max_iterations` or when the residual norm falls to
/// `relative_tolerance` times the norm of `b`.
///
/// If the residual is a direction of non-positive curvature (the matrix is not
/// positive definite), the iteration stops and reports `truncated`.
pub fn steepest_descent(
    matrix: &BlockMatrix,
    rhs: &[Vector3<f64>],
    held: &[Held],
    relative_tolerance: f64,
    max_iterations: usize,
) -> (Vec<Vector3<f64>>, LinearReport) {
    let mut residual = rhs.to_vec();
    mask(&mut residual, held);
    let b_norm = dot(&residual, &residual).sqrt();
    let mut x = vec![Vector3::zeros(); rhs.len()];
    let mut report = LinearReport {
        iterations: 0,
        relative_residual: if b_norm == 0.0 { 0.0 } else { 1.0 },
        truncated: false,
    };
    if b_norm == 0.0 {
        return (x, report);
    }
    for iteration in 0..max_iterations {
        if report.relative_residual <= relative_tolerance {
            break;
        }
        let mut k_residual = matrix.multiply(&residual);
        mask(&mut k_residual, held);
        let curvature = dot(&residual, &k_residual);
        if curvature.is_nan() || curvature <= 0.0 {
            report.truncated = true;
            break;
        }
        // The lowest point along the residual: where the new residual is at
        // right angles to the old one.
        let step = dot(&residual, &residual) / curvature;
        for node in 0..x.len() {
            x[node] += residual[node] * step;
            residual[node] -= k_residual[node] * step;
        }
        report.iterations = iteration + 1;
        report.relative_residual = dot(&residual, &residual).sqrt() / b_norm;
    }
    (x, report)
}

/// Solves `K d = b` on the free coordinates by node-by-node Gauss–Seidel from
/// `d = 0`, for exactly `sweeps` sweeps or until the residual norm falls to
/// `relative_tolerance` times the norm of `b`.
///
/// One sweep visits the nodes in order and moves each to where the forces on
/// it balance, its neighbours held where they are: `d_i ← d_i + K_ii⁻¹ r_i`
/// with `r_i` the residual at node `i` as it stands at that moment. This is
/// the relaxation that position-based simulation methods run on their
/// constraints (Macklin, Müller & Chentanez 2016, *XPBD*, section 4), kept
/// here as the baseline that shows what a fixed number of sweeps leaves
/// undone. A node block that is not positive definite on its free
/// coordinates stops the iteration and is reported as `truncated`.
pub fn gauss_seidel(
    matrix: &BlockMatrix,
    rhs: &[Vector3<f64>],
    held: &[Held],
    relative_tolerance: f64,
    sweeps: usize,
) -> (Vec<Vector3<f64>>, LinearReport) {
    let count = rhs.len();
    let mut rows: Vec<Vec<(usize, nalgebra::Matrix3<f64>)>> = vec![Vec::new(); count];
    for (row, column, block) in matrix.blocks() {
        if let Some(entries) = rows.get_mut(row) {
            entries.push((column, *block));
        }
    }
    let free = |node: usize, axis: usize| !held.get(node).is_some_and(|flags| flags[axis]);
    let mut b = rhs.to_vec();
    mask(&mut b, held);
    let b_norm = dot(&b, &b).sqrt();
    let mut x = vec![Vector3::zeros(); count];
    let mut report = LinearReport {
        iterations: 0,
        relative_residual: if b_norm == 0.0 { 0.0 } else { 1.0 },
        truncated: false,
    };
    if b_norm == 0.0 {
        return (x, report);
    }
    // Each node's block on its free coordinates, inverted once; a held
    // coordinate is decoupled as an identity row.
    let mut inverses = Vec::with_capacity(count);
    for node in 0..count {
        let mut block = matrix.diagonal(node);
        for axis in 0..3 {
            if !free(node, axis) {
                for other in 0..3 {
                    block[(axis, other)] = 0.0;
                    block[(other, axis)] = 0.0;
                }
                block[(axis, axis)] = 1.0;
            }
        }
        match block.cholesky() {
            Some(factor) => inverses.push(factor.inverse()),
            None => {
                report.truncated = true;
                return (x, report);
            }
        }
    }
    let residual_at = |x: &[Vector3<f64>], node: usize| {
        let mut r = b[node];
        for (column, block) in &rows[node] {
            r -= block * x[*column];
        }
        for axis in 0..3 {
            if !free(node, axis) {
                r[axis] = 0.0;
            }
        }
        r
    };
    for sweep in 0..sweeps {
        for node in 0..count {
            let step = inverses[node] * residual_at(&x, node);
            x[node] += step;
        }
        let residual: Vec<Vector3<f64>> = (0..count).map(|node| residual_at(&x, node)).collect();
        report.iterations = sweep + 1;
        report.relative_residual = dot(&residual, &residual).sqrt() / b_norm;
        if report.relative_residual <= relative_tolerance {
            break;
        }
    }
    (x, report)
}

#[cfg(test)]
mod tests {
    use nalgebra::Matrix3;

    use super::*;
    use crate::tissue::sparse::conjugate_gradient;

    /// Two unknowns, the x coordinates of two nodes, coupled by
    /// `[[a, b], [b, a]]`: a bowl whose curvatures are `a + b` and `a − b`.
    fn two_unknowns(a: f64, b: f64) -> (BlockMatrix, [Held; 2]) {
        let mut matrix = BlockMatrix::for_elements(2, &[[0usize, 1]]);
        let only_x = |value: f64| Matrix3::new(value, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        for node in 0..2 {
            matrix.add(node, node, &only_x(a));
            matrix.add(node, 1 - node, &only_x(b));
        }
        (matrix, [[false, true, true]; 2])
    }

    fn x_of(solution: &[Vector3<f64>]) -> [f64; 2] {
        [solution[0].x, solution[1].x]
    }

    #[test]
    fn steps_follow_the_hand_worked_example() {
        // K = [[5, 4], [4, 5]], b = (1.8, 0): the answer is (1, −0.8).
        // Step 1 moves 1/5 of the residual (1.8, 0); step 2 moves 1/5 of (0, −1.44).
        let (matrix, held) = two_unknowns(5.0, 4.0);
        let rhs = [Vector3::new(1.8, 0.0, 0.0), Vector3::zeros()];
        let (one, report) = steepest_descent(&matrix, &rhs, &held, 0.0, 1);
        assert_eq!(report.iterations, 1);
        assert!((x_of(&one)[0] - 0.36).abs() < 1e-12 && x_of(&one)[1].abs() < 1e-12);
        assert!((report.relative_residual - 0.8).abs() < 1e-12);
        let (two, report) = steepest_descent(&matrix, &rhs, &held, 0.0, 2);
        assert!((x_of(&two)[0] - 0.36).abs() < 1e-12 && (x_of(&two)[1] + 0.288).abs() < 1e-12);
        assert!((report.relative_residual - 0.64).abs() < 1e-12);
        // Run to the end, it reaches the answer.
        let (end, report) = steepest_descent(&matrix, &rhs, &held, 1e-12, 1000);
        assert!(!report.truncated && report.relative_residual <= 1e-12);
        assert!((x_of(&end)[0] - 1.0).abs() < 1e-11 && (x_of(&end)[1] + 0.8).abs() < 1e-11);
    }

    #[test]
    fn worst_case_start_shrinks_the_residual_by_the_published_factor_every_step() {
        // From the worst starting point in a bowl whose curvatures are in the
        // ratio κ, every step multiplies the error by (κ − 1)/(κ + 1)
        // (Shewchuk 1994, equation 27 and figure 19).
        for kappa in [2.0, 9.0, 60.0] {
            let (matrix, held) = two_unknowns(0.5 * (kappa + 1.0), 0.5 * (kappa - 1.0));
            let rhs = [
                Vector3::new(2.0 * kappa / (kappa + 1.0), 0.0, 0.0),
                Vector3::zeros(),
            ];
            let factor = (kappa - 1.0) / (kappa + 1.0);
            for steps in 1..=12 {
                let (_, report) = steepest_descent(&matrix, &rhs, &held, 0.0, steps);
                let expected = factor.powi(steps as i32);
                assert!(
                    (report.relative_residual / expected - 1.0).abs() < 1e-10,
                    "κ = {kappa}, step {steps}"
                );
            }
        }
    }

    #[test]
    fn first_step_is_the_first_step_of_conjugate_gradients_which_then_finishes() {
        // With equal diagonal entries the block preconditioner of the
        // conjugate-gradient solver is a multiple of the identity, which
        // leaves its steps those of the plain method.
        let (matrix, held) = two_unknowns(5.0, 4.0);
        let rhs = [Vector3::new(1.8, 0.0, 0.0), Vector3::zeros()];
        let (descent, _) = steepest_descent(&matrix, &rhs, &held, 0.0, 1);
        let (conjugate, _) = conjugate_gradient(&matrix, &rhs, &held, 0.0, 1);
        assert!((descent[0] - conjugate[0]).norm() < 1e-12);
        assert!((descent[1] - conjugate[1]).norm() < 1e-12);
        let (conjugate, report) = conjugate_gradient(&matrix, &rhs, &held, 1e-12, 10);
        assert_eq!(report.iterations, 2);
        assert!((x_of(&conjugate)[0] - 1.0).abs() < 1e-12);
        assert!((x_of(&conjugate)[1] + 0.8).abs() < 1e-12);
    }

    #[test]
    fn held_coordinates_stay_at_zero_and_a_zero_load_needs_no_steps() {
        let (matrix, _) = two_unknowns(3.0, 1.0);
        let rhs = [Vector3::new(1.0, 5.0, -2.0), Vector3::new(0.5, 1.0, 1.0)];
        let held = [[false, true, true], [true, true, true]];
        let (solution, report) = steepest_descent(&matrix, &rhs, &held, 1e-12, 50);
        assert_eq!(solution[1], Vector3::zeros());
        assert_eq!((solution[0].y, solution[0].z), (0.0, 0.0));
        // One free unknown: 3 x = 1, found in one step.
        assert_eq!(report.iterations, 1);
        assert!((solution[0].x - 1.0 / 3.0).abs() < 1e-12);
        let (still, report) = steepest_descent(&matrix, &[Vector3::zeros(); 2], &held, 1e-12, 50);
        assert_eq!(still, vec![Vector3::zeros(); 2]);
        assert_eq!((report.iterations, report.relative_residual), (0, 0.0));
    }

    #[test]
    fn gauss_seidel_follows_the_hand_worked_sweeps_of_two_springs() {
        // A spring of 100 N/m from a wall to node 0, one of 10 000 N/m from
        // node 0 to node 1, and 1 N on node 1. Each sweep sets node 0 to
        // 10 000/10 100 of node 1 and node 1 to node 0 plus 0.1 mm, so node 1
        // follows x ← (100/101) x + 0.1 mm towards 10.1 mm.
        let (soft, stiff) = (100.0, 10_000.0);
        let mut matrix = BlockMatrix::for_elements(2, &[[0usize, 1]]);
        let only_x = |value: f64| Matrix3::new(value, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        matrix.add(0, 0, &only_x(soft + stiff));
        matrix.add(0, 1, &only_x(-stiff));
        matrix.add(1, 0, &only_x(-stiff));
        matrix.add(1, 1, &only_x(stiff));
        let held = [[false, true, true]; 2];
        let rhs = [Vector3::zeros(), Vector3::new(1.0, 0.0, 0.0)];
        for sweeps in [1, 2, 10, 100] {
            let (x, report) = gauss_seidel(&matrix, &rhs, &held, 0.0, sweeps);
            assert_eq!(report.iterations, sweeps);
            let expected = 0.0101 * (1.0 - (100.0f64 / 101.0).powi(sweeps as i32));
            assert!((x[1].x - expected).abs() < 1e-15, "{sweeps}: {}", x[1].x);
            assert!((x[0].x - (x[1].x - 1e-4)).abs() < 1e-15);
            assert_eq!((x[0].y, x[1].z), (0.0, 0.0));
        }
        // Run to a tolerance, it reaches the balance.
        let (x, report) = gauss_seidel(&matrix, &rhs, &held, 1e-12, 100_000);
        assert!(report.relative_residual <= 1e-12 && !report.truncated);
        assert!((x[1].x - 0.0101).abs() < 1e-12 && (x[0].x - 0.01).abs() < 1e-12);
    }

    #[test]
    fn gauss_seidel_stops_on_a_node_that_is_not_positive_definite() {
        let (matrix, held) = two_unknowns(-2.0, 0.0);
        let rhs = [Vector3::new(1.0, 0.0, 0.0), Vector3::zeros()];
        let (x, report) = gauss_seidel(&matrix, &rhs, &held, 0.0, 10);
        assert!(report.truncated);
        assert_eq!((report.iterations, x[0].x), (0, 0.0));
    }

    #[test]
    fn negative_curvature_stops_the_iteration() {
        let (matrix, held) = two_unknowns(-2.0, 0.0);
        let rhs = [Vector3::new(1.0, 0.0, 0.0), Vector3::zeros()];
        let (solution, report) = steepest_descent(&matrix, &rhs, &held, 1e-12, 10);
        assert!(report.truncated);
        assert_eq!((report.iterations, solution[0].x), (0, 0.0));
    }
}
