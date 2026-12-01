//! Time integration of first-order systems `dy/dt = f(t, y)`: explicit and
//! implicit single steps, and adaptive integrators that choose their own step.

use nalgebra::{DMatrix, DVector, Dyn, LU};

/// One explicit (forward) Euler step of size `h`: the whole step uses the
/// derivative at its start.
pub fn euler_step<E>(
    derivative: &mut impl FnMut(f64, &DVector<f64>) -> Result<DVector<f64>, E>,
    t: f64,
    y: &DVector<f64>,
    h: f64,
) -> Result<DVector<f64>, E> {
    Ok(y + derivative(t, y)? * h)
}

/// One semi-implicit (symplectic) Euler step of size `h` for a second-order
/// system `dq/dt = v`, `dv/dt = a(t, q, v)`.
///
/// The velocity is advanced first, using the acceleration at the start of the
/// step; the position is then advanced with the new velocity. Returns the new
/// `(q, v)`.
pub fn semi_implicit_euler_step<E>(
    acceleration: &mut impl FnMut(f64, &DVector<f64>, &DVector<f64>) -> Result<DVector<f64>, E>,
    t: f64,
    q: &DVector<f64>,
    v: &DVector<f64>,
    h: f64,
) -> Result<(DVector<f64>, DVector<f64>), E> {
    let v_next = v + acceleration(t, q, v)? * h;
    let q_next = q + &v_next * h;
    Ok((q_next, v_next))
}

/// One classical fourth-order Runge–Kutta step of size `h`.
pub fn rk4_step<E>(
    derivative: &mut impl FnMut(f64, &DVector<f64>) -> Result<DVector<f64>, E>,
    t: f64,
    y: &DVector<f64>,
    h: f64,
) -> Result<DVector<f64>, E> {
    let k1 = derivative(t, y)?;
    let k2 = derivative(t + 0.5 * h, &(y + &k1 * (0.5 * h)))?;
    let k3 = derivative(t + 0.5 * h, &(y + &k2 * (0.5 * h)))?;
    let k4 = derivative(t + h, &(y + &k3 * h))?;
    Ok(y + (k1 + k2 * 2.0 + k3 * 2.0 + k4) * (h / 6.0))
}

/// Error tolerances for [`dopri5`].
#[derive(Clone, Copy, Debug)]
pub struct Tolerance {
    pub absolute: f64,
    pub relative: f64,
}

/// Why [`dopri5`] stopped before reaching the end time.
#[derive(Debug, thiserror::Error)]
pub enum IntegrationError<E> {
    #[error("the derivative failed: {0}")]
    Derivative(E),
    #[error("step size fell below {minimum} s at t = {time} s")]
    StepTooSmall { time: f64, minimum: f64 },
}

/// Integrates from `t0` to `t1` with the Dormand–Prince 5(4) embedded pair and
/// adaptive step size (Dormand & Prince 1980, *J. Comput. Appl. Math.* 6:19–26).
///
/// `observe` is called after every accepted step with the new time and state.
/// If the derivative fails at a trial point inside a step, the step is retried
/// shorter; the failure is returned only when no step is short enough.
///
/// An interval shorter than the minimum step (1e-12 s) is taken in a single
/// step, and an interval of zero length returns the starting state.
pub fn dopri5<E>(
    derivative: &mut impl FnMut(f64, &DVector<f64>) -> Result<DVector<f64>, E>,
    t0: f64,
    t1: f64,
    y0: &DVector<f64>,
    tolerance: Tolerance,
    observe: &mut impl FnMut(f64, &DVector<f64>),
) -> Result<DVector<f64>, IntegrationError<E>> {
    // Butcher tableau of the Dormand–Prince pair.
    const C: [f64; 6] = [1.0 / 5.0, 3.0 / 10.0, 4.0 / 5.0, 8.0 / 9.0, 1.0, 1.0];
    const A2: [f64; 1] = [1.0 / 5.0];
    const A3: [f64; 2] = [3.0 / 40.0, 9.0 / 40.0];
    const A4: [f64; 3] = [44.0 / 45.0, -56.0 / 15.0, 32.0 / 9.0];
    const A5: [f64; 4] = [
        19372.0 / 6561.0,
        -25360.0 / 2187.0,
        64448.0 / 6561.0,
        -212.0 / 729.0,
    ];
    const A6: [f64; 5] = [
        9017.0 / 3168.0,
        -355.0 / 33.0,
        46732.0 / 5247.0,
        49.0 / 176.0,
        -5103.0 / 18656.0,
    ];
    const B5: [f64; 6] = [
        35.0 / 384.0,
        0.0,
        500.0 / 1113.0,
        125.0 / 192.0,
        -2187.0 / 6784.0,
        11.0 / 84.0,
    ];
    // Difference between the fifth- and fourth-order weights.
    const E: [f64; 7] = [
        71.0 / 57600.0,
        0.0,
        -71.0 / 16695.0,
        71.0 / 1920.0,
        -17253.0 / 339200.0,
        22.0 / 525.0,
        -1.0 / 40.0,
    ];
    const MINIMUM_STEP: f64 = 1e-12;

    let combine = |y: &DVector<f64>, h: f64, weights: &[f64], stages: &[DVector<f64>]| {
        let mut out = y.clone();
        for (weight, stage) in weights.iter().zip(stages) {
            out.axpy(h * weight, stage, 1.0);
        }
        out
    };
    let mut eval =
        |t: f64, y: &DVector<f64>| derivative(t, y).map_err(IntegrationError::Derivative);

    let mut t = t0;
    let mut y = y0.clone();
    // An interval shorter than the minimum step is taken in one step. A longer
    // one starts with a hundredth of itself, which for a short interval is
    // also below the minimum step. A step is too small only when error
    // control has driven it below both the minimum and that first step.
    let mut h = if t1 - t0 < MINIMUM_STEP {
        t1 - t0
    } else {
        (t1 - t0) / 100.0
    };
    let smallest = MINIMUM_STEP.min(h);
    let mut k1 = eval(t, &y)?;
    while t < t1 {
        h = h.min(t1 - t);
        let [c2, c3, c4, c5, c6, c7] = C;
        // A trial point may lie outside the region where the derivative is
        // defined (a muscle shorter than its tendon, say). That is a sign the
        // step is too long, not a failure: reject it and try a shorter one.
        let trial = (|| -> Result<_, IntegrationError<E>> {
            let k2 = eval(t + c2 * h, &combine(&y, h, &A2, std::slice::from_ref(&k1)))?;
            let k3 = eval(t + c3 * h, &combine(&y, h, &A3, &[k1.clone(), k2.clone()]))?;
            let k4 = eval(
                t + c4 * h,
                &combine(&y, h, &A4, &[k1.clone(), k2.clone(), k3.clone()]),
            )?;
            let k5 = eval(
                t + c5 * h,
                &combine(
                    &y,
                    h,
                    &A5,
                    &[k1.clone(), k2.clone(), k3.clone(), k4.clone()],
                ),
            )?;
            let k6 = eval(
                t + c6 * h,
                &combine(
                    &y,
                    h,
                    &A6,
                    &[k1.clone(), k2.clone(), k3.clone(), k4.clone(), k5.clone()],
                ),
            )?;
            let stages = [k1.clone(), k2, k3, k4, k5, k6];
            let candidate = combine(&y, h, &B5, &stages);
            let k7 = eval(t + c7 * h, &candidate)?;
            Ok((stages, candidate, k7))
        })();
        let (stages, candidate, k7) = match trial {
            Ok(found) => found,
            Err(error) => {
                h *= 0.2;
                if h < smallest {
                    return Err(error);
                }
                continue;
            }
        };

        let mut error_squared = 0.0;
        for index in 0..y.len() {
            let mut error = E[6] * k7[index];
            for (weight, stage) in E.iter().zip(&stages) {
                error += weight * stage[index];
            }
            let scale = tolerance.absolute
                + tolerance.relative * y[index].abs().max(candidate[index].abs());
            error_squared += (h * error / scale).powi(2);
        }
        let error_norm = (error_squared / y.len().max(1) as f64).sqrt();

        if error_norm <= 1.0 {
            t += h;
            y = candidate;
            k1 = k7; // first-same-as-last
            observe(t, &y);
        }
        let factor = if !error_norm.is_finite() {
            0.2
        } else if error_norm == 0.0 {
            5.0
        } else {
            0.9 * error_norm.powf(-0.2)
        };
        h *= factor.clamp(0.2, 5.0);
        if h < smallest && t < t1 {
            return Err(IntegrationError::StepTooSmall {
                time: t,
                minimum: smallest,
            });
        }
    }
    Ok(y)
}

