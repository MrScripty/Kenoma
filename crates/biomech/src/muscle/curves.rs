//! The four dimensionless curves of the muscle–tendon model.

/// Coefficients of the three Gaussian-like terms of the active force–length
/// curve, `(b1, b2, b3, b4)` for each term (OpenSim 4.6
/// `DeGrooteFregly2016Muscle.h`, lines 950–961).
const ACTIVE: [[f64; 4]; 3] = [
    [
        0.8150671134243542,
        1.055033428970575,
        0.162384573599574,
        0.063303448465465,
    ],
    [
        0.433004984392647,
        0.716775413397760,
        -0.029947116970696,
        0.200356847296188,
    ],
    [0.1, 1.0, 0.353553390593274, 0.0],
];
/// Exponential shape factor of the passive force–length curve.
const PASSIVE_SHAPE: f64 = 4.0;
/// Normalised fibre length at which the passive curve is zero.
const MIN_NORM_FIBER_LENGTH: f64 = 0.2;
/// Tendon curve constants `c1`, `c2`, `c3`.
const TENDON: [f64; 3] = [0.200, 1.0, 0.200];
/// Force–velocity constants `d1`…`d4`.
const VELOCITY: [f64; 4] = [-0.3211346127989808, -8.149, -0.374, 0.8825327733249912];

/// Active force–length multiplier and its slope at normalised fibre length `l`.
///
/// The multiplier is 1 at the optimal length (`l = 1`) and falls towards 0 on
/// both sides.
pub fn active_force_length(l: f64) -> (f64, f64) {
    let (mut value, mut slope) = (0.0, 0.0);
    for [b1, b2, b3, b4] in ACTIVE {
        let width = b3 + b4 * l;
        let u = (l - b2) / width;
        let term = b1 * (-0.5 * u * u).exp();
        // Where a term's width passes through zero the term and its slope
        // both tend to zero, but the slope's factors are 0 × ∞ there.
        if term == 0.0 || !term.is_finite() {
            continue;
        }
        let du = (width - (l - b2) * b4) / (width * width);
        value += term;
        slope -= term * u * du;
    }
    (value, slope)
}

/// Passive force–length multiplier and its slope at normalised fibre length
/// `l`. `strain_at_one` is the fibre strain at which the passive force equals
/// the maximum isometric force (0.6 by default).
pub fn passive_force_length(l: f64, strain_at_one: f64) -> (f64, f64) {
    let rate = PASSIVE_SHAPE / strain_at_one;
    let offset = (rate * (MIN_NORM_FIBER_LENGTH - 1.0)).exp();
    let denominator = PASSIVE_SHAPE.exp() - offset;
    let exponential = (rate * (l - 1.0)).exp();
    (
        (exponential - offset) / denominator,
        rate * exponential / denominator,
    )
}

/// Force–velocity multiplier and its slope at normalised fibre velocity `v`
/// (negative when shortening). The multiplier is 0 at `v = −1`, 1 at rest and
/// about 1.79 at `v = +1`.
pub fn force_velocity(v: f64) -> (f64, f64) {
    let [d1, d2, d3, d4] = VELOCITY;
    let w = d2 * v + d3;
    (d1 * w.asinh() + d4, d1 * d2 / (w * w + 1.0).sqrt())
}

/// The normalised fibre velocity at which the force–velocity multiplier equals `multiplier`.
pub fn force_velocity_inverse(multiplier: f64) -> f64 {
    let [d1, d2, d3, d4] = VELOCITY;
    (((multiplier - d4) / d1).sinh() - d3) / d2
}

fn tendon_stiffness(strain_at_one: f64) -> f64 {
    let [c1, c2, c3] = TENDON;
    ((1.0 + c3) / c1).ln() / (1.0 + strain_at_one - c2)
}

/// Normalised tendon force and its slope at normalised tendon length `l`.
/// `strain_at_one` is the tendon strain at which the force equals the maximum
/// isometric force (0.049 by default). The force is zero at slack length.
pub fn tendon_force(l: f64, strain_at_one: f64) -> (f64, f64) {
    let [c1, c2, c3] = TENDON;
    let k = tendon_stiffness(strain_at_one);
    let exponential = c1 * (k * (l - c2)).exp();
    (exponential - c3, k * exponential)
}

/// The normalised tendon length at which the normalised tendon force equals `force`.
pub fn tendon_length(force: f64, strain_at_one: f64) -> f64 {
    let [c1, c2, c3] = TENDON;
    ((force + c3) / c1).ln() / tendon_stiffness(strain_at_one) + c2
}

