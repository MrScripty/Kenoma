//! Round P19: ways of reaching the tissue's balance with less work, each
//! off by default and each leaving the physics as it is
//! (`docs/plans/accurate-arm-baseline/reports/p19-solver-cost.md`).
//!
//! Every option here changes only the path the search takes to a shape
//! that passes the same balance test: how a rejected step is shortened and
//! where a search starts. With every option off the searches are
//! those of the base bit for bit.

use nalgebra::Vector3;

#[cfg(not(target_arch = "wasm32"))]
use super::counters::{self, Counter};
#[cfg(not(target_arch = "wasm32"))]
use super::solid::{Curvature, SolidError};
use super::sparse::Held;
#[cfg(not(target_arch = "wasm32"))]
use super::system::KeptStiffness;
use super::system::System;

/// Round P19's options; each off unless set.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EconomyOptions {
    /// How the line search shortens a rejected step
    /// ([`super::newton::PathOptions::interpolate`] is the quadratic rule of
    /// round P3; this is the cubic of `nocedal-wright-2006` section 3.5).
    pub cubic: bool,
    /// Start each search of a step whose first search failed (the bound
    /// nodes carried again from the step's start, whole and then in halves)
    /// from the tangent prediction of the bound nodes' move
    /// ([`bound_predictor`]) instead of the start shape with the bound
    /// nodes moved alone.
    pub predict_carry: bool,
    /// Start each step's first search from the tangent prediction of the
    /// bound nodes' move from the extrapolated shape ([`bound_predictor`]).
    pub predict_start: bool,
    /// With [`super::fallback::FallbackOptions::continuation`], begin each
    /// iteration's shifts from the raise that last factorised in the
    /// search, instead of a quarter of it: half the base's factorisations
    /// fail on that quarter (7,387 of 15,144 in the curl).
    pub hold_shift: bool,
    /// Round SOLVE1. The searches of a carried move's intermediate shapes
    /// (the halves, quarters, … of the bound nodes' move that only lead to
    /// the next search) stop once no free coordinate carries more than this
    /// force, in newtons, instead of the settings' tolerance; the search at
    /// the move's end still goes to the settings' tolerance. `None` takes
    /// every search to the settings' tolerance.
    pub carry_loose: Option<f64>,
    /// Round SOLVE1. With [`super::fallback::FallbackOptions::continuation`],
    /// the line search of a step made with a new factor tries at most this
    /// many lengths (1, ½, ¼, …); when none is accepted the iteration is
    /// made again at the same shape, without a new assembly, with the shift
    /// raised [`RETRY_GROWTH`]-fold, up to [`RETRIES`] times, the last with
    /// the full line search (a Levenberg–Marquardt shift raised after a
    /// rejected step, `nocedal-wright-2006` chapter 4, in place of a step
    /// halved until it does almost nothing). `None` halves as before.
    pub retry: Option<usize>,
    /// Round SOLVE2. With [`super::fallback::FallbackOptions::continuation`],
    /// skip, before factorising, every rung of the shift that a Rayleigh
    /// quotient of an approximate lowest mode proves cannot factorise (an
    /// upper bound on the stiffness's lowest eigenvalue,
    /// [`super::shift_ladder`]), and try the rest from the lowest as before.
    /// The same rung is taken, so the same step bit for bit; fewer
    /// factorisations fail. Native builds only (the browser build has no
    /// factor). Off here; the arm's default list names it since round GPU7.
    pub certify_shift: bool,
    /// Round SOLVE3. Nonlinear elimination ([`super::relax`]): at every
    /// shape the line search tries, the free nodes held only by bricks
    /// filled less than this fraction (and with their own volume laws) are
    /// first moved to where their own bricks balance them. `None` leaves
    /// them where the step puts them.
    pub relax: Option<f64>,
}

/// The factor [`EconomyOptions::retry`] raises the shift by for each
/// attempt made again: the short line search found no step down to a
/// sixteenth of the length, and the length of a step dominated by its shift
/// falls as the shift rises (a choice).
pub const RETRY_GROWTH: f64 = 16.0;

/// Attempts [`EconomyOptions::retry`] makes again in one iteration, at
/// most: the shift up to `RETRY_GROWTH³`, about 4,000 times the one that
/// factorised.
pub const RETRIES: usize = 3;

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