/// Where the first stage of a TR-BDF2 step ends, as a fraction of the step.
/// With this value both implicit stages share one iteration matrix and the
/// method damps infinitely fast components completely (Hosea & Shampine 1996,
/// section 2).
const TR_BDF2_GAMMA: f64 = 2.0 - std::f64::consts::SQRT_2;
/// Weight of each implicit TR-BDF2 stage on its own slope.
const TR_BDF2_D: f64 = TR_BDF2_GAMMA / 2.0;
/// Weight of the two earlier slopes in the last TR-BDF2 stage.
const TR_BDF2_W: f64 = std::f64::consts::SQRT_2 / 4.0;
/// Newton iterations allowed for one implicit stage.
const NEWTON_ITERATIONS: usize = 8;

/// The Jacobian of the derivative at `(t, y)` by forward differences, where
/// `f0` is the derivative there.
///
/// A state on the edge of the derivative's domain (hand round H2w: a muscle
/// held at full activation, 1, where an activation of 1 + 1e-7 is outside
/// the muscle model's inputs) has no forward neighbour, so that column is
/// taken by a backward difference instead, from inside the domain. Where
/// the forward point is in the domain the Jacobian is unchanged; where
/// neither is, the forward point's error is returned.
fn difference_jacobian<E>(
    eval: &mut impl FnMut(f64, &DVector<f64>) -> Result<DVector<f64>, E>,
    t: f64,
    y: &DVector<f64>,
    f0: &DVector<f64>,
) -> Result<DMatrix<f64>, E> {
    let n = y.len();
    let mut jacobian = DMatrix::zeros(n, n);
    for column in 0..n {
        let delta = 1e-7 * y[column].abs().max(1e-3);
        let mut shifted = y.clone();
        shifted[column] += delta;
        let slope = match eval(t, &shifted) {
            Ok(forward) => (forward - f0) / delta,
            Err(outside) => {
                shifted[column] = y[column] - delta;
                match eval(t, &shifted) {
                    Ok(backward) => (f0 - backward) / delta,
                    Err(_) => return Err(outside),
                }
            }
        };
        jacobian.set_column(column, &slope);
    }
    Ok(jacobian)
}

/// The factors of `I − scale·J`, the matrix every Newton iteration of an
/// implicit stage solves with.
type IterationMatrix = LU<f64, Dyn, Dyn>;

fn iteration_matrix(jacobian: &DMatrix<f64>, scale: f64) -> IterationMatrix {
    let n = jacobian.nrows();
    (DMatrix::identity(n, n) - jacobian * scale).lu()
}

