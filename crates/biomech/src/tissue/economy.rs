//! Round P19: ways of reaching the tissue's balance with less work, each
//! off by default and each leaving the physics as it is
//! (`docs/plans/accurate-arm-baseline/reports/p19-solver-cost.md`).
//!
//! Every option here changes only the path the search takes to a shape
//! that passes the same balance test: how a rejected step is shortened,
//! where a search after a failed one starts, and how a failed step's move
//! of the bound nodes is carried. With every option off the searches are
//! those of the base bit for bit.

use nalgebra::Vector3;

use super::counters::{self, Counter};
use super::solid::{Curvature, SolidError};
use super::sparse::Held;
use super::system::{KeptStiffness, System};

/// Round P19's options; each off unless set.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EconomyOptions {
    /// How the line search shortens a rejected step
    /// ([`super::newton::PathOptions::interpolate`] is the quadratic rule of
    /// round P3; this is the cubic of `nocedal-wright-2006` section 3.5).
    pub cubic: bool,
    /// How a step whose first search fails carries the bound nodes.
    pub carry: CarryRule,
    /// Start each carried search ([`Self::carry`]) from the tangent
    /// prediction of the bound nodes' move ([`bound_predictor`]) instead
    /// of the start shape with the bound nodes moved alone.
    pub predict_carry: bool,
    /// Start each step's first search from the tangent prediction of the
    /// bound nodes' move from the extrapolated shape ([`bound_predictor`]).
    pub predict_start: bool,
}

/// The first stiffness, in N/m on every free coordinate, added to the exact
/// stiffness for [`bound_predictor`]'s solve when the exact one does not
/// factorise (near a balance it seldom does, round P11), raised fourfold
/// until the matrix factorises, at most [`PREDICTOR_TRIES`] times: small
/// against the soft directions' few hundred N/m (round P16), so that the
/// prediction is nearly the exact tangent's (a choice).
pub const PREDICTOR_SHIFT: f64 = 1.0;

/// Shifts tried after the exact stiffness: up to [`PREDICTOR_SHIFT`] times
/// 4⁹, about 2.6 × 10⁵ N/m.
pub const PREDICTOR_TRIES: usize = 10;

/// The tangent prediction of the shape after the bound nodes move from
/// `base` to `targets` (round P19): the free coordinates moved by
/// `δ = −(K + σI)⁻¹ (r + K Δ)`, with `K` the exact stiffness and `r` the
/// free forces at `base`, `Δ` the bound nodes' move, and `σ` zero or, if
/// `K` does not factorise, [`PREDICTOR_SHIFT`] raised until it does: one Newton step
/// from the moved shape linearised about `base`, so that the bricks next to
/// the bound nodes are carried with them instead of being stretched (or
/// turned inside out) by their move alone. The bound nodes are at their
/// targets, the tied nodes where the nodes they follow put them.
///
/// `None` when `base` cannot be evaluated, no shift factorises, or neither
/// the predicted shape nor one with half or a quarter of `δ` can be
/// evaluated: the caller keeps its own guess. The browser build has no
/// direct solver and always gives `None`.
pub fn bound_predictor(
    system: &System<'_>,
    base: &[Vector3<f64>],
    targets: &[(usize, Vector3<f64>)],
    held: &[Held],
    loads: &[Vector3<f64>],
) -> Option<Vec<Vector3<f64>>> {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (system, base, targets, held, loads);
        None
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        predicted(system, base, targets, held, loads).ok().flatten()
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn predicted(
    system: &System<'_>,
    base: &[Vector3<f64>],
    targets: &[(usize, Vector3<f64>)],
    held: &[Held],
    loads: &[Vector3<f64>],
) -> Result<Option<Vec<Vector3<f64>>>, SolidError> {
    let extension = system.extension();
    let mut base = base.to_vec();
    extension.place(&mut base);
    // The tied nodes are not solved for, and loads on them act on the
    // nodes they follow ([`super::newton::minimise_with`]).
    let mut carried = loads.to_vec();
    let mut solve_held = held.to_vec();
    if !extension.is_empty() {
        extension.carry(&mut carried);
        for entry in extension.tied() {
            solve_held[entry.node] = [true; 3];
        }
    }
    let mut stiffness = system.stiffness_pattern();
    let mut kept = KeptStiffness::default();
    counters::count(Counter::Assemblies);
    let state = counters::timed(Counter::AssemblyNanos, || {
        system.evaluate_keeping(&base, &mut stiffness, &mut kept)
    })?;
    let mut moved = vec![Vector3::zeros(); base.len()];
    for (node, target) in targets {
        if let Some(slot) = moved.get_mut(*node) {
            *slot = target - base[*node];
        }
    }
    let coupled = stiffness.multiply(&moved);
    let rhs: Vec<Vector3<f64>> = state
        .gradient
        .iter()
        .zip(&carried)
        .zip(&coupled)
        .zip(&solve_held)
        .map(|(((g, load), k), flags)| {
            let mut r = -(g - load + k);
            for axis in 0..3 {
                if flags[axis] {
                    r[axis] = 0.0;
                }
            }
            r
        })
        .collect();
    let Some(solver) = super::direct::DirectSolver::analyse(&stiffness, &solve_held) else {
        return Ok(None);
    };
    let mut step = solver.solve(&stiffness, &rhs);
    let mut size = PREDICTOR_SHIFT;
    for _ in 0..PREDICTOR_TRIES {
        if step.is_some() {
            break;
        }
        let mut shifted = stiffness.clone();
        for (node, flags) in solve_held.iter().enumerate() {
            if flags.iter().all(|&flag| flag) {
                continue;
            }
            shifted.add(node, node, &(nalgebra::Matrix3::identity() * size));
        }
        step = solver.solve(&shifted, &rhs);
        size *= 4.0;
    }
    let Some(mut step) = step else {
        return Ok(None);
    };
    extension.place(&mut step);
    for fraction in [1.0, 0.5, 0.25] {
        let mut guess: Vec<Vector3<f64>> = base
            .iter()
            .zip(&step)
            .map(|(p, d)| p + d * fraction)
            .collect();
        for (node, target) in targets {
            guess[*node] = *target;
        }
        extension.place(&mut guess);
        counters::count(Counter::ForceEvaluations);
        match system.evaluate(&guess, None, Curvature::Exact) {
            Ok(_) => return Ok(Some(guess)),
            Err(SolidError::Deformation { .. }) => continue,
            Err(error) => return Err(error),
        }
    }
    Ok(None)
}

/// How [`super::coupled::CoupledTissue`] carries the bound nodes of a group
/// whose first search of a step failed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CarryRule {
    /// The base: the whole move again from the step's start shape, then,
    /// if that fails too, in halves.
    #[default]
    WholeThenHalves,
    /// Straight to the halves: the whole move from the start shape is the
    /// search that has just failed, from a nearby guess.
    Halves,
}

