//! The way [`share_load`](super::share_load) was computed before it was
//! solved on the joint equations, kept unchanged as the reference the tests
//! compare the present routine with.
//!
//! It is the method of multipliers with every inner minimisation done by
//! cyclic coordinate descent over the muscles
//! ([`box_constrained_quadratic`](super::box_constrained_quadratic)). It is
//! slow (milliseconds for the whole arm, against microseconds) and stops a
//! little short of its limit: an inner minimisation ends when a sweep
//! changes no activation by more than 1e-14, which with slowly converging
//! sweeps leaves an error many times that.

use nalgebra::{DMatrix, DVector};

use super::{box_constrained_quadratic, LoadSharing};

/// Activations of least total squared effort whose joint forces match
/// `wanted`, by coordinate descent inside the method of multipliers.
pub(super) fn share_load_by_coordinate_descent(
    capacity: &DMatrix<f64>,
    passive: &DVector<f64>,
    wanted: &DVector<f64>,
) -> LoadSharing {
    const PENALTY: f64 = 10.0;
    const OUTER_ITERATIONS: usize = 2000;
    // A joint whose strongest muscle has less than this fraction of the
    // strongest capacity anywhere is scaled like the strongest joint.
    const POWERLESS: f64 = 1e-9;
    let muscles = capacity.ncols();
    // Work with each joint's forces scaled by the strongest capacity at that
    // joint. The multiplier of a joint settles at a rate set by the square
    // of its scaled capacities, so under one scale for all joints a joint
    // with weak muscles (forearm rotation beside the shoulder) settles
    // thousands of times more slowly than one with strong muscles. The
    // answer to a request within the muscles' strength does not depend on
    // the scales; the shortfall of one beyond it is the least in these
    // scaled units.
    let overall = capacity.amax().max(f64::MIN_POSITIVE);
    let mut matrix = capacity.clone();
    let mut needed = wanted - passive;
    for (joint, mut row) in matrix.row_iter_mut().enumerate() {
        let own = row.amax();
        let scale = if own > POWERLESS * overall {
            own
        } else {
            overall
        };
        row /= scale;
        if let Some(value) = needed.get_mut(joint) {
            *value /= scale;
        }
    }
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