/// Solves `z = h f(time, base + weight·z)` for the stage increment `z` by
/// Newton's method from `guess`, with the iteration matrix `I − weight·h·J`
/// held fixed. Returns `None` when the iteration does not settle or a trial
/// point lies outside the derivative's domain: both mean the step is too long.
#[allow(clippy::too_many_arguments)]
fn solve_stage<E>(
    eval: &mut impl FnMut(f64, &DVector<f64>) -> Result<DVector<f64>, E>,
    factor: &IterationMatrix,
    time: f64,
    base: &DVector<f64>,
    weight: f64,
    h: f64,
    guess: DVector<f64>,
    tolerance: Tolerance,
) -> Option<DVector<f64>> {
    let n = base.len();
    let mut z = guess;
    for _ in 0..NEWTON_ITERATIONS {
        let point = base + &z * weight;
        let Ok(slope) = eval(time, &point) else {
            return None;
        };
        let residual = &z - slope * h;
        let change = factor.solve(&residual)?;
        z -= &change;
        let size = (0..n)
            .map(|i| {
                let scale = tolerance.absolute + tolerance.relative * point[i].abs();
                (change[i] * weight / scale).abs()
            })
            .fold(0.0, f64::max);
        if !size.is_finite() {
            return None;
        }
        if size < 1e-3 {
            return Some(z);
        }
    }
    None
}

/// The two implicit stage increments of a TR-BDF2 step and the new state.
type Stages = (DVector<f64>, DVector<f64>, DVector<f64>);

/// The two implicit stages of one TR-BDF2 step of size `h` from `(t, y)`:
/// a trapezoidal stage to `t + γh`, then a second-order backward
/// differentiation stage to `t + h`. `z1` is `h f(t, y)` and `factor` the
/// iteration matrix `I − d·h·J`. Returns `None` when a stage cannot be solved.
fn tr_bdf2_stages<E>(
    eval: &mut impl FnMut(f64, &DVector<f64>) -> Result<DVector<f64>, E>,
    factor: &IterationMatrix,
    t: f64,
    y: &DVector<f64>,
    z1: &DVector<f64>,
    h: f64,
    tolerance: Tolerance,
) -> Option<Stages> {
    let (gamma, d, w) = (TR_BDF2_GAMMA, TR_BDF2_D, TR_BDF2_W);
    let z2 = solve_stage(
        eval,
        factor,
        t + gamma * h,
        &(y + z1 * d),
        d,
        h,
        z1.clone(),
        tolerance,
    )?;
    let base = y + z1 * w + &z2 * w;
    let z3 = solve_stage(eval, factor, t + h, &base, d, h, z2.clone(), tolerance)?;
    let candidate = &base + &z3 * d;
    Some((z2, z3, candidate))
}

/// Why a single implicit step could not be taken.
#[derive(Debug, thiserror::Error)]
pub enum ImplicitStepError<E> {
    #[error("the derivative failed: {0}")]
    Derivative(E),
    #[error("the equation of a step of {step} s from t = {time} s could not be solved")]
    NotSolved { time: f64, step: f64 },
}

/// One backward (implicit) Euler step of size `h`: the whole step uses the
/// derivative at its end, `y_new = y + h f(t + h, y_new)`.
///
/// The equation for `y_new` is solved by Newton's method with a
/// finite-difference Jacobian taken at the start of the step, until an
/// iteration changes no component by more than a thousandth of `tolerance`.
/// The derivative failing at the starting point is an error; failing at a
/// trial point, or the iteration not settling, is reported as
/// [`ImplicitStepError::NotSolved`], which a shorter step may cure.
pub fn backward_euler_step<E>(
    derivative: &mut impl FnMut(f64, &DVector<f64>) -> Result<DVector<f64>, E>,
    t: f64,
    y: &DVector<f64>,
    h: f64,
    tolerance: Tolerance,
) -> Result<DVector<f64>, ImplicitStepError<E>> {
    let f0 = derivative(t, y).map_err(ImplicitStepError::Derivative)?;
    let jacobian =
        difference_jacobian(derivative, t, y, &f0).map_err(ImplicitStepError::Derivative)?;
    let factor = iteration_matrix(&jacobian, h);
    let z = solve_stage(derivative, &factor, t + h, y, 1.0, h, &f0 * h, tolerance)
        .ok_or(ImplicitStepError::NotSolved { time: t, step: h })?;
    Ok(y + z)
}

/// One TR-BDF2 step of size `h`: the step [`tr_bdf2`] takes, without its
/// error estimate or step-size control. See [`backward_euler_step`] for how
/// the stage equations are solved and how failures are reported.
pub fn tr_bdf2_step<E>(
    derivative: &mut impl FnMut(f64, &DVector<f64>) -> Result<DVector<f64>, E>,
    t: f64,
    y: &DVector<f64>,
    h: f64,
    tolerance: Tolerance,
) -> Result<DVector<f64>, ImplicitStepError<E>> {
    let f0 = derivative(t, y).map_err(ImplicitStepError::Derivative)?;
    let jacobian =
        difference_jacobian(derivative, t, y, &f0).map_err(ImplicitStepError::Derivative)?;
    let factor = iteration_matrix(&jacobian, TR_BDF2_D * h);
    let z1 = &f0 * h;
    let (_, _, candidate) = tr_bdf2_stages(derivative, &factor, t, y, &z1, h, tolerance)
        .ok_or(ImplicitStepError::NotSolved { time: t, step: h })?;
    Ok(candidate)
}

/// What one step multiplies the solution of the test equation `y′ = λ y` by,
/// for each rule, as a function of `z = hλ` (step times rate).
///
/// A rule keeps a decaying solution (`z < 0`) from growing exactly when its
/// factor has size at most 1. The exact solution is multiplied by `e^z`.
pub mod amplification {
    use super::{TR_BDF2_D, TR_BDF2_GAMMA};

    /// Explicit Euler: `1 + z`. Its size exceeds 1 for `z < −2`.
    pub fn explicit_euler(z: f64) -> f64 {
        1.0 + z
    }