/// The next scale after the step of `scale` changed the potential by
/// `change`, the step before it (of `earlier`, changing the potential by
/// `earlier_change`) also rejected, the slope at the start being `slope`:
/// the minimum of the cubic through the start, its slope and the two
/// rejected trials (`nocedal-wright-2006` eq. 3.59), or, for the first
/// rejection, of the quadratic through the start, its slope and the trial
/// (eq. 3.58). Kept within a tenth and a half of `scale`; a cubic without a
/// minimum there falls back to halving.
pub(crate) fn cubic_scale(scale: f64, change: f64, slope: f64, earlier: Option<(f64, f64)>) -> f64 {
    let (low, high) = (0.1 * scale, 0.5 * scale);
    let candidate = match earlier {
        None => {
            let curvature = (change - slope * scale) / (scale * scale);
            (curvature > 0.0).then(|| -slope / (2.0 * curvature))
        }
        Some((before, before_change)) => {
            // φ(α) − φ(0) − φ'(0)α = aα³ + bα² for the two trials.
            let r1 = change - slope * scale;
            let r0 = before_change - slope * before;
            let denominator = scale * scale * before * before * (scale - before);
            let a = (before * before * r1 - scale * scale * r0) / denominator;
            let b = (-before * before * before * r1 + scale * scale * scale * r0) / denominator;
            if a.abs() < f64::EPSILON * b.abs().max(f64::MIN_POSITIVE) {
                (b > 0.0).then(|| -slope / (2.0 * b))
            } else {
                let discriminant = b * b - 3.0 * a * slope;
                (discriminant >= 0.0).then(|| (-b + discriminant.sqrt()) / (3.0 * a))
            }
        }
    };
    match candidate {
        Some(next) if next.is_finite() => next.clamp(low, high),
        _ => high,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_quadratic_rule_finds_the_minimum_of_a_parabola() {
        // φ(α) = (α − 0.3)² − 0.09: slope −0.6 at 0, change at 1 is 0.4.
        let next = cubic_scale(1.0, 0.4, -0.6, None);
        assert!((next - 0.3).abs() < 1e-12);
    }

    #[test]
    fn the_cubic_rule_finds_the_minimum_of_a_cubic() {
        // φ(α) − φ(0) = α³ − α²/2 − 0.1α: φ'(0) = −0.1, minimum where
        // 3α² − α − 0.1 = 0, α = (1 + √2.2)/6.
        let phi = |a: f64| a * a * a - 0.5 * a * a - 0.1 * a;
        let expected = (1.0 + 2.2_f64.sqrt()) / 6.0;
        let next = cubic_scale(0.9, phi(0.9), -0.1, Some((1.0, phi(1.0))));
        assert!((next - expected).abs() < 1e-12, "{next} against {expected}");
    }

    #[test]
    fn the_rules_stay_within_a_tenth_and_a_half_of_the_step() {
        // A potential that rose steeply: the minimum is near zero.
        assert_eq!(cubic_scale(1.0, 1e6, -1.0, None), 0.1);
        // A potential that fell, but too little: the minimum lies beyond.
        assert_eq!(cubic_scale(1.0, -1e-9, -1.0, None), 0.5);
    }
}
