//! Choosing muscle activations that produce wanted joint forces.
//!
//! More muscles cross a joint than it has degrees of freedom, so many
//! activation patterns give the same joint forces. The standard way to pick
//! one is static optimisation: among all patterns that produce the wanted
//! joint forces, take the one with the least total squared activation
//! (Crowninshield & Brand 1981, *J. Biomech.* 14:793–801; Anderson & Pandy
//! 2001, *J. Biomech.* 34:153–161). Activations are confined to 0–1, so a
//! request beyond the muscles' strength is met as closely as possible.

use nalgebra::{DMatrix, DVector};

/// Minimises `½ xᵀQx − cᵀx` subject to `lower ≤ x ≤ upper`, for a symmetric
/// positive-definite `Q`, by cyclic coordinate descent from `start`: each
/// sweep sets one coordinate at a time to its best value given the others,
/// clipped to its bounds. Returns the minimiser and whether it converged.
pub fn box_constrained_quadratic(
    q: &DMatrix<f64>,
    c: &DVector<f64>,
    (lower, upper): (f64, f64),
    start: &DVector<f64>,
    tolerance: f64,
    max_sweeps: usize,
) -> (DVector<f64>, bool) {
    let n = c.len();
    let mut x = start.map(|value| value.clamp(lower, upper));
    for _ in 0..max_sweeps {
        let mut largest_change: f64 = 0.0;
        for i in 0..n {
            // Gradient component with x_i's own term removed.
            let rest: f64 = (0..n).filter(|&j| j != i).map(|j| q[(i, j)] * x[j]).sum();
            let best = ((c[i] - rest) / q[(i, i)]).clamp(lower, upper);
            largest_change = largest_change.max((best - x[i]).abs());
            x[i] = best;
        }
        if largest_change <= tolerance {
            return (x, true);
        }
    }
    (x, false)
}

/// Result of [`share_load`].
#[derive(Clone, Debug)]
pub struct LoadSharing {
    /// One activation per muscle, each between 0 and 1.
    pub activations: DVector<f64>,
    /// Wanted joint forces minus what the chosen activations deliver. Zero
    /// when the request is within the muscles' strength.
    pub shortfall: DVector<f64>,
    pub converged: bool,
}