    /// Backward Euler: `1 / (1 − z)`, between 0 and 1 for every `z < 0`.
    pub fn backward_euler(z: f64) -> f64 {
        1.0 / (1.0 - z)
    }

    /// TR-BDF2: `(1 + (1 − γ) z) / (1 − d z)²` with `γ = 2 − √2` and
    /// `d = γ/2`. Its size is at most 1 for every `z ≤ 0` and it tends to
    /// zero as `z → −∞` (Hosea & Shampine 1996, section 6).
    pub fn tr_bdf2(z: f64) -> f64 {
        (1.0 + (1.0 - TR_BDF2_GAMMA) * z) / (1.0 - TR_BDF2_D * z).powi(2)
    }
}

/// Why [`tr_bdf2`] stopped before reaching the end time.
#[derive(Debug, thiserror::Error)]
pub enum ImplicitError<E> {
    #[error("the derivative failed: {0}")]
    Derivative(E),
    #[error("step size fell below {minimum} s at t = {time} s")]
    StepTooSmall { time: f64, minimum: f64 },
}

/// Counts of work done by [`tr_bdf2`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImplicitReport {
    pub accepted_steps: usize,
    pub rejected_steps: usize,
    pub jacobians: usize,
}

/// Integrates a stiff system from `t0` to `t1` with the TR-BDF2 method: each
/// step is a trapezoidal stage to `t + γh` followed by a second-order backward
/// differentiation stage to `t + h`, with `γ = 2 − √2`. The method is
/// second-order accurate and damps arbitrarily fast components (L-stable), so
/// its step is limited by accuracy rather than by the stiffest part of the
/// system; an embedded third-order formula estimates the error and sets the
/// step (Bank et al. 1985, *IEEE Trans. Electron Devices* 32:1992–2007; Hosea
/// & Shampine 1996, *Appl. Numer. Math.* 20:21–37).
///
/// The Jacobian is formed by finite differences, so this is intended for
/// systems of at most a few hundred states. `observe` is called after every
/// accepted step.
///
/// An interval shorter than the minimum step (1e-13 s) is taken in a single
/// step, and an interval of zero length returns the starting state.
pub fn tr_bdf2<E>(
    derivative: &mut impl FnMut(f64, &DVector<f64>) -> Result<DVector<f64>, E>,
    t0: f64,
    t1: f64,
    y0: &DVector<f64>,
    tolerance: Tolerance,
    observe: &mut impl FnMut(f64, &DVector<f64>),
) -> Result<(DVector<f64>, ImplicitReport), ImplicitError<E>> {
    const MINIMUM_STEP: f64 = 1e-13;
    let (d, w) = (TR_BDF2_D, TR_BDF2_W);
    // Third-order companion weights minus the method's own weights.
    let error_weights = [(1.0 - w) / 3.0 - w, (3.0 * w + 1.0) / 3.0 - w, d / 3.0 - d];
    let n = y0.len();
    let mut eval = |t: f64, y: &DVector<f64>| derivative(t, y).map_err(ImplicitError::Derivative);
    let scale_of = |a: &DVector<f64>, b: &DVector<f64>, i: usize| {
        tolerance.absolute + tolerance.relative * a[i].abs().max(b[i].abs())
    };

    let mut report = ImplicitReport::default();
    let mut t = t0;
    let mut y = y0.clone();
    // The first step is a hundredth of the interval but never below the
    // minimum step; clipped to what is left of the interval just below, that
    // takes an interval shorter than the minimum step in one step.
    let mut h = ((t1 - t0) / 100.0).max(MINIMUM_STEP);
    let mut f0 = eval(t, &y)?;
    while t < t1 {
        h = h.min(t1 - t);
        // Finite-difference Jacobian at the start of the step.
        let jacobian = difference_jacobian(&mut eval, t, &y, &f0)?;
        report.jacobians += 1;
        let factor = iteration_matrix(&jacobian, d * h);

        // A stage that cannot be solved (the iteration does not settle, or a
        // trial point is outside the derivative's domain) means the step is
        // too long: it is retried shorter.
        let z1 = &f0 * h;
        let attempt = tr_bdf2_stages(&mut eval, &factor, t, &y, &z1, h, tolerance);

        let (error_norm, accepted) = match attempt {
            None => (f64::INFINITY, None),
            Some((z2, z3, candidate)) => {
                let raw = &z1 * error_weights[0] + &z2 * error_weights[1] + &z3 * error_weights[2];
                // Filtering the estimate through the iteration matrix keeps it
                // meaningful for very stiff components (Hosea & Shampine 1996).
                let estimate = factor.solve(&raw).unwrap_or(raw);
                let squared: f64 = (0..n)
                    .map(|i| (estimate[i] / scale_of(&y, &candidate, i)).powi(2))
                    .sum();
                ((squared / n.max(1) as f64).sqrt(), Some((z3, candidate)))
            }
        };
        match accepted {
            Some((z3, candidate)) if error_norm <= 1.0 => {
                t += h;
                y = candidate;
                // The last stage, z3 / h, approximates the derivative at the
                // new point only as closely as Newton's method converged. The
                // next step's Jacobian is a difference against this value over
                // a very small shift, so it is evaluated afresh.
                drop(z3);
                f0 = eval(t, &y)?;
                report.accepted_steps += 1;
                observe(t, &y);
            }
            _ => report.rejected_steps += 1,
        }
        let factor_h = if error_norm.is_finite() {
            if error_norm == 0.0 {
                5.0
            } else {
                0.9 * error_norm.powf(-1.0 / 3.0)
            }
        } else {
            0.25
        };
        h *= factor_h.clamp(0.2, 5.0);
        if h < MINIMUM_STEP && t < t1 {
            return Err(ImplicitError::StepTooSmall {
                time: t,
                minimum: MINIMUM_STEP,
            });
        }
    }
    Ok((y, report))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::convert::Infallible;

    /// Fast decay towards zero whose derivative is undefined below zero, so
    /// a step long enough to overshoot zero lands outside its domain.
    fn decay_above_zero(_: f64, y: &DVector<f64>) -> Result<DVector<f64>, &'static str> {
        if y[0] < 0.0 {
            Err("below zero")
        } else {
            Ok(y * -100.0)
        }
    }

    /// A rise towards 1 whose derivative is undefined above 1, as a muscle's
    /// activation is (hand round H2w).
    fn rise_to_one(_: f64, y: &DVector<f64>) -> Result<DVector<f64>, &'static str> {
        if y[0] > 1.0 {
            Err("above one")
        } else {
            Ok(DVector::from_element(1, 10.0 * (1.0 - y[0])))
        }
    }

    #[test]
    fn a_state_on_the_edge_of_the_domain_gets_its_jacobian_from_inside() {
        // At 1 the forward point 1 + 1e-7 is outside the domain: the
        // column is the backward difference, the slope −10.
        let mut eval = rise_to_one;
        let edge = DVector::from_element(1, 1.0);
        let f0 = DVector::from_element(1, 0.0);
        let jacobian = difference_jacobian(&mut eval, 0.0, &edge, &f0);
        assert!(matches!(&jacobian, Ok(j) if (j[(0, 0)] + 10.0).abs() < 1e-6));
        // Inside the domain the forward difference is kept, bit for bit.
        let inside = DVector::from_element(1, 0.5);
        let f_inside = DVector::from_element(1, 5.0);
        let forward = (rise_to_one(0.0, &DVector::from_element(1, 0.5 + 0.5e-7))
            .unwrap_or_else(|_| DVector::from_element(1, f64::NAN))
            - &f_inside)
            / 0.5e-7;
        let kept = difference_jacobian(&mut eval, 0.0, &inside, &f_inside);
        assert!(matches!(&kept, Ok(j) if j[(0, 0)] == forward[0]));
        // A state held at the edge integrates; the derivative check stays.
        let tolerance = Tolerance {
            absolute: 1e-12,
            relative: 1e-9,
        };
        let held = tr_bdf2(&mut eval, 0.0, 1.0, &edge, tolerance, &mut |_, _| {});
        assert!(matches!(held, Ok((end, _)) if end[0] == 1.0));
        let outside = DVector::from_element(1, 1.0 + 1e-6);
        assert!(tr_bdf2(&mut eval, 0.0, 1.0, &outside, tolerance, &mut |_, _| {}).is_err());
    }

    #[test]
    fn a_step_that_leaves_the_derivatives_domain_is_retried_shorter() {
        // The first trial step is (2 − 0)/100 = 0.02 s, twice the decay time.
        let start = DVector::from_element(1, 1.0);
        let tolerance = Tolerance {
            absolute: 1e-12,
            relative: 1e-9,
        };
        let explicit = dopri5(
            &mut decay_above_zero,
            0.0,
            2.0,
            &start,
            tolerance,
            &mut |_, _| {},
        );
        assert!(matches!(explicit, Ok(end) if end[0].abs() < 1e-9));
        let implicit = tr_bdf2(
            &mut decay_above_zero,
            0.0,
            2.0,
            &start,
            tolerance,
            &mut |_, _| {},
        );
        assert!(matches!(implicit, Ok((end, _)) if end[0].abs() < 1e-9));
        // A derivative that fails at the starting point itself is an error.
        let below = DVector::from_element(1, -1.0);
        assert!(dopri5(
            &mut decay_above_zero,
            0.0,
            2.0,
            &below,
            tolerance,
            &mut |_, _| {}
        )
        .is_err());
    }

    #[test]
    fn a_fast_decaying_component_below_tolerance_is_never_amplified() {
        // y' = −3000 y from a value far below the absolute tolerance. The
        // exact solution only decays, and an L-stable method must not make
        // it grow, however loose the tolerance and however long the step.
        let mut decay = |_: f64, y: &DVector<f64>| Ok::<_, Infallible>(y * -3000.0);
        let start = DVector::from_element(1, 1e-6);
        let tolerance = Tolerance {
            absolute: 1e-2,
            relative: 1e-2,
        };
        let mut largest: f64 = 0.0;
        let result = tr_bdf2(&mut decay, 0.0, 1000.0, &start, tolerance, &mut |_, y| {
            largest = largest.max(y[0].abs());
        });
        assert!(result.is_ok());
        assert!(largest <= 1e-6, "grew to {largest}");
    }

    fn oscillator(_: f64, y: &DVector<f64>) -> Result<DVector<f64>, Infallible> {
        Ok(DVector::from_vec(vec![y[1], -y[0]]))
    }

    /// The same oscillator as a second-order system: acceleration is minus position.
    fn restoring(_: f64, q: &DVector<f64>, _: &DVector<f64>) -> Result<DVector<f64>, Infallible> {
        Ok(-q)
    }

    /// Position after `steps` explicit Euler steps to t = 1 from (1, 0).
    fn explicit_euler_position(steps: usize) -> f64 {
        let h = 1.0 / steps as f64;
        let mut y = DVector::from_vec(vec![1.0, 0.0]);
        for step in 0..steps {
            y = match euler_step(&mut oscillator, step as f64 * h, &y, h) {
                Ok(next) => next,
                Err(never) => match never {},
            };
        }
        y[0]
    }

    /// Position and velocity after `steps` semi-implicit Euler steps of size `h` from (1, 0).
    fn semi_implicit_euler_state(steps: usize, h: f64) -> (f64, f64) {
        let mut q = DVector::from_element(1, 1.0);
        let mut v = DVector::from_element(1, 0.0);
        for step in 0..steps {
            (q, v) = match semi_implicit_euler_step(&mut restoring, step as f64 * h, &q, &v, h) {
                Ok(next) => next,
                Err(never) => match never {},
            };
        }
        (q[0], v[0])
    }

    #[test]
    fn explicit_euler_multiplies_oscillator_energy_by_one_plus_h_squared_every_step() {
        // With q' = v and v' = -q, one step gives
        // (q + h v)² + (v - h q)² = (1 + h²)(q² + v²): the cross terms cancel.
        let h: f64 = 0.05;
        let mut y = DVector::from_vec(vec![0.6, -0.8]);
        for step in 0..200 {
            let before = y.norm_squared();
            y = match euler_step(&mut oscillator, f64::from(step) * h, &y, h) {
                Ok(next) => next,
                Err(never) => match never {},
            };
            let growth = y.norm_squared() / before;
            assert!((growth - (1.0 + h * h)).abs() < 1e-12, "growth {growth}");
        }
    }

    #[test]
    fn semi_implicit_euler_keeps_a_nearby_energy_exactly_on_the_oscillator() {
        // The step leaves v² + q² - h q v unchanged, so the true energy
        // q² + v² stays between 1/(1 + h/2) and 1/(1 - h/2) of that constant.
        let h = 0.05;
        let modified = |q: f64, v: f64| v * v + q * q - h * q * v;
        let initial = modified(1.0, 0.0);
        for steps in [1, 7, 100, 20_000] {
            let (q, v) = semi_implicit_euler_state(steps, h);
            assert!((modified(q, v) - initial).abs() < 1e-11);
            let energy = q * q + v * v;
            assert!(energy >= initial / (1.0 + 0.5 * h) - 1e-11);
            assert!(energy <= initial / (1.0 - 0.5 * h) + 1e-11);
        }
    }

    #[test]
    fn both_euler_rules_halve_their_error_when_the_step_halves() {
        let exact = 1.0_f64.cos();
        let explicit = |steps: usize| (explicit_euler_position(steps) - exact).abs();
        let semi_implicit =
            |steps: usize| (semi_implicit_euler_state(steps, 1.0 / steps as f64).0 - exact).abs();
        let explicit_ratio = explicit(400) / explicit(800);
        let semi_implicit_ratio = semi_implicit(400) / semi_implicit(800);
        assert!(
            (explicit_ratio - 2.0).abs() < 0.05,
            "explicit {explicit_ratio}"
        );
        assert!(
            (semi_implicit_ratio - 2.0).abs() < 0.05,
            "semi-implicit {semi_implicit_ratio}"
        );
    }

    #[test]
    fn rk4_error_falls_sixteenfold_when_the_step_halves() {
        let error = |steps: usize| {
            let h = 1.0 / steps as f64;
            let mut y = DVector::from_vec(vec![1.0, 0.0]);
            for step in 0..steps {
                y = match rk4_step(&mut oscillator, step as f64 * h, &y, h) {
                    Ok(next) => next,
                    Err(never) => match never {},
                };
            }
            (y[0] - 1.0_f64.cos()).abs()
        };
        let ratio = error(20) / error(40);
        assert!((ratio - 16.0).abs() < 1.0, "observed ratio {ratio}");
    }

    #[test]
    fn dopri5_meets_its_tolerance_on_the_harmonic_oscillator() {
        let tolerance = Tolerance {
            absolute: 1e-10,
            relative: 1e-10,
        };
        let mut steps = 0;
        let y = dopri5(
            &mut oscillator,
            0.0,
            10.0,
            &DVector::from_vec(vec![1.0, 0.0]),
            tolerance,
            &mut |_, _| steps += 1,
        );
        let y = match y {
            Ok(y) => y,
            Err(error) => panic!("integration failed: {error}"),
        };
        assert!((y[0] - 10.0_f64.cos()).abs() < 1e-8);
        assert!((y[1] + 10.0_f64.sin()).abs() < 1e-8);
        assert!(steps > 10);
    }

    /// Robertson's chemical kinetics problem: three reaction rates spanning
    /// nine orders of magnitude (Robertson 1966; Hairer & Wanner, *Solving
    /// Ordinary Differential Equations II*, section IV.1).
    fn robertson(_: f64, y: &DVector<f64>) -> Result<DVector<f64>, Infallible> {
        let (a, b, c) = (0.04 * y[0], 1e4 * y[1] * y[2], 3e7 * y[1] * y[1]);
        Ok(DVector::from_vec(vec![-a + b, a - b - c, c]))
    }

    #[test]
    fn tr_bdf2_matches_the_explicit_solver_on_a_stiff_problem_with_far_fewer_steps() {
        let start = DVector::from_vec(vec![1.0, 0.0, 0.0]);
        let mut explicit_steps = 0;
        let reference = dopri5(
            &mut robertson,
            0.0,
            4.0,
            &start,
            Tolerance {
                absolute: 1e-13,
                relative: 1e-10,
            },
            &mut |_, _| explicit_steps += 1,
        );
        let reference = match reference {
            Ok(y) => y,
            Err(error) => panic!("explicit integration failed: {error}"),
        };
        let result = tr_bdf2(
            &mut robertson,
            0.0,
            4.0,
            &start,
            Tolerance {
                absolute: 1e-11,
                relative: 1e-7,
            },
            &mut |_, _| {},
        );
        let (y, report) = match result {
            Ok(found) => found,
            Err(error) => panic!("implicit integration failed: {error}"),
        };
        for i in 0..3 {
            let scale = reference[i].abs().max(1e-6);
            assert!(
                (y[i] - reference[i]).abs() < 1e-4 * scale,
                "component {i}: implicit {}, explicit {}",
                y[i],
                reference[i]
            );
        }
        // Mass is conserved by the reactions.
        assert!((y.sum() - 1.0).abs() < 1e-9);
        assert!(
            report.accepted_steps * 10 < explicit_steps,
            "implicit took {} steps, explicit {explicit_steps}",
            report.accepted_steps
        );
    }

    #[test]
    fn tr_bdf2_is_second_order_accurate() {
        // On the oscillator, tightening the tolerance by 1000 should cut the
        // error by roughly 100 for a second-order method with a third-order
        // error estimate; require at least a tenfold improvement and a small
        // final error.
        let error = |tolerance: f64| {
            let result = tr_bdf2(
                &mut oscillator,
                0.0,
                3.0,
                &DVector::from_vec(vec![1.0, 0.0]),
                Tolerance {
                    absolute: tolerance,
                    relative: tolerance,
                },
                &mut |_, _| {},
            );
            match result {
                Ok((y, _)) => (y[0] - 3.0_f64.cos()).abs(),
                Err(error) => panic!("{error}"),
            }
        };
        let (loose, tight) = (error(1e-5), error(1e-8));
        assert!(tight < loose / 10.0, "loose {loose}, tight {tight}");
        assert!(tight < 1e-6);
    }

    /// Intervals around and far below both integrators' minimum steps, as
    /// `(start, length)` in seconds. Each length is exactly representable at its start.
    const SHORT_INTERVALS: [(f64, f64); 6] = [
        (0.0, 1e-17),
        (0.0, 4e-14),
        (0.0, 5e-13),
        (0.0, 7e-12),
        (0.0, 6e-11),
        (0.25, 1.0 / 1_125_899_906_842_624.0), // 2⁻⁵⁰ s, about 9e-16 s
    ];

    #[test]
    fn dopri5_takes_an_interval_shorter_than_its_minimum_step_in_one_step() {
        let tolerance = Tolerance {
            absolute: 1e-10,
            relative: 1e-10,
        };
        let start = DVector::from_vec(vec![1.0, 0.0]);
        for (t0, length) in SHORT_INTERVALS {
            let (mut steps, mut last) = (0, t0);
            let end = dopri5(
                &mut oscillator,
                t0,
                t0 + length,
                &start,
                tolerance,
                &mut |t, _| {
                    steps += 1;
                    last = t;
                },
            );
            let end = match end {
                Ok(end) => end,
                Err(error) => panic!("{length} s from {t0} s: {error}"),
            };
            // The last step ends on the end time, to within rounding of the sum of several steps.
            assert!(
                (last - (t0 + length)).abs() <= 4.0 * f64::EPSILON * (t0 + length),
                "{length} s from {t0} s ended at {last}"
            );
            // Over so short a time the speed has changed by −length and the position not at all.
            assert_eq!(end[0], 1.0);
            assert!((end[1] + length).abs() < 1e-6 * length);
            if length < 1e-12 {
                assert_eq!(steps, 1, "{length} s from {t0} s");
            }
        }
        // No time at all: the starting state comes back and no step is reported.
        let mut steps = 0;
        let same = dopri5(&mut oscillator, 0.7, 0.7, &start, tolerance, &mut |_, _| {
            steps += 1;
        });
        assert!(matches!(same, Ok(end) if end == start));
        assert_eq!(steps, 0);
    }

    #[test]
    fn tr_bdf2_takes_an_interval_shorter_than_its_minimum_step_in_one_step() {
        let tolerance = Tolerance {
            absolute: 1e-10,
            relative: 1e-10,
        };
        let start = DVector::from_vec(vec![1.0, 0.0]);
        for (t0, length) in SHORT_INTERVALS {
            let mut last = t0;
            let result = tr_bdf2(
                &mut oscillator,
                t0,
                t0 + length,
                &start,
                tolerance,
                &mut |t, _| last = t,
            );
            let (end, report) = match result {
                Ok(found) => found,
                Err(error) => panic!("{length} s from {t0} s: {error}"),
            };
            // The last step ends on the end time, to within rounding of the sum of several steps.
            assert!(
                (last - (t0 + length)).abs() <= 4.0 * f64::EPSILON * (t0 + length),
                "{length} s from {t0} s ended at {last}"
            );
            assert_eq!(end[0], 1.0);
            assert!((end[1] + length).abs() < 1e-6 * length);
            if length < 1e-13 {
                assert_eq!(
                    (report.accepted_steps, report.rejected_steps),
                    (1, 0),
                    "{length} s from {t0} s"
                );
            }
        }
        let same = tr_bdf2(&mut oscillator, 0.7, 0.7, &start, tolerance, &mut |_, _| {});
        assert!(
            matches!(same, Ok((end, report)) if end == start && report == ImplicitReport::default())
        );
    }

    /// How closely the fixed-step implicit rules solve their step equations in these tests.
    const SOLVE: Tolerance = Tolerance {
        absolute: 1e-10,
        relative: 1e-10,
    };

    /// A swinging weight with unit length and gravity: a nonlinear system.
    fn pendulum(_: f64, y: &DVector<f64>) -> Result<DVector<f64>, Infallible> {
        Ok(DVector::from_vec(vec![y[1], -y[0].sin()]))
    }

    #[test]
    fn each_rule_multiplies_the_test_equation_by_its_amplification_factor() {
        // y' = λ y with λ = −k: one step of size h multiplies y by R(−hk).
        for (k, h) in [(1.0, 0.1), (4.0, 0.25), (50.0, 0.1), (3000.0, 0.1)] {
            let z = -k * h;
            let mut decay = |_: f64, y: &DVector<f64>| Ok::<_, Infallible>(y * -k);
            let start = DVector::from_element(1, 0.7);
            let explicit = match euler_step(&mut decay, 0.0, &start, h) {
                Ok(next) => next[0] / 0.7,
                Err(never) => match never {},
            };
            assert!((explicit - amplification::explicit_euler(z)).abs() < 1e-12 * z.abs().max(1.0));
            let backward = match backward_euler_step(&mut decay, 0.0, &start, h, SOLVE) {
                Ok(next) => next[0] / 0.7,
                Err(error) => panic!("backward Euler: {error}"),
            };
            assert!(
                (backward - amplification::backward_euler(z)).abs() < 1e-9,
                "z = {z}: backward Euler factor {backward}"
            );
            let composite = match tr_bdf2_step(&mut decay, 0.0, &start, h, SOLVE) {
                Ok(next) => next[0] / 0.7,
                Err(error) => panic!("TR-BDF2: {error}"),
            };
            assert!(
                (composite - amplification::tr_bdf2(z)).abs() < 1e-9,
                "z = {z}: TR-BDF2 factor {composite}"
            );
        }
    }

    #[test]
    fn implicit_factors_never_exceed_one_and_tr_bdf2_removes_the_fastest_decay() {
        // Sampled over twelve orders of magnitude of step × rate.
        let mut z = -1e-6;
        let mut previous = f64::INFINITY;
        while z > -1e6 {
            let backward = amplification::backward_euler(z);
            assert!(backward > 0.0 && backward < 1.0);
            assert!(amplification::tr_bdf2(z).abs() <= 1.0, "z = {z}");
            // Past the point where its factor changes sign, TR-BDF2's factor shrinks steadily.
            if z < -20.0 {
                let size = amplification::tr_bdf2(z).abs();
                assert!(size < previous, "z = {z}");
                previous = size;
            }
            z *= 1.5;
        }
        assert!(amplification::tr_bdf2(-1e9).abs() < 1e-8);
        // Explicit Euler is safe only down to z = −2.
        assert!(amplification::explicit_euler(-2.0).abs() <= 1.0);
        assert!(amplification::explicit_euler(-2.01).abs() > 1.0);
        // For small z all three agree with e^z to first order, TR-BDF2 to second.
        let z: f64 = -1e-3;
        assert!((amplification::explicit_euler(z) - z.exp()).abs() < z * z);
        assert!((amplification::backward_euler(z) - z.exp()).abs() < z * z);
        assert!((amplification::tr_bdf2(z) - z.exp()).abs() < z.abs().powi(3));
    }

    #[test]
    fn the_fixed_tr_bdf2_step_is_the_step_the_adaptive_integrator_takes() {
        // The adaptive integrator's first trial step is a hundredth of the
        // interval; with a loose tolerance it is accepted as it stands.
        let start = DVector::from_vec(vec![1.2, -0.3]);
        let tolerance = Tolerance {
            absolute: 1e-3,
            relative: 1e-3,
        };
        let mut first: Option<(f64, DVector<f64>)> = None;
        let adaptive = tr_bdf2(&mut pendulum, 0.0, 0.5, &start, tolerance, &mut |t, y| {
            if first.is_none() {
                first = Some((t, y.clone()));
            }
        });
        assert!(adaptive.is_ok());
        let Some((time, state)) = first else {
            panic!("the integrator took no step");
        };
        assert_eq!(time, 0.005);
        let fixed = match tr_bdf2_step(&mut pendulum, 0.0, &start, 0.005, tolerance) {
            Ok(next) => next,
            Err(error) => panic!("{error}"),
        };
        assert_eq!(fixed, state);
    }

    #[test]
    fn backward_euler_is_first_order_and_the_fixed_tr_bdf2_step_second_order() {
        // Angle of the pendulum at t = 1 from (1, 0), against a tight explicit reference.
        let start = DVector::from_vec(vec![1.0, 0.0]);
        let reference = match dopri5(
            &mut pendulum,
            0.0,
            1.0,
            &start,
            Tolerance {
                absolute: 1e-13,
                relative: 1e-13,
            },
            &mut |_, _| {},
        ) {
            Ok(y) => y[0],
            Err(error) => panic!("{error}"),
        };
        type Rule = fn(f64, &DVector<f64>, f64) -> DVector<f64>;
        let backward: Rule = |t, y, h| match backward_euler_step(&mut pendulum, t, y, h, SOLVE) {
            Ok(next) => next,
            Err(error) => panic!("{error}"),
        };
        let composite: Rule = |t, y, h| match tr_bdf2_step(&mut pendulum, t, y, h, SOLVE) {
            Ok(next) => next,
            Err(error) => panic!("{error}"),
        };
        let error = |rule: Rule, steps: usize| {
            let h = 1.0 / steps as f64;
            let mut y = start.clone();
            for step in 0..steps {
                y = rule(step as f64 * h, &y, h);
            }
            (y[0] - reference).abs()
        };
        let first_order = error(backward, 200) / error(backward, 400);
        assert!((first_order - 2.0).abs() < 0.05, "ratio {first_order}");
        let second_order = error(composite, 50) / error(composite, 100);
        assert!((second_order - 4.0).abs() < 0.1, "ratio {second_order}");
    }

    #[test]
    fn a_fixed_implicit_step_that_leaves_the_domain_is_reported_as_not_solved() {
        // The first Newton trial point is y (1 − 100 h): below zero for h above 0.01 s.
        let start = DVector::from_element(1, 1.0);
        for h in [0.02, 0.5] {
            assert!(matches!(
                backward_euler_step(&mut decay_above_zero, 0.0, &start, h, SOLVE),
                Err(ImplicitStepError::NotSolved { time, step }) if time == 0.0 && step == h
            ));
        }
        assert!(
            matches!(backward_euler_step(&mut decay_above_zero, 0.0, &start, 0.005, SOLVE),
            Ok(next) if (next[0] - 1.0 / 1.5).abs() < 1e-9)
        );
        // Starting outside the domain is the derivative's own failure.
        let below = DVector::from_element(1, -1.0);
        assert!(matches!(
            tr_bdf2_step(&mut decay_above_zero, 0.0, &below, 0.001, SOLVE),
            Err(ImplicitStepError::Derivative("below zero"))
        ));
    }
}
