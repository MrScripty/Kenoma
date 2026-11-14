//! Explicit time integration of first-order systems `dy/dt = f(t, y)`.

use nalgebra::{DMatrix, DVector};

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
    let mut h = (t1 - t0) / 100.0;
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
                if h < MINIMUM_STEP {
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
        if h < MINIMUM_STEP && t < t1 {
            return Err(IntegrationError::StepTooSmall {
                time: t,
                minimum: MINIMUM_STEP,
            });
        }
    }
    Ok(y)
}

/// The two implicit stage increments of a TR-BDF2 step and the new state.
type Stages = (DVector<f64>, DVector<f64>, DVector<f64>);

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
pub fn tr_bdf2<E>(
    derivative: &mut impl FnMut(f64, &DVector<f64>) -> Result<DVector<f64>, E>,
    t0: f64,
    t1: f64,
    y0: &DVector<f64>,
    tolerance: Tolerance,
    observe: &mut impl FnMut(f64, &DVector<f64>),
) -> Result<(DVector<f64>, ImplicitReport), ImplicitError<E>> {
    const MINIMUM_STEP: f64 = 1e-13;
    const NEWTON_ITERATIONS: usize = 8;
    let gamma = 2.0 - std::f64::consts::SQRT_2;
    let d = gamma / 2.0;
    let w = std::f64::consts::SQRT_2 / 4.0;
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
    let mut h = ((t1 - t0) / 100.0).max(MINIMUM_STEP);
    let mut f0 = eval(t, &y)?;
    while t < t1 {
        h = h.min(t1 - t);
        // Finite-difference Jacobian at the start of the step.
        let mut jacobian = DMatrix::zeros(n, n);
        for column in 0..n {
            let delta = 1e-7 * y[column].abs().max(1e-3);
            let mut shifted = y.clone();
            shifted[column] += delta;
            jacobian.set_column(column, &((eval(t, &shifted)? - &f0) / delta));
        }
        report.jacobians += 1;
        let factor = (DMatrix::identity(n, n) - &jacobian * (d * h)).lu();

        // Solves z = h f(time, base + d z) by Newton's method from `guess`.
        let mut stage = |time: f64,
                         base: &DVector<f64>,
                         guess: DVector<f64>|
         -> Result<Option<DVector<f64>>, ImplicitError<E>> {
            let mut z = guess;
            for _ in 0..NEWTON_ITERATIONS {
                let point = base + &z * d;
                // A point outside the derivative's domain means the step is
                // too long: give up on this stage so the step is retried shorter.
                let Ok(slope) = eval(time, &point) else {
                    return Ok(None);
                };
                let residual = &z - slope * h;
                let Some(change) = factor.solve(&residual) else {
                    return Ok(None);
                };
                z -= &change;
                let size = (0..n)
                    .map(|i| (change[i] * d / scale_of(&point, &point, i)).abs())
                    .fold(0.0, f64::max);
                if !size.is_finite() {
                    return Ok(None);
                }
                if size < 1e-3 {
                    return Ok(Some(z));
                }
            }
            Ok(None)
        };

        let z1 = &f0 * h;
        let attempt = (|| -> Result<Option<Stages>, ImplicitError<E>> {
            let Some(z2) = stage(t + gamma * h, &(&y + &z1 * d), z1.clone())? else {
                return Ok(None);
            };
            let base = &y + &z1 * w + &z2 * w;
            let Some(z3) = stage(t + h, &base, z2.clone())? else {
                return Ok(None);
            };
            let candidate = &base + &z3 * d;
            Ok(Some((z2, z3, candidate)))
        })()?;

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
}
