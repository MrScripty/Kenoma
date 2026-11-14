//! Explicit time integration of first-order systems `dy/dt = f(t, y)`.

use nalgebra::DVector;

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
        let factor = if error_norm == 0.0 {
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::convert::Infallible;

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
}