/// Area under the passive force–length curve from its zero (normalised
/// length 0.2) to `l`: the passive elastic energy of the fibres divided by
/// maximum isometric force × optimal fibre length.
pub fn passive_energy(l: f64, strain_at_one: f64) -> f64 {
    let rate = PASSIVE_SHAPE / strain_at_one;
    let offset = (rate * (MIN_NORM_FIBER_LENGTH - 1.0)).exp();
    let denominator = PASSIVE_SHAPE.exp() - offset;
    (((rate * (l - 1.0)).exp() - offset) / rate - offset * (l - MIN_NORM_FIBER_LENGTH))
        / denominator
}

/// Area under the tendon curve from slack length to `l`: the tendon's elastic
/// energy divided by maximum isometric force × tendon slack length.
pub fn tendon_energy(l: f64, strain_at_one: f64) -> f64 {
    let [c1, c2, c3] = TENDON;
    let k = tendon_stiffness(strain_at_one);
    c1 / k * ((k * (l - c2)).exp() - (k * (1.0 - c2)).exp()) - c3 * (l - 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_force_length_is_finite_where_a_term_has_zero_width() {
        // The third term's width b3 + b4 l is zero at this length.
        let (value, slope) = active_force_length(0.149_468_896_994_696_2);
        assert!(value.is_finite() && slope.is_finite());
        let (near, near_slope) = active_force_length(0.1495);
        assert!((value - near).abs() < 1e-4 && (slope - near_slope).abs() < 1e-2);
    }

    fn slope_matches(f: impl Fn(f64) -> (f64, f64), x: f64) {
        let h = 1e-6;
        let numeric = (f(x + h).0 - f(x - h).0) / (2.0 * h);
        assert!(
            (numeric - f(x).1).abs() < 1e-7 * numeric.abs().max(1.0),
            "at {x}"
        );
    }

    #[test]
    fn curves_pass_through_their_defining_points() {
        assert!((active_force_length(1.0).0 - 1.0).abs() < 1e-12);
        assert!(passive_force_length(0.2, 0.6).0.abs() < 1e-15);
        assert!((passive_force_length(1.6, 0.6).0 - 1.0).abs() < 1e-12);
        assert!(force_velocity(-1.0).0.abs() < 1e-12);
        assert!((force_velocity(0.0).0 - 1.0).abs() < 1e-12);
        assert!(tendon_force(1.0, 0.049).0.abs() < 1e-15);
        assert!((tendon_force(1.049, 0.049).0 - 1.0).abs() < 1e-12);
    }

    #[test]
    fn slopes_are_the_derivatives_of_the_curves() {
        for x in [0.45, 0.8, 1.0, 1.3, 1.7] {
            slope_matches(active_force_length, x);
            slope_matches(|l| passive_force_length(l, 0.6), x);
        }
        for v in [-0.9, -0.3, 0.0, 0.4, 0.95] {
            slope_matches(force_velocity, v);
        }
        for l in [0.995, 1.0, 1.02, 1.05] {
            slope_matches(|x| tendon_force(x, 0.049), l);
        }
    }

    #[test]
    fn energies_are_the_integrals_of_the_force_curves() {
        let h = 1e-6;
        for l in [0.6, 1.0, 1.3, 1.55] {
            let slope = (passive_energy(l + h, 0.6) - passive_energy(l - h, 0.6)) / (2.0 * h);
            assert!((slope - passive_force_length(l, 0.6).0).abs() < 1e-8);
        }
        for l in [1.0, 1.02, 1.045] {
            let slope = (tendon_energy(l + h, 0.049) - tendon_energy(l - h, 0.049)) / (2.0 * h);
            assert!((slope - tendon_force(l, 0.049).0).abs() < 1e-8);
        }
        assert_eq!(passive_energy(0.2, 0.6), 0.0);
        assert_eq!(tendon_energy(1.0, 0.049), 0.0);
    }

    #[test]
    fn inverses_undo_the_curves() {
        for v in [-1.0, -0.4, 0.0, 0.7] {
            assert!((force_velocity_inverse(force_velocity(v).0) - v).abs() < 1e-12);
        }
        for l in [0.99, 1.0, 1.03, 1.06] {
            assert!((tendon_length(tendon_force(l, 0.049).0, 0.049) - l).abs() < 1e-12);
        }
    }

    #[test]
    fn force_falls_with_shortening_speed_and_rises_with_stretch() {
        // The force–velocity and both elastic curves increase monotonically.
        let mut last = (f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for step in 0..=200 {
            let s = f64::from(step) / 200.0;
            let now = (
                force_velocity(-1.0 + 2.0 * s).0,
                passive_force_length(0.2 + 1.6 * s, 0.6).0,
                tendon_force(0.99 + 0.08 * s, 0.049).0,
            );
            assert!(now.0 > last.0 && now.1 > last.1 && now.2 > last.2);
            last = now;
        }
    }
}