/// Activations of least total squared effort whose joint forces match `wanted`.
///
/// `capacity` has one row per joint coordinate and one column per muscle:
/// the joint force that muscle gives at full activation (moment arm times
/// its active force at the current length and speed). `passive` is the joint
/// force the muscles give at zero activation.
///
/// The match is imposed by the augmented-Lagrangian method (Nocedal & Wright,
/// *Numerical Optimization*, 2nd ed., chapter 17): a moderate penalty on the
/// mismatch is minimised repeatedly while a multiplier accumulates the
/// remaining mismatch, which drives it to zero when the request is feasible.
/// A request beyond the muscles' strength leaves a `shortfall`.
pub fn share_load(
    capacity: &DMatrix<f64>,
    passive: &DVector<f64>,
    wanted: &DVector<f64>,
) -> LoadSharing {
    const PENALTY: f64 = 10.0;
    const OUTER_ITERATIONS: usize = 2000;
    let muscles = capacity.ncols();
    // Work with joint forces scaled by the strongest muscle's capacity.
    let scale = capacity.amax().max(f64::MIN_POSITIVE);
    let matrix = capacity / scale;
    let needed = (wanted - passive) / scale;
    let q = matrix.transpose() * &matrix * PENALTY + DMatrix::identity(muscles, muscles);
    let mut multiplier = DVector::zeros(needed.len());
    let mut activations = DVector::zeros(muscles);
    let mut converged = false;
    let mut last_mismatch = f64::INFINITY;
    for _ in 0..OUTER_ITERATIONS {
        let c = matrix.transpose() * (&needed * PENALTY - &multiplier);
        let (next, inner) =
            box_constrained_quadratic(&q, &c, (0.0, 1.0), &activations, 1e-14, 10_000);
        activations = next;
        let mismatch = &matrix * &activations - &needed;
        let size = mismatch.norm();
        // Done when the request is met, or when the mismatch has stopped
        // shrinking because the muscles are saturated.
        if inner && (size <= 1e-12 || (last_mismatch - size).abs() <= 1e-13) {
            converged = true;
            break;
        }
        last_mismatch = size;
        multiplier += mismatch * PENALTY;
    }
    let shortfall = (wanted - passive) - capacity * &activations;
    LoadSharing {
        activations,
        shortfall,
        converged,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interior_minimum_solves_the_linear_system() {
        let q = DMatrix::from_row_slice(2, 2, &[4.0, 1.0, 1.0, 3.0]);
        let c = DVector::from_vec(vec![1.0, 2.0]);
        let (x, converged) =
            box_constrained_quadratic(&q, &c, (-10.0, 10.0), &DVector::zeros(2), 1e-14, 1000);
        assert!(converged);
        assert!((&q * &x - &c).norm() < 1e-12);
    }

    #[test]
    fn bounds_hold_and_the_gradient_points_outward_at_active_bounds() {
        // Unconstrained minimum is at (2, −1); the box [0, 1]² clips both.
        let q = DMatrix::from_row_slice(2, 2, &[2.0, 0.0, 0.0, 2.0]);
        let c = DVector::from_vec(vec![4.0, -2.0]);
        let (x, converged) =
            box_constrained_quadratic(&q, &c, (0.0, 1.0), &DVector::zeros(2), 1e-14, 1000);
        assert!(converged);
        assert_eq!((x[0], x[1]), (1.0, 0.0));
        let gradient = &q * &x - &c;
        assert!(gradient[0] < 0.0 && gradient[1] > 0.0); // would leave the box if allowed
    }

    #[test]
    fn two_muscles_share_a_torque_in_proportion_to_their_capacity() {
        // Minimising a₁² + a₂² with k₁a₁ + k₂a₂ = τ gives aᵢ = τ kᵢ/(k₁² + k₂²).
        let capacity = DMatrix::from_row_slice(1, 2, &[30.0, 10.0]);
        let result = share_load(
            &capacity,
            &DVector::zeros(1),
            &DVector::from_element(1, 8.0),
        );
        assert!(result.converged);
        let denominator = 30.0 * 30.0 + 10.0 * 10.0;
        assert!((result.activations[0] - 8.0 * 30.0 / denominator).abs() < 1e-9);
        assert!((result.activations[1] - 8.0 * 10.0 / denominator).abs() < 1e-9);
        assert!(result.shortfall.norm() < 1e-9);
    }

    #[test]
    fn opposing_muscles_are_left_off_and_passive_force_is_credited() {
        // A flexor (+20 N·m) and an extensor (−15 N·m); 6 N·m of flexion is
        // wanted and the passive tissues already give 1 N·m.
        let capacity = DMatrix::from_row_slice(1, 2, &[20.0, -15.0]);
        let result = share_load(
            &capacity,
            &DVector::from_element(1, 1.0),
            &DVector::from_element(1, 6.0),
        );
        assert!((result.activations[0] - 0.25).abs() < 1e-9);
        assert!(result.activations[1].abs() < 1e-9);
    }

    #[test]
    fn a_request_beyond_strength_saturates_and_reports_the_shortfall() {
        let capacity = DMatrix::from_row_slice(1, 2, &[20.0, 10.0]);
        let result = share_load(
            &capacity,
            &DVector::zeros(1),
            &DVector::from_element(1, 50.0),
        );
        assert!((result.activations[0] - 1.0).abs() < 1e-12);
        assert!((result.activations[1] - 1.0).abs() < 1e-12);
        assert!((result.shortfall[0] - 20.0).abs() < 1e-9);
    }
}
